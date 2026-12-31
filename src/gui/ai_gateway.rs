use std::cell::RefCell;
use std::rc::Rc;

use wxdragon::prelude::*;
use wxdragon::widgets::dataview::CustomDataViewVirtualListModel;

use crate::ai_gateway::config::{
    AiGatewayConfig, ProviderConfig, ProviderType, is_gmclaw_provider_name,
    is_workbuddy_provider_name, provider_display_base_url, provider_route_id,
};

use super::UiHandles;
use super::api::ApiClient;
use super::text::{GuiLocale, GuiText};
use super::widgets::{LucideIconKind, ProviderLogoKind, lucide_icon_bitmap, provider_logo_bitmap};

pub(super) fn is_minimax_channel(provider_type: &ProviderType, name: &str, base_url: &str) -> bool {
    *provider_type == ProviderType::ChatCompletions
        && (name.trim().to_ascii_lowercase().starts_with("minimax")
            || url::Url::parse(base_url).is_ok_and(|url| {
                matches!(
                    url.host_str(),
                    Some("api.minimax.cn" | "api.minimax.io" | "api.minimaxi.com")
                )
            }))
}

pub(super) type AiGwProviderRows = Rc<RefCell<Vec<AiGwProviderRow>>>;
pub(super) type AiGwProviderModel = Rc<RefCell<CustomDataViewVirtualListModel>>;
pub(super) type PendingAiGwChannelToggle = Rc<RefCell<Option<AiGwChannelToggle>>>;

#[derive(Clone, PartialEq, Eq)]
pub(super) struct AiGwProviderRow {
    pub(super) enabled: bool,
    pub(super) route: String,
    pub(super) name: String,
    pub(super) display_name: String,
    pub(super) provider_type: ProviderType,
    pub(super) compatibility: Option<String>,
    pub(super) base_url: String,
    pub(super) models_url: Option<String>,
    pub(super) weight: u32,
    pub(super) scope_label: String,
}

pub(super) fn provider_scope_display(name: &str, text: GuiText) -> &'static str {
    if let Some(key) = name
        .strip_prefix(crate::desktop::models::PREFIX)
        .and_then(|n| n.split(':').next())
    {
        crate::desktop::clients::ClientId::ALL
            .into_iter()
            .find(|c| c.key() == key)
            .map(|c| c.name())
            .unwrap_or("客户端专用")
    } else if is_workbuddy_provider_name(name) {
        text.ai_gw_scope_workbuddy()
    } else if is_gmclaw_provider_name(name) {
        text.ai_gw_scope_gmclaw()
    } else {
        text.ai_gw_scope_codex()
    }
}

pub(super) fn provider_scope_help(name: &str, text: GuiText) -> &'static str {
    if name.starts_with(crate::desktop::models::PREFIX) {
        "此模型配置只用于所属客户端，可独立调整；同步来源需在对应客户端页面选择。"
    } else if is_workbuddy_provider_name(name) {
        text.ai_gw_scope_workbuddy_help()
    } else if is_gmclaw_provider_name(name) {
        text.ai_gw_scope_gmclaw_help()
    } else {
        text.ai_gw_scope_codex_help()
    }
}

#[derive(Clone)]
pub(super) struct AiGwChannelToggle {
    pub(super) row: usize,
    pub(super) name: String,
    pub(super) enabled: bool,
    pub(super) previous_enabled: bool,
}

pub(super) enum AiGwActionResult {
    Save(Result<(), String>),
    Delete(Result<(), String>),
    ChannelToggle {
        row: usize,
        previous_enabled: bool,
        result: Result<(), String>,
    },
    FilterImageGeneration(Result<bool, String>),
    RequestLogging(Result<bool, String>),
    RequestLogDetails(Result<bool, String>),
    RequestLogLimit(Result<crate::config::LogPolicies, String>),
}

#[derive(Debug)]
pub(super) enum ProviderError {
    Name(String),
    Save(String),
}

impl ProviderError {
    pub(super) fn message(self) -> String {
        match self {
            Self::Name(error) | Self::Save(error) => error,
        }
    }
}

/// Local checks use the visible snapshot. Repeat them against the latest
/// configuration immediately before submitting its revision to the writer.
pub(super) fn provider_name_error<'a>(
    name: &str,
    original: Option<&ProviderConfig>,
    names: impl Iterator<Item = &'a str>,
    text: GuiText,
) -> Option<String> {
    let name = name.trim();
    if name.is_empty() {
        return Some(text.ai_gw_provider_name_empty().into());
    }
    let reserved = original.is_some_and(ProviderConfig::is_client_reserved);
    if (reserved && original.is_some_and(|p| p.name != name))
        || (!reserved
            && (is_workbuddy_provider_name(name)
                || is_gmclaw_provider_name(name)
                || name.starts_with(crate::desktop::models::PREFIX)))
    {
        return Some(text.ai_gw_reserved_provider_name().into());
    }
    let mut own = original.map(|p| p.name.as_str());
    for other in names {
        if own == Some(other) {
            own = None;
        } else if other.trim().eq_ignore_ascii_case(name) {
            return Some(match text.locale {
                GuiLocale::ZhCn => format!("「{name}」已存在，请换一个名称。"),
                GuiLocale::EnUs => format!("“{name}” already exists. Choose another name."),
            });
        }
    }
    None
}

// The dashboard supplies a complete provider. Reject both a stale editor and a
// stale confirmation; a reused name alone is not permission to change an object.
fn expected_index(
    config: &AiGatewayConfig,
    expected: &ProviderConfig,
    text: GuiText,
) -> Result<usize, String> {
    let mut matches = config
        .providers
        .iter()
        .enumerate()
        .filter(|(_, p)| p.name == expected.name);
    if let Some((index, current)) = matches.next()
        && matches.next().is_none()
        && let (Ok(a), Ok(b)) = (
            serde_json::to_value(expected),
            serde_json::to_value(current),
        )
        && a == b
    {
        return Ok(index);
    }
    Err(match text.locale {
        GuiLocale::ZhCn => "原厂商已更改、被删除或名称不唯一，请刷新后重新选择。".into(),
        GuiLocale::EnUs => "The original provider changed, was removed, or is ambiguous. Refresh and select it again.".into(),
    })
}

fn rename_references(
    config: &mut AiGatewayConfig,
    original: &ProviderConfig,
    provider: &ProviderConfig,
) -> Result<(), ProviderError> {
    let old_route = provider_route_id(original);
    let new_route = provider_route_id(provider);
    let mut bindings = config
        .providers
        .iter_mut()
        .filter_map(|p| p.desktop_binding.as_mut())
        .filter(|binding| binding.source_route == old_route)
        .peekable();
    if bindings.peek().is_some() {
        // A renamed source is still the same source. Rebase the fingerprint of
        // an in-sync copy on the name alone, not on unsynchronized edits.
        let fingerprint = |p: &ProviderConfig| {
            crate::desktop::models::fingerprint(p).map_err(|e| ProviderError::Save(e.to_string()))
        };
        let before = fingerprint(original)?;
        let mut renamed = original.clone();
        renamed.name.clone_from(&provider.name);
        let after = fingerprint(&renamed)?;
        for binding in bindings {
            binding.source_route.clone_from(&new_route);
            if binding.source_fingerprint == before {
                binding.source_fingerprint.clone_from(&after);
            }
        }
    }
    if config.default_provider == original.name {
        config.default_provider.clone_from(&provider.name);
    }
    Ok(())
}

fn apply_provider_edit(
    config: &mut AiGatewayConfig,
    original: Option<&ProviderConfig>,
    mut provider: ProviderConfig,
    text: GuiText,
) -> Result<bool, ProviderError> {
    provider.name = provider.name.trim().to_string();
    if let Some(error) = provider_name_error(
        &provider.name,
        original,
        config.providers.iter().map(|p| p.name.as_str()),
        text,
    ) {
        return Err(ProviderError::Name(error));
    }
    provider.base_url = if provider.provider_type == ProviderType::ChatGptResponses {
        crate::ai_gateway::chatgpt_auth::BASE_URL.into()
    } else {
        provider_display_base_url(&provider.base_url)
    };
    let refresh = provider.has_model_input_switch()
        && config
            .codex_visible_models
            .iter()
            .any(|id| provider.matches_model(id))
        && original.is_none_or(|p| {
            p.text_only_models != provider.text_only_models
                || p.models != provider.models
                || p.model_aliases != provider.model_aliases
        });
    if let Some(original) = original {
        let index = expected_index(config, original, text).map_err(ProviderError::Save)?;
        if original.name != provider.name {
            rename_references(config, original, &provider)?;
        }
        config.providers[index] = provider;
    } else {
        config.providers.push(provider);
    }
    Ok(refresh)
}

pub(super) fn save_ai_gw_provider(
    api: &ApiClient,
    original: Option<&ProviderConfig>,
    provider: ProviderConfig,
    text: GuiText,
) -> Result<bool, ProviderError> {
    let mut config = api.get_app_config().map_err(ProviderError::Save)?;
    let refresh = apply_provider_edit(&mut config.ai_gateway, original, provider, text)?;
    api.save_app_config(&config).map_err(ProviderError::Save)?;
    Ok(refresh)
}

pub(super) fn delete_ai_gw_provider(
    api: &ApiClient,
    expected: &ProviderConfig,
    text: GuiText,
) -> Result<(), String> {
    let mut config = api.get_app_config()?;
    apply_provider_delete(&mut config.ai_gateway, expected, text)?;
    api.save_app_config(&config)?;
    Ok(())
}

fn apply_provider_delete(
    config: &mut AiGatewayConfig,
    expected: &ProviderConfig,
    text: GuiText,
) -> Result<(), String> {
    let index = expected_index(config, expected, text)?;
    config.providers.remove(index);
    if config.default_provider == expected.name {
        config.default_provider.clear();
    }
    Ok(())
}

pub(super) fn save_confirmed_provider_url(
    api: &ApiClient,
    expected: &ProviderConfig,
    corrected: &str,
) -> Result<(), String> {
    if corrected == expected.base_url {
        return Ok(());
    }
    let mut config = api.get_app_config()?;
    if config
        .ai_gateway
        .providers
        .iter()
        .filter(|p| p.name == expected.name)
        .count()
        != 1
    {
        return Ok(());
    }
    let Some(current) = config
        .ai_gateway
        .providers
        .iter_mut()
        .find(|p| p.name == expected.name)
    else {
        return Ok(());
    };
    if serde_json::to_value(&*current).ok() != serde_json::to_value(expected).ok() {
        return Ok(());
    }
    if !current.confirm_base_url(corrected) {
        return Ok(());
    }
    api.save_app_config(&config).map(|_| ())
}

pub(super) fn set_ai_gw_provider_enabled(
    api: &ApiClient,
    name: &str,
    enabled: bool,
) -> Result<(), String> {
    let mut config = api.get_app_config()?;
    let Some(provider) = config
        .ai_gateway
        .providers
        .iter_mut()
        .find(|provider| provider.name == name)
    else {
        return Err(format!("AI Gateway channel not found: {name}"));
    };
    provider.enabled = enabled;
    api.save_app_config(&config)?;
    Ok(())
}

pub(super) fn set_filter_image_generation_tool(
    api: &ApiClient,
    enabled: bool,
) -> Result<bool, String> {
    let mut config = api.get_app_config()?;
    config.ai_gateway.filter_image_generation_tool = enabled;
    api.save_app_config(&config)?;
    Ok(enabled)
}

pub(super) fn refresh_ai_gw_filter_image_generation(handles: &UiHandles, enabled: bool) {
    if !handles.image_filter_saving.get() {
        handles.ai_gw_filter_image_generation.set_value(enabled);
    }
}

pub(super) fn set_request_logging_enabled(api: &ApiClient, enabled: bool) -> Result<bool, String> {
    let mut config = api.get_app_config()?;
    config.ai_gateway.request_logging_enabled = enabled;
    if !enabled {
        config.ai_gateway.request_log_details_enabled = false;
    }
    api.save_app_config(&config)?;
    Ok(enabled)
}

pub(super) fn set_request_log_details_enabled(
    api: &ApiClient,
    enabled: bool,
) -> Result<bool, String> {
    let mut config = api.get_app_config()?;
    config.ai_gateway.request_log_details_enabled =
        enabled && config.ai_gateway.request_logging_enabled;
    api.save_app_config(&config)?;
    Ok(config.ai_gateway.request_log_details_enabled)
}

pub(super) fn refresh_ai_gw_enable_logging(
    handles: &UiHandles,
    enabled: bool,
    details_enabled: bool,
) {
    if !handles.ai_gw_enable_logging.has_focus() {
        handles.ai_gw_enable_logging.set_value(enabled);
    }
    handles.ai_gw_enable_log_details.enable(enabled);
    if !handles.ai_gw_enable_log_details.has_focus() {
        handles
            .ai_gw_enable_log_details
            .set_value(enabled && details_enabled);
    }
    // Show/hide the disabled hint based on logging state
    if enabled {
        handles.request_log_disabled_hint.show(false);
    } else {
        handles.request_log_disabled_hint.show(true);
    }
}

pub(super) fn refresh_ai_gw_provider_list(handles: &UiHandles, config: Option<&AiGatewayConfig>) {
    // A graph/channel jump reveals the exact dedicated scope before selecting it.
    if let Some(provider) = handles.shell.take_source_focus().and_then(|route| {
        config.and_then(|c| {
            c.providers
                .iter()
                .find(|p| crate::ai_gateway::config::provider_route_id(p) == route)
        })
    }) {
        handles.ai_gw_scope.set_selection(provider_scope(provider));
    }
    let rows = ai_gw_provider_list_rows(config, handles.ai_gw_scope.get_selection().unwrap_or(0));
    let mut current_rows = handles.ai_gw_provider_rows.borrow_mut();
    if *current_rows == rows {
        drop(current_rows);
        focus_pending_source(handles);
        return;
    }

    let previous_len = current_rows.len();
    let selected_row = handles.ai_gw_provider_list.get_selected_row();
    let selection = selection_after_refresh(&current_rows, &rows, selected_row);
    let new_len = rows.len();
    let previous_rows = std::mem::replace(&mut *current_rows, rows);
    drop(current_rows);

    if previous_len != new_len {
        handles.ai_gw_provider_model.borrow_mut().reset(new_len);
    } else {
        let model = handles.ai_gw_provider_model.borrow();
        let current_rows = handles.ai_gw_provider_rows.borrow();
        for row in 0..new_len {
            if previous_rows.get(row) != current_rows.get(row) {
                model.row_changed(row);
            }
        }
    }
    if handles.ai_gw_provider_list.get_selected_row() != selection {
        handles.ai_gw_provider_list.unselect_all();
        if let Some(row) = selection {
            handles.ai_gw_provider_list.select_row(row);
        }
    }
    focus_pending_source(handles);
    update_provider_selection(handles);
}

fn selection_after_refresh(
    previous: &[AiGwProviderRow],
    rows: &[AiGwProviderRow],
    selected: Option<usize>,
) -> Option<usize> {
    let original = previous.get(selected?)?;
    rows.iter().position(|row| row.route == original.route)
}

pub(super) fn update_provider_selection(handles: &UiHandles) {
    let selected = handles.ai_gw_provider_list.get_selected_row();
    let rows = handles.ai_gw_provider_rows.borrow();
    let provider = selected.and_then(|index| rows.get(index));
    let ready = handles.ai_gw_provider_list.is_enabled() && provider.is_some();
    handles.ai_gw_new_button.set_primary(provider.is_none());
    handles.ai_gw_edit_button.set_primary(provider.is_some());
    handles.ai_gw_edit_button.enable(ready);
    handles.ai_gw_delete_button.enable(ready);
    let name = provider.map_or("", |row| row.display_name.as_str());
    handles.ai_gw_selected.set_label(name);
    handles.ai_gw_selected.set_tooltip(name);
}

fn focus_pending_source(handles: &UiHandles) {
    if handles.shell.current() != super::shell::PageId::Sources {
        return;
    }
    if let Some(route) = handles.shell.take_source_focus() {
        let index = handles
            .ai_gw_provider_rows
            .borrow()
            .iter()
            .position(|row| row.route == route);
        if let Some(index) = index {
            handles.ai_gw_provider_list.select_row(index);
            update_provider_selection(handles);
            handles.shell.clear_source_focus();
        }
    }
}

fn provider_scope(provider: &ProviderConfig) -> u32 {
    if provider.is_workbuddy() {
        1
    } else if provider.is_gmclaw() {
        2
    } else if provider.is_client_reserved() {
        3
    } else {
        0
    }
}
fn ai_gw_provider_list_rows(config: Option<&AiGatewayConfig>, scope: u32) -> Vec<AiGwProviderRow> {
    let Some(config) = config else {
        return Vec::new();
    };
    config
        .providers
        .iter()
        .filter(|p| scope == 4 || provider_scope(p) == scope)
        .map(|provider| AiGwProviderRow {
            route: provider_route_id(provider),
            enabled: provider.enabled,
            name: provider.name.clone(),
            display_name: provider_display_name(provider),
            provider_type: provider.provider_type.clone(),
            compatibility: provider.compatibility.clone(),
            base_url: provider.base_url.clone(),
            models_url: provider.models_url.clone(),
            weight: provider.effective_weight(),
            scope_label: provider
                .desktop_binding
                .as_ref()
                .map(|b| format!("{} 专用", b.client.name()))
                .unwrap_or_default(),
        })
        .collect()
}

pub(super) fn provider_display_name(provider: &ProviderConfig) -> String {
    if let Some(binding) = &provider.desktop_binding {
        return if binding.label.trim().is_empty() {
            binding.model.clone()
        } else {
            binding.label.clone()
        };
    }
    if provider.is_workbuddy() || provider.is_gmclaw() {
        // Alias keys can include a native entry UUID or local routing name.
        // The upstream model list is the actual model, never the channel ID.
        return provider
            .models
            .iter()
            .find(|model| !model.trim().is_empty())
            .or_else(|| {
                provider
                    .model_aliases
                    .values()
                    .find(|model| !model.trim().is_empty())
            })
            .cloned()
            .unwrap_or_else(|| "未配置模型".into());
    }
    provider.name.clone()
}

#[cfg(test)]
mod display_tests {
    use super::*;

    fn source(name: &str) -> ProviderConfig {
        ProviderConfig {
            name: name.into(),
            base_url: "https://source.example.invalid/v1".into(),
            models: vec!["m".into()],
            ..Default::default()
        }
    }

    #[test]
    fn provider_edit_preserves_other_rows_and_rejects_conflicts() {
        let text = GuiText::new(GuiLocale::ZhCn);
        let a = source("A");
        let b = source("B");
        let mut config = AiGatewayConfig {
            providers: vec![a.clone(), b.clone()],
            ..Default::default()
        };
        let before = serde_json::to_value(&config).unwrap();
        for (original, name) in [
            (None, "B"),
            (Some(&a), "B"),
            (Some(&a), " b "),
            (None, "workbuddy:test"),
            (None, "__tiancai_client_zcode:test"),
        ] {
            assert!(matches!(
                apply_provider_edit(&mut config, original, source(name), text),
                Err(ProviderError::Name(_))
            ));
            assert_eq!(serde_json::to_value(&config).unwrap(), before);
        }
        apply_provider_edit(&mut config, Some(&a), source(" C "), text).unwrap();
        assert_eq!(config.providers.len(), 2);
        assert_eq!(config.providers[0].name, "C");
        assert_eq!(
            serde_json::to_value(&config.providers[1]).unwrap(),
            serde_json::to_value(&b).unwrap()
        );
        assert!(apply_provider_edit(&mut config, Some(&a), source("D"), text).is_err());
        assert!(apply_provider_delete(&mut config, &a, text).is_err());
    }

    #[test]
    fn renamed_source_preserves_copy_and_only_rebases_in_sync_references() {
        use crate::desktop::models::{Binding, fingerprint};
        let text = GuiText::new(GuiLocale::ZhCn);
        let a = source("A");
        let copy = |id: &str, source_fingerprint: String| ProviderConfig {
            desktop_binding: Some(Binding {
                id: id.into(),
                client: crate::desktop::clients::ClientId::ZCode,
                target_id: "target".into(),
                mode: "local".into(),
                model: "m".into(),
                label: "m".into(),
                source_route: provider_route_id(&a),
                source_fingerprint,
                local_token: String::new(),
                wire_protocol: String::new(),
                capabilities: Default::default(),
                native_files: vec![],
            }),
            ..source(&format!("__tiancai_client_zcode:{id}"))
        };
        let mut config = AiGatewayConfig {
            providers: vec![
                a.clone(),
                copy("first", fingerprint(&a).unwrap()),
                copy("second", "stale".into()),
            ],
            ..Default::default()
        };
        let mut edited = source("C");
        edited.models.push("added".into());
        apply_provider_edit(&mut config, Some(&a), edited, text).unwrap();
        let first = config.providers[1].desktop_binding.as_ref().unwrap();
        let second = config.providers[2].desktop_binding.as_ref().unwrap();
        assert_eq!(first.source_route, provider_route_id(&config.providers[0]));
        assert_eq!(first.source_route, second.source_route);
        assert_eq!(first.source_fingerprint, fingerprint(&source("C")).unwrap());
        assert_ne!(
            first.source_fingerprint,
            fingerprint(&config.providers[0]).unwrap()
        );
        assert_eq!(second.source_fingerprint, "stale");
        assert_eq!(config.providers[1].models, a.models);
    }

    #[test]
    fn refresh_follows_route_and_stale_confirmation_cannot_remove_another_provider() {
        let text = GuiText::new(GuiLocale::ZhCn);
        let a = source("A");
        let mut config = AiGatewayConfig {
            providers: vec![a.clone(), source("B")],
            ..Default::default()
        };
        let before = ai_gw_provider_list_rows(Some(&config), 0);
        config.providers.swap(0, 1);
        let reordered = ai_gw_provider_list_rows(Some(&config), 0);
        assert_eq!(
            selection_after_refresh(&before, &reordered, Some(0)),
            Some(1)
        );
        assert_eq!(selection_after_refresh(&before, &reordered, None), None);
        config.providers[1].models.push("later".into());
        assert!(apply_provider_delete(&mut config, &a, text).is_err());
        assert!(apply_provider_edit(&mut config, Some(&a), source("C"), text).is_err());
        config.providers[1] = a.clone();
        config.providers.push(a.clone());
        assert!(apply_provider_delete(&mut config, &a, text).is_err());
        config.providers.pop();
        apply_provider_delete(&mut config, &a, text).unwrap();
        let after = ai_gw_provider_list_rows(Some(&config), 0);
        assert_eq!(selection_after_refresh(&before, &after, Some(0)), None);
        assert_eq!(selection_after_refresh(&before, &after, Some(1)), Some(0));
    }

    #[test]
    fn dedicated_channels_display_real_models_and_keep_internal_identity() {
        let mut provider = ProviderConfig {
            name: crate::ai_gateway::config::workbuddy_provider_name(
                "11111111-2222-3333-4444-555555555555",
            )
            .unwrap(),
            models: vec!["gpt-6-astra".into()],
            model_aliases: std::collections::BTreeMap::from([(
                "0000-native-id".into(),
                "gpt-6-astra".into(),
            )]),
            ..Default::default()
        };
        let name = provider.name.clone();
        let mut config = AiGatewayConfig::default();
        config.providers.push(provider.clone());
        let rows = ai_gw_provider_list_rows(Some(&config), 4);
        assert_eq!(rows[0].display_name, "gpt-6-astra");
        assert_eq!(rows[0].name, name);
        provider.name =
            crate::ai_gateway::config::gmclaw_provider_name("11111111-2222-3333-4444-555555555555")
                .unwrap();
        assert_eq!(provider_display_name(&provider), "gpt-6-astra");
        provider.models.clear();
        assert_eq!(provider_display_name(&provider), "gpt-6-astra");
        provider.model_aliases.clear();
        assert_eq!(provider_display_name(&provider), "未配置模型");
        provider.name = "我的普通渠道".into();
        assert_eq!(provider_display_name(&provider), "我的普通渠道");
    }
}

pub(super) fn provider_logo_variant(row: &AiGwProviderRow) -> Variant {
    let bitmap = if is_minimax_channel(&row.provider_type, &row.name, &row.base_url) {
        lucide_icon_bitmap(LucideIconKind::Router, 18)
    } else {
        provider_logo_bitmap(provider_logo_kind(row), 18)
    };
    (&bitmap).into()
}

fn provider_logo_kind(row: &AiGwProviderRow) -> ProviderLogoKind {
    match row.provider_type {
        ProviderType::OpenAiResponses | ProviderType::ChatGptResponses => ProviderLogoKind::OpenAi,
        ProviderType::DeepSeekResponses => ProviderLogoKind::DeepSeek,
        ProviderType::KimiResponses => ProviderLogoKind::Kimi,
        ProviderType::GrokResponses => ProviderLogoKind::Grok,
        ProviderType::ChatCompletions if row.compatibility.as_deref() == Some("openai_chat") => {
            ProviderLogoKind::OpenAi
        }
        ProviderType::ChatCompletions => ProviderLogoKind::DeepSeek,
        ProviderType::AnthropicMessages => match row.compatibility.as_deref() {
            Some("glm_anthropic" | "zhipu_anthropic") => ProviderLogoKind::Zhipu,
            _ => ProviderLogoKind::Anthropic,
        },
    }
}

pub(super) fn provider_protocol_display(
    provider_type: &ProviderType,
    compatibility: Option<&str>,
) -> String {
    match provider_type {
        ProviderType::OpenAiResponses => "OpenAI Responses".to_string(),
        ProviderType::ChatGptResponses => "ChatGPT OAuth".to_string(),
        ProviderType::DeepSeekResponses => "DeepSeek Responses".to_string(),
        ProviderType::KimiResponses => "Kimi Responses".to_string(),
        ProviderType::GrokResponses => "Grok Responses".to_string(),
        ProviderType::ChatCompletions => "Chat Completions".to_string(),
        ProviderType::AnthropicMessages => match compatibility {
            Some("glm_anthropic" | "zhipu_anthropic") => "Z.AI Anthropic".to_string(),
            _ => "Anthropic Messages".to_string(),
        },
    }
}

pub(super) fn apply_pending_ai_gw_action(
    handles: &UiHandles,
    frame: &Frame,
    result: AiGwActionResult,
) {
    match result {
        AiGwActionResult::Save(Ok(())) => {
            handles
                .ai_gw_delete_button
                .set_label(handles.text.ai_gw_delete_channel());
            set_ai_gw_actions_enabled(handles, true);
            super::show_info(frame, handles.text.ai_gw_saved());
        }
        AiGwActionResult::Save(Err(err)) => {
            handles
                .ai_gw_delete_button
                .set_label(handles.text.ai_gw_delete_channel());
            set_ai_gw_actions_enabled(handles, true);
            super::show_error(frame, &handles.text.ai_gw_save_failed(&err));
        }
        AiGwActionResult::Delete(Ok(())) => {
            handles.ai_gw_provider_list.unselect_all();
            handles
                .ai_gw_delete_button
                .set_label(handles.text.ai_gw_delete_channel());
            set_ai_gw_actions_enabled(handles, true);
            super::show_info(frame, handles.text.ai_gw_deleted());
        }
        AiGwActionResult::Delete(Err(err)) => {
            handles
                .ai_gw_delete_button
                .set_label(handles.text.ai_gw_delete_channel());
            set_ai_gw_actions_enabled(handles, true);
            super::show_error(frame, &handles.text.ai_gw_delete_failed(&err));
        }
        AiGwActionResult::ChannelToggle {
            row,
            previous_enabled: _,
            result: Ok(()),
        } => {
            handles
                .ai_gw_provider_model
                .borrow()
                .row_value_changed(row, 0);
        }
        AiGwActionResult::ChannelToggle {
            row,
            previous_enabled,
            result: Err(err),
        } => {
            if let Some(row_data) = handles.ai_gw_provider_rows.borrow_mut().get_mut(row) {
                row_data.enabled = previous_enabled;
            }
            handles
                .ai_gw_provider_model
                .borrow()
                .row_value_changed(row, 0);
            super::show_error(frame, &handles.text.ai_gw_save_failed(&err));
        }
        AiGwActionResult::FilterImageGeneration(outcome) => {
            handles.image_filter_saving.set(false);
            let input = handles.ai_gw_filter_image_generation;
            input.enable(handles.ai_gw_provider_list.is_enabled());
            match outcome {
                Ok(enabled) => {
                    input.set_value(enabled);
                    let label = match (handles.text.locale, enabled) {
                        (GuiLocale::ZhCn, true) => "已开启生图工具过滤",
                        (GuiLocale::ZhCn, false) => "已关闭生图工具过滤",
                        (GuiLocale::EnUs, true) => "Image tool filtering enabled",
                        (GuiLocale::EnUs, false) => "Image tool filtering disabled",
                    };
                    super::show_info(frame, label);
                }
                Err(err) => {
                    input.set_value(!input.get_value());
                    let message = match handles.text.locale {
                        GuiLocale::ZhCn => format!("生图工具过滤设置失败：{err}"),
                        GuiLocale::EnUs => format!("Could not update image tool filtering: {err}"),
                    };
                    super::show_error(frame, &message);
                }
            }
        }
        AiGwActionResult::RequestLogging(Ok(_enabled)) => {}
        AiGwActionResult::RequestLogging(Err(err)) => {
            super::show_error(frame, &handles.text.ai_gw_save_failed(&err));
        }
        AiGwActionResult::RequestLogDetails(Ok(_enabled)) => {}
        AiGwActionResult::RequestLogDetails(Err(err)) => {
            super::show_error(frame, &handles.text.ai_gw_save_failed(&err));
        }
        AiGwActionResult::RequestLogLimit(result) => {
            handles
                .request_log_limit
                .finish(result.as_ref().ok().copied());
            if let Err(err) = result {
                super::show_error(frame, &handles.text.request_log_limit_failed(&err));
            }
        }
    }
}

pub(super) fn set_ai_gw_actions_enabled(handles: &UiHandles, enabled: bool) {
    handles.ai_gw_new_button.enable(enabled);
    handles.ai_gw_provider_list.enable(enabled);
    handles
        .ai_gw_filter_image_generation
        .enable(enabled && !handles.image_filter_saving.get());
    update_provider_selection(handles);
}
