use std::{
    cmp::Reverse,
    path::{Path, PathBuf},
};

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use toml_edit::{DocumentMut, ImDocument, Item, Table};

use super::{backup_existing, default_codex_home, write_file_atomically};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ContextSettings {
    pub(crate) model_context_window: Option<i64>,
    pub(crate) model_auto_compact_token_limit: Option<i64>,
}

const WINDOW: &str = "model_context_window";
const COMPACT_LIMIT: &str = "model_auto_compact_token_limit";
const BOM: char = '\u{feff}';

#[cfg(any(feature = "gui", test))]
impl ContextSettings {
    pub(crate) fn from_inputs(window: &str, compact_limit: &str) -> Result<Self> {
        fn parse_input(value: &str, key: &str) -> Result<Option<i64>> {
            let value = value.trim();
            if value.is_empty() {
                return Ok(None);
            }
            let number = value
                .bytes()
                .all(|byte| byte.is_ascii_digit())
                .then(|| value.parse::<i64>().ok())
                .flatten()
                .filter(|number| *number > 0)
                .with_context(|| format!("{key} 请填写 1 至 {} 的整数，或留空。", i64::MAX))?;
            Ok(Some(number))
        }
        Ok(Self {
            model_context_window: parse_input(window, WINDOW)?,
            model_auto_compact_token_limit: parse_input(compact_limit, COMPACT_LIMIT)?,
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ContextSettingsStatus {
    pub(crate) config_path: PathBuf,
    pub(crate) settings: Option<ContextSettings>,
    pub(crate) error: Option<String>,
}

impl ContextSettingsStatus {
    pub(super) fn from_document(path: &Path, doc: &DocumentMut) -> Self {
        match settings_in(doc.as_table()) {
            Ok(settings) => Self {
                config_path: path.to_path_buf(),
                settings: Some(settings),
                error: None,
            },
            Err(error) => Self::failed(path, error),
        }
    }

    pub(super) fn failed(path: &Path, error: anyhow::Error) -> Self {
        Self {
            config_path: path.to_path_buf(),
            settings: None,
            error: Some(error.to_string()),
        }
    }
}

fn integer_option(doc: &Table, key: &str) -> Result<Option<i64>> {
    doc.get(key)
        .map(|item| {
            item.as_integer()
                .with_context(|| format!("Codex 配置中的 {key} 必须为整数。"))
        })
        .transpose()
}

fn settings_in(doc: &Table) -> Result<ContextSettings> {
    Ok(ContextSettings {
        model_context_window: integer_option(doc, WINDOW)?,
        model_auto_compact_token_limit: integer_option(doc, COMPACT_LIMIT)?,
    })
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ContextSettingsRequest {
    pub(crate) config_path: PathBuf,
    pub(crate) expected: ContextSettings,
    pub(crate) settings: ContextSettings,
}

#[derive(Debug, thiserror::Error)]
#[error("Codex 配置的上下文设置已更改，请重新读取后再保存。")]
pub(crate) struct ContextSettingsConflict;

#[derive(Debug, thiserror::Error)]
#[error("Codex 上下文窗口和自动压缩阈值须为正整数或留空。")]
pub(crate) struct InvalidContextSettings;

pub(crate) fn save_codex_context_settings(
    request: ContextSettingsRequest,
) -> Result<ContextSettings> {
    // Serialize this read/modify/write with existing Codex configuration and repair work.
    let _access = crate::codex_access::repair()
        .map_err(|_| anyhow::anyhow!("Hub 暂时无法锁定 Codex 配置，请稍后重试。"))?;
    save_at(&default_codex_home().join("config.toml"), request)
}

fn read_config(path: &Path) -> Result<String> {
    match std::fs::read_to_string(path) {
        Ok(raw) => Ok(raw),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(String::new()),
        Err(error) => Err(error).with_context(|| format!("无法读取 Codex 配置 {}", path.display())),
    }
}

pub(super) fn read_document(path: &Path) -> Result<DocumentMut> {
    let raw = read_config(path)?;
    Ok(parse_config(&raw)?.into_mut())
}

fn parse_config(raw: &str) -> Result<ImDocument<&str>> {
    // Keep the diagnostic independent of TOML values, which can include secrets.
    ImDocument::parse(raw.strip_prefix(BOM).unwrap_or(raw))
        .map_err(|_| anyhow::anyhow!("Codex 配置不是有效的 TOML，请先修正 config.toml。"))
}

fn save_at(path: &Path, request: ContextSettingsRequest) -> Result<ContextSettings> {
    let ContextSettingsRequest {
        config_path,
        expected,
        settings,
    } = request;
    if path != config_path {
        return Err(ContextSettingsConflict.into());
    }
    if [
        settings.model_context_window,
        settings.model_auto_compact_token_limit,
    ]
    .into_iter()
    .flatten()
    .any(|value| value < 1)
    {
        return Err(InvalidContextSettings.into());
    }

    let raw = read_config(path)?;
    let doc = parse_config(&raw)?;
    if settings_in(doc.as_table())? != expected {
        return Err(ContextSettingsConflict.into());
    }
    if settings == expected {
        return Ok(settings);
    }

    let updated = edit_root_values(&raw, doc.as_table(), expected, settings)?;
    backup_existing(path)?;
    if read_config(path)? != raw {
        return Err(ContextSettingsConflict.into());
    }
    write_file_atomically(path, updated.as_bytes())?;

    let verified = settings_in(parse_config(&read_config(path)?)?.as_table())?;
    if verified != settings {
        bail!("写入后未能核对 Codex 上下文设置，请重新读取配置。");
    }
    Ok(verified)
}

fn edit_root_values(
    raw: &str,
    table: &Table,
    expected: ContextSettings,
    settings: ContextSettings,
) -> Result<String> {
    let content = raw.strip_prefix(BOM).unwrap_or(raw);
    let newline = if content
        .find('\n')
        .is_some_and(|index| content[..index].ends_with('\r'))
    {
        "\r\n"
    } else {
        "\n"
    };
    let fields = [
        (
            WINDOW,
            expected.model_context_window,
            settings.model_context_window,
        ),
        (
            COMPACT_LIMIT,
            expected.model_auto_compact_token_limit,
            settings.model_auto_compact_token_limit,
        ),
    ];
    let mut edits = Vec::new();
    let mut additions = String::new();
    for (key, before, after) in fields {
        if before == after {
            continue;
        }
        if before.is_some() {
            let mut span = table
                .get(key)
                .and_then(Item::span)
                .with_context(|| format!("无法定位 Codex 配置中的 {key}。"))?;
            let replacement = if let Some(value) = after {
                value.to_string()
            } else {
                // A scalar integer assignment occupies one line. Keep standalone comments.
                span.start = content[..span.start]
                    .rfind('\n')
                    .map_or(0, |index| index + 1);
                span.end = content[span.end..]
                    .find('\n')
                    .map_or(content.len(), |index| span.end + index + 1);
                String::new()
            };
            edits.push((span, replacement));
        } else if let Some(value) = after {
            additions.push_str(&format!("{key} = {value}{newline}"));
        }
    }

    let mut updated = content.to_owned();
    edits.sort_unstable_by_key(|(span, _)| Reverse(span.start));
    for (span, replacement) in edits {
        updated.replace_range(span, &replacement);
    }
    if !additions.is_empty() {
        // Insert root fields ahead of the first assignment or table and after any header comments.
        let start = updated
            .split_inclusive('\n')
            .take_while(|line| {
                let line = line.trim_start();
                line.is_empty() || line.starts_with('#')
            })
            .map(str::len)
            .sum();
        if start > 0 && !updated[..start].ends_with('\n') {
            additions.insert_str(0, newline);
        }
        updated.insert_str(start, &additions);
    }
    if raw.starts_with(BOM) {
        updated.insert(0, BOM);
    }
    Ok(updated)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codex_context_settings_round_trip_preserves_unrelated_toml() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("config.toml");
        let raw = "\u{feff}# model selection\r\nmodel = 'local'\r\n# model window comment\r\nmodel_context_window = 100_000 # tokens\r\n\r\n[profiles.custom]\r\nmodel_context_window = 300_000 # override\r\n";
        std::fs::write(&path, raw).unwrap();
        let status = ContextSettingsStatus::from_document(&path, &read_document(&path).unwrap());
        let before = status.settings.unwrap();
        assert_eq!(before.model_context_window, Some(100_000));
        assert_eq!(before.model_auto_compact_token_limit, None);
        let updated = ContextSettings {
            model_context_window: Some(250_000),
            model_auto_compact_token_limit: Some(200_000),
        };
        assert_eq!(
            save_at(
                &path,
                ContextSettingsRequest {
                    config_path: path.clone(),
                    expected: before,
                    settings: updated,
                }
            )
            .unwrap(),
            updated
        );
        assert_eq!(
            std::fs::read_to_string(path.with_extension("toml.bak")).unwrap(),
            raw
        );
        let written = read_config(&path).unwrap();
        assert_eq!(
            written,
            raw.replacen(
                "model =",
                "model_auto_compact_token_limit = 200000\r\nmodel =",
                1
            )
            .replacen("100_000", "250000", 1)
        );

        let cleared = ContextSettings {
            model_context_window: None,
            ..updated
        };
        assert_eq!(
            save_at(
                &path,
                ContextSettingsRequest {
                    config_path: path.clone(),
                    expected: updated,
                    settings: cleared,
                }
            )
            .unwrap(),
            cleared
        );
        let written = read_config(&path).unwrap();
        assert!(written.contains("model_auto_compact_token_limit = 200000\r\n"));
        assert!(written.ends_with("# model window comment\r\n\r\n[profiles.custom]\r\nmodel_context_window = 300_000 # override\r\n"));
    }

    #[test]
    fn codex_context_settings_reject_invalid_or_stale_edits() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("config.toml");
        let disk = "model_context_window = 150000\n";
        std::fs::write(&path, disk).unwrap();
        let current = ContextSettings {
            model_context_window: Some(150_000),
            model_auto_compact_token_limit: None,
        };
        let old = ContextSettings {
            model_context_window: Some(100_000),
            ..current
        };
        let desired = ContextSettings {
            model_context_window: Some(200_000),
            ..current
        };
        let invalid = ContextSettings {
            model_auto_compact_token_limit: Some(0),
            ..desired
        };
        let save = |config_path: PathBuf, expected, settings| {
            save_at(
                &path,
                ContextSettingsRequest {
                    config_path,
                    expected,
                    settings,
                },
            )
            .unwrap_err()
        };
        assert!(save(path.clone(), old, desired).is::<ContextSettingsConflict>());
        assert!(save(path.with_extension("new"), current, desired).is::<ContextSettingsConflict>());
        assert!(save(path.clone(), current, invalid).is::<InvalidContextSettings>());
        assert_eq!(read_config(&path).unwrap(), disk);
        assert!(!path.with_extension("toml.bak").exists());
    }
}
