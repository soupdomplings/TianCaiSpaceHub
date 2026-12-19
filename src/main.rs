#![cfg_attr(all(windows, feature = "gui"), windows_subsystem = "windows")]

mod ai_gateway;
mod app_state;
mod bridge;
mod chain_log;
mod cli;
mod client_overview;
mod codex;
mod codex_access;
mod codex_app_config;
mod codex_app_enhanced;
mod codex_project_status;
mod codex_repair_center;
mod codex_session_history;
mod codex_startup_repair;
mod config;
mod daemon_process;
mod desktop;
mod diagnostics_export;
mod external_import;
mod gmclaw_config;
mod gmclaw_desktop;
mod gmclaw_executor;
mod gmclaw_im;
mod gmclaw_runtime;
mod tiangong_session_history;
#[cfg(feature = "gui")]
mod gui;
mod im;
mod im_runtime;
mod local_assistance;
#[cfg(any(test, target_os = "linux"))]
mod linux_desktop;
mod assistant;
mod nvwa;
mod outbound_http;
mod remote_control_backend;
mod remote_frontend;
mod remote_network;
mod remote_sessions;
mod store;
mod types;
mod vscode_extension_patch;
mod web;
mod workbuddy_config;
#[cfg(windows)]
mod xshellb;
#[cfg(windows)]
mod windows_startup;

use std::{
    env,
    net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr},
    path::{Path, PathBuf},
    time::Duration,
};

use anyhow::{Context, Result};
use axum::Router;
use serde_json::Value;
use tokio::{net::TcpListener, sync::watch};
use tower_http::trace::TraceLayer;
use tracing_subscriber::EnvFilter;

use crate::{
    app_state::AppState,
    cli::{Cli, Command},
    config::AppConfig,
};

fn main() -> anyhow::Result<()> {
    let cli = match Cli::parse() {
        Ok(cli) => cli,
        Err(error) => {
            #[cfg(all(any(windows, target_os = "macos"), feature = "gui"))]
            if std::env::args().any(|arg| arg == "import-url" || arg.contains("://")) {
                external_import::registration::show_startup_error(&error.to_string());
            }
            return Err(error);
        }
    };
    match &cli.command {
        #[cfg(windows)]
        Command::RemoveLoginStartup => return windows_startup::remove_on_uninstall(),
        #[cfg(windows)]
        Command::XshellBridge => {
            return xshellb::serve(&config_path_from_cli(cli.config_path.clone()));
        }
        Command::Import(link) => {
            #[cfg(feature = "gui")]
            {
                gui::run_with_import(Some(link.clone()));
                return Ok(());
            }
            #[cfg(not(feature = "gui"))]
            {
                let _ = link;
                anyhow::bail!("Import requires a GUI build");
            }
        }
        Command::RegisterImport => {
            return external_import::registration::register().map_err(anyhow::Error::msg);
        }
        Command::UnregisterImport => {
            return external_import::registration::unregister().map_err(anyhow::Error::msg);
        }
        _ => {}
    }
    // GUI 需要在自己的线程里创建 tokio 运行时，若这里先建立外层运行时，
    // gui::run() 内层运行时退出时会在 async 上下文中被 drop，触发
    // "Cannot drop a runtime in a context where blocking is not allowed" panic。
    // 因此 GUI 分支在创建任何 tokio 运行时之前直接走同步路径返回。
    if matches!(cli.command, Command::Gui) {
        return run_gui_command();
    }

    tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?
        .block_on(async_main(cli))
}

async fn async_main(cli: Cli) -> anyhow::Result<()> {
    let config_path = config_path_from_cli(cli.config_path.clone());
    let mut config = AppConfig::load_or_default(&config_path)?;
    let should_save_config = !config_path.exists() || config.apply_platform_defaults();
    normalize_config_paths(&mut config, &config_path);
    let log_path = init_logging(&config)?;
    tracing::info!(
        target: "codexhub::logging",
        path = %log_path.display(),
        "TianCaiSpaceHub chain log initialized"
    );
    if should_save_config {
        config.save(&config_path)?;
    }

    match cli.command {
        Command::Daemon => run_daemon(config_path, config).await,
        Command::On => set_bridge_enabled(&config_path, true).await,
        Command::Off => set_bridge_enabled(&config_path, false).await,
        Command::Status => print_status(&config).await,
        Command::ConfigureCodexApp {
            codex_home,
            provider_name,
            provider_base_url,
            provider_key,
            model: _,
        } => {
            let backend_url = config.remote_control_base_url();
            let report = codex_app_config::configure_codex_app(
                codex_app_config::ConfigureCodexAppOptions {
                    codex_home,
                    backend_url: backend_url.clone(),
                    connection_mode: config.local_connection_mode,
                    account_id: "acct_codexhub_local".to_string(),
                    user_id: "user_codexhub_local".to_string(),
                    email: "codexhub-local@example.local".to_string(),
                    plan_type: "pro".to_string(),
                    provider_name,
                    provider_base_url,
                    provider_key,
                    activate_provider: true,
                    image_generation_enabled: None,
                    provider_supports_websockets: None,
                },
            )?;
            println!("Codex App configured:");
            println!("  codex home: {}", report.codex_home.display());
            println!("  config: {}", report.config_path.display());
            println!("  auth: {}", report.auth_path.display());
            println!("  chatgpt_base_url: {}", report.backend_url);
            println!(
                "  remote_control switch: {}",
                if report.remote_control_switch.configured {
                    "enabled"
                } else {
                    "not enabled"
                }
            );
            Ok(())
        }
        Command::UninstallCodexApp { codex_home } => {
            let backend_url = config.remote_control_base_url();
            let report = codex_app_config::uninstall_codex_app(codex_home, &backend_url)?;
            println!("Codex App local remote-control config removed:");
            println!("  codex home: {}", report.codex_home.display());
            println!("  config: {}", report.config_path.display());
            println!("  auth: {}", report.auth_path.display());
            println!(
                "  removed chatgpt_base_url: {}",
                report.removed_chatgpt_base_url
            );
            println!(
                "  removed model_provider: {}",
                report.removed_model_provider
            );
            println!("  removed local auth: {}", report.removed_auth);
            println!(
                "  Codex App GUI backend: {}",
                report.gui_api_base.value.as_deref().unwrap_or("<unset>")
            );
            Ok(())
        }
        #[cfg(windows)]
        Command::XshellBridge => unreachable!("stdio starts before config loading"),
        #[cfg(windows)]
        Command::RemoveLoginStartup => unreachable!("uninstall cleanup runs before config loading"),
        Command::Gui | Command::Import(_) | Command::RegisterImport | Command::UnregisterImport => {
            unreachable!("GUI command is handled before config loading")
        }
    }
}

fn run_gui_command() -> anyhow::Result<()> {
    #[cfg(feature = "gui")]
    {
        gui::run();
        Ok(())
    }

    #[cfg(not(feature = "gui"))]
    {
        anyhow::bail!("this TianCaiSpaceHub build does not include GUI support")
    }
}

async fn run_daemon(config_path: PathBuf, config: AppConfig) -> anyhow::Result<()> {
    let daemon_identity = daemon_process::DaemonIdentity::new();
    let _daemon_lock = daemon_process::DaemonInstanceLock::acquire(&config_path, &daemon_identity)?;
    let bind = config.bind.clone();
    outbound_http::init(&config.outbound_proxy, config.local_listen_port())?;
    let chain_log_path = chain_log_path(&config);
    let (shutdown_tx, shutdown_rx) = tokio::sync::oneshot::channel();
    let (server_shutdown_tx, server_shutdown_rx) = watch::channel(false);
    let state = AppState::new(
        config_path,
        config,
        Some(shutdown_tx),
        Some(daemon_identity),
    );
    // Recover only Hub-owned temporary sessions, before accepting new work.
    // Persistent Server binaries and saved client configuration are separate.
    if !cfg!(target_os = "linux") && let Err(error) = local_assistance::recover_runs(&state.config_path) {
        tracing::warn!(error = %error, "天工协助临时内容待清理");
    }
    if !cfg!(target_os = "linux") && let Err(error) = assistant::recover_runs(&state.config_path).await {
        tracing::warn!(error = %error, "天才搭档临时内容待清理");
    }
    {
        let config = state.config.lock().await;
        state
            .push_event(
                "info",
                "config_loaded",
                format!(
                    "config={} state={}",
                    state.config_path.display(),
                    config.state_path.display()
                ),
            )
            .await;
    }
    state
        .push_event(
            "info",
            "chain_log_ready",
            format!("path={}", chain_log_path.display()),
        )
        .await;
    let app = web::router(state.clone()).layer(TraceLayer::new_for_http());
    let addr: SocketAddr = bind
        .parse()
        .with_context(|| format!("invalid bind address `{bind}`"))?;
    tracing::info!(target: "codexhub::startup", addr = %addr, "binding local service");
    let listener = bind_service_listener(addr).await?;
    let assistant_supervisor = (!cfg!(target_os = "linux"))
        .then(|| tokio::spawn(assistant::run(state.clone())));
    let remote_state = state.clone();
    let remote_startup = tokio::spawn(async move {
        if cfg!(target_os = "linux") {
            return;
        }
        if let Err(error) = remote_network::startup(remote_state.clone()).await {
            remote_state
                .push_event("warn", "remote_network_startup_failed", error.to_string())
                .await;
        }
    });
    println!("TianCaiSpaceHub web: http://{addr}");
    tracing::info!(target: "codexhub::startup", addr = %addr, "local service listener ready");

    // Environment-variable updates can synchronously broadcast WM_SETTINGCHANGE
    // to every desktop window on Windows. Keep that work out of the service's
    // startup path so the local API can respond even if another application is
    // slow or hung while handling the broadcast.
    let backend_url = state.config.lock().await.remote_control_base_url();
    let environment_state = state.clone();
    tokio::spawn(async move {
        if cfg!(target_os = "linux") {
            return;
        }
        tracing::info!(target: "codexhub::startup", "starting Codex App environment synchronization");
        let result = tokio::task::spawn_blocking(move || {
            tracing::info!(target: "codexhub::startup", "Codex App environment synchronization entered blocking worker");
            let gui_environment = codex_app_config::sync_gui_environment_on_startup(&backend_url);
            let proxy_cleanup = codex_app_config::cleanup_legacy_app_server_proxy_environment();
            (gui_environment, proxy_cleanup)
        })
        .await;

        match result {
            Ok((gui_environment, proxy_cleanup)) => {
                let (level, status) = match gui_environment {
                    Ok(change) => ("info", format!("action={}", change.as_str())),
                    Err(error) => ("warn", format!("action=failed error={error}")),
                };
                tracing::info!(
                    target: "codexhub::startup",
                    status = %status,
                    proxy_cleanup_ok = proxy_cleanup.is_ok(),
                    "Codex App environment synchronization finished"
                );
                environment_state
                    .push_event(level, "codex_app_direct_api_environment_checked", status)
                    .await;
                environment_state
                    .push_event(
                        if proxy_cleanup.is_ok() {
                            "info"
                        } else {
                            "warn"
                        },
                        "codex_app_server_proxy_environment_cleanup_checked",
                        match proxy_cleanup {
                            Ok(()) => "cleaned=true".to_string(),
                            Err(error) => format!("cleaned=false error={error}"),
                        },
                    )
                    .await;
            }
            Err(error) => {
                tracing::warn!(target: "codexhub::startup", error = %error, "Codex App environment synchronization worker failed");
                environment_state
                    .push_event(
                        "warn",
                        "codex_app_direct_api_environment_check_failed",
                        format!("error={error}"),
                    )
                    .await;
            }
        }
    });
    #[cfg(not(target_os = "linux"))]
    tokio::spawn(run_daemon_startup_tasks(state.clone()));
    tokio::spawn(ai_gateway::request_log::retention::monitor(
        state.clone(),
        server_shutdown_rx.clone(),
    ));
    #[cfg(not(target_os = "linux"))]
    tokio::spawn(gmclaw_runtime::run_connection_monitor(
        state.clone(),
        server_shutdown_rx.clone(),
    ));
    let nvwa_state = state.clone();
    let nvwa_shutdown = server_shutdown_rx.clone();
    let mut nvwa_task = tokio::spawn(async move {
        if cfg!(target_os = "linux") {
            return;
        }
        match nvwa::NvwaService::new(&nvwa_state.config_path, nvwa_state.clone()) {
            Ok(service) => {
                if service.serve(nvwa_shutdown).await.is_err() {
                    tracing::warn!(target: "codexhub::nvwa", "NVWA local service unavailable");
                }
            }
            Err(_) => {
                tracing::warn!(target: "codexhub::nvwa", "NVWA local service could not be prepared")
            }
        }
    });

    let companion = compatible_loopback_addr(addr);
    let mut companion_tasks = Vec::new();
    if let Some(companion_addr) = companion {
        match bind_service_listener(companion_addr).await {
            Ok(companion_listener) => {
                println!("TianCaiSpaceHub web: http://{companion_addr}");
                companion_tasks.push(tokio::spawn(serve_http(
                    companion_listener,
                    app.clone(),
                    server_shutdown_rx.clone(),
                )));
            }
            Err(err) => {
                tracing::warn!(
                    target: "codexhub::server",
                    addr = %companion_addr,
                    error = %err,
                    "compatible loopback listener unavailable"
                );
            }
        }
    }
    let shutdown_task_tx = server_shutdown_tx.clone();
    let shutdown_state = state.clone();
    let shutdown_task = tokio::spawn(async move {
        let _ = shutdown_rx.await;
        let _ = shutdown_task_tx.send(true);
        remote_startup.abort();
        let _ = remote_startup.await;
        if cfg!(target_os = "linux") {
            return;
        }
        remote_network::shutdown(&shutdown_state).await;
        let (_, assistance) = tokio::join!(
            assistant::shutdown_and_cleanup(&shutdown_state),
            local_assistance::shutdown_and_cleanup(&shutdown_state),
        );
        if let Err(error) = assistance {
            tracing::warn!(error = %error, "天工协助临时内容待下次启动回收");
        }
        crate::desktop::mcp_bridge::shutdown().await;
    });

    let primary_result = serve_http(listener, app, server_shutdown_rx).await;
    let _ = server_shutdown_tx.send(true);
    // A listener failure also takes the normal cleanup path.
    if !shutdown_task.is_finished() {
        let _ = state.request_shutdown().await;
    }
    let _ = shutdown_task.await;
    if let Some(supervisor) = assistant_supervisor {
        supervisor.abort();
    }
    crate::desktop::mcp_bridge::shutdown().await;
    if tokio::time::timeout(Duration::from_millis(1200), &mut nvwa_task)
        .await
        .is_err()
    {
        nvwa_task.abort();
        let _ = nvwa_task.await;
    }
    for task in companion_tasks {
        match task.await {
            Ok(Ok(())) => {}
            Ok(Err(err)) => {
                tracing::warn!(
                    target: "codexhub::server",
                    error = %err,
                    "compatible loopback server stopped with error"
                );
            }
            Err(err) => {
                tracing::warn!(
                    target: "codexhub::server",
                    error = %err,
                    "compatible loopback server task failed"
                );
            }
        }
    }
    primary_result?;
    #[cfg(not(target_os = "linux"))]
    match vscode_extension_patch::restore_remote_control() {
        Ok(report) => {
            tracing::info!(
                target: "codexhub::vscode_extension_patch",
                action = %report.action,
                extension_js = %report.extension_js.as_ref().map(|path| path.display().to_string()).unwrap_or_default(),
                message = %report.message,
                "VS Code Codex extension restore finished"
            );
        }
        Err(err) => {
            tracing::warn!(
                target: "codexhub::vscode_extension_patch",
                error = %err,
                "VS Code Codex extension restore failed"
            );
        }
    }
    Ok(())
}

fn compatible_loopback_addr(addr: SocketAddr) -> Option<SocketAddr> {
    let port = addr.port();
    match addr.ip() {
        IpAddr::V4(ip) if ip == Ipv4Addr::LOCALHOST => {
            Some(SocketAddr::new(IpAddr::V6(Ipv6Addr::LOCALHOST), port))
        }
        IpAddr::V6(ip) if ip == Ipv6Addr::LOCALHOST => {
            Some(SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), port))
        }
        _ => None,
    }
}

async fn bind_service_listener(addr: SocketAddr) -> std::io::Result<TcpListener> {
    #[cfg(windows)]
    {
        use std::os::windows::io::AsRawSocket;
        use windows_sys::Win32::Foundation::{HANDLE, HANDLE_FLAG_INHERIT, SetHandleInformation};

        // Mio's Windows socket() listener is inheritable. Rust's std listener
        // is created with WSA_FLAG_NO_HANDLE_INHERIT, avoiding the interval
        // between socket creation and flag clearing in a concurrent spawn.
        let listener = std::net::TcpListener::bind(addr)?;
        let cleared = unsafe {
            SetHandleInformation(listener.as_raw_socket() as HANDLE, HANDLE_FLAG_INHERIT, 0)
        };
        if cleared == 0 {
            return Err(std::io::Error::last_os_error());
        }
        listener.set_nonblocking(true)?;
        TcpListener::from_std(listener)
    }
    #[cfg(not(windows))]
    {
        TcpListener::bind(addr).await
    }
}

async fn serve_http(
    listener: TcpListener,
    app: Router,
    mut shutdown_rx: watch::Receiver<bool>,
) -> Result<()> {
    axum::serve(listener, app)
        .with_graceful_shutdown(async move {
            if *shutdown_rx.borrow() {
                return;
            }
            let _ = shutdown_rx.changed().await;
        })
        .await?;
    Ok(())
}

async fn run_daemon_startup_tasks(state: crate::app_state::SharedState) {
    match vscode_extension_patch::enable_remote_control() {
        Ok(report) => {
            state
                .push_event(
                    "info",
                    "vscode_codex_extension_patch",
                    format!(
                        "action={} extension_js={} message={}",
                        report.action,
                        report
                            .extension_js
                            .as_ref()
                            .map(|path| path.display().to_string())
                            .unwrap_or_default(),
                        report.message
                    ),
                )
                .await;
        }
        Err(err) => {
            state
                .push_event(
                    "warn",
                    "vscode_codex_extension_patch_failed",
                    err.to_string(),
                )
                .await;
        }
    }
    if state.config.lock().await.bridge.enabled {
        web::start_bridge_if_ready(&state, "bridge start requested during daemon startup").await;
    } else {
        state
            .push_event("warn", "bridge_disabled", "bridge disabled by config")
            .await;
    }
}

fn config_path_from_cli(path: Option<PathBuf>) -> PathBuf {
    if let Some(path) = path {
        return absolutize(path);
    }

    if env::var_os("CODEXHUB_HOME").is_some() {
        return app_support_config_path();
    }

    if let Some(path) = adjacent_config_from_current_exe() {
        return path;
    }

    if env::var_os("CODEXHUB_USE_REPO_CONFIG").is_none() {
        return app_support_config_path();
    }

    inferred_repo_config_from_target_exe()
        .or_else(|| {
            std::env::current_dir()
                .ok()
                .map(|cwd| cwd.join("config.toml"))
                .filter(|path| path.exists())
        })
        .unwrap_or_else(|| absolutize(PathBuf::from("config.toml")))
}

fn app_support_config_path() -> PathBuf {
    if let Some(base) = env::var_os("CODEXHUB_HOME").map(PathBuf::from) {
        return base.join("config.toml");
    }
    platform_app_support_config_path()
}

#[cfg(target_os = "windows")]
fn platform_app_support_config_path() -> PathBuf {
    let legacy = env::var_os("HOME")
        .map(PathBuf::from)
        .map(|home| home.join("Library/Application Support/CodexHub/config.toml"));
    if let Some(path) = legacy.filter(|path| path.exists()) {
        return path;
    }
    let base = env::var_os("LOCALAPPDATA")
        .or_else(|| env::var_os("APPDATA"))
        .map(PathBuf::from)
        .or_else(|| env::current_dir().ok())
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("CodexHub").join("config.toml")
}

#[cfg(target_os = "linux")]
fn platform_app_support_config_path() -> PathBuf {
    linux_desktop::config_path(env::var_os("HOME"), env::var_os("XDG_CONFIG_HOME"))
}

#[cfg(not(any(target_os = "windows", target_os = "linux")))]
fn platform_app_support_config_path() -> PathBuf {
    let base = env::var_os("HOME")
        .map(PathBuf::from)
        .map(|home| home.join("Library/Application Support/CodexHub"))
        .or_else(|| env::current_dir().ok())
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("config.toml")
}

fn inferred_repo_config_from_target_exe() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let profile_dir = exe.parent()?;
    let target_dir = profile_dir.parent()?;
    if target_dir.file_name().and_then(|value| value.to_str()) != Some("target") {
        return None;
    }
    let profile = profile_dir.file_name().and_then(|value| value.to_str())?;
    if profile != "debug" && profile != "release" {
        return None;
    }
    let config = target_dir.parent()?.join("config.toml");
    config.exists().then_some(config)
}

fn adjacent_config_from_current_exe() -> Option<PathBuf> {
    std::env::current_exe()
        .ok()
        .and_then(|path| path.parent().map(|parent| parent.join("config.toml")))
        .filter(|path| path.exists())
        .filter(|path| {
            // Only use the exe-adjacent config when its directory is actually
            // writable. Installed builds under protected locations such as
            // `C:\\Program Files\\CodexHub` ship a default `config.toml` next to
            // the exe, but the directory is read-only for normal-privilege
            // processes, so saving config there fails. In that case fall through
            // to the per-user app-support path instead.
            path.parent()
                .map(config_directory_is_writable)
                .unwrap_or(false)
        })
}

/// Returns true when a config file can be created/replaced inside `dir`.
fn config_directory_is_writable(dir: &Path) -> bool {
    use std::time::{SystemTime, UNIX_EPOCH};
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|value| value.as_nanos())
        .unwrap_or(0);
    let probe = dir.join(format!(".codexhub-write-probe-{nanos}"));
    match std::fs::File::create(&probe) {
        Ok(_) => {
            let _ = std::fs::remove_file(&probe);
            true
        }
        Err(_) => false,
    }
}

fn normalize_config_paths(config: &mut AppConfig, config_path: &Path) {
    let base = config_path
        .parent()
        .filter(|path| !path.as_os_str().is_empty())
        .map(Path::to_path_buf)
        .or_else(|| std::env::current_dir().ok())
        .unwrap_or_else(|| PathBuf::from("."));
    if config.state_path.is_relative() {
        config.state_path = base.join(&config.state_path);
    }
}

fn init_logging(config: &AppConfig) -> anyhow::Result<PathBuf> {
    let path = chain_log_path(config);
    crate::chain_log::init(
        &path,
        effective_chain_log_diagnostic(config),
        config.logging.max_mb.saturating_mul(1024 * 1024),
        config.logging.retention_days,
    )?;

    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::from_default_env()
                .add_directive("codexhub=info".parse()?)
                .add_directive("TianCaiSpaceHub=info".parse()?),
        )
        .with_ansi(false)
        .init();
    Ok(path)
}

fn effective_chain_log_diagnostic(config: &AppConfig) -> bool {
    config.logging.diagnostic
}

fn chain_log_path(config: &AppConfig) -> PathBuf {
    log_dir_from_config(config).join("codexhub-chain.log")
}

fn log_dir_from_config(config: &AppConfig) -> PathBuf {
    config
        .state_path
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from("."))
        .join("logs")
}

async fn set_bridge_enabled(config_path: &Path, enabled: bool) -> anyhow::Result<()> {
    let mut config = AppConfig::load_or_default(&config_path.to_path_buf())?;
    config.bridge.enabled = enabled;
    config.save(&config_path.to_path_buf())?;
    let _ = notify_daemon_bridge(&config, enabled).await;
    println!(
        "TianCaiSpaceHub Feishu bridge {}",
        if enabled { "enabled" } else { "disabled" }
    );
    Ok(())
}

async fn print_status(config: &AppConfig) -> anyhow::Result<()> {
    println!(
        "Feishu bridge: {}",
        if config.bridge.enabled {
            "enabled"
        } else {
            "disabled"
        }
    );
    println!(
        "remote-control backend: {}",
        config.remote_control_base_url()
    );
    let status = query_daemon_backend_status(config).await;
    match status {
        Ok(status) => {
            let reason = status
                .get("reason")
                .and_then(Value::as_str)
                .filter(|value| !value.is_empty())
                .or_else(|| {
                    status
                        .get("remoteControlBaseUrl")
                        .and_then(Value::as_str)
                        .filter(|value| !value.is_empty())
                })
                .unwrap_or("ok");
            let available = status
                .get("available")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            println!(
                "daemon: {} ({reason})",
                if available {
                    "available"
                } else {
                    "unavailable"
                }
            );
        }
        Err(err) => println!("daemon: unavailable ({err})"),
    }
    Ok(())
}

async fn notify_daemon_bridge(config: &AppConfig, enabled: bool) -> anyhow::Result<()> {
    let action = if enabled { "start" } else { "stop" };
    let url = format!("http://{}/api/bridge/{action}", config.bind);
    local_daemon_http_client()?
        .post(url)
        .timeout(Duration::from_millis(700))
        .send()
        .await?;
    Ok(())
}

async fn query_daemon_backend_status(config: &AppConfig) -> anyhow::Result<Value> {
    let url = format!("http://{}/api/remote-control/backend-status", config.bind);
    let response = local_daemon_http_client()?
        .get(url)
        .timeout(Duration::from_millis(700))
        .send()
        .await?;
    if !response.status().is_success() {
        anyhow::bail!("daemon returned {}", response.status());
    }
    response.json::<Value>().await.map_err(Into::into)
}

fn local_daemon_http_client() -> anyhow::Result<reqwest::Client> {
    reqwest::Client::builder()
        .no_proxy()
        .build()
        .context("failed to build local daemon HTTP client")
}

fn absolutize(path: PathBuf) -> PathBuf {
    if path.is_absolute() {
        path
    } else {
        std::env::current_dir()
            .map(|cwd| cwd.join(&path))
            .unwrap_or_else(|_| path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compatible_loopback_addr_pairs_ipv4_and_ipv6_localhost() {
        let ipv4 = SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), 3847);
        let ipv6 = SocketAddr::new(IpAddr::V6(Ipv6Addr::LOCALHOST), 3847);

        assert_eq!(compatible_loopback_addr(ipv4), Some(ipv6));
        assert_eq!(compatible_loopback_addr(ipv6), Some(ipv4));
    }

    #[test]
    fn compatible_loopback_addr_ignores_non_loopback() {
        let public_addr = SocketAddr::new(IpAddr::V4(Ipv4Addr::new(0, 0, 0, 0)), 3847);

        assert_eq!(compatible_loopback_addr(public_addr), None);
    }

    #[cfg(windows)]
    #[tokio::test]
    async fn service_listeners_do_not_pass_their_sockets_to_children() {
        use std::os::windows::io::AsRawSocket;
        use windows_sys::Win32::Foundation::{GetHandleInformation, HANDLE, HANDLE_FLAG_INHERIT};

        for ip in [
            IpAddr::V4(Ipv4Addr::LOCALHOST),
            IpAddr::V6(Ipv6Addr::LOCALHOST),
        ] {
            let listener = bind_service_listener(SocketAddr::new(ip, 0)).await.unwrap();
            let mut flags = 0;
            assert_ne!(
                unsafe { GetHandleInformation(listener.as_raw_socket() as HANDLE, &mut flags) },
                0
            );
            assert_eq!(flags & HANDLE_FLAG_INHERIT, 0);
        }
    }
}
