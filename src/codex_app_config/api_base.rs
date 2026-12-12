//! Track the single user-scoped API override across initialization and restore.
use std::{fs, io::ErrorKind, path::Path};

use serde::{Deserialize, Serialize};

#[cfg(any(windows, target_os = "macos"))]
use super::CODEX_API_BASE_URL_ENV;
use super::{GuiApiEnvironmentChange, write_file_atomically};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Value {
    text: String,
    #[serde(default)]
    expandable: bool,
}

impl Value {
    fn plain(text: &str) -> Self {
        Self {
            text: text.to_owned(),
            expandable: false,
        }
    }
}

#[derive(Serialize, Deserialize)]
struct Backup {
    original: Option<Value>,
    // Keep the previous and next addresses across an interrupted update.
    managed: Vec<String>,
}

#[cfg(any(windows, target_os = "macos"))]
pub(super) fn set(path: &Path, address: &str) -> Result<(), String> {
    // Initialize and enhanced launch can both hold the shared Codex lock.
    // Serialize their changes to this one user environment value and backup.
    fs::create_dir_all(path.parent().expect("API address backup directory"))
        .map_err(|error| error.to_string())?;
    let lock = fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(false)
        .open(path.with_extension("lock"))
        .map_err(|error| error.to_string())?;
    fs2::FileExt::lock_exclusive(&lock).map_err(|error| error.to_string())?;
    let current = read()?;
    set_with(path, address, current.as_ref(), |value| {
        write(current.as_ref(), Some(value))
    })
}

#[cfg(any(windows, target_os = "macos"))]
pub(super) fn restore(path: &Path, address: &str) -> Result<GuiApiEnvironmentChange, String> {
    let current = read()?;
    restore_with(path, address, current.as_ref(), |value| {
        write(current.as_ref(), value)
    })
}

fn set_with(
    path: &Path,
    address: &str,
    current: Option<&Value>,
    write: impl FnOnce(&Value) -> Result<(), String>,
) -> Result<(), String> {
    let next = Value::plain(address);
    if current == Some(&next) {
        return Ok(());
    }

    let previous = read_backup(path)?;
    let mut backup = Backup {
        original: current.cloned(),
        managed: vec![address.to_owned()],
    };
    if let Some(current) = current {
        if let Some(previous) = previous.filter(|backup| matches_backup(current, backup)) {
            backup.original = previous.original;
            backup.managed.push(current.text.clone());
        } else if is_legacy_address(current, address) {
            backup.original = None;
            backup.managed.push(current.text.clone());
        }
    }

    let data = serde_json::to_vec(&backup).map_err(|error| error.to_string())?;
    write_file_atomically(path, &data).map_err(|error| error.to_string())?;
    write(&next)
}

fn restore_with(
    path: &Path,
    address: &str,
    current: Option<&Value>,
    write: impl FnOnce(Option<&Value>) -> Result<(), String>,
) -> Result<GuiApiEnvironmentChange, String> {
    let backup = read_backup(path)?;
    let original = match (current, &backup) {
        (Some(current), Some(backup)) if matches_backup(current, backup) => {
            Some(backup.original.as_ref())
        }
        (Some(current), None) if is_legacy_address(current, address) => Some(None),
        _ => None,
    };
    let change = match original {
        Some(original) if original != current => {
            write(original)?;
            if original.is_some() {
                GuiApiEnvironmentChange::Restored
            } else {
                GuiApiEnvironmentChange::Removed
            }
        }
        _ => GuiApiEnvironmentChange::Unchanged,
    };
    if backup.is_some() {
        match fs::remove_file(path) {
            Ok(()) => {}
            Err(error) if error.kind() == ErrorKind::NotFound => {}
            Err(error) => return Err(error.to_string()),
        }
    }
    Ok(change)
}

fn read_backup(path: &Path) -> Result<Option<Backup>, String> {
    let raw = match fs::read(path) {
        Ok(raw) => raw,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error.to_string()),
    };
    serde_json::from_slice(&raw)
        .map(Some)
        .map_err(|error| format!("无法读取 ChatGPT API 地址备份（{error}）"))
}

fn matches_backup(current: &Value, backup: &Backup) -> bool {
    !current.expandable && backup.managed.contains(&current.text)
}

fn is_legacy_address(current: &Value, address: &str) -> bool {
    if current.expandable {
        return false;
    }
    fn loopback_suffix(value: &str) -> Option<&str> {
        value
            .strip_prefix("http://127.0.0.1:")
            .or_else(|| value.strip_prefix("http://localhost:"))
    }
    if current.text == address {
        return true;
    }
    loopback_suffix(&current.text).is_some_and(|suffix| {
        // Older builds wrote this default before the user initialized Codex.
        suffix == "3847/api" || Some(suffix) == loopback_suffix(address)
    })
}

#[cfg(windows)]
fn read() -> Result<Option<Value>, String> {
    use winreg::{RegKey, enums::HKEY_CURRENT_USER};

    match RegKey::predef(HKEY_CURRENT_USER).open_subkey("Environment") {
        Ok(key) => read_registry(&key),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error.to_string()),
    }
}

#[cfg(windows)]
fn read_registry(key: &winreg::RegKey) -> Result<Option<Value>, String> {
    use winreg::{enums::*, types::FromRegValue};

    let raw = match key.get_raw_value(CODEX_API_BASE_URL_ENV) {
        Ok(raw) => raw,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error.to_string()),
    };
    if !matches!(raw.vtype, REG_SZ | REG_EXPAND_SZ) {
        return Err("CODEX_API_BASE_URL 不是文本类型".to_owned());
    }
    let text = String::from_reg_value(&raw).map_err(|error| error.to_string())?;
    Ok(Some(Value {
        text,
        expandable: raw.vtype == REG_EXPAND_SZ,
    }))
}

#[cfg(windows)]
fn write(expected: Option<&Value>, next: Option<&Value>) -> Result<(), String> {
    use winreg::{RegKey, enums::*, types::ToRegValue};

    let (key, _) = RegKey::predef(HKEY_CURRENT_USER)
        .create_subkey("Environment")
        .map_err(|error| error.to_string())?;
    if read_registry(&key)?.as_ref() != expected {
        return Err("CODEX_API_BASE_URL 已改变，请重试".to_owned());
    }
    if let Some(next) = next {
        let mut value = next.text.to_reg_value();
        if next.expandable {
            value.vtype = REG_EXPAND_SZ;
        }
        key.set_raw_value(CODEX_API_BASE_URL_ENV, &value)
            .map_err(|error| error.to_string())?;
    } else {
        key.delete_value(CODEX_API_BASE_URL_ENV)
            .map_err(|error| error.to_string())?;
    }
    super::broadcast_windows_environment_change();
    Ok(())
}

#[cfg(target_os = "macos")]
fn read() -> Result<Option<Value>, String> {
    super::gui_getenv(CODEX_API_BASE_URL_ENV).map(|value| value.map(|text| Value::plain(&text)))
}

#[cfg(target_os = "macos")]
fn write(expected: Option<&Value>, next: Option<&Value>) -> Result<(), String> {
    if read()?.as_ref() != expected {
        return Err("CODEX_API_BASE_URL 已改变，请重试".to_owned());
    }
    super::gui_set_or_unsetenv(
        CODEX_API_BASE_URL_ENV,
        next.map(|value| value.text.as_str()),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use GuiApiEnvironmentChange::{Removed, Restored, Unchanged};

    const DEFAULT: &str = "http://127.0.0.1:3847/api";
    const CUSTOM_PORT: &str = "http://localhost:5432/api";

    #[test]
    fn startup_gui_environment_removes_only_recognized_legacy_urls() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("api-base.json");
        for address in [
            DEFAULT,
            "http://localhost:3847/api",
            CUSTOM_PORT,
            "http://127.0.0.1:5432/api",
        ] {
            let mut actual = Some(Value::plain(address));
            let current = actual.clone();
            let change = restore_with(&path, CUSTOM_PORT, current.as_ref(), |next| {
                actual = next.cloned();
                Ok(())
            })
            .unwrap();
            assert_eq!(change, Removed);
            assert!(actual.is_none());
        }
        for address in [
            "https://api.example.test",
            "http://127.0.0.1:6800/api",
            "http://localhost:3847/v1",
        ] {
            let current = Value::plain(address);
            assert_eq!(
                restore_with(&path, CUSTOM_PORT, Some(&current), |_| {
                    panic!("an unrelated value must be preserved")
                })
                .unwrap(),
                Unchanged
            );
        }
        assert!(!path.exists());
    }

    #[test]
    fn startup_gui_environment_restores_original_after_port_change_or_interruption() {
        let dir = tempfile::tempdir().unwrap();
        let original = Value {
            text: "https://%PROXY_HOST%/api".to_owned(),
            expandable: true,
        };
        for interrupted in [false, true] {
            let path = dir.path().join("api-base.json");
            let mut actual = Some(original.clone());
            for address in [DEFAULT, CUSTOM_PORT] {
                let current = actual.clone();
                let result = set_with(&path, address, current.as_ref(), |next| {
                    if address == CUSTOM_PORT && interrupted {
                        return Err("simulated write failure".to_owned());
                    }
                    actual = Some(next.clone());
                    Ok(())
                });
                assert_eq!(result.is_err(), address == CUSTOM_PORT && interrupted);
            }
            let current = actual.clone();
            assert_eq!(
                restore_with(&path, CUSTOM_PORT, current.as_ref(), |next| {
                    actual = next.cloned();
                    Ok(())
                })
                .unwrap(),
                Restored
            );
            assert_eq!(actual.as_ref(), Some(&original));
            assert!(!path.exists());
        }
    }

    #[test]
    fn startup_gui_environment_preserves_a_later_user_edit() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("api-base.json");
        set_with(&path, DEFAULT, None, |_| Ok(())).unwrap();
        let current = Value::plain("https://other.example.test/api");
        assert_eq!(
            restore_with(&path, DEFAULT, Some(&current), |_| {
                panic!("a later user edit must be preserved")
            })
            .unwrap(),
            Unchanged
        );
        assert!(!path.exists());
    }
}
