// SPDX-FileCopyrightText: 2026 Julie Stenning
// SPDX-License-Identifier: GPL-3.0-or-later

//! In-process Read-Only secondary window management.
//!
//! Opens real OS windows (`WebviewWindow`) inside the single running Tauri
//! process so users can Alt+Tab between windows and place searches side by side
//! across dual monitors without risking cross-process SQLite locks, Windows
//! file-handle conflicts during Restore/Migration, or stale data.

use serde::Serialize;
use std::sync::atomic::{AtomicU64, Ordering};
use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindowBuilder};

/// Prefix shared by all secondary read-only window labels.
pub const READONLY_WINDOW_PREFIX: &str = "readonly-";

/// Maximum number of simultaneous read-only secondary windows.
pub const MAX_READONLY_WINDOWS: usize = 4;

/// Event emitted to `"main"` whenever the count of open read-only windows changes.
pub const READONLY_WINDOW_COUNT_EVENT: &str = "app:readonly-window-count";

/// Event emitted to all `readonly-*` windows after a catalogue edit in `"main"`.
pub const CATALOGUE_MUTATED_EVENT: &str = "app:catalogue-mutated";

/// Managed Tauri state generating unique labels for read-only secondary windows.
#[derive(Default)]
pub struct ReadOnlyWindowManager {
    next_id: AtomicU64,
}

impl ReadOnlyWindowManager {
    fn next_label(&self) -> String {
        let id = self.next_id.fetch_add(1, Ordering::SeqCst) + 1;
        format!("{READONLY_WINDOW_PREFIX}{id}")
    }
}

/// Result returned to the frontend by `open_readonly_window`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OpenReadOnlyWindowResult {
    pub opened: bool,
    pub label: String,
    pub count: usize,
    pub at_limit: bool,
}

/// Return true if `label` belongs to a secondary read-only window.
pub fn is_readonly_label(label: &str) -> bool {
    label.starts_with(READONLY_WINDOW_PREFIX)
}

/// Build the OS window title for the Nth (1-indexed) read-only window so
/// Alt+Tab and the Windows taskbar clearly distinguish it from the main window.
pub fn readonly_window_title(open_index: usize) -> String {
    if open_index <= 1 {
        "Embroidery Catalogue — Read-Only View".to_string()
    } else {
        format!("Embroidery Catalogue — Read-Only View #{open_index}")
    }
}

/// Return the number of currently open read-only secondary windows.
pub fn count_readonly_windows(app_handle: &AppHandle) -> usize {
    app_handle
        .webview_windows()
        .keys()
        .filter(|label| is_readonly_label(label))
        .count()
}

/// Notify `"main"` of the current number of open read-only windows.
pub fn emit_readonly_window_count(app_handle: &AppHandle) {
    let count = count_readonly_windows(app_handle);
    if let Some(main_win) = app_handle.get_webview_window("main") {
        let _ = main_win.emit(READONLY_WINDOW_COUNT_EVENT, count);
    }
}

/// Open a new read-only secondary window inside the current process, or focus
/// an existing read-only window if `MAX_READONLY_WINDOWS` is already reached.
pub fn open_readonly_window_for_app(
    app_handle: &AppHandle,
) -> Result<OpenReadOnlyWindowResult, String> {
    let mut existing: Vec<(String, tauri::WebviewWindow)> = app_handle
        .webview_windows()
        .into_iter()
        .filter(|(label, _)| is_readonly_label(label))
        .collect();
    existing.sort_by(|a, b| a.0.cmp(&b.0));

    if existing.len() >= MAX_READONLY_WINDOWS {
        let (label, win) = existing.pop().unwrap();
        let _ = win.unminimize();
        let _ = win.show();
        let _ = win.set_focus();
        let count = count_readonly_windows(app_handle);
        return Ok(OpenReadOnlyWindowResult {
            opened: false,
            label,
            count,
            at_limit: true,
        });
    }

    let label = if let Some(mgr) = app_handle.try_state::<ReadOnlyWindowManager>() {
        mgr.next_label()
    } else {
        format!("{READONLY_WINDOW_PREFIX}{}", existing.len() + 1)
    };
    let open_index = existing.len() + 1;
    let title = readonly_window_title(open_index);

    let window = WebviewWindowBuilder::new(app_handle, &label, WebviewUrl::default())
        .title(&title)
        .inner_size(1280.0, 800.0)
        .resizable(true)
        .center()
        .initialization_script("window.__EMBROIDERY_READONLY_WINDOW__ = true;")
        .build()
        .map_err(|err| format!("Failed to open Read-Only window: {err}"))?;

    let _ = window.set_focus();
    emit_readonly_window_count(app_handle);

    let count = count_readonly_windows(app_handle);
    Ok(OpenReadOnlyWindowResult {
        opened: true,
        label,
        count,
        at_limit: false,
    })
}

/// Close all currently open read-only secondary windows.
pub fn close_all_readonly_windows(app_handle: &AppHandle) {
    let windows: Vec<tauri::WebviewWindow> = app_handle
        .webview_windows()
        .into_iter()
        .filter(|(label, _)| is_readonly_label(label))
        .map(|(_, win)| win)
        .collect();
    for win in windows {
        let _ = win.destroy();
    }
}

/// Bring the main (editing) window to the foreground.
pub fn focus_main_window_for_app(app_handle: &AppHandle) {
    if let Some(main_win) = app_handle.get_webview_window("main") {
        let _ = main_win.unminimize();
        let _ = main_win.show();
        let _ = main_win.set_focus();
    }
}

/// Broadcast a refresh signal to all open read-only windows after an edit in `"main"`.
pub fn notify_readonly_windows_mutated(app_handle: &AppHandle) {
    for (label, win) in app_handle.webview_windows() {
        if is_readonly_label(&label) {
            let _ = win.emit(CATALOGUE_MUTATED_EVENT, ());
        }
    }
}

#[tauri::command]
pub async fn open_readonly_window(
    app_handle: AppHandle,
) -> Result<OpenReadOnlyWindowResult, String> {
    open_readonly_window_for_app(&app_handle)
}

#[tauri::command]
pub fn get_readonly_window_count(app_handle: AppHandle) -> usize {
    count_readonly_windows(&app_handle)
}

#[tauri::command]
pub fn focus_main_window(app_handle: AppHandle) -> Result<(), String> {
    focus_main_window_for_app(&app_handle);
    Ok(())
}

#[tauri::command]
pub fn notify_catalogue_mutated(app_handle: AppHandle) -> Result<(), String> {
    notify_readonly_windows_mutated(&app_handle);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identifies_readonly_labels_accurately() {
        assert!(is_readonly_label("readonly-1"));
        assert!(is_readonly_label("readonly-42"));
        assert!(!is_readonly_label("main"));
        assert!(!is_readonly_label("other"));
    }

    #[test]
    fn formats_readonly_window_titles_cleanly() {
        assert_eq!(
            readonly_window_title(1),
            "Embroidery Catalogue — Read-Only View"
        );
        assert_eq!(
            readonly_window_title(2),
            "Embroidery Catalogue — Read-Only View #2"
        );
        assert_eq!(
            readonly_window_title(4),
            "Embroidery Catalogue — Read-Only View #4"
        );
    }

    #[test]
    fn open_result_serializes_in_camel_case() {
        let res = OpenReadOnlyWindowResult {
            opened: true,
            label: "readonly-1".to_string(),
            count: 1,
            at_limit: false,
        };
        let json = serde_json::to_value(&res).expect("serialize");
        assert_eq!(json["opened"], true);
        assert_eq!(json["label"], "readonly-1");
        assert_eq!(json["count"], 1);
        assert_eq!(json["atLimit"], false);
    }
}
