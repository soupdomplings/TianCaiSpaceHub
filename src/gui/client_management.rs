//! Client discovery and user-initiated installs, separate from Hub updates.
use std::{io::Read, path::PathBuf, process::Output, time::Duration};

mod cli;
#[cfg(any(windows, target_os = "macos", test))]
mod desktop;
mod job;
#[cfg(any(target_os = "linux", test))]
mod linux;
mod transfer;
mod view;
use transfer::Progress;
pub(super) use view::Management;
pub(super) const TAB: usize = 5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tone {
    Normal,
    Good,
    Attention,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Action {
    Install,
    Update,
    #[cfg(windows)]
    Rollback,
    #[cfg(any(target_os = "linux", test))]
    Repair,
}

impl Action {
    fn label(self) -> &'static str {
        match self {
            Self::Install => "安装",
            Self::Update => "更新",
            #[cfg(windows)]
            Self::Rollback => "回退",
            #[cfg(any(target_os = "linux", test))]
            Self::Repair => "检查并修复",
        }
    }
}

// A prepared operation owns its verified files until cancelled or consumed.
enum PlanKind {
    #[cfg(any(windows, target_os = "macos"))]
    Desktop(desktop::Installer),
    #[cfg(target_os = "linux")]
    Apt(linux::AptPlan),
    Archive(cli::Archive),
    Command {
        program: PathBuf,
        args: Vec<String>,
    },
}

enum Execution {
    CheckLocal(String),
    #[cfg(target_os = "macos")]
    Finder,
}

struct Plan {
    action: Action,
    version: String,
    summary: String,
    detail: String,
    kind: PlanKind,
}

impl Plan {
    fn new(
        action: Action,
        version: impl Into<String>,
        summary: impl Into<String>,
        detail: impl Into<String>,
        kind: PlanKind,
    ) -> Self {
        Self {
            action,
            version: version.into(),
            summary: summary.into(),
            detail: detail.into(),
            kind,
        }
    }

    // Only a handoff to Finder leaves execution to the user.
    fn apply(self) -> Result<Execution, String> {
        let result = match self.kind {
            #[cfg(target_os = "macos")]
            PlanKind::Desktop(installer) => return installer.apply(),
            #[cfg(windows)]
            PlanKind::Desktop(installer) => installer.apply(),
            #[cfg(target_os = "linux")]
            PlanKind::Apt(apt) => apt.apply(),
            PlanKind::Archive(archive) => archive.apply(),
            PlanKind::Command { program, args } => {
                use std::process::{Command, Stdio};
                if !program.is_absolute() {
                    return Err("无法确认软件包管理器的位置".into());
                }
                let mut command = Command::new(program);
                for var in [
                    "NODE_OPTIONS",
                    "NODE_PATH",
                    "BASH_ENV",
                    "ENV",
                    "RUBYOPT",
                    "RUBYLIB",
                ] {
                    command.env_remove(var);
                }
                #[cfg(windows)]
                {
                    use std::os::windows::process::CommandExt;
                    command.creation_flags(0x08000000);
                }
                let ok = command
                    .args(args)
                    .stdin(Stdio::null())
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .status()
                    .map_err(|_| "无法启动软件包管理器")?;
                if ok.success() {
                    Ok("软件包管理器已完成操作，请核对 Codex CLI 的本机版本。".into())
                } else {
                    Err("软件包管理器未能完成操作。请检查网络和安装目录的写入权限。".into())
                }
            }
        };
        result.map(Execution::CheckLocal)
    }
}

#[derive(Debug)]
struct Report {
    version: String,
    status: String,
    detail: String,
    tone: Tone,
    action: Option<Action>,
    target: Option<String>,
}

impl Report {
    fn new(
        version: impl Into<String>,
        status: impl Into<String>,
        detail: impl Into<String>,
        tone: Tone,
    ) -> Self {
        Self {
            version: version.into(),
            status: status.into(),
            detail: detail.into(),
            tone,
            action: None,
            target: None,
        }
    }

    fn action(mut self, action: Action) -> Self {
        self.action = Some(action);
        self
    }

    fn update(current: &str, target: &str, channel: &str) -> Self {
        let mut result = Self::new(
            current,
            format!("可更新至 {target}"),
            channel,
            Tone::Attention,
        )
        .action(Action::Update);
        result.target = Some(target.to_owned());
        result
    }

    fn reached(&self, target: &str) -> bool {
        !self.version.is_empty()
            && (self.version == target || newer(&self.version, target) == Some(false))
    }

    fn updated(mut self) -> Self {
        self.status = "已更新".into();
        self.tone = Tone::Good;
        self
    }

    fn completed(self, action: Action, target: &str) -> Result<Self, String> {
        #[cfg(windows)]
        if action == Action::Rollback {
            // A newer registration can be the *unchanged* app after a failed downgrade.
            if self.version != target {
                return Err(format!("未确认回退到 {target}，请重新检查本机版本。"));
            }
            return Ok(Self {
                status: "已回退".into(),
                tone: Tone::Good,
                ..self
            });
        }
        if !self.reached(target) {
            return Err(format!("尚未检测到目标版本 {target}，请稍后检查更新。"));
        }
        Ok(if action == Action::Update {
            self.updated()
        } else {
            self
        })
    }
}

#[derive(Clone, Copy)]
pub(super) struct Host {
    name: &'static str,
    arch: &'static str,
}

impl Host {
    pub(super) fn current() -> Option<Self> {
        #[cfg(target_os = "linux")]
        {
            let (system, arch) = super::update::linux_target()?;
            let name = match system {
                "Kylin-V10" => "银河麒麟 V10",
                "UOS-V20" => "统信 UOS V20",
                _ => return None,
            };
            Some(Self { name, arch })
        }
        #[cfg(not(target_os = "linux"))]
        {
            let (name, arch) = match (std::env::consts::OS, std::env::consts::ARCH) {
                ("windows", "x86_64") => ("Windows", "x64"),
                ("windows", "aarch64") => ("Windows", "ARM64"),
                ("macos", "x86_64") => ("macOS", "Intel"),
                ("macos", "aarch64") => ("macOS", "Apple 芯片"),
                _ => return None,
            };
            Some(Self { name, arch })
        }
    }
}

// The worker never executes a discovered desktop app or shell wrapper.
pub(super) fn run(program: &str, args: &[&str], timeout_secs: u64) -> Result<Output, String> {
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|_| "无法启动系统检查")?;
    rt.block_on(async {
        let mut command = tokio::process::Command::new(program);
        command
            .args(args)
            .env("LC_ALL", "C")
            .stdin(std::process::Stdio::null())
            .kill_on_drop(true);
        #[cfg(windows)]
        command.creation_flags(0x08000000);
        tokio::time::timeout(Duration::from_secs(timeout_secs), command.output())
            .await
            .map_err(|_| "系统检查超时")?
            .map_err(|_| "系统工具不可用".to_string())
    })
}

// Only small, public version indexes. No session data, credentials or package payloads.
fn get(url: &str) -> Result<Vec<u8>, String> {
    const LIMIT: u64 = 2 * 1024 * 1024;
    let url = reqwest::Url::parse(url)
        .ok()
        .filter(|u| transfer::trusted(u, false))
        .ok_or("版本来源不受支持")?;
    let response = super::apply_outbound_blocking_proxy(
        reqwest::blocking::Client::builder()
            .https_only(true)
            .redirect(transfer::redirects(false))
            .user_agent(concat!("TianCaiSpaceHub/", env!("CARGO_PKG_VERSION")))
            .timeout(Duration::from_secs(10)),
    )?
    .build()
    .and_then(|client| client.get(url).send())
    .and_then(|r| r.error_for_status())
    .map_err(|_| "无法获取官方版本信息")?;
    let mut body = Vec::new();
    response
        .take(LIMIT + 1)
        .read_to_end(&mut body)
        .map_err(|_| "未能读取版本信息")?;
    if body.len() as u64 > LIMIT {
        return Err("版本信息过大".into());
    }
    Ok(body)
}

fn newer(installed: &str, candidate: &str) -> Option<bool> {
    fn numeric(value: &str) -> Option<[u32; 4]> {
        let mut parts = [0; 4];
        for (i, part) in value.split('.').enumerate() {
            if !part.bytes().all(|c| c.is_ascii_digit()) {
                return None;
            }
            *parts.get_mut(i)? = part.parse().ok()?;
        }
        Some(parts)
    }
    Some(numeric(candidate)? > numeric(installed)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(windows)]
    #[test]
    fn rollback_requires_the_selected_build_even_when_a_newer_app_is_installed() {
        let local = |v: &str| Report::new(v, "已安装", "", Tone::Normal);
        let target = "26.1215.2850.0";
        for wrong in ["", "26.1215.5372.0", "26.1212.5555.0"] {
            assert!(local(wrong).completed(Action::Rollback, target).is_err());
        }
        assert_eq!(
            local(target)
                .completed(Action::Rollback, target)
                .unwrap()
                .status,
            "已回退"
        );
        assert_eq!(
            local("26.1215.5372.0")
                .completed(Action::Update, target)
                .unwrap()
                .status,
            "已更新"
        );
    }

    #[test]
    fn compare_release_numbers_without_confusing_preview_or_build_metadata() {
        assert_eq!(newer("1.9.10", "1.10.0"), Some(true));
        assert_eq!(newer("26.45.1.0", "26.45.1"), Some(false));
        assert_eq!(newer("26.45.1.10", "26.45.1.2"), Some(false));
        for ambiguous in ["", "1..1", "1.0-beta", "1.0.0.0.1", "1.+2"] {
            assert_eq!(newer(ambiguous, "2.0.0"), None);
        }
    }
}
