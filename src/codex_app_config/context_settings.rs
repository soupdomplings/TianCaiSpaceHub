use std::{
    cmp::Reverse,
    path::{Path, PathBuf},
    sync::Mutex,
};

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use toml_edit::{DocumentMut, ImDocument, Item, Table};

use super::{MODEL_REASONING_EFFORTS, backup_existing, default_codex_home, write_file_atomically};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ContextSettings {
    pub(crate) model_context_window: Option<i64>,
    pub(crate) model_auto_compact_token_limit: Option<i64>,
    #[serde(default = "all_efforts")]
    pub(crate) enabled_reasoning_efforts: Vec<String>,
}

const WINDOW: &str = "model_context_window";
const COMPACT_LIMIT: &str = "model_auto_compact_token_limit";
fn all_efforts() -> Vec<String> {
    MODEL_REASONING_EFFORTS
        .iter()
        .map(|s| s.to_string())
        .collect()
}

impl Default for ContextSettings {
    fn default() -> Self {
        Self {
            model_context_window: None,
            model_auto_compact_token_limit: None,
            enabled_reasoning_efforts: all_efforts(),
        }
    }
}

fn selected_efforts(values: &[String]) -> Vec<String> {
    MODEL_REASONING_EFFORTS
        .iter()
        .filter(|&&v| values.iter().any(|s| s == v))
        .map(|s| s.to_string())
        .collect()
}
const BOM: char = '\u{feff}';

#[cfg(any(feature = "gui", test))]
impl ContextSettings {
    pub(crate) fn from_inputs(
        window: &str,
        compact_limit: &str,
        enabled_reasoning_efforts: Vec<String>,
    ) -> Result<Self> {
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
            enabled_reasoning_efforts,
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
        enabled_reasoning_efforts: super::desktop_reasoning_efforts_in(doc)?
            .map(|list| selected_efforts(&list))
            .unwrap_or_else(all_efforts),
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
#[error("Codex 的上下文或思考强度已更改，请重新读取后再保存。")]
pub(crate) struct ContextSettingsConflict;

#[derive(Debug, thiserror::Error)]
#[error("上下文大小和压缩阈值须为正整数或留空，请至少选择一种可用的思考强度。")]
pub(crate) struct InvalidContextSettings;

// Keep ordinary chat requests on the same snapshot as /models without reopening
// config.toml per request. A fresh catalog read also picks up external edits.
static CATALOG_SETTINGS: Mutex<Option<ContextSettings>> = Mutex::new(None);

pub(crate) fn catalog_settings(refresh: bool) -> ContextSettings {
    let mut cached = CATALOG_SETTINGS.lock().unwrap_or_else(|e| e.into_inner());
    if refresh || cached.is_none() {
        let path = default_codex_home().join("config.toml");
        *cached = read_config(&path)
            .and_then(|raw| settings_in(parse_config(&raw)?.as_table()))
            .ok();
    }
    cached.clone().unwrap_or_default()
}

pub(crate) fn save_codex_context_settings(
    request: ContextSettingsRequest,
    backend_url: &str,
) -> Result<ContextSettings> {
    // Serialize this read/modify/write with existing Codex configuration and repair work.
    let _access = crate::codex_access::repair()
        .map_err(|_| anyhow::anyhow!("Hub 暂时无法锁定 Codex 配置，请稍后重试。"))?;
    save_at(
        &default_codex_home().join("config.toml"),
        request,
        backend_url,
    )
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

fn save_at(
    path: &Path,
    request: ContextSettingsRequest,
    backend_url: &str,
) -> Result<ContextSettings> {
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
        || settings.enabled_reasoning_efforts.is_empty()
        || selected_efforts(&settings.enabled_reasoning_efforts)
            != settings.enabled_reasoning_efforts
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

    let updated = edit_root_values(&raw, doc.as_table(), &expected, &settings)?;
    backup_existing(path)?;
    if read_config(path)? != raw {
        return Err(ContextSettingsConflict.into());
    }
    write_file_atomically(path, updated.as_bytes())?;

    let verified_doc = read_document(path)?;
    let verified = settings_in(verified_doc.as_table())?;
    if verified != settings {
        bail!("写入后未能核对 Codex 接入设置，请重新读取配置。");
    }
    if settings.model_context_window != expected.model_context_window
        || settings.enabled_reasoning_efforts != expected.enabled_reasoning_efforts
    {
        *CATALOG_SETTINGS.lock().unwrap_or_else(|e| e.into_inner()) = None;
        if let Some(home) = path.parent()
            && super::cc_switch::uses_hub_catalog(&verified_doc, backend_url)
        {
            // The caller already holds the exclusive Codex maintenance lock.
            super::remove_models_cache(home)
                .context("接入设置已保存，未能清除模型缓存。请完全退出客户端后刷新模型列表。")?;
        }
    }
    Ok(verified)
}

fn edit_root_values(
    raw: &str,
    table: &Table,
    expected: &ContextSettings,
    settings: &ContextSettings,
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
            expected.model_context_window.map(|n| n.to_string()),
            settings.model_context_window.map(|n| n.to_string()),
        ),
        (
            COMPACT_LIMIT,
            expected
                .model_auto_compact_token_limit
                .map(|n| n.to_string()),
            settings
                .model_auto_compact_token_limit
                .map(|n| n.to_string()),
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
                value
            } else {
                // Remove the scalar assignment, keeping standalone comments.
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
    if settings.enabled_reasoning_efforts != expected.enabled_reasoning_efforts {
        updated = edit_efforts(&updated, &settings.enabled_reasoning_efforts, newline)?;
    }
    if raw.starts_with(BOM) {
        updated.insert(0, BOM);
    }
    Ok(updated)
}

// This is the desktop picker's list, not the current conversation's
// model_reasoning_effort. Preserve persistent, custom values and their order.
fn edit_efforts(raw: &str, selected: &[String], newline: &str) -> Result<String> {
    use super::{DEFAULT_DESKTOP_REASONING_EFFORTS, DESKTOP_REASONING_EFFORTS_KEY as KEY};
    let parsed = parse_config(raw)?;
    let span = parsed
        .as_table()
        .get("desktop")
        .and_then(|d| d.get(KEY))
        .and_then(Item::span);
    let mut doc = parsed.into_mut();
    if !doc.contains_key("desktop") {
        doc["desktop"] = Item::Table(Table::new());
    }
    let desktop = doc["desktop"]
        .as_table_like_mut()
        .context("desktop 必须为配置表。")?;
    if !desktop.contains_key(KEY) {
        let initial: toml_edit::Array = DEFAULT_DESKTOP_REASONING_EFFORTS.iter().copied().collect();
        desktop.insert(KEY, toml_edit::value(initial));
    }
    let efforts = desktop
        .get_mut(KEY)
        .and_then(Item::as_array_mut)
        .context("思考强度配置必须为列表。")?;
    efforts.retain(|v| {
        v.as_str().is_some_and(|s| {
            !MODEL_REASONING_EFFORTS.contains(&s) || selected.iter().any(|level| level == s)
        })
    });
    for value in selected {
        if !efforts.iter().any(|v| v.as_str() == Some(value.as_str())) {
            efforts.push(value.as_str());
        }
    }
    if let Some(span) = span {
        // Replace only the array, preserving comments and the surrounding file.
        efforts.decor_mut().clear();
        let mut updated = raw.to_string();
        updated.replace_range(span, &efforts.to_string().replace('\n', newline));
        return Ok(updated);
    }
    Ok(doc.to_string().replace('\n', newline))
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
            ..Default::default()
        };
        assert_eq!(
            save_at(
                &path,
                ContextSettingsRequest {
                    config_path: path.clone(),
                    expected: before,
                    settings: updated.clone(),
                },
                ""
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
            ..updated.clone()
        };
        assert_eq!(
            save_at(
                &path,
                ContextSettingsRequest {
                    config_path: path.clone(),
                    expected: updated,
                    settings: cleared.clone(),
                },
                ""
            )
            .unwrap(),
            cleared
        );
        let written = read_config(&path).unwrap();
        assert!(written.contains("model_auto_compact_token_limit = 200000\r\n"));
        assert!(!written.contains("model_reasoning_effort"));
        assert!(written.ends_with("# model window comment\r\n\r\n[profiles.custom]\r\nmodel_context_window = 300_000 # override\r\n"));
    }

    #[test]
    fn effort_edits_preserve_legacy_values_and_invalidate_only_managed_catalogs() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("config.toml");
        let cache = temp.path().join("models_cache.json");
        let url = "http://127.0.0.1:8090/backend-api";
        for (extra, remove) in [
            ("", true),
            ("model_catalog_json = 'own.json'", false),
            ("[features]\napi_key_model_discovery = false", false),
        ] {
            let raw = format!(
                "model_provider = 'ai-gateway'\nmodel_reasoning_effort = 'minimal' # keep\n{extra}\n[model_providers.ai-gateway]\nname = 'ai-gateway'\nbase_url = 'http://127.0.0.1:8090/ai-gateway/v1'\nwire_api = 'responses'\nrequires_openai_auth = true\nsupports_standalone_web_search = true\n"
            );
            std::fs::write(&path, raw).unwrap();
            std::fs::write(&cache, "cached").unwrap();
            let save = |expected, settings| {
                save_at(
                    &path,
                    ContextSettingsRequest {
                        config_path: path.clone(),
                        expected,
                        settings,
                    },
                    url,
                )
            };
            let expected = settings_in(read_document(&path).unwrap().as_table()).unwrap();
            let mut settings = expected.clone();
            settings.model_auto_compact_token_limit = Some(90_000);
            save(expected, settings.clone()).unwrap();
            assert!(cache.exists());
            assert!(read_config(&path).unwrap().contains("'minimal' # keep"));
            let old = settings.clone();
            settings.enabled_reasoning_efforts = vec!["high".into(), "xhigh".into()];
            let actual = save(old.clone(), settings.clone()).unwrap();
            assert_eq!(actual, settings);
            assert_eq!(cache.exists(), !remove);
            let doc = read_document(&path).unwrap();
            assert_eq!(doc["model_reasoning_effort"].as_str(), Some("minimal"));
            assert_eq!(
                super::super::desktop_reasoning_efforts(&doc)
                    .unwrap()
                    .unwrap(),
                ["high", "xhigh", "persistent"]
            );
            let mut reinitialized = doc.clone();
            super::super::enable_model_controls(temp.path(), &mut reinitialized).unwrap();
            assert_eq!(settings_in(reinitialized.as_table()).unwrap(), actual);
            assert!(
                save(old, settings)
                    .unwrap_err()
                    .is::<ContextSettingsConflict>()
            );
        }
    }

    #[test]
    fn effort_selection_preserves_desktop_fields_and_custom_levels() {
        let raw = "# user\r\nmodel_reasoning_effort = 'low'\r\n[desktop]\r\nenabled-reasoning-efforts = ['low', 'high', 'custom', 'persistent'] # list\r\nother = 'yes'\r\n";
        let chosen = vec!["medium".to_owned(), "high".to_owned()];
        for template in [
            raw,
            "desktop = { other = 'yes' }\r\n",
            "[desktop]\r\nother = 'yes'\r\n",
        ] {
            let edited = edit_efforts(template, &chosen, "\r\n").unwrap();
            let doc = parse_config(&edited).unwrap().into_mut();
            assert_eq!(
                settings_in(doc.as_table())
                    .unwrap()
                    .enabled_reasoning_efforts,
                chosen
            );
            assert_eq!(doc["desktop"]["other"].as_str(), Some("yes"));
            assert!(!edited.contains("\r\r\n"));
            if template == raw {
                assert!(edited.contains("'custom', 'persistent'"));
                assert!(edited.contains("] # list\r\n"));
                assert!(edited.starts_with("# user\r\nmodel_reasoning_effort = 'low'\r\n"));
            }
        }
    }

    #[test]
    fn codex_context_settings_reject_invalid_or_stale_edits() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("config.toml");
        let disk = "model_context_window = 150000\n";
        std::fs::write(&path, disk).unwrap();
        let current = ContextSettings {
            model_context_window: Some(150_000),
            ..Default::default()
        };
        let old = ContextSettings {
            model_context_window: Some(100_000),
            ..current.clone()
        };
        let desired = ContextSettings {
            model_context_window: Some(200_000),
            ..current.clone()
        };
        let invalid = ContextSettings {
            model_auto_compact_token_limit: Some(0),
            ..desired.clone()
        };
        let save = |config_path: PathBuf, expected, settings| {
            save_at(
                &path,
                ContextSettingsRequest {
                    config_path,
                    expected,
                    settings,
                },
                "",
            )
            .unwrap_err()
        };
        assert!(save(path.clone(), old, desired.clone()).is::<ContextSettingsConflict>());
        assert!(
            save(path.with_extension("new"), current.clone(), desired.clone())
                .is::<ContextSettingsConflict>()
        );
        let empty = ContextSettings {
            enabled_reasoning_efforts: vec![],
            ..desired.clone()
        };
        assert!(save(path.clone(), current.clone(), empty).is::<InvalidContextSettings>());
        let unsupported = ContextSettings {
            enabled_reasoning_efforts: vec!["persistent".into()],
            ..desired
        };
        assert!(save(path.clone(), current.clone(), unsupported).is::<InvalidContextSettings>());
        assert!(save(path.clone(), current, invalid).is::<InvalidContextSettings>());
        assert_eq!(read_config(&path).unwrap(), disk);
        assert!(!path.with_extension("toml.bak").exists());
    }
}
