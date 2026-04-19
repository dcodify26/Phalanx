//! Storage safety — refuse to install Phalanx's SQLite store inside any
//! cloud-synced folder. SQLite WAL files corrupt under OneDrive / Dropbox /
//! Google Drive sync (RESEARCH §7.1). This module is the single chokepoint
//! the host calls before opening the pool, and that any future "user picks
//! a different folder" UI command will also call.
//!
//! Detection strategy (all three checks run, first hit wins):
//!   1. **OneDrive** — the OneDrive client sets `OneDrive`,
//!      `OneDriveCommercial`, and `OneDriveConsumer` env vars to its sync
//!      root. We canonicalise the candidate and the env-var paths, then
//!      check `starts_with`.
//!   2. **Dropbox** — `%APPDATA%/Dropbox/info.json` is a JSON file with
//!      `personal.path` / `business.path` keys pointing at the install
//!      directory. We parse the JSON and use the same `starts_with` check.
//!   3. **Google Drive** — defensive substring match on `\google drive\`
//!      or `\google drivefs\` in the canonical path string. Google's
//!      Drive-for-Desktop client doesn't expose an env var or registry
//!      key that's both stable and per-user; the well-known directory
//!      name is the most reliable signal.
//!
//! Tests live in this module under `#[cfg(test)]` because they need to
//! mutate process env vars and create scratch files; colocating keeps the
//! synced-state surface inside one file.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use crate::error::{AppError, SyncedFolderKind};

/// Probe `path` and return `Some(kind)` if it lives inside a known cloud
/// sync surface, otherwise `None`. Never errors — failure to read an env
/// var or info.json is treated as "no signal" rather than propagated.
pub fn is_path_in_synced_folder(path: &Path) -> Option<SyncedFolderKind> {
    // We need the candidate to exist on disk to canonicalize. Callers
    // (`require_safe_storage_dir` below) ensure this by `create_dir_all`
    // before calling. If canonicalize fails we still attempt the case-
    // insensitive substring fallback for Google Drive on the original.
    let canonical = path.canonicalize().ok();

    // 1. OneDrive — env vars set by the OneDrive client.
    for var in ["OneDrive", "OneDriveCommercial", "OneDriveConsumer"] {
        if let Ok(raw) = env::var(var) {
            let env_path = PathBuf::from(raw);
            // Try canonicalised match first (most accurate).
            if let (Some(can_path), Ok(can_env)) = (canonical.as_ref(), env_path.canonicalize()) {
                if can_path.starts_with(&can_env) {
                    return Some(SyncedFolderKind::OneDrive);
                }
            }
            // Fallback: lossy substring on the original. Helpful when
            // canonicalize fails on the env var path (e.g., the sync
            // root was deleted but the env var lingers).
            if path_starts_with_lossy(path, &env_path) {
                return Some(SyncedFolderKind::OneDrive);
            }
        }
    }

    // 2. Dropbox — %APPDATA%/Dropbox/info.json
    if let Ok(appdata) = env::var("APPDATA") {
        let info = PathBuf::from(appdata).join("Dropbox").join("info.json");
        if let Ok(json) = fs::read_to_string(&info) {
            if let Ok(value) = serde_json::from_str::<serde_json::Value>(&json) {
                for key in ["personal", "business"] {
                    if let Some(p) = value
                        .get(key)
                        .and_then(|o| o.get("path"))
                        .and_then(|s| s.as_str())
                    {
                        let dropbox_path = PathBuf::from(p);
                        if let (Some(can_path), Ok(can_dropbox)) =
                            (canonical.as_ref(), dropbox_path.canonicalize())
                        {
                            if can_path.starts_with(&can_dropbox) {
                                return Some(SyncedFolderKind::Dropbox);
                            }
                        }
                        if path_starts_with_lossy(path, &dropbox_path) {
                            return Some(SyncedFolderKind::Dropbox);
                        }
                    }
                }
            }
        }
    }

    // 3. Google Drive — defensive substring on canonical (or original) path.
    let probe = canonical
        .as_ref()
        .map(|p| p.to_string_lossy().to_lowercase())
        .unwrap_or_else(|| path.to_string_lossy().to_lowercase());
    // Match both forward- and back-slash variants so the check works on
    // POSIX-style canonical forms too. The literal patterns Google uses
    // on Windows are `\Google Drive\` and `\Google DriveFS\`.
    if probe.contains("\\google drive\\")
        || probe.contains("\\google drivefs\\")
        || probe.contains("/google drive/")
        || probe.contains("/google drivefs/")
    {
        return Some(SyncedFolderKind::GoogleDrive);
    }

    None
}

/// Case-insensitive prefix check that does NOT require either path to
/// exist on disk. Splits both on the platform separator so we don't
/// match `C:\Userdata` against `C:\User` by raw byte prefix.
fn path_starts_with_lossy(candidate: &Path, prefix: &Path) -> bool {
    let cand: Vec<String> = candidate
        .components()
        .map(|c| c.as_os_str().to_string_lossy().to_lowercase())
        .collect();
    let pre: Vec<String> = prefix
        .components()
        .map(|c| c.as_os_str().to_string_lossy().to_lowercase())
        .collect();
    if pre.is_empty() || pre.len() > cand.len() {
        return false;
    }
    cand.iter().zip(pre.iter()).all(|(a, b)| a == b)
}

/// Single chokepoint for "is this folder safe to write a SQLite database
/// into?" Returns `Err(AppError::UnsafeStorageDir { kind, path })` if
/// any of the three sync surfaces match; `Ok(())` otherwise.
///
/// Called from [`default_storage_dir`] and from any future "user picks a
/// different folder" command.
pub fn require_safe_storage_dir(path: &Path) -> Result<(), AppError> {
    if let Some(kind) = is_path_in_synced_folder(path) {
        return Err(AppError::UnsafeStorageDir {
            path: path.to_path_buf(),
            kind,
        });
    }
    Ok(())
}

/// Resolve Phalanx's default storage dir under `%LOCALAPPDATA%`, create
/// it on disk if missing, and verify it's not inside a synced folder.
///
/// "Belt and braces" — Tauri's `app_local_data_dir()` should already
/// resolve to `%LOCALAPPDATA%/dev.phalanx.app`, but a misconfigured
/// machine could in theory point that variable inside OneDrive (the user
/// chose to relocate the entire `%LOCALAPPDATA%` tree). We refuse rather
/// than risk corruption.
pub fn default_storage_dir(app: &tauri::AppHandle) -> Result<PathBuf, AppError> {
    use tauri::Manager;
    let dir = app.path().app_local_data_dir()?;
    fs::create_dir_all(&dir)?;
    require_safe_storage_dir(&dir)?;
    Ok(dir)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serial_test::serial;
    use tempfile::TempDir;

    fn make_path(base: &Path, child: &str) -> PathBuf {
        let p = base.join(child);
        fs::create_dir_all(&p).expect("create child dir");
        p
    }

    /// Test 1 — When `OneDrive` env var points at a directory and our
    /// candidate is inside that directory, returns `Some(OneDrive)`.
    #[test]
    #[serial]
    fn detects_onedrive_via_env_var() {
        let tmp = TempDir::new().unwrap();
        let onedrive_root = tmp.path().join("OneDrive");
        fs::create_dir_all(&onedrive_root).unwrap();
        let candidate = make_path(&onedrive_root, "Documents/Phalanx");

        temp_env::with_var("OneDrive", Some(onedrive_root.to_str().unwrap()), || {
            let detected = is_path_in_synced_folder(&candidate);
            assert_eq!(detected, Some(SyncedFolderKind::OneDrive));
            // require_safe_storage_dir surfaces the structured error.
            let err = require_safe_storage_dir(&candidate).unwrap_err();
            match err {
                AppError::UnsafeStorageDir { kind, path } => {
                    assert_eq!(kind, SyncedFolderKind::OneDrive);
                    assert_eq!(path, candidate);
                }
                other => panic!("expected UnsafeStorageDir, got {other:?}"),
            }
        });
    }

    /// Test 2 — A path outside any synced folder is safe.
    #[test]
    #[serial]
    fn safe_path_returns_none() {
        let tmp = TempDir::new().unwrap();
        // Wipe all known sync env vars in this scope so no leakage from
        // the host machine pollutes the assertion.
        let scrub: Vec<(&str, Option<&str>)> = vec![
            ("OneDrive", None),
            ("OneDriveCommercial", None),
            ("OneDriveConsumer", None),
        ];
        temp_env::with_vars(scrub, || {
            let candidate = make_path(tmp.path(), "Phalanx");
            assert_eq!(is_path_in_synced_folder(&candidate), None);
            assert!(require_safe_storage_dir(&candidate).is_ok());
        });
    }

    /// Helper — produces a `Vec<(&str, Option<&str>)>` of scrubbed sync
    /// env vars. Typed at the call site to satisfy `with_vars`'s
    /// `AsRef<OsStr> + Clone` bound.
    fn scrub_sync_env() -> Vec<(&'static str, Option<&'static str>)> {
        vec![
            ("OneDrive", None),
            ("OneDriveCommercial", None),
            ("OneDriveConsumer", None),
        ]
    }

    /// Test 3 — When `%APPDATA%/Dropbox/info.json` declares a `personal.path`
    /// and our candidate is under it, returns `Some(Dropbox)`.
    #[test]
    #[serial]
    fn detects_dropbox_via_info_json() {
        let tmp = TempDir::new().unwrap();
        let appdata = tmp.path().join("AppData");
        let dropbox_dir = appdata.join("Dropbox");
        fs::create_dir_all(&dropbox_dir).unwrap();
        let install_root = tmp.path().join("DropboxInstall");
        fs::create_dir_all(&install_root).unwrap();

        // Forward-slash escape so we can paste a Windows-shaped path
        // directly without JSON escaping headaches.
        let info_body = format!(
            r#"{{
  "personal": {{ "path": {:?}, "host": 123 }}
}}"#,
            install_root.to_string_lossy()
        );
        fs::write(dropbox_dir.join("info.json"), info_body).unwrap();

        let candidate = make_path(&install_root, "Phalanx");

        let mut env: Vec<(&str, Option<&str>)> = vec![("APPDATA", appdata.to_str())];
        env.extend(scrub_sync_env());
        temp_env::with_vars(env, || {
            assert_eq!(
                is_path_in_synced_folder(&candidate),
                Some(SyncedFolderKind::Dropbox),
            );
        });
    }

    /// Test 4 — A path containing `\Google Drive\` or `\Google DriveFS\`
    /// in its canonical form returns `Some(GoogleDrive)`.
    ///
    /// We don't actually need the directory to exist — the substring
    /// fallback fires off the original `path.to_string_lossy()` when
    /// canonicalize fails. We use a non-existent path with the literal
    /// pattern in it so the test is deterministic.
    #[test]
    #[serial]
    fn detects_google_drive_via_path_substring() {
        // Scrub OneDrive vars so they can't match first.
        temp_env::with_vars(scrub_sync_env(), || {
            // Backslash form (Windows native).
            let win_style = PathBuf::from(r"C:\Users\test\Google Drive\Phalanx");
            assert_eq!(
                is_path_in_synced_folder(&win_style),
                Some(SyncedFolderKind::GoogleDrive),
            );
            // DriveFS variant.
            let drivefs = PathBuf::from(r"C:\Users\test\Google DriveFS\Phalanx");
            assert_eq!(
                is_path_in_synced_folder(&drivefs),
                Some(SyncedFolderKind::GoogleDrive),
            );
        });
    }

    /// Test 5 — `require_safe_storage_dir` returns `Err(UnsafeStorageDir)`
    /// with both `kind` and `path` populated when given a synced path.
    /// (Asserted in Test 1; this test specifically checks the error
    /// shape independently of the OneDrive code path.)
    #[test]
    #[serial]
    fn require_safe_storage_dir_returns_structured_error() {
        let path = PathBuf::from(r"C:\Users\test\Google Drive\Phalanx");
        temp_env::with_vars(scrub_sync_env(), || {
            let err = require_safe_storage_dir(&path).unwrap_err();
            match err {
                AppError::UnsafeStorageDir {
                    kind,
                    path: returned_path,
                } => {
                    assert_eq!(kind, SyncedFolderKind::GoogleDrive);
                    assert_eq!(returned_path, path);
                }
                other => panic!("expected UnsafeStorageDir, got {other:?}"),
            }
        });
    }
}
