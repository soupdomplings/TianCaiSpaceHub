mod context_settings;
mod image_model;
#[cfg(test)]
mod remote_models_tests;
#[cfg(windows)]
mod client_restart;

use super::controls::Button;
use crate::gui::controls::Choice;
use std::{
    cell::{Cell, RefCell},
    collections::BTreeMap,
    rc::Rc,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread,
};

use tokio::sync::mpsc::UnboundedSender;
use wxdragon::prelude::*;

use crate::ai_gateway::config::AiGatewayConfig;
use crate::config::LocalConnectionMode;

use super::api::{ApiClient, ConfigureRequest, EnhancedLaunchError, ModelListRefresh};
use super::codex_model_catalog::{Discoveries, Discovery, merge_selected, source_index};
use super::text::GuiText;
use super::theme;
use super::widgets::card_section;
use super::{
    DashboardRefresh, confirm_uninstall_codex_app_config, ensure_service_ready_for_action,
    force_dashboard_refresh, schedule_dashboard_refresh, show_error, show_info,
};

type CodexModelsInitialized = Rc<Cell<bool>>;
type CodexConfigured = Rc<Cell<bool>>;
type CodexHubReady = Rc<Cell<bool>>;
type CodexServiceEnabled = Rc<Cell<bool>>;

#[derive(Clone)]
pub(super) struct CodexTab {
    pub(super) page: Panel,
    text: GuiText,
    inject_button: Button,
    clear_button: Button,
    session_history_button: Button,
    enhanced_launch_button: Button,
    launch_pending: Rc<Cell<bool>>,
    startup_repair_button: Button,
    websocket_checkbox: CheckBox,
    websocket_enabled: Rc<Cell<bool>>,
    websocket_saving: Rc<Cell<bool>>,
    image_model: image_model::Picker,
    context_settings: context_settings::Editor,
    save_models_button: Button,
    fetch_models_button: Button,
    model_provider: Choice,
    model_provider_names: Rc<RefCell<Vec<String>>>,
    models_updated: Panel,
    discovered_models: Rc<RefCell<Discoveries>>,
    base_models: Rc<RefCell<Option<Vec<String>>>>,
    latest_models: Rc<RefCell<Option<Vec<String>>>>,
    list_saved: Rc<RefCell<Option<Rc<dyn Fn()>>>>,
    model_picker: super::codex_models::ChannelModels,
    models_initialized: CodexModelsInitialized,
    configured: CodexConfigured,
    config_up_to_date: Rc<Cell<bool>>,
    config_saving: Rc<Cell<bool>>,
    remote_ready: CodexHubReady,
    service_enabled: CodexServiceEnabled,
    local_connection_mode: Rc<Cell<LocalConnectionMode>>,
}

pub(super) fn create(parent: &dyn WxWidget, text: GuiText) -> CodexTab {
    create_with_settings(parent, text, None, None)
}
pub(super) fn create_with_settings(
    parent: &dyn WxWidget,
    text: GuiText,
    settings: Option<&Panel>,
    header_actions: Option<(Button, Button)>,
) -> CodexTab {
    let page = Panel::builder(parent).build();
    page.set_background_color(theme::theme().bg_card_alt);
    let sizer = BoxSizer::builder(Orientation::Vertical).build();

    let (local_config_box, local_config_section) = if let Some(parent) = settings {
        card_section(parent, text.codex_local_config())
    } else {
        card_section(&page, text.codex_local_config())
    };
    local_config_box.set_tooltip(text.codex_local_config_help());
    let local_config_hint = StaticText::builder(&local_config_box)
        .with_label(text.codex_local_config_help())
        .build();
    local_config_hint.set_foreground_color(theme::theme().ink_muted);
    local_config_hint.wrap(760);
    let inject_button = Button::builder(&local_config_box)
        .with_label(text.inject_codex_access())
        .build();
    inject_button.set_tooltip(text.inject_codex_access_help());
    inject_button.enable(false);
    let enhanced_launch_button = header_actions.map(|a| a.0).unwrap_or_else(|| {
        Button::builder(&local_config_box)
            .with_label(text.codex_enhanced_launch())
            .build()
    });
    enhanced_launch_button.set_tooltip(text.codex_enhanced_launch_help());
    enhanced_launch_button.enable(false);
    let clear_button = Button::builder(&local_config_box)
        .with_label(text.clear_codex_access())
        .build();
    clear_button.set_tooltip(text.clear_codex_access_help());
    clear_button.enable(false);
    local_config_section.add(
        &local_config_hint,
        0,
        SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right | SizerFlag::Top,
        10,
    );
    let websocket_checkbox = CheckBox::builder(&local_config_box)
        .with_label(text.provider_websocket())
        .with_value(false)
        .build();
    websocket_checkbox.set_tooltip(text.provider_websocket_help());
    websocket_checkbox.set_foreground_color(theme::theme().ink_primary);
    websocket_checkbox.enable(false);
    local_config_section.add(
        &websocket_checkbox,
        0,
        SizerFlag::Left | SizerFlag::Right | SizerFlag::Top,
        10,
    );
    let image_model = image_model::Picker::new(&local_config_box, &local_config_section, text);
    let context_settings =
        context_settings::Editor::new(&local_config_box, &local_config_section, text);
    let local_config_actions = BoxSizer::builder(Orientation::Horizontal).build();
    local_config_actions.add_stretch_spacer(1);
    if header_actions.is_none() {
        local_config_actions.add(
            &enhanced_launch_button,
            0,
            SizerFlag::AlignCenterVertical | SizerFlag::Right,
            12,
        );
    }
    local_config_actions.add(
        &inject_button,
        0,
        SizerFlag::AlignCenterVertical | SizerFlag::Right,
        8,
    );
    local_config_actions.add(&clear_button, 0, SizerFlag::AlignCenterVertical, 0);
    local_config_section.add_sizer(
        &local_config_actions,
        0,
        SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right | SizerFlag::Top,
        10,
    );

    let startup_repair_button = Button::builder(&local_config_box)
        .with_label(text.codex_startup_repair())
        .build();
    startup_repair_button.set_tooltip(text.codex_startup_repair_help());
    startup_repair_button.enable(cfg!(any(windows, target_os = "macos")));
    local_config_section.add(
        &startup_repair_button,
        0,
        SizerFlag::AlignRight | SizerFlag::Right | SizerFlag::Top,
        10,
    );

    let session_hint = StaticText::builder(&local_config_box)
        .with_label(text.codex_session_history_help())
        .build();
    session_hint.set_foreground_color(theme::theme().ink_muted);
    session_hint.wrap(760);
    let session_history_button = Button::builder(&local_config_box)
        .with_label(text.open_codex_session_history())
        .build();
    session_history_button.enable(false);
    if cfg!(target_os = "linux") {
        startup_repair_button.hide();
        session_hint.hide();
        session_history_button.hide();
        enhanced_launch_button.hide();
    }
    local_config_section.add(
        &session_hint,
        0,
        SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right | SizerFlag::Top,
        10,
    );
    let session_actions = BoxSizer::builder(Orientation::Horizontal).build();
    session_actions.add_stretch_spacer(1);
    session_actions.add(
        &session_history_button,
        0,
        SizerFlag::AlignCenterVertical,
        0,
    );
    local_config_section.add_sizer(
        &session_actions,
        0,
        SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right | SizerFlag::Top | SizerFlag::Bottom,
        10,
    );
    if let Some(settings) = settings {
        if let Some(settings_sizer) = settings.get_sizer() {
            settings_sizer.add(&local_config_box, 0, SizerFlag::Expand | SizerFlag::All, 12);
        }
    } else {
        sizer.add(
            &local_config_box,
            0,
            SizerFlag::Expand
                | SizerFlag::Left
                | SizerFlag::Right
                | SizerFlag::Top
                | SizerFlag::Bottom,
            12,
        );
    }

    local_config_hint.hide();
    session_hint.hide();
    let (models_box, models_section) = card_section(&page, text.codex_visible_models());
    models_box.set_tooltip(text.codex_visible_models_help());
    let models_hint = StaticText::builder(&models_box)
        .with_label(text.codex_visible_models_help())
        .build();
    models_hint.set_foreground_color(theme::theme().ink_muted);
    models_hint.wrap(980);
    models_hint.hide();
    models_section.add(
        &models_hint,
        0,
        SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right | SizerFlag::Top,
        10,
    );
    let models_scope_warning = StaticText::builder(&models_box)
        .with_label(text.codex_visible_models_scope_warning())
        .build();
    models_scope_warning.set_foreground_color(theme::theme().error);
    models_scope_warning.hide();
    models_scope_warning.wrap(980);
    models_section.add(
        &models_scope_warning,
        0,
        SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right | SizerFlag::Top,
        6,
    );
    let models_warning = StaticText::builder(&models_box)
        .with_label(text.codex_visible_models_warning())
        .build();
    models_warning.set_foreground_color(theme::theme().warn);
    models_warning.hide();
    models_warning.wrap(980);
    models_section.add(
        &models_warning,
        0,
        SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right | SizerFlag::Top,
        6,
    );

    let model_picker = super::codex_models::ChannelModels::new(&models_box);
    let model_provider = model_picker.channel;
    models_section.add(
        &model_picker.page,
        1,
        SizerFlag::Expand | SizerFlag::All,
        page.from_dip(10),
    );
    let models_updated = Panel::builder(&models_box).build();
    models_updated.set_background_color(models_box.get_background_color());
    let updated_row = BoxSizer::builder(Orientation::Horizontal).build();
    let updated_hint = StaticText::builder(&models_updated)
        .with_label("模型配置已更新，未保存的选择已保留。")
        .build();
    updated_hint.set_foreground_color(theme::theme().warn);
    let load_updated = Button::builder(&models_updated)
        .with_label("载入更新")
        .with_kind(super::controls::ButtonKind::Ghost)
        .build();
    updated_row.add(&updated_hint, 1, SizerFlag::AlignCenterVertical, 0);
    updated_row.add(
        &load_updated,
        0,
        SizerFlag::Left,
        models_updated.from_dip(8),
    );
    models_updated.set_sizer(updated_row, false);
    models_updated.hide();
    models_section.add(
        &models_updated,
        0,
        SizerFlag::Expand | SizerFlag::All,
        page.from_dip(10),
    );

    let save_models_button = Button::builder(&models_box)
        .with_label(text.save_codex_models())
        .build();
    let fetch_models_button = Button::builder(&models_box)
        .with_label(text.ai_gw_fetch_models())
        .build();
    fetch_models_button.enable(false);
    save_models_button.enable(false);
    let models_actions = BoxSizer::builder(Orientation::Horizontal).build();
    models_actions.add_stretch_spacer(1);
    models_actions.add(&fetch_models_button, 0, SizerFlag::Right, 8);
    models_actions.add(&save_models_button, 0, SizerFlag::Right, 0);
    models_section.add_sizer(
        &models_actions,
        0,
        SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right | SizerFlag::Top | SizerFlag::Bottom,
        10,
    );
    sizer.add(
        &models_box,
        1,
        SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right | SizerFlag::Bottom,
        page.from_dip(12),
    );

    page.set_sizer(sizer, true);
    page.layout();

    let tab = CodexTab {
        page,
        text,
        inject_button,
        clear_button,
        session_history_button,
        enhanced_launch_button,
        launch_pending: Default::default(),
        startup_repair_button,
        websocket_checkbox,
        websocket_enabled: Rc::new(Cell::new(false)),
        websocket_saving: Rc::new(Cell::new(false)),
        image_model,
        context_settings,
        save_models_button,
        fetch_models_button,
        model_provider,
        model_provider_names: Rc::new(RefCell::new(Vec::new())),
        models_updated,
        discovered_models: Default::default(),
        base_models: Default::default(),
        latest_models: Default::default(),
        list_saved: Default::default(),
        model_picker,
        models_initialized: Rc::new(Cell::new(false)),
        configured: Rc::new(Cell::new(false)),
        config_up_to_date: Rc::new(Cell::new(false)),
        config_saving: Rc::new(Cell::new(false)),
        remote_ready: Rc::new(Cell::new(false)),
        service_enabled: Rc::new(Cell::new(false)),
        local_connection_mode: Rc::new(Cell::new(LocalConnectionMode::Standard)),
    };
    let rebase = tab.clone();
    load_updated.on_click(move |_| reload_visible_models(&rebase));
    tab
}

pub(super) fn invalidate_visible_models(tab: &CodexTab) {
    tab.models_initialized.set(false);
}
pub(super) fn reload_visible_models(tab: &CodexTab) {
    tab.models_initialized.set(false);
    tab.discovered_models.borrow_mut().clear();
    if let Some(models) = tab.latest_models.borrow().clone() {
        *tab.base_models.borrow_mut() = Some(models.clone());
        tab.model_picker.replace_selected_models(&models);
        tab.models_initialized.set(true);
    }
    tab.models_updated.hide();
    tab.page.layout();
    if let Some(saved) = tab.list_saved.borrow().clone() {
        saved();
    }
}
pub(super) fn focus_model(tab: &CodexTab, model: &str) {
    tab.model_picker.focus_model(model);
}
pub(super) fn bind_model_list(tab: &CodexTab, page: &super::clients::ClientPage) {
    let view = page.clone();
    let current = tab.clone();
    tab.model_picker.on_changed(move |models| {
        view.set_codex_selection(
            models,
            current.base_models.borrow().clone().unwrap_or_default(),
        );
    });
    let picker = tab.model_picker.clone();
    page.on_model_remove(move |model| picker.remove_model(model));
    let view = page.clone();
    *tab.list_saved.borrow_mut() = Some(Rc::new(move || view.finish_codex_models()));
}
#[cfg(all(test, windows))]
pub(super) fn review_picker(tab: &CodexTab) -> super::codex_models::ChannelModels {
    tab.model_picker.clone()
}
#[cfg(all(test, windows))]
pub(super) fn review_remote_model_updates(tab: &CodexTab, config: &mut AiGatewayConfig) {
    let original = config.codex_visible_models.clone();
    config.codex_visible_models = vec!["external-saved-model".into()];
    initialize_visible_model_checks(tab, config);
    assert_eq!(tab.model_picker.selected_models(), ["external-saved-model"]);
    assert!(!tab.models_updated.is_shown());

    // Preserve the local selection until the user explicitly loads the remote update.
    tab.model_picker.select_models(&["draft-model".into()]);
    config.codex_visible_models = vec!["second-external-model".into()];
    initialize_visible_model_checks(tab, config);
    assert!(
        tab.model_picker
            .selected_models()
            .contains(&"draft-model".into())
    );
    assert!(tab.models_updated.is_shown());
    reload_visible_models(tab);
    assert_eq!(
        tab.model_picker.selected_models(),
        ["second-external-model"]
    );
    assert!(!tab.models_updated.is_shown());

    config.codex_visible_models = original;
    initialize_visible_model_checks(tab, config);
}

pub(super) fn bind_actions(
    api: &ApiClient,
    frame: &Frame,
    tab: &CodexTab,
    refresh: &DashboardRefresh,
    gui_tx: &UnboundedSender<super::GuiMessage>,
    in_flight: &Arc<AtomicBool>,
) {
    super::startup_repair::bind_button(&tab.startup_repair_button, frame, tab.text, in_flight);
    bind_inject_action(api, frame, tab, refresh, gui_tx, in_flight);
    bind_websocket_action(api, frame, tab, refresh, gui_tx, in_flight);
    image_model::bind(api, frame, tab, refresh, gui_tx, in_flight);
    context_settings::bind(api, frame, tab, refresh, gui_tx, in_flight);
    bind_enhanced_launch_action(api, frame, tab, refresh, gui_tx, in_flight);
    bind_save_models_action(api, frame, tab, refresh, gui_tx, in_flight);
    bind_fetch_models_action(api, frame, tab, refresh, gui_tx, in_flight);
    bind_clear_action(api, frame, tab, refresh, gui_tx, in_flight);
    bind_session_history_action(api, frame, tab, refresh);
}

pub(super) fn set_actions_enabled(tab: &CodexTab, enabled: bool) {
    tab.service_enabled.set(enabled);
    tab.context_settings.enable(enabled);
    tab.save_models_button.enable(enabled);
    set_candidate_actions_enabled(tab, enabled);
    refresh_config_buttons(tab, enabled);
    tab.session_history_button
        .enable(enabled && tab.remote_ready.get());
}

fn set_candidate_actions_enabled(tab: &CodexTab, enabled: bool) {
    let has_channel = !tab.model_provider_names.borrow().is_empty();
    tab.fetch_models_button.enable(enabled && has_channel);
    tab.model_picker.enable(enabled);
}

pub(super) fn refresh_configured(tab: &CodexTab, configured: bool, config_up_to_date: bool) {
    tab.configured.set(configured);
    tab.config_up_to_date.set(configured && config_up_to_date);
    refresh_config_buttons(tab, tab.service_enabled.get());
}

pub(super) fn refresh_websocket(tab: &CodexTab, enabled: bool) {
    if !tab.websocket_saving.get() {
        tab.websocket_enabled.set(enabled);
        tab.websocket_checkbox.set_value(enabled);
    }
}

pub(super) fn refresh_local_connection_mode(tab: &CodexTab, mode: LocalConnectionMode) {
    tab.local_connection_mode.set(mode);
}

pub(super) fn refresh_remote_ready(tab: &CodexTab, remote_ready: bool) {
    tab.remote_ready.set(remote_ready);
    tab.session_history_button
        .enable(tab.service_enabled.get() && remote_ready);
}

pub(super) fn initialize_visible_model_checks(tab: &CodexTab, gateway_config: &AiGatewayConfig) {
    tab.context_settings
        .sync_large_requests(gateway_config.codex_auto_compact_large_requests);
    tab.image_model
        .sync(gateway_config, tab.service_enabled.get());
    *tab.latest_models.borrow_mut() = Some(gateway_config.codex_visible_models.clone());
    let (names, mut groups) = super::codex_model_catalog::channel_groups(gateway_config);
    if *tab.model_provider_names.borrow() != names {
        let previous = selected_model_provider(tab);
        tab.model_provider.clear();
        for name in &names {
            tab.model_provider.append(name);
        }
        if !names.is_empty() {
            let index = previous
                .and_then(|name| names.iter().position(|item| item == &name))
                .unwrap_or(0);
            tab.model_provider.set_selection(index as u32);
        }
        *tab.model_provider_names.borrow_mut() = names;
        set_candidate_actions_enabled(tab, tab.service_enabled.get());
    }
    for (index, name) in tab.model_provider_names.borrow().iter().enumerate() {
        if let (Some(group), Some(found)) = (
            groups.get_mut(index),
            tab.discovered_models.borrow().get(name),
        ) {
            for model in &found.models {
                if !group.iter().any(|m| m.eq_ignore_ascii_case(model)) {
                    group.push(model.clone());
                }
            }
        }
    }
    let base = tab.base_models.borrow().clone();
    let has_draft = tab.model_picker.has_pending_checks()
        || base.as_ref()
            .is_some_and(|base| !same_model_set(&tab.model_picker.selected_models(), base));
    let remote_changed = base
        .as_ref()
        .is_some_and(|base| !same_model_set(base, &gateway_config.codex_visible_models));
    let reload = !tab.models_initialized.get() || (remote_changed && !has_draft);
    if reload || !remote_changed {
        *tab.base_models.borrow_mut() = Some(gateway_config.codex_visible_models.clone());
    }
    let show_update = remote_changed && has_draft && !reload;
    if tab.models_updated.is_shown() != show_update {
        tab.models_updated.show(show_update);
        tab.page.layout();
    }
    tab.model_picker.update(
        groups,
        reload.then_some(&gateway_config.codex_visible_models),
    );
    tab.models_initialized.set(true);
}

pub(super) fn same_model_set(left: &[String], right: &[String]) -> bool {
    use std::collections::BTreeSet;
    left.iter().collect::<BTreeSet<_>>() == right.iter().collect::<BTreeSet<_>>()
}

pub(super) fn apply_pending_action(
    api: &ApiClient,
    tab: &CodexTab,
    #[cfg(windows)] action_status: &StaticText,
    text: GuiText,
    frame: &Frame,
    refresh: &DashboardRefresh,
    gui_tx: &UnboundedSender<super::GuiMessage>,
    in_flight: &Arc<AtomicBool>,
    result: CodexActionResult,
) {
    if matches!(
        &result,
        CodexActionResult::Inject(_) | CodexActionResult::Clear(_)
    ) {
        tab.config_saving.set(false);
    }
    tab.inject_button.set_label(text.inject_codex_access());
    tab.clear_button.set_label(text.clear_codex_access());
    tab.save_models_button.set_label(text.save_codex_models());
    tab.fetch_models_button.set_label(text.ai_gw_fetch_models());
    let service_enabled = tab.service_enabled.get();
    refresh_config_buttons(tab, service_enabled);
    tab.save_models_button.enable(service_enabled);
    set_candidate_actions_enabled(tab, service_enabled);

    match result {
        CodexActionResult::LargeRequestCompaction(result) => {
            tab.context_settings.finish_large_requests(result, frame);
            force_dashboard_refresh(api, refresh);
        }
        CodexActionResult::ContextSettings(result) => {
            tab.context_settings.finish(result, frame);
            force_dashboard_refresh(api, refresh);
        }
        CodexActionResult::ImageModel(result) => {
            tab.image_model.finish(result, frame, service_enabled);
            force_dashboard_refresh(api, refresh);
        }
        CodexActionResult::WebSocket(result) => {
            tab.websocket_saving.set(false);
            match result {
                Ok(enabled) => {
                    refresh_websocket(tab, enabled);
                    show_info(frame, text.provider_websocket_saved());
                }
                Err(error) => {
                    tab.websocket_checkbox
                        .set_value(tab.websocket_enabled.get());
                    show_error(frame, &error);
                }
            }
            refresh_config_buttons(tab, service_enabled);
            force_dashboard_refresh(api, refresh);
        }
        CodexActionResult::Inject(Ok(response)) => {
            refresh_configured(tab, true, true);
            let sidebar = response.get("projectSidebar").and_then(|value| {
                let projects = value
                    .get("changedCount")
                    .and_then(|v| v.as_u64())
                    .unwrap_or(0);
                let threads = value
                    .get("groupedThreadCount")
                    .and_then(|v| v.as_u64())
                    .unwrap_or(0);
                (projects > 0 || threads > 0).then_some((projects, threads))
            });
            let history = response.get("projectHistory").cloned().and_then(|v| {
                serde_json::from_value::<crate::codex_project_status::ProjectStatus>(v).ok()
            });
            let deferred_repair = response.get("projectSidebar").and_then(|v| {
                v.get("skipped")?.as_bool()?.then(|| match text.locale {
                    super::text::GuiLocale::ZhCn => format!(
                        "配置已重建。{}", v.get("detail").and_then(|d| d.as_str())
                            .unwrap_or("项目归属可稍后在「检查与修复」中恢复。")
                    ),
                    super::text::GuiLocale::EnUs =>
                        "Config rebuilt. Project recovery was deferred. Fully quit Codex, then use Check and Repair to inspect project history.".into(),
                })
            });
            let restored = sidebar.map(|(projects, threads)| match text.locale {
                super::text::GuiLocale::ZhCn => format!("配置已重建。已补回 {projects} 个项目，{threads} 个会话已归入项目。请重新打开 Codex 查看。"),
                super::text::GuiLocale::EnUs => format!("Config rebuilt. Restored {projects} projects and grouped {threads} conversations. Reopen Codex to view them."),
            });
            let notice = deferred_repair.or(restored).or_else(|| {
                history.as_ref().and_then(|h| match (h.project_count?, h.grouped_thread_count?) {
                    (0, _) => None,
                    (projects, chats) => Some(match text.locale {
                        super::text::GuiLocale::ZhCn => format!("配置已重建。本机原库中有 {projects} 个项目、{chats} 个已归入项目的未归档会话。请完全退出并重新打开 Codex 查看。"),
                        super::text::GuiLocale::EnUs => format!("Config rebuilt. The local database contains {projects} projects and {chats} unarchived project chats. Fully quit and reopen Codex to view them."),
                    }),
                })
            });
            show_info(
                frame,
                notice
                    .as_deref()
                    .unwrap_or_else(|| text.codex_app_config_injected()),
            );
            force_dashboard_refresh(api, refresh);
        }
        CodexActionResult::Inject(Err(err)) => {
            show_error(frame, &err);
            force_dashboard_refresh(api, refresh);
        }
        CodexActionResult::Clear(Ok(_)) => {
            refresh_configured(tab, false, false);
            show_info(frame, text.codex_app_config_uninstalled());
            force_dashboard_refresh(api, refresh);
        }
        CodexActionResult::Clear(Err(err)) => {
            show_error(frame, &err);
            force_dashboard_refresh(api, refresh);
        }
        CodexActionResult::SaveModels(Ok(saved_models)) => {
            *tab.base_models.borrow_mut() = Some(saved_models.confirmed);
            tab.models_initialized.set(false);
            tab.discovered_models.borrow_mut().clear();
            if let Some(saved) = tab.list_saved.borrow().clone() {
                saved();
            }
            let mut message = text.codex_models_saved(&saved_models.refresh, &saved_models.unmatched);
            let added = saved_models.added;
            if added > 0 {
                message.push_str(&match text.locale {
                    super::text::GuiLocale::ZhCn => format!("\n已向对应渠道添加 {added} 个远端模型。"),
                    super::text::GuiLocale::EnUs => format!("\nRemote models added to their source channels: {added}."),
                });
            }
            if matches!(
                saved_models.refresh,
                ModelListRefresh::CcSwitchCatalog
                    | ModelListRefresh::NeedsSetup
                    | ModelListRefresh::CustomCatalog
                    | ModelListRefresh::Incomplete
                    | ModelListRefresh::MissingFromRuntime(_)
                    | ModelListRefresh::Failed(_)
            ) {
                show_error(frame, &message);
            } else {
                show_info(frame, &message);
            }
            force_dashboard_refresh(api, refresh);
        }
        CodexActionResult::SaveModels(Err(err)) => {
            let message = match text.locale {
                super::text::GuiLocale::ZhCn => format!("Hub 未能确认保存模型列表：{err}"),
                super::text::GuiLocale::EnUs => {
                    format!("Hub could not confirm the model list was saved: {err}")
                }
            };
            show_error(frame, &message);
            force_dashboard_refresh(api, refresh);
        }
        CodexActionResult::FetchModels(provider, Ok(found)) => {
            if let Some(index) = tab
                .model_provider_names
                .borrow()
                .iter()
                .position(|name| name == &provider)
            {
                tab.model_picker.show_discovered(index, &found.models);
                let count = found.models.len();
                tab.discovered_models.borrow_mut().insert(provider, found);
                let message = match text.locale {
                    super::text::GuiLocale::ZhCn => format!("已获取 {count} 个候选模型。保存模型列表时，勾选的新模型会加入对应渠道。"),
                    super::text::GuiLocale::EnUs => format!("Fetched {count} models. Saving the list adds newly checked models to their source channels."),
                };
                show_info(frame, &message);
            } else {
                show_error(frame, "所选渠道已变化，请重新读取模型列表");
            }
        }
        CodexActionResult::FetchModels(_, Err(err)) => {
            show_error(frame, &err);
        }
        CodexActionResult::EnhancedLaunch(Ok(_)) => {
            finish_launch_action(tab, in_flight);
            show_info(frame, text.codex_enhanced_launch_ready());
            force_dashboard_refresh(api, refresh);
        }
        CodexActionResult::EnhancedLaunch(Err(EnhancedLaunchError::CdpStartTimeout(detail))) => {
            #[cfg(windows)]
            {
                let attempt = observe_quit_prompt("cdp_start_timeout");
                let message = format!("{detail}\n\n{}", text.codex_quit_warning());
                let title = format!("{} · {:08x}", text.codex_quit_timeout_title(), attempt.id.as_fields().0);
                let confirmed = super::feedback::confirm(
                    frame, &title, &message, text.codex_quit_action()
                );
                let choice = if confirmed { CloseChoice::Quit } else { CloseChoice::Cancel };
                choice.log(attempt.id);
                if confirmed {
                    start_client_quit(tab, gui_tx, attempt);
                    return;
                }
            }
            #[cfg(not(windows))]
            show_error(frame, &detail);
            finish_launch_action(tab, in_flight);
            force_dashboard_refresh(api, refresh);
        }
        CodexActionResult::EnhancedLaunch(Err(EnhancedLaunchError::Other(err))) => {
            finish_launch_action(tab, in_flight);
            show_error(frame, &err);
            force_dashboard_refresh(api, refresh);
        }
        #[cfg(windows)]
        CodexActionResult::ClientQuit(attempt, result) => {
            finish_launch_action(tab, in_flight);
            let failed = result.is_err();
            let message = quit_feedback(text, attempt, result);
            if let Some(owner) = action_status.get_parent() {
                action_status.set_label(&message);
                action_status.set_foreground_color(if failed {
                    theme::theme().error
                } else {
                    theme::theme().ink_secondary
                });
                action_status.wrap((owner.get_client_size().width - owner.from_dip(20)).max(owner.from_dip(240)));
                action_status.show(true);
                owner.layout();
            }
            if failed {
                show_error(frame, &message);
            }
            force_dashboard_refresh(api, refresh);
        }
    }
}

fn refresh_config_buttons(tab: &CodexTab, service_enabled: bool) {
    let configured = tab.configured.get();
    if !tab.config_saving.get() {
        tab.inject_button.set_label(if tab.config_up_to_date.get() {
            tab.text.codex_config_up_to_date()
        } else if configured {
            tab.text.update_codex_access()
        } else {
            tab.text.inject_codex_access()
        });
    }
    tab.inject_button.enable(config_update_enabled(
        service_enabled,
        tab.config_up_to_date.get(),
        tab.config_saving.get(),
    ));
    tab.enhanced_launch_button
        .enable(service_enabled && configured && !tab.launch_pending.get());
    tab.clear_button.enable(service_enabled && configured);
    tab.websocket_checkbox
        .enable(service_enabled && configured && !tab.websocket_saving.get());
    tab.image_model.enable(service_enabled);
}

fn config_update_enabled(service_enabled: bool, up_to_date: bool, saving: bool) -> bool {
    service_enabled && !up_to_date && !saving
}

pub(super) enum CodexActionResult {
    LargeRequestCompaction(Result<bool, String>),
    ContextSettings(Result<crate::codex_app_config::ContextSettings, String>),
    ImageModel(Result<Option<String>, String>),
    WebSocket(Result<bool, String>),
    Inject(Result<serde_json::Value, String>),
    Clear(Result<serde_json::Value, String>),
    SaveModels(Result<SavedModels, String>),
    FetchModels(String, Result<Discovery, String>),
    EnhancedLaunch(Result<serde_json::Value, EnhancedLaunchError>),
    #[cfg(windows)]
    ClientQuit(uuid::Uuid, Result<(), String>),
}

pub(super) fn refresh_context_settings(
    tab: &CodexTab,
    status: Option<&crate::codex_app_config::ContextSettingsStatus>,
) {
    tab.context_settings.sync(status);
}

fn bind_inject_action(
    api: &ApiClient,
    frame: &Frame,
    tab: &CodexTab,
    refresh: &DashboardRefresh,
    gui_tx: &UnboundedSender<super::GuiMessage>,
    in_flight: &Arc<AtomicBool>,
) {
    let api = api.clone();
    let refresh = refresh.clone();
    let frame = *frame;
    let tab = tab.clone();
    let gui_tx = gui_tx.clone();
    let in_flight = in_flight.clone();
    let inject_button = tab.inject_button;
    inject_button.on_click(move |_| {
        if in_flight.swap(true, Ordering::SeqCst) {
            return;
        }
        if !ensure_service_ready_for_action(&api, &frame, &refresh) {
            in_flight.store(false, Ordering::SeqCst);
            return;
        }
        tab.config_saving.set(true);
        tab.inject_button
            .set_label(tab.text.injecting_codex_access());
        tab.inject_button.enable(false);
        let request = ConfigureRequest {
            connection_mode: tab.local_connection_mode.get(),
            provider_name: None,
            provider_base_url: None,
            provider_key: None,
            activate: true,
            image_generation_enabled: None,
            supports_websockets: None,
        };
        let thread_api = api.clone();
        let gui_tx = gui_tx.clone();
        let in_flight = in_flight.clone();
        thread::spawn(move || {
            let outcome = thread_api.configure_codex_app(&request);
            in_flight.store(false, Ordering::SeqCst);
            let _ = gui_tx.send(super::GuiMessage::CodexAction(CodexActionResult::Inject(
                outcome,
            )));
            wxdragon::wake_up_idle();
        });
        schedule_dashboard_refresh(&api, &refresh);
    });
}

fn bind_websocket_action(
    api: &ApiClient,
    frame: &Frame,
    tab: &CodexTab,
    refresh: &DashboardRefresh,
    gui_tx: &UnboundedSender<super::GuiMessage>,
    in_flight: &Arc<AtomicBool>,
) {
    let api = api.clone();
    let frame = *frame;
    let tab = tab.clone();
    let refresh = refresh.clone();
    let gui_tx = gui_tx.clone();
    let in_flight = in_flight.clone();
    let checkbox = tab.websocket_checkbox;
    checkbox.on_toggled(move |_| {
        let enabled = checkbox.get_value();
        if !tab.configured.get()
            || tab.websocket_saving.get()
            || in_flight.swap(true, Ordering::SeqCst)
        {
            checkbox.set_value(tab.websocket_enabled.get());
            return;
        }
        if !ensure_service_ready_for_action(&api, &frame, &refresh) {
            checkbox.set_value(tab.websocket_enabled.get());
            in_flight.store(false, Ordering::SeqCst);
            return;
        }
        tab.websocket_saving.set(true);
        checkbox.enable(false);
        let api = api.clone();
        let gui_tx = gui_tx.clone();
        let in_flight = in_flight.clone();
        thread::spawn(move || {
            let outcome = api.set_codex_websocket(enabled);
            in_flight.store(false, Ordering::SeqCst);
            let _ = gui_tx.send(super::GuiMessage::CodexAction(
                CodexActionResult::WebSocket(outcome),
            ));
            wxdragon::wake_up_idle();
        });
    });
}

fn bind_enhanced_launch_action(
    api: &ApiClient,
    frame: &Frame,
    tab: &CodexTab,
    refresh: &DashboardRefresh,
    gui_tx: &UnboundedSender<super::GuiMessage>,
    in_flight: &Arc<AtomicBool>,
) {
    let api = api.clone();
    let refresh = refresh.clone();
    let frame = *frame;
    let tab = tab.clone();
    let gui_tx = gui_tx.clone();
    let in_flight = in_flight.clone();
    let button = tab.enhanced_launch_button;
    button.on_click(move |_| {
        if in_flight.swap(true, Ordering::SeqCst) {
            return;
        }
        if !ensure_service_ready_for_action(&api, &frame, &refresh) {
            in_flight.store(false, Ordering::SeqCst);
            return;
        }
        match api.codex_app_enhanced_preflight() {
            Ok(response) if response.status.running => {
                #[cfg(windows)]
                let attempt = observe_quit_prompt("preflight_running");
                let title = tab.text.codex_enhanced_launch_close_title();
                #[cfg(windows)]
                let title = format!("{title} · {:08x}", attempt.id.as_fields().0);
                let choice = wait_for_codex_app_to_close(&frame, tab.text, &api, title.as_ref());
                #[cfg(windows)]
                choice.log(attempt.id);
                match choice {
                    CloseChoice::Launch => {}
                    #[cfg(windows)]
                    CloseChoice::Quit => {
                        start_client_quit(&tab, &gui_tx, attempt);
                        return;
                    }
                    CloseChoice::Cancel => {
                        in_flight.store(false, Ordering::SeqCst);
                        return;
                    }
                }
            }
            Ok(_) => {}
            Err(err) => {
                show_error(
                    &frame,
                    &tab.text.codex_enhanced_launch_check_failed_detail(&err),
                );
                in_flight.store(false, Ordering::SeqCst);
                return;
            }
        }
        tab.launch_pending.set(true);
        button.set_label(tab.text.codex_enhanced_launching());
        button.enable(false);
        let thread_api = api.clone();
        let gui_tx = gui_tx.clone();
        thread::spawn(move || {
            let outcome = thread_api.launch_codex_app_enhanced();
            let _ = gui_tx.send(super::GuiMessage::CodexAction(
                CodexActionResult::EnhancedLaunch(outcome),
            ));
            wxdragon::wake_up_idle();
        });
        schedule_dashboard_refresh(&api, &refresh);
    });
}

fn finish_launch_action(tab: &CodexTab, in_flight: &AtomicBool) {
    tab.launch_pending.set(false);
    in_flight.store(false, Ordering::SeqCst);
    tab.enhanced_launch_button.set_label(tab.text.codex_enhanced_launch());
    refresh_config_buttons(tab, tab.service_enabled.get());
}

#[cfg(windows)]
struct QuitAttempt {
    id: uuid::Uuid,
    observation: thread::JoinHandle<()>,
}

#[cfg(windows)]
fn observe_quit_prompt(trigger: &'static str) -> QuitAttempt {
    let attempt = uuid::Uuid::new_v4();
    super::daemon::write_client_restart_log(format!(
        "[codex_client_restart] event=prompt action=quit attempt={attempt} trigger={trigger}"
    ));
    let observation = thread::spawn(move || client_restart::log_observation(attempt));
    QuitAttempt { id: attempt, observation }
}

#[cfg(windows)]
fn quit_feedback(
    text: GuiText,
    attempt: uuid::Uuid,
    result: Result<(), String>,
) -> String {
    let message = match result {
        Ok(()) => text.codex_quit_finished().to_owned(),
        Err(detail) => detail,
    };
    let number = format!("{:08x}", attempt.as_fields().0);
    format!("{message}\n{}", text.codex_quit_diagnostics(&number))
}

#[cfg(windows)]
fn start_client_quit(
    tab: &CodexTab,
    gui_tx: &UnboundedSender<super::GuiMessage>,
    attempt: QuitAttempt,
) {
    tab.launch_pending.set(true);
    tab.enhanced_launch_button.set_label(tab.text.codex_quitting());
    tab.enhanced_launch_button.enable(false);
    let gui_tx = gui_tx.clone();
    thread::spawn(move || {
        // Preserve the pre-action observation even if the user confirms immediately.
        let _ = attempt.observation.join();
        let result = client_restart::quit(attempt.id);
        let _ = gui_tx.send(super::GuiMessage::CodexAction(CodexActionResult::ClientQuit(attempt.id, result)));
        wxdragon::wake_up_idle();
    });
}

#[derive(Debug, PartialEq, Eq)]
enum CloseChoice {
    Cancel,
    Launch,
    #[cfg(windows)]
    Quit,
}

impl CloseChoice {
    #[cfg(windows)]
    fn log(&self, attempt: uuid::Uuid) {
        let choice = match self {
            Self::Quit => "confirm_quit",
            Self::Launch => "manual_continue",
            Self::Cancel => "cancel",
        };
        super::daemon::write_client_restart_log(format!(
            "[codex_client_restart] event=choice action=quit attempt={attempt} choice={choice}"
        ));
    }

    fn from_modal(result: Id) -> Self {
        match result {
            ID_OK => Self::Launch,
            #[cfg(windows)]
            ID_YES => Self::Quit,
            _ => Self::Cancel,
        }
    }
}

fn wait_for_codex_app_to_close(parent: &Frame, text: GuiText, api: &ApiClient, title: &str) -> CloseChoice {
    let dialog = Dialog::builder(parent, title)
        .with_style(DialogStyle::DefaultDialogStyle)
        .with_size(parent.from_dip(550), parent.from_dip(if cfg!(windows) { 300 } else { 230 }))
        .build();
    super::motion::install_dialog(dialog);
    dialog.set_background_color(theme::theme().bg_card);
    let panel = Panel::builder(&dialog).build();
    panel.set_background_color(theme::theme().bg_card);
    let sizer = BoxSizer::builder(Orientation::Vertical).build();

    let title = StaticText::builder(&panel)
        .with_label(text.codex_enhanced_launch_close_title())
        .build();
    title.set_font(&theme::font(theme::TextRole::Title));
    title.set_foreground_color(theme::theme().ink_primary);
    sizer.add(
        &title,
        0,
        SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right | SizerFlag::Top,
        18,
    );

    let running_message = text.codex_enhanced_launch_close_running();
    #[cfg(windows)]
    let running_message = format!("{running_message}\n{}", text.codex_quit_warning());
    let message = StaticText::builder(&panel)
        .with_label(running_message.as_ref())
        .build();
    message.set_foreground_color(theme::theme().ink_muted);
    message.wrap(parent.from_dip(500));
    sizer.add(
        &message,
        0,
        SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right | SizerFlag::Top,
        18,
    );

    let status = StaticText::builder(&panel)
        .with_label(text.codex_enhanced_launch_waiting_for_close())
        .build();
    status.set_min_size(Size::new(470, 32));
    status.set_foreground_color(theme::theme().warn);
    status.wrap(510);
    sizer.add(
        &status,
        0,
        SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right | SizerFlag::Top,
        16,
    );

    let actions = BoxSizer::builder(Orientation::Horizontal).build();
    let cancel_button = Button::builder(&panel)
        .with_id(ID_CANCEL)
        .with_label(text.cancel())
        .build();
    let confirm_button = Button::builder(&panel)
        .with_id(ID_OK)
        .with_label(text.codex_enhanced_launch_confirm())
        .build();
    confirm_button.enable(false);
    confirm_button.set_default();
    actions.add_stretch_spacer(1);
    actions.add(&cancel_button, 0, SizerFlag::Right, 8);
    #[cfg(windows)]
    {
        let quit = Button::builder(&panel)
            .with_id(ID_YES)
            .with_label(text.codex_quit_action())
            .build();
        quit.on_click(move |_| dialog.end_modal(ID_YES));
        actions.add(&quit, 0, SizerFlag::Right, 8);
    }
    actions.add(&confirm_button, 0, SizerFlag::Right, 0);
    sizer.add_sizer(
        &actions,
        0,
        SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right | SizerFlag::Top | SizerFlag::Bottom,
        18,
    );

    panel.set_sizer(sizer, true);
    let dialog_sizer = BoxSizer::builder(Orientation::Vertical).build();
    dialog_sizer.add(&panel, 1, SizerFlag::Expand, 0);
    dialog.set_sizer(dialog_sizer, true);
    dialog.center();

    let timer = Timer::new(&dialog);
    {
        let api = api.clone();
        timer.on_tick(move |_| {
            refresh_enhanced_launch_preflight(&api, text, &status, &confirm_button);
        });
    }
    timer.start(500, false);
    {
        let dialog = dialog;
        cancel_button.on_click(move |_| dialog.end_modal(ID_CANCEL));
    }
    {
        let dialog = dialog;
        confirm_button.on_click(move |_| dialog.end_modal(ID_OK));
    }

    let choice = CloseChoice::from_modal(dialog.show_modal());
    timer.stop();
    dialog.destroy();
    choice
}

fn refresh_enhanced_launch_preflight(
    api: &ApiClient,
    text: GuiText,
    status: &StaticText,
    confirm_button: &Button,
) {
    match api.codex_app_enhanced_preflight() {
        Ok(response) if response.status.running => {
            status.set_label(text.codex_enhanced_launch_waiting_for_close());
            status.set_foreground_color(theme::theme().warn);
            confirm_button.enable(false);
        }
        Ok(_) => {
            status.set_label(text.codex_enhanced_launch_ready_to_start());
            status.set_foreground_color(theme::theme().ok);
            confirm_button.enable(true);
        }
        Err(_) => {
            status.set_label(text.codex_enhanced_launch_check_failed());
            status.set_foreground_color(theme::theme().error);
            confirm_button.enable(false);
        }
    }
}

fn bind_save_models_action(
    api: &ApiClient,
    frame: &Frame,
    tab: &CodexTab,
    refresh: &DashboardRefresh,
    gui_tx: &UnboundedSender<super::GuiMessage>,
    in_flight: &Arc<AtomicBool>,
) {
    let api = api.clone();
    let refresh = refresh.clone();
    let frame = *frame;
    let tab = tab.clone();
    let gui_tx = gui_tx.clone();
    let in_flight = in_flight.clone();
    let save_models_button = tab.save_models_button;
    save_models_button.on_click(move |_| {
        if in_flight.swap(true, Ordering::SeqCst) {
            return;
        }
        if !ensure_service_ready_for_action(&api, &frame, &refresh) {
            in_flight.store(false, Ordering::SeqCst);
            return;
        }
        tab.save_models_button
            .set_label(tab.text.saving_codex_models());
        tab.save_models_button.enable(false);
        let selected_models = tab.model_picker.selected_models();
        let expected_models = tab.base_models.borrow().clone();
        let discoveries = tab.discovered_models.borrow().clone();
        let origins = tab.model_picker.selected_origins();
        let thread_api = api.clone();
        let gui_tx = gui_tx.clone();
        let in_flight = in_flight.clone();
        thread::spawn(move || {
            let outcome = save_visible_models(
                &thread_api, selected_models, expected_models, &discoveries, &origins,
            );
            in_flight.store(false, Ordering::SeqCst);
            let _ = gui_tx.send(super::GuiMessage::CodexAction(
                CodexActionResult::SaveModels(outcome),
            ));
            wxdragon::wake_up_idle();
        });
        schedule_dashboard_refresh(&api, &refresh);
    });
}

fn bind_clear_action(
    api: &ApiClient,
    frame: &Frame,
    tab: &CodexTab,
    refresh: &DashboardRefresh,
    gui_tx: &UnboundedSender<super::GuiMessage>,
    in_flight: &Arc<AtomicBool>,
) {
    let api = api.clone();
    let refresh = refresh.clone();
    let frame = *frame;
    let tab = tab.clone();
    let gui_tx = gui_tx.clone();
    let in_flight = in_flight.clone();
    let clear_button = tab.clear_button;
    clear_button.on_click(move |_| {
        if in_flight.swap(true, Ordering::SeqCst) {
            return;
        }
        if !ensure_service_ready_for_action(&api, &frame, &refresh) {
            in_flight.store(false, Ordering::SeqCst);
            return;
        }
        if !confirm_uninstall_codex_app_config(&frame, tab.text) {
            in_flight.store(false, Ordering::SeqCst);
            return;
        }
        tab.config_saving.set(true);
        tab.clear_button.set_label(tab.text.clearing_codex_access());
        tab.clear_button.enable(false);
        let thread_api = api.clone();
        let gui_tx = gui_tx.clone();
        let in_flight = in_flight.clone();
        thread::spawn(move || {
            let outcome = thread_api.uninstall_codex_app();
            in_flight.store(false, Ordering::SeqCst);
            let _ = gui_tx.send(super::GuiMessage::CodexAction(CodexActionResult::Clear(
                outcome,
            )));
            wxdragon::wake_up_idle();
        });
        schedule_dashboard_refresh(&api, &refresh);
    });
}

fn bind_session_history_action(
    api: &ApiClient,
    frame: &Frame,
    tab: &CodexTab,
    refresh: &DashboardRefresh,
) {
    let api = api.clone();
    let frame = *frame;
    let tab = tab.clone();
    let refresh = refresh.clone();
    let button = tab.session_history_button;
    button.on_click(move |_| {
        if !ensure_service_ready_for_action(&api, &frame, &refresh) {
            return;
        }
        super::show_session_history_window(&frame, tab.text, api.clone());
    });
}

#[derive(Debug)]
pub(super) struct SavedModels {
    confirmed: Vec<String>,
    added: usize,
    unmatched: Vec<String>,
    refresh: ModelListRefresh,
}

fn save_visible_models(
    api: &ApiClient,
    models: Vec<String>,
    expected_models: Option<Vec<String>>,
    discoveries: &Discoveries,
    origins: &BTreeMap<String, String>,
) -> Result<SavedModels, String> {
    let mut config = api.get_app_config()?;
    let changed = prepare_visible_models(&mut config.ai_gateway, models, expected_models)?;
    let added = merge_selected(&mut config.ai_gateway, discoveries, origins)?;
    if changed || added > 0 {
        api.save_app_config(&config)?;
    }
    let unmatched = config
        .ai_gateway
        .codex_visible_models
        .iter()
        .filter(|id| config.ai_gateway.select_provider(id).is_none())
        .cloned()
        .collect();
    // Refresh even when nothing changed: the previous save may have happened offline.
    let refresh = api
        .refresh_codex_app_models()
        .unwrap_or_else(ModelListRefresh::Failed);
    Ok(SavedModels {
        confirmed: config.ai_gateway.codex_visible_models,
        added,
        unmatched,
        refresh,
    })
}

pub(super) fn prepare_visible_models(
    config: &mut AiGatewayConfig,
    mut models: Vec<String>,
    expected_models: Option<Vec<String>>,
) -> Result<bool, String> {
    if expected_models.as_ref() != Some(&config.codex_visible_models) {
        return Err("模型列表已在其他位置更新，请重新读取后核对；未覆盖原列表".into());
    }
    let mut seen = std::collections::HashSet::new();
    models.retain(|id| seen.insert(id.to_ascii_lowercase()));
    // Saving a nonempty selection activates the gateway just like adding a
    // model from a channel. Retry also repairs lists saved by older versions.
    let enable_gateway = !models.is_empty() && !config.enabled;
    let changed = config.codex_visible_models != models || enable_gateway;
    if enable_gateway {
        config.enabled = true;
    }
    config.codex_visible_models = models;
    Ok(changed)
}

fn selected_model_provider(tab: &CodexTab) -> Option<String> {
    let index = tab.model_provider.get_selection()? as usize;
    tab.model_provider_names.borrow().get(index).cloned()
}

fn fetch_channel_models(api: &ApiClient, provider_name: &str) -> Result<Discovery, String> {
    let config = api.get_app_config()?;
    let index = source_index(&config.ai_gateway, provider_name)?;
    let provider = &config.ai_gateway.providers[index];
    if provider.provider_type == crate::ai_gateway::config::ProviderType::ChatGptResponses {
        let id = provider.chatgpt_auth_id.as_deref().ok_or_else(|| {
            "Sign in to the selected ChatGPT channel first".to_string()
        })?;
        let models = api.post_json_with_timeout::<_, Vec<String>>(
            "/api/chatgpt/account/models",
            &serde_json::json!({"id": id}),
            std::time::Duration::from_secs(75),
        )?;
        return Discovery::new(provider, models);
    }
    let (models, corrected_base) = super::fetch_remote_models(
        Some(&config),
        &provider.base_url,
        provider.models_url.as_deref(),
        &super::known_models_urls_for_provider(provider),
        &provider.api_key,
        super::GUI_MODEL_LIST_FETCH_TIMEOUT_SECS,
    )?;
    super::ai_gateway::save_confirmed_provider_url(api, provider, &corrected_base)?;
    // Include a verified /v1 correction in the expected source, but never
    // accept unrelated channel edits that happened while fetching.
    let mut expected = provider.clone();
    expected.confirm_base_url(&corrected_base);
    Discovery::new(
        &expected,
        super::filter_fetched_models_for_provider(&expected.provider_type, models),
    )
}

fn bind_fetch_models_action(
    api: &ApiClient,
    frame: &Frame,
    tab: &CodexTab,
    refresh: &DashboardRefresh,
    gui_tx: &UnboundedSender<super::GuiMessage>,
    in_flight: &Arc<AtomicBool>,
) {
    let api = api.clone();
    let frame = *frame;
    let tab = tab.clone();
    let refresh = refresh.clone();
    let gui_tx = gui_tx.clone();
    let in_flight = in_flight.clone();
    let button = tab.fetch_models_button;
    button.on_click(move |_| {
        let Some(provider_name) = selected_model_provider(&tab) else {
            show_error(&frame, tab.text.codex_model_choose_provider());
            return;
        };
        if in_flight.swap(true, Ordering::SeqCst) {
            return;
        }
        if !ensure_service_ready_for_action(&api, &frame, &refresh) {
            in_flight.store(false, Ordering::SeqCst);
            return;
        }
        tab.fetch_models_button.enable(false);
        tab.model_provider.enable(false);
        tab.fetch_models_button
            .set_label(tab.text.ai_gw_fetching_models());
        let api = api.clone();
        let gui_tx = gui_tx.clone();
        let in_flight = in_flight.clone();
        thread::spawn(move || {
            let outcome = fetch_channel_models(&api, &provider_name);
            in_flight.store(false, Ordering::SeqCst);
            let _ = gui_tx.send(super::GuiMessage::CodexAction(
                CodexActionResult::FetchModels(provider_name, outcome),
            ));
            wxdragon::wake_up_idle();
        });
    });
}

#[cfg(test)]
mod dynamic_model_tests {
    use super::*;
    use crate::ai_gateway::config::ProviderConfig;

    #[tokio::test]
    async fn saving_after_cc_switch_keeps_the_list_and_retries_only_refresh() {
        use crate::config::AppConfig;
        use axum::{
            Json, Router,
            routing::{get, post},
        };
        use serde_json::json;
        use std::sync::{Mutex, atomic::AtomicUsize};

        // Simulate Hub writes and successive runtime replies without touching any client files.
        let mut config = AppConfig::default();
        config.ai_gateway.codex_visible_models = vec!["legacy-manual".into()];
        let current = Arc::new(Mutex::new(config));
        let reading = current.clone();
        let writes = Arc::new(AtomicUsize::new(0));
        let writing = writes.clone();
        let refreshes = Arc::new(AtomicUsize::new(0));
        let refreshing = refreshes.clone();
        let router = Router::new()
            .route("/api/config", get(move || async move { Json(reading.lock().unwrap().clone()) })
                .post(move |Json(value): Json<AppConfig>| async move {
                    writing.fetch_add(1, Ordering::SeqCst);
                    *current.lock().unwrap() = value;
                    Json(json!({"ok": true}))
                }))
            .route("/api/codex-app/models/refresh", post(move || async move {
                Json(match refreshing.fetch_add(1, Ordering::SeqCst) {
                    0 => json!({"modelListRefreshed": false, "reason": "ccSwitchCatalog"}),
                    1 => json!({"modelListRefreshed": false, "reason": "disconnected"}),
                    2 => json!({"modelListRefreshed": false, "error": "fixture runtime failed"}),
                    3 => json!({"modelListRefreshed": true, "count": 1, "missingModel":"provider-model"}),
                    _ => json!({"modelListRefreshed": true, "count": 2}),
                })
            }));
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let server = tokio::spawn(async { axum::serve(listener, router).await.unwrap() });
        tokio::task::spawn_blocking(move || {
            let text = GuiText::new(super::super::text::GuiLocale::ZhCn);
            let api = ApiClient::new(url, text);
            let chosen = vec!["legacy-manual".to_owned(), "provider-model".to_owned()];
            let discoveries = Discoveries::new();
            let origins = BTreeMap::new();
            let save = |base| save_visible_models(&api, chosen.clone(), Some(base), &discoveries, &origins).unwrap();
            let first = save(vec!["legacy-manual".into()]);
            assert_eq!(first.refresh, ModelListRefresh::CcSwitchCatalog);
            assert!(first.unmatched.contains(&"legacy-manual".into()));
            assert_eq!(save(chosen.clone()).refresh, ModelListRefresh::Disconnected);
            assert_eq!(
                save(chosen.clone()).refresh,
                ModelListRefresh::Failed("fixture runtime failed".into())
            );
            assert_eq!(
                save(chosen.clone()).refresh,
                ModelListRefresh::MissingFromRuntime("provider-model".into())
            );
            assert_eq!(save(chosen.clone()).refresh, ModelListRefresh::Queried);
            assert!(save_visible_models(&api, vec![], Some(vec![]), &discoveries, &origins).is_err()); // A stale edit may not refresh.
        })
        .await
        .unwrap();
        assert_eq!(writes.load(Ordering::SeqCst), 1);
        assert_eq!(refreshes.load(Ordering::SeqCst), 5);
        server.abort();
    }

    #[tokio::test]
    async fn legacy_builtin_selection_survives_upgrade_and_updates_the_running_catalog() {
        use crate::{ai_gateway::handler::handle_models, app_state::AppState, config::AppConfig};
        use axum::{extract::State, response::IntoResponse};

        async fn catalog(state: &crate::app_state::SharedState) -> (Vec<String>, String) {
            let response = handle_models(State(state.clone())).await.into_response();
            let etag = response.headers()["etag"].to_str().unwrap().to_owned();
            let bytes = axum::body::to_bytes(response.into_body(), 1024 * 1024)
                .await
                .unwrap();
            let json: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
            (
                json["models"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|m| m["slug"].as_str().unwrap().to_owned())
                    .collect(),
                etag,
            )
        }

        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.toml");
        // This is the on-disk shape written by the former built-in picker.
        let raw = r#"[aiGateway]
enabled = true
codexVisibleModels = ["deepseek-v4-pro", "gpt-5.4-mini", "old-public-name"]
[[aiGateway.providers]]
name = "fixture"
providerType = "open_ai_responses"
models = ["deepseek-v4-pro", "upstream-name", "not-selected"]
[aiGateway.providers.modelAliases]
old-public-name = "upstream-name"
"#;
        std::fs::write(&path, raw).unwrap();
        let mut config = AppConfig::load_or_default(&path).unwrap();
        config.state_path = dir.path().join("state.json");
        let state = AppState::new(path.clone(), config.clone(), None, None);
        let expected = ["deepseek-v4-pro", "gpt-5.4-mini", "old-public-name"];
        let client = crate::desktop::models::public(&config.ai_gateway);
        assert_eq!(client["codexVisibleModels"], serde_json::json!(expected));
        let (ids, original_etag) = catalog(&state).await;
        assert_eq!(ids, expected);
        let gateway = &mut config.ai_gateway;
        let sources = serde_json::to_value(&gateway.providers).unwrap();
        assert!(gateway.select_provider("gpt-5.4-mini").is_none());
        assert_eq!(
            gateway
                .select_provider("old-public-name")
                .unwrap()
                .resolve_upstream_model("old-public-name"),
            Some("upstream-name")
        );
        assert!(!prepare_visible_models(gateway, ids.clone(), Some(ids.clone())).unwrap());
        assert_eq!(std::fs::read_to_string(&path).unwrap(), raw);

        // Save an explicit clear and re-read through the same running Hub. A
        // fresh gateway response is not proof that the native picker refetched it.
        assert!(prepare_visible_models(gateway, vec![], Some(ids)).unwrap());
        config.save(&path).unwrap();
        let reloaded = AppConfig::load_or_default(&path).unwrap();
        assert!(reloaded.ai_gateway.codex_visible_models.is_empty());
        assert_eq!(
            serde_json::to_value(&reloaded.ai_gateway.providers).unwrap(),
            sources
        );
        *state.config.lock().await = reloaded;
        let (ids, cleared_etag) = catalog(&state).await;
        assert!(ids.is_empty());
        assert_ne!(cleared_etag, original_etag);
    }

    #[test]
    fn legacy_builtin_selection_absent_or_explicitly_empty_stays_empty() {
        use crate::{ai_gateway::catalog::configured_models_response, config::AppConfig};
        for selection in ["", "codexVisibleModels = []"] {
            let config: AppConfig = toml::from_str(&format!(
                "[aiGateway]\n{selection}\n[[aiGateway.providers]]\nname='fixture'\nmodels=['gpt-5.6-sol']"
            )).unwrap();
            assert!(config.ai_gateway.codex_visible_models.is_empty());
            assert_eq!(
                configured_models_response(&config.ai_gateway)["models"],
                serde_json::json!([])
            );
        }
    }

    #[test]
    fn saving_visible_ids_never_creates_or_changes_a_channel() {
        let mut config = AiGatewayConfig {
            codex_visible_models: vec!["orphan".into()],
            providers: vec![
                ProviderConfig {
                    name: "source".into(),
                    enabled: true,
                    models: vec!["upstream".into()],
                    model_aliases: [("client-id".into(), "upstream".into())].into(),
                    ..Default::default()
                },
                ProviderConfig {
                    name: crate::ai_gateway::config::workbuddy_provider_name("sample").unwrap(),
                    models: vec!["client-only".into()],
                    ..Default::default()
                },
            ],
            ..Default::default()
        };
        let before = serde_json::to_value(&config.providers).unwrap();
        let base = config.codex_visible_models.clone();
        let picked = vec!["client-id".into(), "not-configured".into()];
        assert!(prepare_visible_models(&mut config, picked.clone(), Some(base.clone())).unwrap());
        let mut same = picked.clone();
        same.push("CLIENT-id".into());
        assert!(!prepare_visible_models(&mut config, same, Some(picked.clone())).unwrap());
        assert_eq!(config.codex_visible_models, picked);
        assert_eq!(serde_json::to_value(&config.providers).unwrap(), before);
        assert_eq!(config.select_provider("client-id").unwrap().name, "source");
        assert!(config.select_provider("not-configured").is_none());

        assert!(prepare_visible_models(&mut config, vec![], Some(base)).is_err());
        assert_eq!(config.codex_visible_models, picked);
        prepare_visible_models(&mut config, vec![], Some(picked)).unwrap();
        assert!(config.codex_visible_models.is_empty());
        assert!(
            crate::ai_gateway::catalog::configured_models_response(&config)["models"]
                .as_array()
                .unwrap()
                .is_empty()
        );
        assert_eq!(serde_json::to_value(&config.providers).unwrap(), before);
    }

}

#[cfg(test)]
mod tests {
    use super::config_update_enabled;

    #[cfg(windows)]
    #[test]
    fn quit_feedback_reports_exit_and_preserves_the_diagnostic_number() {
        use super::quit_feedback;
        use crate::gui::text::{GuiLocale, GuiText};
        let attempt = uuid::Uuid::parse_str("0037ad40-95cd-40ba-9300-3347e3b76774").unwrap();
        let text = GuiText::new(GuiLocale::ZhCn);
        let finished = quit_feedback(text, attempt, Ok(()));
        assert!(finished.contains("ChatGPT 已完全退出"));
        let failed = quit_feedback(text, attempt, Err("仍有 ChatGPT 进程正在退出".into()));
        assert!(failed.contains("仍有 ChatGPT 进程正在退出"));
        assert!(!failed.contains("已完全退出"));
        for message in [finished, failed] {
            assert!(message.contains("0037ad40") && message.contains("帮助 → 导出连接诊断"));
        }
    }

    #[cfg(windows)]
    #[test]
    fn pending_quit_survives_dashboard_refresh_until_worker_result() {
        use super::*;
        wxdragon::app::render_offscreen(|| {
            theme::init(theme::ThemeMode::Light);
            let frame = Frame::builder().with_title("synthetic launch action").build();
            let text = GuiText::new(crate::gui::text::GuiLocale::ZhCn);
            let tab = create(&frame, text);
            tab.configured.set(true);
            tab.service_enabled.set(true);
            tab.launch_pending.set(true);
            tab.enhanced_launch_button.set_label(text.codex_quitting());
            let locked = AtomicBool::new(true);
            refresh_config_buttons(&tab, true);
            assert!(!tab.enhanced_launch_button.is_enabled());
            assert_eq!(tab.enhanced_launch_button.get_label(), text.codex_quitting());
            finish_launch_action(&tab, &locked);
            assert!(!locked.load(Ordering::SeqCst));
            assert!(tab.enhanced_launch_button.is_enabled());
            assert_eq!(tab.enhanced_launch_button.get_label(), text.codex_enhanced_launch());
            assert_eq!(CloseChoice::from_modal(ID_OK), CloseChoice::Launch);
            assert_eq!(CloseChoice::from_modal(ID_YES), CloseChoice::Quit);
            assert_eq!(CloseChoice::from_modal(ID_CANCEL), CloseChoice::Cancel);
            frame.destroy();
        }).unwrap();
    }

    #[test]
    fn config_update_button_only_enables_for_pending_changes() {
        assert!(config_update_enabled(true, false, false));
        assert!(!config_update_enabled(true, true, false));
        assert!(!config_update_enabled(true, false, true));
        assert!(!config_update_enabled(true, true, true));
        assert!(!config_update_enabled(false, false, false));
        assert!(!config_update_enabled(false, true, false));
    }
}
