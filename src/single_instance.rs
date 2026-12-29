// SPDX-FileCopyrightText: 2026 Julie Stenning
// SPDX-License-Identifier: GPL-3.0-or-later

//! Single-instance process guard with loopback window-focus wakeup.
//!
//! Acquires an OS-kernel exclusive file lock (`fs4`) on `instance.lock` before
//! SQLite or WebView2 initialises. If another instance already owns the lock,
//! the secondary launch sends a per-session token over loopback (`127.0.0.1`)
//! to bring the existing window to the front and exits cleanly.
//!
//! Because the lock is held by the OS kernel, a crash or forced kill releases
//! it automatically — a stale lock file can never permanently block startup.

use crate::paths::{instance_endpoint_path, instance_lock_path, AppPaths};
use rand::Rng;
use serde::{Deserialize, Serialize};
use std::fs::{File, OpenOptions, TryLockError};
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager};

const FOCUS_CONNECT_TIMEOUT: Duration = Duration::from_millis(500);
const FOCUS_IO_TIMEOUT: Duration = Duration::from_millis(500);
const MAX_TOKEN_BYTES: usize = 128;

/// Metadata written by the primary instance so a secondary launch can focus it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct InstanceEndpoint {
    port: u16,
    token: String,
}

/// Result of attempting to acquire the single-instance lock at startup.
pub enum AcquireOutcome {
    /// Lock acquired; this process is the primary instance.
    Acquired(SingleInstanceGuard),
    /// Another instance already holds the lock (and was signalled to focus).
    AlreadyRunning { notified: bool },
}

/// Managed Tauri state holding the OS-kernel single-instance lock.
pub struct SingleInstanceGuard {
    lock_file: Mutex<Option<File>>,
    endpoint_path: PathBuf,
    listener: Mutex<Option<TcpListener>>,
    token: String,
}

impl SingleInstanceGuard {
    /// Explicitly release the OS lock and remove the endpoint file.
    ///
    /// Called before `app_handle.request_restart()` and during clean exit so a
    /// relaunched process can immediately acquire the lock.
    pub fn release(&self) {
        if let Ok(mut guard) = self.lock_file.lock() {
            if let Some(file) = guard.take() {
                let _ = file.unlock();
                drop(file);
            }
        }
        if let Ok(mut listener_guard) = self.listener.lock() {
            let _ = listener_guard.take();
        }
        let _ = std::fs::remove_file(&self.endpoint_path);
    }

    /// Start the background loopback listener that brings the main window to
    /// the front whenever a duplicate launch sends the matching session token.
    pub fn start_focus_listener(&self, app_handle: AppHandle) {
        let listener = self.listener.lock().ok().and_then(|mut guard| guard.take());
        let Some(listener) = listener else {
            return;
        };
        let expected_token = self.token.clone();

        spawn_focus_listener_with_callback(listener, expected_token, move || {
            focus_main_window(&app_handle);
        });
    }
}

impl Drop for SingleInstanceGuard {
    fn drop(&mut self) {
        self.release();
    }
}

/// Event name emitted to the frontend when a second launch focuses the running window.
pub const SECOND_INSTANCE_FOCUSED_EVENT: &str = "app:second-instance-focused";

/// User-facing message emitted when the read-only window limit is already reached.
pub const SECOND_INSTANCE_LIMIT_MESSAGE: &str = "Maximum of 4 Read-Only windows are already open.";

/// Handle a duplicate launch by opening a new in-process Read-Only window
/// (or focusing an existing one if the cap has been reached).
fn focus_main_window(app_handle: &AppHandle) {
    match crate::readonly_window::open_readonly_window_for_app(app_handle) {
        Ok(res) if res.at_limit => {
            if let Some(main_win) = app_handle.get_webview_window("main") {
                let _ = main_win.emit(SECOND_INSTANCE_FOCUSED_EVENT, SECOND_INSTANCE_LIMIT_MESSAGE);
            }
        }
        Ok(_) => {}
        Err(err) => {
            tracing::warn!("Could not open Read-Only window on second launch: {err}");
            crate::readonly_window::focus_main_window_for_app(app_handle);
        }
    }
}

/// Spawn a lightweight background thread accepting loopback focus signals.
fn spawn_focus_listener_with_callback<F>(listener: TcpListener, expected_token: String, on_focus: F)
where
    F: Fn() + Send + 'static,
{
    let _ = std::thread::Builder::new()
        .name("single-instance-focus".to_string())
        .spawn(move || {
            for stream in listener.incoming() {
                let Ok(mut stream) = stream else {
                    break;
                };
                let _ = stream.set_read_timeout(Some(FOCUS_IO_TIMEOUT));
                let mut buf = [0u8; MAX_TOKEN_BYTES];
                if let Ok(n) = stream.read(&mut buf) {
                    let received = String::from_utf8_lossy(&buf[..n]);
                    if received.trim() == expected_token {
                        on_focus();
                    }
                }
            }
        });
}

fn generate_session_token() -> String {
    let mut bytes = [0u8; 16];
    rand::rng().fill(&mut bytes);
    bytes.iter().map(|b| format!("{:02x}", b)).collect()
}

/// Acquire the single-instance lock for `paths`, or notify the running instance.
pub fn acquire_or_notify(paths: &AppPaths) -> Result<AcquireOutcome, std::io::Error> {
    let lock_path = instance_lock_path(paths);
    let endpoint_path = instance_endpoint_path(paths);
    try_acquire_at(&lock_path, &endpoint_path)
}

/// Core acquisition logic factored out over explicit paths for testability.
pub fn try_acquire_at(
    lock_path: &Path,
    endpoint_path: &Path,
) -> Result<AcquireOutcome, std::io::Error> {
    if let Some(parent) = lock_path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)?;
        }
    }

    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(lock_path)?;

    match file.try_lock() {
        Ok(()) => {}
        Err(TryLockError::WouldBlock) => {
            let notified = notify_existing_instance(endpoint_path);
            return Ok(AcquireOutcome::AlreadyRunning { notified });
        }
        Err(TryLockError::Error(err)) => return Err(err),
    }

    let token = generate_session_token();
    let listener = match TcpListener::bind("127.0.0.1:0") {
        Ok(listener) => {
            if let Ok(addr) = listener.local_addr() {
                let endpoint = InstanceEndpoint {
                    port: addr.port(),
                    token: token.clone(),
                };
                if let Ok(json) = serde_json::to_string(&endpoint) {
                    let _ = std::fs::write(endpoint_path, json);
                }
            }
            Some(listener)
        }
        Err(_) => None,
    };

    Ok(AcquireOutcome::Acquired(SingleInstanceGuard {
        lock_file: Mutex::new(Some(file)),
        endpoint_path: endpoint_path.to_path_buf(),
        listener: Mutex::new(listener),
        token,
    }))
}

/// Send the session token from `endpoint_path` to the running primary instance.
pub fn notify_existing_instance(endpoint_path: &Path) -> bool {
    let Ok(raw) = std::fs::read_to_string(endpoint_path) else {
        return false;
    };
    let Ok(endpoint) = serde_json::from_str::<InstanceEndpoint>(&raw) else {
        return false;
    };
    send_focus_token(endpoint.port, &endpoint.token)
}

fn send_focus_token(port: u16, token: &str) -> bool {
    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    let Ok(mut stream) = TcpStream::connect_timeout(&addr, FOCUS_CONNECT_TIMEOUT) else {
        return false;
    };
    let _ = stream.set_write_timeout(Some(FOCUS_IO_TIMEOUT));
    stream.write_all(token.as_bytes()).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;

    fn temp_test_dir(label: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "embroidery_single_instance_{}_{}_{}",
            label,
            std::process::id(),
            rand::rng().random::<u32>()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn first_acquire_succeeds_and_second_reports_already_running() {
        let dir = temp_test_dir("lock");
        let lock_path = dir.join("instance.lock");
        let endpoint_path = dir.join("instance.port");

        let first = try_acquire_at(&lock_path, &endpoint_path).expect("first acquire");
        let guard = match first {
            AcquireOutcome::Acquired(g) => g,
            AcquireOutcome::AlreadyRunning { .. } => panic!("expected first acquire to succeed"),
        };

        let second = try_acquire_at(&lock_path, &endpoint_path).expect("second acquire");
        assert!(matches!(second, AcquireOutcome::AlreadyRunning { .. }));

        // Releasing the guard (e.g. clean exit or in-app restart) lets a new launch acquire.
        guard.release();
        let third = try_acquire_at(&lock_path, &endpoint_path).expect("third acquire");
        assert!(matches!(third, AcquireOutcome::Acquired(_)));

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn focus_listener_triggers_only_on_matching_token() {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind loopback");
        let port = listener.local_addr().unwrap().port();
        let token = "secret-session-token-123".to_string();
        let count = Arc::new(AtomicUsize::new(0));
        let count_clone = Arc::clone(&count);

        spawn_focus_listener_with_callback(listener, token.clone(), move || {
            count_clone.fetch_add(1, Ordering::SeqCst);
        });

        // Wrong token must be ignored.
        assert!(send_focus_token(port, "wrong-token"));
        std::thread::sleep(Duration::from_millis(50));
        assert_eq!(count.load(Ordering::SeqCst), 0);

        // Matching token must trigger callback.
        assert!(send_focus_token(port, &token));
        for _ in 0..20 {
            if count.load(Ordering::SeqCst) == 1 {
                break;
            }
            std::thread::sleep(Duration::from_millis(25));
        }
        assert_eq!(count.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn instance_paths_isolate_dev_and_installed_modes() {
        let dev_paths = AppPaths {
            mode: crate::paths::ExecutionMode::Dev,
            data_root: PathBuf::from("D:/tmp/e2e_worker_1"),
            embroidery_designs_dir: PathBuf::from("D:/tmp/e2e_worker_1/designs"),
            database_dir: PathBuf::from("D:/tmp/e2e_worker_1/db"),
            database_path: PathBuf::from("D:/tmp/e2e_worker_1/db/EmbroideryCatalogue.db"),
            log_dir: PathBuf::from("D:/tmp/e2e_worker_1/logs"),
        };
        assert_eq!(
            instance_lock_path(&dev_paths),
            PathBuf::from("D:/tmp/e2e_worker_1/instance.lock")
        );
        assert_eq!(
            instance_endpoint_path(&dev_paths),
            PathBuf::from("D:/tmp/e2e_worker_1/instance.port")
        );

        let installed_paths = AppPaths {
            mode: crate::paths::ExecutionMode::Installed,
            ..dev_paths
        };
        assert_eq!(
            instance_lock_path(&installed_paths).parent(),
            crate::paths::bootstrap_config_path().parent()
        );
        assert_eq!(
            instance_endpoint_path(&installed_paths).parent(),
            crate::paths::bootstrap_config_path().parent()
        );
    }
}
