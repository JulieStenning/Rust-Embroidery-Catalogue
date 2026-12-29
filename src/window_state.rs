// SPDX-FileCopyrightText: 2026 Julie Stenning
// SPDX-License-Identifier: GPL-3.0-or-later

//! Main application window geometry persistence (size, position, and maximised state).
//!
//! Geometry is stored per-machine in `window_state.json` (outside the SQLite
//! catalogue database) so display-specific coordinates never travel inside
//! database backups and can be restored immediately at startup.

use crate::paths::{window_state_path, AppPaths};
use serde::{Deserialize, Serialize};
use std::path::Path;
use std::sync::Mutex;
use tauri::{PhysicalPosition, PhysicalSize, Position, Size, WebviewWindow};

/// Minimum sane window dimensions enforced when restoring persisted state.
pub const MIN_WINDOW_WIDTH: u32 = 640;
pub const MIN_WINDOW_HEIGHT: u32 = 480;

/// Persisted main window geometry in physical screen coordinates.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct WindowState {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub maximized: bool,
}

/// Physical bounding rectangle of a connected monitor's usable work area.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MonitorRect {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

/// Managed Tauri state tracking the latest valid (non-minimised) window bounds.
///
/// Tracking normal bounds on move/resize ensures that if the user maximises the
/// window and then closes the app, the underlying normal size and position are
/// preserved alongside `maximized: true`.
#[derive(Default)]
pub struct WindowStateTracker {
    state: Mutex<Option<WindowState>>,
}

impl WindowStateTracker {
    /// Seed or overwrite the tracked window state.
    pub fn set(&self, state: WindowState) {
        if let Ok(mut guard) = self.state.lock() {
            *guard = Some(state);
        }
    }

    /// Return a copy of the currently tracked window state, if any.
    pub fn get(&self) -> Option<WindowState> {
        self.state.lock().ok().and_then(|guard| *guard)
    }

    /// Record the latest bounds from a live window event (Moved / Resized / Close).
    ///
    /// - Minimised windows are ignored so Windows' iconic (-32000, -32000) coordinates
    ///   never overwrite valid bounds.
    /// - When maximised, only the `maximized` flag is updated; the previously recorded
    ///   normal (unmaximised) `x, y, width, height` are preserved.
    pub fn record_from_window(&self, window: &WebviewWindow) {
        if window.is_minimized().unwrap_or(false) {
            return;
        }

        let maximized = window.is_maximized().unwrap_or(false);
        if maximized {
            if let Ok(mut guard) = self.state.lock() {
                if let Some(existing) = guard.as_mut() {
                    existing.maximized = true;
                } else if let (Ok(pos), Ok(size)) = (window.outer_position(), window.inner_size()) {
                    if size.width > 0 && size.height > 0 {
                        *guard = Some(WindowState {
                            x: pos.x,
                            y: pos.y,
                            width: size.width,
                            height: size.height,
                            maximized: true,
                        });
                    }
                }
            }
            return;
        }

        if let (Ok(pos), Ok(size)) = (window.outer_position(), window.inner_size()) {
            if size.width > 0 && size.height > 0 {
                self.set(WindowState {
                    x: pos.x,
                    y: pos.y,
                    width: size.width,
                    height: size.height,
                    maximized: false,
                });
            }
        }
    }
}

/// Compute the overlapping area (in square pixels) between a window rectangle
/// and a monitor work area.
fn overlap_area(win: WindowState, mon: MonitorRect) -> u64 {
    let win_left = win.x as i64;
    let win_top = win.y as i64;
    let win_right = win_left + win.width as i64;
    let win_bottom = win_top + win.height as i64;

    let mon_left = mon.x as i64;
    let mon_top = mon.y as i64;
    let mon_right = mon_left + mon.width as i64;
    let mon_bottom = mon_top + mon.height as i64;

    let overlap_w = (win_right.min(mon_right) - win_left.max(mon_left)).max(0) as u64;
    let overlap_h = (win_bottom.min(mon_bottom) - win_top.max(mon_top)).max(0) as u64;
    overlap_w.saturating_mul(overlap_h)
}

/// Validate and clamp a persisted `WindowState` against the currently connected
/// monitors' work areas.
///
/// Returns `None` if the saved geometry is degenerate or does not intersect any
/// connected monitor (e.g. an external display was disconnected), signalling
/// the caller to keep the default centred window bounds.
pub fn sanitize_window_state(saved: WindowState, monitors: &[MonitorRect]) -> Option<WindowState> {
    if saved.width == 0 || saved.height == 0 {
        return None;
    }

    if monitors.is_empty() {
        return Some(WindowState {
            width: saved.width.max(MIN_WINDOW_WIDTH),
            height: saved.height.max(MIN_WINDOW_HEIGHT),
            ..saved
        });
    }

    // Choose the monitor with the largest overlap area with the saved window.
    let best_monitor = monitors
        .iter()
        .copied()
        .filter(|m| m.width > 0 && m.height > 0)
        .map(|m| (m, overlap_area(saved, m)))
        .filter(|(_, area)| *area > 0)
        .max_by_key(|(_, area)| *area)
        .map(|(m, _)| m)?;

    let min_w = MIN_WINDOW_WIDTH.min(best_monitor.width);
    let min_h = MIN_WINDOW_HEIGHT.min(best_monitor.height);
    let width = saved.width.clamp(min_w, best_monitor.width);
    let height = saved.height.clamp(min_h, best_monitor.height);

    let max_x = best_monitor
        .x
        .saturating_add((best_monitor.width.saturating_sub(width)) as i32);
    let max_y = best_monitor
        .y
        .saturating_add((best_monitor.height.saturating_sub(height)) as i32);

    let x = saved.x.clamp(best_monitor.x, max_x.max(best_monitor.x));
    let y = saved.y.clamp(best_monitor.y, max_y.max(best_monitor.y));

    Some(WindowState {
        x,
        y,
        width,
        height,
        maximized: saved.maximized,
    })
}

/// Read persisted window state from `path`. Missing or unreadable files return `None`.
pub fn load_window_state_from_path(path: &Path) -> Option<WindowState> {
    let raw = std::fs::read_to_string(path).ok()?;
    match serde_json::from_str::<WindowState>(&raw) {
        Ok(state) => Some(state),
        Err(err) => {
            tracing::warn!(
                "Ignoring invalid window state file {}: {}",
                path.display(),
                err
            );
            None
        }
    }
}

/// Atomically persist `state` to `path` (creating parent directories if needed).
pub fn save_window_state_to_path(path: &Path, state: &WindowState) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)?;
        }
    }
    let json = serde_json::to_string_pretty(state)
        .map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?;

    let tmp_path = path.with_extension("json.tmp");
    std::fs::write(&tmp_path, json)?;
    std::fs::rename(&tmp_path, path)?;
    Ok(())
}

/// Restore saved window geometry onto `window` during startup, validating against
/// currently connected monitors.
pub fn restore_window_state(
    window: &WebviewWindow,
    paths: &AppPaths,
    tracker: &WindowStateTracker,
) {
    let path = window_state_path(paths);
    let Some(saved) = load_window_state_from_path(&path) else {
        tracker.record_from_window(window);
        return;
    };

    let monitors: Vec<MonitorRect> = window
        .available_monitors()
        .unwrap_or_default()
        .into_iter()
        .map(|m| {
            let area = m.work_area();
            MonitorRect {
                x: area.position.x,
                y: area.position.y,
                width: area.size.width,
                height: area.size.height,
            }
        })
        .collect();

    let Some(valid) = sanitize_window_state(saved, &monitors) else {
        tracing::info!(
            "Saved window state ({}, {}, {}x{}) is off-screen for current monitors; using default centred bounds",
            saved.x,
            saved.y,
            saved.width,
            saved.height
        );
        tracker.record_from_window(window);
        return;
    };

    let _ = window.set_size(Size::Physical(PhysicalSize::new(valid.width, valid.height)));
    let _ = window.set_position(Position::Physical(PhysicalPosition::new(valid.x, valid.y)));
    if valid.maximized {
        let _ = window.maximize();
    }
    tracker.set(valid);
}

/// Flush the latest tracked window geometry to disk (called on window close).
pub fn persist_window_state(
    window: &WebviewWindow,
    paths: &AppPaths,
    tracker: &WindowStateTracker,
) {
    tracker.record_from_window(window);
    if let Some(state) = tracker.get() {
        let path = window_state_path(paths);
        if let Err(err) = save_window_state_to_path(&path, &state) {
            tracing::warn!(
                "Failed to persist window state to {}: {}",
                path.display(),
                err
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn primary_1080p() -> MonitorRect {
        MonitorRect {
            x: 0,
            y: 0,
            width: 1920,
            height: 1040,
        }
    }

    #[test]
    fn sanitize_keeps_valid_in_bounds_window() {
        let saved = WindowState {
            x: 120,
            y: 80,
            width: 1400,
            height: 900,
            maximized: false,
        };
        let result = sanitize_window_state(saved, &[primary_1080p()]);
        assert_eq!(result, Some(saved));
    }

    #[test]
    fn sanitize_clamps_oversized_window_to_monitor() {
        let saved = WindowState {
            x: 100,
            y: 100,
            width: 2500,
            height: 1400,
            maximized: false,
        };
        let result = sanitize_window_state(saved, &[primary_1080p()]).unwrap();
        assert_eq!(result.width, 1920);
        assert_eq!(result.height, 1040);
        assert_eq!(result.x, 0);
        assert_eq!(result.y, 0);
    }

    #[test]
    fn sanitize_enforces_minimum_dimensions() {
        let saved = WindowState {
            x: 50,
            y: 50,
            width: 200,
            height: 150,
            maximized: false,
        };
        let result = sanitize_window_state(saved, &[primary_1080p()]).unwrap();
        assert_eq!(result.width, MIN_WINDOW_WIDTH);
        assert_eq!(result.height, MIN_WINDOW_HEIGHT);
    }

    #[test]
    fn sanitize_rejects_completely_off_screen_disconnected_monitor() {
        // Saved on a secondary monitor to the right (x = 2000) that is no longer attached.
        let saved = WindowState {
            x: 2000,
            y: 100,
            width: 1280,
            height: 800,
            maximized: false,
        };
        assert_eq!(sanitize_window_state(saved, &[primary_1080p()]), None);
    }

    #[test]
    fn sanitize_picks_secondary_monitor_with_negative_coordinates() {
        let left_monitor = MonitorRect {
            x: -1920,
            y: 0,
            width: 1920,
            height: 1040,
        };
        let saved = WindowState {
            x: -1700,
            y: 60,
            width: 1400,
            height: 900,
            maximized: true,
        };
        let result = sanitize_window_state(saved, &[primary_1080p(), left_monitor]);
        assert_eq!(result, Some(saved));
    }

    #[test]
    fn sanitize_rejects_zero_dimensions() {
        let saved = WindowState {
            x: 0,
            y: 0,
            width: 0,
            height: 800,
            maximized: false,
        };
        assert_eq!(sanitize_window_state(saved, &[primary_1080p()]), None);
    }

    #[test]
    fn save_and_load_round_trip() {
        let dir = std::env::temp_dir().join(format!(
            "embroidery_window_state_test_{}",
            std::process::id()
        ));
        let path = dir.join("window_state.json");
        let _ = std::fs::remove_dir_all(&dir);

        let expected = WindowState {
            x: 240,
            y: 110,
            width: 1500,
            height: 920,
            maximized: true,
        };
        save_window_state_to_path(&path, &expected).expect("save window state");
        let loaded = load_window_state_from_path(&path);
        assert_eq!(loaded, Some(expected));

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn load_returns_none_on_missing_or_corrupt_file() {
        let dir = std::env::temp_dir().join(format!(
            "embroidery_window_state_corrupt_{}",
            std::process::id()
        ));
        let path = dir.join("window_state.json");
        let _ = std::fs::remove_dir_all(&dir);

        assert_eq!(load_window_state_from_path(&path), None);

        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(&path, "{not valid json").unwrap();
        assert_eq!(load_window_state_from_path(&path), None);

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn window_state_path_isolates_dev_and_installed_modes() {
        let dev_paths = AppPaths {
            mode: crate::paths::ExecutionMode::Dev,
            data_root: std::path::PathBuf::from("D:/tmp/dev_root"),
            embroidery_designs_dir: std::path::PathBuf::from("D:/tmp/dev_root/designs"),
            database_dir: std::path::PathBuf::from("D:/tmp/dev_root/db"),
            database_path: std::path::PathBuf::from("D:/tmp/dev_root/db/EmbroideryCatalogue.db"),
            log_dir: std::path::PathBuf::from("D:/tmp/dev_root/logs"),
        };
        assert_eq!(
            window_state_path(&dev_paths),
            std::path::PathBuf::from("D:/tmp/dev_root/window_state.json")
        );

        let installed_paths = AppPaths {
            mode: crate::paths::ExecutionMode::Installed,
            ..dev_paths
        };
        let installed_window_path = window_state_path(&installed_paths);
        assert_eq!(
            installed_window_path.file_name().and_then(|n| n.to_str()),
            Some("window_state.json")
        );
        assert_eq!(
            installed_window_path.parent(),
            crate::paths::bootstrap_config_path().parent()
        );
    }
}
