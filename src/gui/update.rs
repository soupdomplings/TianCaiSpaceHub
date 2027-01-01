//! The desktop follows the official GitHub Latest release. Only an explicit
//! user action can download an installer or close the running Hub.
use std::{
    cell::{Cell, RefCell},
    collections::BTreeMap,
    error::Error,
    fs,
    io::Read,
    path::Path,
    rc::Rc,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
    thread,
    time::{Duration, Instant},
};

use reqwest::{blocking::Client, redirect::Policy};
use serde::Deserialize;
#[cfg(any(windows, target_os = "macos"))]
use std::process::Command;
use url::Url;
use wxdragon::{prelude::*, timer::Timer};

#[cfg(any(target_os = "linux", test))]
mod deb;
mod transfer;
use super::controls::{Button, ButtonKind};
use super::download::format_download_bytes;
use super::text::GuiText;
use super::{
    FrameTimerStore, GuiMessage, GuiTimers, PROJECT_HOME_URL, apply_outbound_blocking_proxy,
    feedback, show_error, show_info, theme,
};
use transfer::{DownloadError, DownloadProgress, download_update};

const CHECK_TIMEOUT: Duration = Duration::from_secs(8);
const DOWNLOAD_STALL_TIMEOUT: Duration = Duration::from_secs(45);
const MAX_MANIFEST_BYTES: u64 = 64 * 1024;
const MAX_UPDATE_BYTES: u64 = 512 * 1024 * 1024;

#[cfg(target_os = "linux")]
pub(super) fn linux_target() -> Option<(&'static str, &'static str)> {
    static TARGET: std::sync::OnceLock<Option<deb::Target>> = std::sync::OnceLock::new();
    *TARGET.get_or_init(|| {
        let release = fs::read_to_string("/etc/os-release")
            .or_else(|_| fs::read_to_string("/usr/lib/os-release"))
            .ok()?;
        deb::target(&release, std::env::consts::ARCH)
    })
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Platform {
    Windows,
    Macos,
}

impl Platform {
    fn current() -> Option<Self> {
        if cfg!(all(target_os = "windows", target_arch = "x86_64")) {
            Some(Self::Windows)
        } else if cfg!(target_os = "macos") {
            Some(Self::Macos)
        } else {
            None
        }
    }

    fn manifest_url(self) -> String {
        let name = match self {
            Self::Windows => "latest-windows.json",
            Self::Macos => "latest-macos.json",
        };
        format!("{PROJECT_HOME_URL}/releases/latest/download/{name}")
    }

    fn asset(self) -> (&'static str, &'static str, &'static str) {
        match self {
            Self::Windows => ("windows-x86_64", "msi", "windows-x64.msi"),
            Self::Macos => ("macos-universal", "dmg", "macos-universal.dmg"),
        }
    }
}

#[derive(Deserialize)]
struct UpdateManifest {
    version: String,
    #[serde(default)]
    notes: Option<String>,
    #[serde(default)]
    assets: BTreeMap<String, UpdateAsset>,
}

#[derive(Deserialize)]
struct UpdateAsset {
    url: String,
    sha256: Option<String>,
    size: Option<u64>,
    #[serde(rename = "type")]
    kind: String,
}

#[derive(Clone, Debug)]
struct UpdateDownload {
    url: String,
    sha256: String,
    size: u64,
    platform: Platform,
}

#[derive(Debug)]
enum Availability {
    Current(String),
    #[cfg(any(target_os = "linux", test))]
    Deb {
        version: String,
        package: String,
    },
    Newer {
        version: String,
        notes: Option<String>,
        download: UpdateDownload,
    },
}

pub(super) struct CheckResult(Result<Availability, String>);

#[derive(Clone, Copy, PartialEq, Eq)]
enum Activity {
    Idle,
    Checking { manual: bool },
    Prompting,
}

#[derive(Default)]
enum Transfer {
    #[default]
    Idle,
    Downloading(Arc<DownloadProgress>),
    Retry(UpdateDownload),
    Ready(DownloadedUpdate),
}

impl Transfer {
    fn cancel(&mut self) {
        // Detach first: a worker finishing after this point owns only its own
        // result slot and can never publish to a later download.
        if let Self::Downloading(progress) = std::mem::take(self) {
            progress.cancel();
        }
    }

    fn take_ready(&mut self) -> Option<DownloadedUpdate> {
        if !matches!(self, Self::Ready(_)) {
            return None;
        }
        let Self::Ready(file) = std::mem::take(self) else {
            unreachable!()
        };
        Some(file)
    }
}

struct UpdateBar {
    root: Panel,
    panel: Panel,
    status: StaticText,
    cancel: Button,
    action: Button,
}

impl UpdateBar {
    fn new(root: Panel, text: GuiText) -> Self {
        let panel = Panel::builder(&root).build();
        panel.set_background_color(theme::theme().bg_card);
        let row = BoxSizer::builder(Orientation::Horizontal).build();
        let status = StaticText::builder(&panel)
            .with_label(text.update_download_preparing())
            .build();
        status.set_font(&theme::font(theme::TextRole::Body));
        status.set_foreground_color(theme::theme().ink_primary);
        let cancel = Button::builder(&panel).with_label(text.cancel()).build();
        let install = Button::builder(&panel)
            .with_label(text.update_install(cfg!(target_os = "windows")))
            .with_kind(ButtonKind::Primary)
            .build();
        let center = SizerFlag::AlignCenterVertical;
        row.add(&status, 1, center | SizerFlag::Left, panel.from_dip(16));
        row.add(&cancel, 0, center | SizerFlag::All, panel.from_dip(8));
        row.add(&install, 0, center | SizerFlag::Right, panel.from_dip(8));
        panel.set_sizer(row, false);
        panel.hide();
        Self {
            root,
            panel,
            status,
            cancel,
            action: install,
        }
    }

    fn display(&self, message: &str, dismiss: &str, action: Option<&str>) {
        self.status.set_label(message);
        self.cancel.set_label(dismiss);
        if let Some(label) = action {
            self.action.set_label(label);
        }
        self.action.show(action.is_some());
        self.panel.show(true);
        self.root.layout();
        self.panel.layout();
    }

    fn hide(&self) {
        self.panel.hide();
        self.root.layout();
    }
}

#[derive(Clone)]
pub(super) struct Updater(Rc<UpdaterState>);

struct UpdaterState {
    frame: Frame,
    text: GuiText,
    bar: UpdateBar,
    timer: FrameTimerStore,
    transfer: RefCell<Transfer>,
    quitting: Rc<AtomicBool>,
    gui_tx: tokio::sync::mpsc::UnboundedSender<GuiMessage>,
    active: Cell<bool>,
    activity: Cell<Activity>,
    pending: RefCell<Option<CheckResult>>,
    last_prompted: RefCell<Option<String>>,
}

impl Updater {
    pub(super) fn new(
        frame: Frame,
        root: Panel,
        timers: &GuiTimers,
        text: GuiText,
        quitting: &Rc<AtomicBool>,
        gui_tx: &tokio::sync::mpsc::UnboundedSender<GuiMessage>,
    ) -> Self {
        let state = Rc::new(UpdaterState {
            frame,
            text,
            bar: UpdateBar::new(root, text),
            timer: Rc::new(RefCell::new(None)),
            transfer: RefCell::new(Transfer::Idle),
            quitting: quitting.clone(),
            gui_tx: gui_tx.clone(),
            active: Cell::new(false),
            activity: Cell::new(Activity::Idle),
            pending: RefCell::new(None),
            last_prompted: RefCell::new(None),
        });
        if Platform::current().is_some() {
            let weak = Rc::downgrade(&state);
            state.bar.cancel.on_click(move |_| {
                if let Some(state) = weak.upgrade() {
                    Self(state).cancel();
                }
            });
            let weak = Rc::downgrade(&state);
            state.bar.action.on_click(move |_| {
                if let Some(state) = weak.upgrade() {
                    Self(state).retry_or_install();
                }
            });
            let timer = Timer::new(&frame);
            let weak = Rc::downgrade(&state);
            timer.on_tick(move |_| {
                if let Some(state) = weak.upgrade() {
                    Self(state).poll_download();
                }
            });
            state.timer.replace(Some(timer));
            timers.track(&state.timer);
        }
        if Platform::current().is_some() || cfg!(target_os = "linux") {
            let weak = Rc::downgrade(&state);
            frame.on_activate(move |event| {
                if let WindowEventData::Activate(event) = &event
                    && let Some(state) = weak.upgrade()
                {
                    state.active.set(event.is_active());
                    if event.is_active() && state.pending.borrow().is_some() {
                        wxdragon::wake_up_idle();
                    }
                }
                event.skip(true);
            });
        }
        Self(state)
    }

    pub(super) fn manual_action(&self) -> Option<Rc<dyn Fn()>> {
        let updater = self.clone();
        #[cfg(target_os = "linux")]
        if let Some(target) = linux_target() {
            return Some(Rc::new(move || {
                updater.check(true, move |text| deb::check(text, target))
            }));
        }
        let platform = Platform::current()?;
        Some(Rc::new(move || {
            updater.check(true, move |text| check_for_updates(text, platform))
        }))
    }

    pub(super) fn start(&self) {
        let Some(platform) = Platform::current() else {
            return;
        };
        self.check(false, move |text| check_for_updates(text, platform));
    }

    fn check(
        &self,
        manual: bool,
        fetch: impl FnOnce(GuiText) -> Result<Availability, String> + Send + 'static,
    ) {
        let state = &self.0;
        if state.quitting.load(Ordering::SeqCst) {
            return;
        }
        if manual && matches!(*state.transfer.borrow(), Transfer::Retry(_)) {
            self.cancel();
        }
        if !matches!(*state.transfer.borrow(), Transfer::Idle) {
            return;
        }
        match state.activity.get() {
            Activity::Idle if manual || state.pending.borrow().is_none() => {}
            Activity::Checking { .. } if manual => {
                state.activity.set(Activity::Checking { manual: true });
                show_info(&state.frame, state.text.checking_updates_busy());
                return;
            }
            _ => return,
        }
        state.pending.take();
        state.activity.set(Activity::Checking { manual });
        let (text, tx) = (state.text, state.gui_tx.clone());
        if manual {
            show_info(&state.frame, text.checking_updates_busy());
        }
        thread::spawn(move || {
            let started = Instant::now();
            let result = fetch(text);
            if let Err(error) = &result {
                write_update_check_diagnostics(started.elapsed(), error);
            }
            let _ = tx.send(GuiMessage::UpdateChecked(CheckResult(result)));
            wxdragon::wake_up_idle();
        });
    }

    pub(super) fn checked(&self, result: CheckResult) {
        let state = &self.0;
        let Activity::Checking { manual } = state.activity.replace(Activity::Idle) else {
            return;
        };
        let notify = match &result.0 {
            Ok(Availability::Newer { version, .. }) => {
                manual || state.last_prompted.borrow().as_ref() != Some(version)
            }
            _ => manual,
        };
        if notify {
            state.pending.replace(Some(result));
        }
    }

    pub(super) fn present_ready(&self) {
        let state = &self.0;
        let frame = &state.frame;
        if state.activity.get() != Activity::Idle
            || !state.active.get()
            || !frame.is_shown()
            || frame.is_iconized()
            || state.quitting.load(Ordering::SeqCst)
        {
            return;
        }
        let Some(CheckResult(result)) = state.pending.take() else {
            return;
        };
        let text = state.text;
        let current = env!("CARGO_PKG_VERSION");
        match result {
            Ok(Availability::Current(latest)) => {
                show_info(frame, &text.already_latest_version(current, &latest));
            }
            #[cfg(any(target_os = "linux", test))]
            Ok(Availability::Deb { version, package }) => {
                state.activity.set(Activity::Prompting);
                let accepted = feedback::confirm_with_cancel(
                    frame,
                    text.update_dialog_title(),
                    &text.new_deb_message(current, &version, &package),
                    text.open_release_page(),
                    text.update_later(),
                );
                state.activity.set(Activity::Idle);
                if accepted && !state.quitting.load(Ordering::SeqCst) {
                    let page = format!("{PROJECT_HOME_URL}/releases/tag/{version}");
                    if let Err(error) = super::browser::open_url_in_browser(text, &page) {
                        show_error(frame, &error);
                    }
                }
            }
            Ok(Availability::Newer {
                version,
                notes,
                download,
            }) => {
                state.last_prompted.replace(Some(version.clone()));
                state.activity.set(Activity::Prompting);
                let message = text.new_version_message(
                    current,
                    &version,
                    &update_notes_for_dialog(text, notes.as_deref()),
                    download.platform == Platform::Windows,
                );
                let accepted = feedback::confirm_with_cancel(
                    frame,
                    text.update_dialog_title(),
                    &message,
                    text.update_accept(),
                    text.update_later(),
                );
                if accepted && !state.quitting.load(Ordering::SeqCst) {
                    self.download(download);
                } else {
                    state.activity.set(Activity::Idle);
                }
            }
            Err(error) => show_error(frame, &text.update_failed(&error)),
        }
    }

    pub(super) fn panel(&self) -> Panel {
        self.0.bar.panel
    }

    fn download(&self, download: UpdateDownload) {
        let state = &self.0;
        let text = state.text;
        let progress = Arc::new(DownloadProgress::new(download.size));
        state
            .transfer
            .replace(Transfer::Downloading(progress.clone()));
        state.activity.set(Activity::Idle);
        state
            .bar
            .display(text.update_download_preparing(), text.cancel(), None);
        if let Some(timer) = state.timer.borrow().as_ref() {
            timer.start(180, false);
        }
        thread::spawn(move || {
            let result = download_update(text, &download, &progress);
            if !progress.cancelled()
                && let Ok(mut slot) = progress.result.lock()
            {
                *slot = Some(result);
            }
        });
    }

    fn poll_download(&self) {
        let state = &self.0;
        if state.quitting.load(Ordering::SeqCst) {
            return;
        }
        let progress = match &*state.transfer.borrow() {
            Transfer::Downloading(task) => task.clone(),
            _ => return,
        };
        let result = progress
            .result
            .try_lock()
            .ok()
            .and_then(|mut slot| slot.take());
        let text = state.text;
        match result {
            None => {
                let bytes = progress.downloaded.load(Ordering::Relaxed);
                if bytes == 0 {
                    return;
                }
                let label = if bytes == progress.total {
                    text.update_download_verifying().to_owned()
                } else {
                    text.update_download_progress(
                        &format_download_bytes(bytes),
                        &format_download_bytes(progress.total),
                        progress.resumed.load(Ordering::Relaxed),
                    )
                };
                state.bar.status.set_label(&label);
            }
            Some(Ok(file)) => {
                self.stop_timer();
                state.transfer.replace(Transfer::Ready(file));
                state.bar.display(
                    text.update_ready(),
                    text.cancel(),
                    Some(text.update_install(cfg!(target_os = "windows"))),
                );
            }
            Some(Err(DownloadError::Retry(download, saved))) => {
                self.stop_timer();
                state.transfer.replace(Transfer::Retry(download));
                let saved = (saved > 0).then(|| format_download_bytes(saved));
                state.bar.display(
                    &text.update_interrupted(saved.as_deref()),
                    text.close(),
                    Some(text.update_retry()),
                );
            }
            Some(Err(DownloadError::Failed(error))) => {
                self.cancel();
                show_error(&state.frame, &error);
            }
        }
    }

    fn stop_timer(&self) {
        if let Some(timer) = self.0.timer.borrow().as_ref() {
            timer.stop();
        }
    }

    pub(super) fn shutdown(&self) {
        // GUI teardown already stops all tracked timers. Do not touch widgets.
        self.0.transfer.borrow_mut().cancel();
    }

    fn cancel(&self) {
        self.stop_timer();
        self.0.transfer.borrow_mut().cancel();
        self.0.bar.hide();
    }

    fn retry_or_install(&self) {
        let state = &self.0;
        if state.quitting.load(Ordering::SeqCst) {
            return;
        }
        let retry = match &*state.transfer.borrow() {
            Transfer::Retry(download) => Some(download.clone()),
            _ => None,
        };
        if let Some(download) = retry {
            self.download(download);
            return;
        }
        let Some(file) = state.transfer.borrow_mut().take_ready() else {
            return;
        };
        state.bar.hide();
        match launch_verified_update(state.text, file) {
            Ok(()) if cfg!(target_os = "windows") => {
                super::tray::request_app_quit(&state.frame, &state.quitting);
            }
            Ok(()) => show_info(&state.frame, state.text.update_installer_started()),
            Err(error) => show_error(&state.frame, &error),
        }
    }
}

#[derive(Debug)]
struct DownloadedUpdate {
    path: tempfile::TempPath,
    url: String,
}

fn trusted_redirect(url: &Url) -> bool {
    if url.scheme() != "https"
        || !url.username().is_empty()
        || url.password().is_some()
        || url.port().is_some()
    {
        return false;
    }
    match url.host_str() {
        Some("github.com") => url
            .path()
            .strip_prefix(PROJECT_HOME_URL.trim_start_matches("https://github.com"))
            .is_some_and(|tail| tail.starts_with("/releases/download/")),
        Some("release-assets.githubusercontent.com" | "objects.githubusercontent.com") => true,
        _ => false,
    }
}

fn update_redirect_policy() -> Policy {
    Policy::custom(|attempt| {
        if attempt.previous().len() >= 5 || !trusted_redirect(attempt.url()) {
            attempt.error("untrusted update redirect")
        } else {
            attempt.follow()
        }
    })
}

fn update_client(text: GuiText, timeout: Duration) -> Result<Client, String> {
    apply_outbound_blocking_proxy(
        Client::builder()
            .connect_timeout(CHECK_TIMEOUT)
            .timeout(timeout)
            .https_only(true)
            .redirect(update_redirect_policy()),
    )?
    .build()
    .map_err(|error| text.update_client_failed(&update_error_details(&error)))
}

fn check_for_updates(text: GuiText, platform: Platform) -> Result<Availability, String> {
    let client = update_client(text, CHECK_TIMEOUT)?;
    let url = platform.manifest_url();
    let body = fetch_update_text(text, &client, &url)?;
    let manifest: UpdateManifest = serde_json::from_str(&body)
        .map_err(|error| text.update_manifest_parse_failed(&error.to_string()))?;
    check_manifest(text, manifest, platform, env!("CARGO_PKG_VERSION"))
}

fn write_update_check_diagnostics(elapsed: std::time::Duration, error: &str) {
    let config_path = super::daemon_config_path().unwrap_or_else(super::app_support_config_path);
    let Ok(mut config) = crate::config::AppConfig::load_or_default(&config_path) else {
        return;
    };
    super::normalize_gui_config_paths(&mut config, &config_path);
    let Some(state_dir) = config.state_path.parent() else {
        return;
    };
    let log_dir = state_dir.join("logs");
    if fs::create_dir_all(&log_dir).is_err() {
        return;
    }
    // Keep only the latest failure; the existing diagnostic export includes this log.
    let _ = fs::write(
        log_dir.join("codexhub-update.log"),
        format!(
            "[ts_ms={}] [update] event=check_failed version={} elapsed_ms={} proxy_mode={:?} proxy={}\n{}\n",
            crate::types::now_ms(),
            env!("CARGO_PKG_VERSION"),
            elapsed.as_millis(),
            config.outbound_proxy.mode,
            crate::outbound_http::masked_proxy_url(&config.outbound_proxy),
            error,
        ),
    );
}

pub(super) fn update_error_details(error: &(dyn Error + 'static)) -> String {
    let mut parts = Vec::new();
    let mut source = Some(error);
    while let Some(error) = source {
        let mut message = error.to_string();
        if let Some(request_error) = error.downcast_ref::<reqwest::Error>()
            && let Some(url) = request_error.url()
        {
            let mut safe_url = url.clone();
            let _ = safe_url.set_username("");
            let _ = safe_url.set_password(None);
            safe_url.set_query(None);
            safe_url.set_fragment(None);
            message = message.replace(url.as_str(), safe_url.as_str());
        }
        if parts.last() != Some(&message) {
            parts.push(message);
        }
        source = error.source();
    }
    parts.join("; caused by: ")
}

fn fetch_update_text(text: GuiText, client: &Client, url: &str) -> Result<String, String> {
    let request_error = |error: &(dyn Error + 'static), timeout| {
        let details = update_error_details(error);
        if timeout {
            text.url_request_timeout(url, &details)
        } else {
            text.url_request_failed(url, &details)
        }
    };
    let response = client
        .get(url)
        .header("User-Agent", "TianCaiSpaceHub")
        .header("Accept", "application/json")
        .send()
        .map_err(|error| request_error(&error, error.is_timeout()))?;
    let status = response.status();
    if !status.is_success() {
        return Err(text.url_http_failed(url, &status.to_string()));
    }
    let mut data = Vec::new();
    response
        .take(MAX_MANIFEST_BYTES + 1)
        .read_to_end(&mut data)
        .map_err(|error| {
            let timeout = error.kind() == std::io::ErrorKind::TimedOut
                || error
                    .get_ref()
                    .and_then(|inner| inner.downcast_ref::<reqwest::Error>())
                    .is_some_and(reqwest::Error::is_timeout);
            request_error(&error, timeout)
        })?;
    if data.len() as u64 > MAX_MANIFEST_BYTES {
        return Err(text.update_manifest_parse_failed("64 KiB limit"));
    }
    String::from_utf8(data).map_err(|error| text.update_manifest_parse_failed(&error.to_string()))
}

fn check_manifest(
    text: GuiText,
    manifest: UpdateManifest,
    platform: Platform,
    current: &str,
) -> Result<Availability, String> {
    let version = manifest.version.trim();
    if parse_stable_version(text, version)? <= parse_stable_version(text, current)? {
        return Ok(Availability::Current(version.to_owned()));
    }
    let (key, kind, suffix) = platform.asset();
    let number = version.strip_prefix('v').unwrap_or(version);
    let expected_url = format!(
        "{PROJECT_HOME_URL}/releases/download/v{number}/TianCaiSpaceHub-v{number}-{suffix}"
    );
    let download = manifest
        .assets
        .get(key)
        .and_then(|asset| {
            let sha = asset.sha256.as_deref()?;
            let size = asset.size.filter(|n| (1..=MAX_UPDATE_BYTES).contains(n))?;
            (asset.url == expected_url
                && asset.kind == kind
                && sha.len() == 64
                && sha.bytes().all(|b| b.is_ascii_hexdigit()))
            .then(|| UpdateDownload {
                url: asset.url.clone(),
                sha256: sha.to_ascii_lowercase(),
                size,
                platform,
            })
        })
        .ok_or_else(|| text.update_incomplete_package().to_owned())?;
    Ok(Availability::Newer {
        version: version.to_owned(),
        notes: manifest.notes,
        download,
    })
}

fn parse_stable_version(text: GuiText, value: &str) -> Result<[u32; 3], String> {
    let invalid = || text.version_not_comparable(value);
    let mut parts = value.strip_prefix('v').unwrap_or(value).split('.');
    let mut version = [0; 3];
    for part in &mut version {
        let digits = parts.next().ok_or_else(invalid)?;
        if !digits.bytes().all(|b| b.is_ascii_digit())
            || (digits.len() > 1 && digits.starts_with('0'))
        {
            return Err(invalid());
        }
        *part = digits.parse().map_err(|_| invalid())?;
    }
    if parts.next().is_some() {
        return Err(invalid());
    }
    Ok(version)
}

fn update_notes_for_dialog(text: GuiText, notes: Option<&str>) -> String {
    let notes = notes.unwrap_or_default().trim();
    if notes.is_empty() {
        return text.release_notes_default().to_string();
    }
    text.release_notes(&compact_update_notes(notes))
}

fn compact_update_notes(notes: &str) -> String {
    const MAX_LINES: usize = 4;
    const MAX_CHARS: usize = 280;

    let compact = notes
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .take(MAX_LINES)
        .collect::<Vec<_>>()
        .join("\n");
    truncate_for_dialog(&compact, MAX_CHARS)
}

fn launch_verified_update(text: GuiText, update: DownloadedUpdate) -> Result<(), String> {
    let url = &update.url;
    let path = update
        .path
        .keep()
        .map_err(|error| text.update_installer_launch_failed(url, &error.to_string()))?;
    if let Err(error) = launch_package(&path) {
        let _ = fs::remove_file(&path);
        return Err(text.update_installer_launch_failed(url, &error.to_string()));
    }
    Ok(())
}

#[cfg(target_os = "windows")]
fn launch_package(path: &Path) -> std::io::Result<()> {
    use base64::{Engine, engine::general_purpose::STANDARD};
    let root = std::env::var_os("SystemRoot")
        .map(std::path::PathBuf::from)
        .filter(|path| path.is_absolute())
        .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::NotFound, "SystemRoot"))?;
    let powershell = root.join("System32/WindowsPowerShell/v1.0/powershell.exe");
    let script = windows_deferred_msi_script(path, std::process::id());
    let encoded = STANDARD.encode(
        script
            .encode_utf16()
            .flat_map(u16::to_le_bytes)
            .collect::<Vec<_>>(),
    );
    let mut command = Command::new(powershell);
    command.args([
        "-NoLogo",
        "-NoProfile",
        "-NonInteractive",
        "-EncodedCommand",
        &encoded,
    ]);
    super::daemon::hide_command_window(&mut command);
    command.spawn().map(|_| ())
}

#[cfg(target_os = "windows")]
fn windows_deferred_msi_script(path: &Path, parent_pid: u32) -> String {
    let msi = path.to_string_lossy().replace('\'', "''");
    format!(
        r#"$ErrorActionPreference='Stop'
$msi='{msi}'
try {{
    $hub=Get-Process -Id {parent_pid} -ErrorAction SilentlyContinue
    if ($hub -and -not $hub.WaitForExit(120000)) {{ exit 1 }}
    $installer=Join-Path $env:SystemRoot 'System32\msiexec.exe'
    Start-Process -FilePath $installer -ArgumentList ('/i "' + $msi + '"') -Wait
}} finally {{
    Remove-Item -LiteralPath $msi -ErrorAction SilentlyContinue
}}"#
    )
}

#[cfg(target_os = "macos")]
fn launch_package(path: &Path) -> std::io::Result<()> {
    Command::new("/usr/bin/open").arg(path).spawn().map(|_| ())
}

#[cfg(not(any(target_os = "windows", target_os = "macos")))]
fn launch_package(_path: &Path) -> std::io::Result<()> {
    Err(std::io::Error::from(std::io::ErrorKind::Unsupported))
}

fn truncate_for_dialog(value: &str, max_chars: usize) -> String {
    let mut chars = value.chars();
    let mut result = chars.by_ref().take(max_chars).collect::<String>();
    if chars.next().is_some() {
        result.push_str("\n...");
    }
    result
}

#[cfg(test)]
mod update_tests {
    use super::super::text::{GuiLocale, GuiText};
    use super::*;
    use sha2::{Digest, Sha256};
    use std::io::Write;

    #[test]
    fn update_transport_errors_preserve_direct_and_proxy_causes() {
        for use_proxy in [false, true] {
            let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
            let url = format!("http://{}/latest.json", listener.local_addr().unwrap());
            let server = thread::spawn(move || {
                let (mut socket, _) = listener.accept().unwrap();
                socket
                    .set_read_timeout(Some(std::time::Duration::from_secs(2)))
                    .unwrap();
                let mut request = [0u8; 4096];
                socket.read(&mut request).unwrap();
                // Fail during the HTTP/proxy handshake, before any usable response.
                socket.write_all(b"not-http\r\n\r\n").unwrap();
            });
            let builder = Client::builder()
                .no_proxy()
                .timeout(std::time::Duration::from_secs(2));
            let (client, target) = if use_proxy {
                (
                    builder
                        .proxy(reqwest::Proxy::all(&url).unwrap())
                        .build()
                        .unwrap(),
                    "https://example.invalid/latest-windows.json",
                )
            } else {
                (builder.build().unwrap(), url.as_str())
            };
            let result = fetch_update_text(GuiText::new(GuiLocale::EnUs), &client, target);
            server.join().unwrap();
            let error = result.unwrap_err();

            assert!(error.contains(target), "{error}");
            assert!(error.contains("caused by:"), "{error}");
            assert!(!error.contains("timed out"), "{error}");
        }
    }

    #[test]
    fn update_error_details_remove_url_credentials_and_signed_query() {
        let client = Client::builder().no_proxy().build().unwrap();
        let error = client
            .get("https://test-user:test-password@example.invalid/update?token=test-secret#private")
            .timeout(std::time::Duration::ZERO)
            .send()
            .unwrap_err();

        let details = update_error_details(&error);
        assert!(
            details.contains("https://example.invalid/update"),
            "{details}"
        );
        for secret in ["test-user", "test-password", "test-secret", "private"] {
            assert!(!details.contains(secret), "{details}");
        }
    }

    #[test]
    fn update_body_timeouts_keep_timeout_classification_and_cause() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/latest.json", listener.local_addr().unwrap());
        let (release, wait) = std::sync::mpsc::channel::<()>();
        let server = thread::spawn(move || {
            let (mut socket, _) = listener.accept().unwrap();
            socket
                .set_read_timeout(Some(std::time::Duration::from_secs(2)))
                .unwrap();
            let mut request = [0u8; 4096];
            socket.read(&mut request).unwrap();
            socket
                .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 100\r\n\r\n{")
                .unwrap();
            let _ = wait.recv_timeout(std::time::Duration::from_secs(2));
        });
        let client = Client::builder()
            .no_proxy()
            .timeout(std::time::Duration::from_millis(500))
            .build()
            .unwrap();
        let result = fetch_update_text(GuiText::new(GuiLocale::EnUs), &client, &url);
        let _ = release.send(());
        server.join().unwrap();

        let error = result.unwrap_err();
        assert!(error.contains("timed out"), "{error}");
        assert!(error.contains("caused by:"), "{error}");
    }

    #[test]
    fn update_http_errors_remain_distinct_from_transport_errors() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/latest.json", listener.local_addr().unwrap());
        let server = thread::spawn(move || {
            let (mut socket, _) = listener.accept().unwrap();
            socket
                .set_read_timeout(Some(std::time::Duration::from_secs(2)))
                .unwrap();
            let mut request = [0u8; 4096];
            socket.read(&mut request).unwrap();
            socket.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 7\r\nConnection: close\r\n\r\nmissing").unwrap();
        });
        let client = Client::builder()
            .no_proxy()
            .timeout(std::time::Duration::from_secs(2))
            .build()
            .unwrap();
        let result = fetch_update_text(GuiText::new(GuiLocale::EnUs), &client, &url);
        server.join().unwrap();

        let error = result.unwrap_err();
        assert!(error.contains("HTTP 404 Not Found"), "{error}");
        assert!(!error.contains("missing"), "{error}");
        assert!(!error.contains("request failed"), "{error}");
    }

    fn manifest(platform: Platform, version: &str, bytes: &[u8]) -> UpdateManifest {
        let (key, kind, suffix) = platform.asset();
        let url = format!(
            "{PROJECT_HOME_URL}/releases/download/{version}/TianCaiSpaceHub-{version}-{suffix}"
        );
        UpdateManifest {
            version: version.to_owned(),
            notes: Some("- synthetic release notes".into()),
            assets: BTreeMap::from([(
                key.into(),
                UpdateAsset {
                    url,
                    size: Some(bytes.len() as u64),
                    sha256: Some(format!("{:x}", Sha256::digest(bytes))),
                    kind: kind.into(),
                },
            )]),
        }
    }

    #[test]
    fn follows_only_newer_stable_versions_with_the_platform_installer() {
        let text = GuiText::new(GuiLocale::EnUs);
        for platform in [Platform::Windows, Platform::Macos] {
            let current = "1.0.67";
            for tag in ["v1.0.61", "v1.0.67"] {
                let check =
                    check_manifest(text, manifest(platform, tag, b"fixture"), platform, current);
                assert!(matches!(check, Ok(Availability::Current(tag_out)) if tag_out == tag));
            }
            for tag in ["v1.0.68-beta", "v1.0.68+variant", "v1.0.068", "v1.0.68.0"] {
                assert!(
                    check_manifest(text, manifest(platform, tag, b"fixture"), platform, current)
                        .is_err()
                );
            }
            let check = check_manifest(
                text,
                manifest(platform, "v1.0.100", b"fixture"),
                platform,
                current,
            );
            let Ok(Availability::Newer {
                version,
                notes,
                download,
            }) = check
            else {
                panic!("newer valid release did not become available");
            };
            assert_eq!(version, "v1.0.100");
            assert_eq!(notes.as_deref(), Some("- synthetic release notes"));
            assert!(download.url.ends_with(platform.asset().2));
        }
        let other = manifest(Platform::Macos, "v1.0.100", b"fixture");
        assert!(check_manifest(text, other, Platform::Windows, "1.0.67").is_err());
    }

    #[test]
    fn rejects_wrong_repo_file_version_or_missing_verification_metadata() {
        let text = GuiText::new(GuiLocale::EnUs);
        let platform = Platform::Windows;
        let key = platform.asset().0;
        let validate = |m| check_manifest(text, m, platform, "1.0.67");
        for edit in [
            (|a: &mut UpdateAsset| a.url = a.url.replace("soupdomplings", "other-owner"))
                as fn(&mut UpdateAsset),
            |a| a.url = a.url.replace("/download/v1.0.68/", "/download/v1.0.69/"),
            |a| a.url.push_str("?alternate"),
            |a| a.kind = "zip".into(),
            |a| a.sha256 = None,
            |a| a.sha256 = Some("z".repeat(64)),
            |a| a.size = None,
            |a| a.size = Some(MAX_UPDATE_BYTES + 1),
        ] {
            let mut update = manifest(platform, "v1.0.68", b"fixture");
            edit(update.assets.get_mut(key).unwrap());
            assert!(validate(update).is_err());
        }
    }

    #[test]
    fn follows_only_github_release_asset_redirects_over_https() {
        let good = format!("{PROJECT_HOME_URL}/releases/download/v1.0.68/latest-windows.json");
        for url in [
            good.as_str(),
            "https://release-assets.githubusercontent.com/file?token=synthetic",
            "https://objects.githubusercontent.com/file",
        ] {
            assert!(trusted_redirect(&Url::parse(url).unwrap()), "{url}");
        }
        for url in [
            "http://release-assets.githubusercontent.com/file",
            "https://github.com/some-fork/TianCaiSpaceHub/releases/download/v1.0.68/update.msi",
            "https://github.com/login",
            "https://release-assets.githubusercontent.com.evil.invalid/file",
            "https://credentials@objects.githubusercontent.com/file",
        ] {
            assert!(!trusted_redirect(&Url::parse(url).unwrap()), "{url}");
        }
    }

    #[test]
    fn cancelling_an_update_discards_late_success_and_never_installs_on_retry() {
        let late = Arc::new(DownloadProgress::new(10));
        let mut transfer = Transfer::Downloading(late.clone());
        transfer.cancel();
        assert!(late.cancelled());
        let next = Arc::new(DownloadProgress::new(20));
        transfer = Transfer::Downloading(next.clone());
        let path = tempfile::NamedTempFile::new().unwrap().into_temp_path();
        let original = path.to_path_buf();
        *late.result.lock().unwrap() = Some(Ok(DownloadedUpdate {
            path,
            url: String::new(),
        }));
        assert!(transfer.take_ready().is_none());
        assert!(!next.cancelled());
        assert!(next.result.lock().unwrap().is_none());
        drop(late);
        assert!(!original.exists());
        transfer.cancel();

        let path = tempfile::NamedTempFile::new().unwrap().into_temp_path();
        let original = path.to_path_buf();
        transfer = Transfer::Ready(DownloadedUpdate {
            path,
            url: String::new(),
        });
        transfer.cancel();
        assert!(!original.exists());
        assert!(transfer.take_ready().is_none());
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn windows_update_launcher_waits_for_current_process_before_msi() {
        let path = Path::new(r"C:\Temp\Hub Update's 安装.msi");
        let script = windows_deferred_msi_script(path, 4242);
        let wait = script.find("WaitForExit(120000)").unwrap();
        let start = script.find("Start-Process").unwrap();
        assert!(wait < start);
        assert!(script.contains("Get-Process -Id 4242"));
        assert!(script.contains("'C:\\Temp\\Hub Update''s 安装.msi'"));
        assert!(script.contains(r#"('/i "' + $msi + '"')"#));
        assert!(script.contains("Remove-Item -LiteralPath $msi"));
    }

    #[test]
    fn in_app_update_notes_are_bounded_to_four_short_lines() {
        let notes = "# Developer changelog\n\n- first user change\n- second user change\n- third user change\n- fourth user change\n- internal verification details";

        let compact = compact_update_notes(notes);

        assert_eq!(compact.lines().count(), 4);
        assert!(compact.chars().count() <= 280);
        assert!(compact.contains("fourth user change"));
        assert!(!compact.contains("internal verification"));
    }

    #[test]
    fn release_workflows_embed_separate_user_update_notes() {
        let windows = include_str!("../../.github/workflows/release-windows.yml");
        let macos = include_str!("../../.github/workflows/release-macos.yml");
        let linux = include_str!("../../.github/workflows/release-linux.yml");

        assert!(windows.contains("Get-Content \"UPDATE_NOTES.md\""));
        assert!(windows.contains("notes = $updateNotes"));
        assert!(macos.contains("Path(\"UPDATE_NOTES.md\").read_text"));
        assert!(macos.contains("\"notes\": update_notes"));
        assert!(linux.contains("Path(\"UPDATE_NOTES.md\").read_text"));
        assert!(linux.contains("target/dist/latest-linux.json"));
        for name in [
            "TianCaiSpaceHub.Linux.x86_64.AppImage",
            "TianCaiSpaceHub.Linux.x86_64.tar.gz",
        ] {
            assert!(linux.contains(&format!("dist / \"{name}\"")));
            assert!(linux.contains(&format!("target/dist/{name}")));
            assert!(
                !linux.contains(&name.replace("TianCaiSpaceHub.Linux.", "TianCaiSpace Hub Linux "))
            );
        }
        assert!(windows.contains("make_latest: false"));
        assert!(linux.contains("make_latest: false"));
        assert!(macos.contains("make_latest: ${{ contains(env.RELEASE_TAG, '-')"));
        assert!(macos.contains("required=(latest-windows.json)"));
        assert!(macos.contains("refusing to promote it to Latest"));
    }

    #[test]
    fn macos_release_workflow_publishes_intel_compat_manifest() {
        // Git checks out this repository with CRLF on Windows; normalize it
        // before asserting against the workflow's shell snippets.
        let workflow =
            include_str!("../../.github/workflows/release-macos.yml").replace("\r\n", "\n");

        assert!(workflow.contains("asset_key: macos-universal"));
        assert!(workflow.contains("sparkle_key: macos-sparkle-universal"));
        assert!(workflow.contains("intel_manifest_name: latest-macos-intel.json"));
        assert!(workflow.contains("\"macos-intel\": manifest[\"assets\"][asset_key]"));
        assert!(workflow.contains("target/dist/${{ matrix.intel_manifest_name }}"));
        let cleanup = workflow
            .find("rm -rf \\\n            target/aarch64-apple-darwin")
            .expect("universal build cleanup");
        let create_dmg = workflow
            .find(
                "\n          python3 \"$RUNNER_TEMP/create-hub-dmg.py\" \"$DMG_STAGING\" \"$DMG\"",
            )
            .expect("DMG creation command");
        assert!(workflow.contains(
            "capacity_mib = max(256, math.ceil(logical_bytes * 2 / (1024 * 1024)) + 128)"
        ));
        assert!(workflow.contains("\"hdiutil\", \"create\", \"-size\", f\"{capacity_mib}m\""));
        assert!(
            workflow.contains("subprocess.run([\"hdiutil\", \"verify\", str(target)], check=True)")
        );
        assert!(cleanup < create_dmg);
    }
}
