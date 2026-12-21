//! Resolve the installed command without running code found on PATH.
use super::{Action, Plan, PlanKind, Progress, Report, Tone, get, newer};
use serde::Deserialize;
use std::{
    env, fs,
    path::{Path, PathBuf},
};

const NPM: &str = "https://registry.npmjs.org/@openai%2fcodex/latest";
const BREW: &str =
    "https://raw.githubusercontent.com/Homebrew/homebrew-cask/master/Casks/c/codex.rb";
mod archive;
pub(super) use archive::Archive;
mod managers;

fn stable(version: &str) -> bool {
    version.split('.').count() == 3
        && version.split('.').all(|n| n == "0" || !n.starts_with('0'))
        && newer(version, version).is_some()
}

#[derive(Deserialize)]
struct Package {
    name: String,
    version: String,
}

fn package(bytes: &[u8]) -> Option<String> {
    let p: Package = serde_json::from_slice(bytes).ok()?;
    (p.name == "@openai/codex"
        && !p.version.is_empty()
        && p.version.len() < 48
        && p.version
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b".-+".contains(&b)))
    .then_some(p.version)
}

fn search_dirs() -> Vec<PathBuf> {
    let mut dirs: Vec<_> = env::split_paths(&env::var_os("PATH").unwrap_or_default())
        .filter(|dir| dir.is_absolute())
        .collect();
    if let Ok(layout) = archive::Layout::current() {
        let current = layout.root.join("current");
        dirs.extend([layout.bin, current.join("bin"), current]);
    }
    if let Some(user) = env::home_dir() {
        dirs.push(user.join(".local/bin"));
    }
    #[cfg(windows)]
    if let Some(appdata) = env::var_os("APPDATA") {
        dirs.push(PathBuf::from(appdata).join("npm"));
    }
    #[cfg(unix)]
    dirs.extend([
        "/opt/homebrew/bin".into(),
        "/usr/local/bin".into(),
        "/home/linuxbrew/.linuxbrew/bin".into(),
    ]);
    dirs
}

// Standalone's "current" link and Homebrew's Caskroom select one release.
// Never pick the biggest number from a directory of old installers.
fn installation(path: &Path) -> Option<(&'static str, String)> {
    let resolved = path.canonicalize().ok()?;
    let mut parent = resolved.parent()?;
    for part in parent.ancestors().take(6) {
        if part.ends_with("Contents/Resources")
            || part.ends_with("app/resources")
            || part.ends_with("chatgpt/resources")
            || part.ends_with("ChatGPT/resources")
            || part.ends_with("Microsoft/WindowsApps")
            || part.ends_with("codex-cli")
            || (part == parent && part.join("resources/app.asar").is_file())
        {
            return None;
        }
    }
    if parent.ends_with("bin") {
        parent = parent.parent()?;
    }
    if let Some(root) = parent.parent() {
        if root.ends_with("standalone/releases") {
            if let Some((version, suffix)) = parent.file_name()?.to_str()?.split_once('-')
                && Some(suffix) == archive::target()
                && stable(version)
            {
                return Some(("独立安装", version.into()));
            }
        }
        if root.ends_with("Caskroom/codex") {
            let version = parent.file_name()?.to_str()?;
            if stable(version) {
                return Some(("Homebrew", version.into()));
            }
        }
    }
    let npm = if parent.ends_with("@openai/codex") {
        Some(parent.to_path_buf())
    } else if path
        .extension()
        .is_some_and(|ext| ext == "cmd" || ext == "ps1")
    {
        Some(path.parent()?.join("node_modules/@openai/codex"))
    } else {
        None
    };
    if let Some(root) = npm {
        let meta = root.join("package.json");
        if meta
            .metadata()
            .is_ok_and(|m| m.is_file() && m.len() <= 128 * 1024)
            && let Some(version) = fs::read(meta).ok().and_then(|b| package(&b))
        {
            return Some(("npm", version));
        }
    }
    Some(("本机命令", String::new()))
}

#[derive(Debug, PartialEq, Eq)]
struct Installed {
    path: PathBuf,
    source: &'static str,
    version: String,
}

fn local(dirs: Vec<PathBuf>) -> Option<Installed> {
    #[cfg(windows)]
    let names = ["codex.exe", "codex.cmd", "codex.ps1"];
    #[cfg(not(windows))]
    let names = ["codex"];
    let mut seen = std::collections::HashSet::new();
    for dir in dirs {
        if !dir.is_absolute() || !seen.insert(dir.clone()) {
            continue;
        }
        for name in names {
            let path = dir.join(name);
            if path.is_file()
                && let Some((source, version)) = installation(&path)
            {
                return Some(Installed {
                    path,
                    source,
                    version,
                });
            }
        }
    }
    None
}

fn channel_version(source: &str) -> Result<String, String> {
    let version = match source {
        "npm" => package(&get(NPM)?),
        "Homebrew" => {
            // Read the official cask as text only; never evaluate downloaded Ruby.
            let bytes = get(BREW)?;
            std::str::from_utf8(&bytes)
                .ok()
                .and_then(managers::cask_version)
        }
        _ => Some(archive::latest()?.version),
    };
    version
        .filter(|v| stable(v))
        .ok_or_else(|| "无法核实 Codex CLI 稳定版".into())
}

pub(super) fn inspect(online: bool) -> Report {
    let (source, version) = local(search_dirs())
        .map(|i| (i.source, i.version))
        .unwrap_or_default();
    let status = if source.is_empty() {
        "未检测到"
    } else if version.is_empty() {
        "版本未知"
    } else {
        "已安装"
    };
    if !online {
        let detail = if source.is_empty() {
            "仅检查独立安装的命令行工具"
        } else if version.is_empty() {
            "找到了命令，但没有可核实的版本信息"
        } else {
            source
        };
        let report = Report::new(version, status, detail, Tone::Normal);
        return if source.is_empty() {
            report.action(Action::Install)
        } else {
            report
        };
    }
    let Ok(latest) = channel_version(source) else {
        let report = Report::new(
            version,
            status,
            "未能获取 Codex CLI 的最新稳定版，请稍后再试",
            Tone::Attention,
        );
        return if source.is_empty() {
            report.action(Action::Install)
        } else {
            report
        };
    };
    if source.is_empty() {
        return Report::new("", status, format!("官方独立版 {latest}"), Tone::Normal)
            .action(Action::Install);
    }
    if !stable(&version) {
        return Report::new(
            version,
            status,
            "无法核实命令来源或版本，请从原渠道更新",
            Tone::Attention,
        );
    }
    match newer(&version, &latest) {
        Some(true) => Report::update(&version, &latest, source),
        Some(false) => Report::new(version, "未发现更新", source, Tone::Good),
        None => Report::new(
            version,
            status,
            format!("官方稳定版 {latest}"),
            Tone::Normal,
        ),
    }
}

pub(super) fn prepare(
    action: Action,
    file: Option<&Path>,
    progress: &Progress,
) -> Result<Plan, String> {
    let installed = local(search_dirs());
    let current = match (action, &installed) {
        (Action::Install, None) => None,
        (Action::Update, Some(found)) if stable(&found.version) => Some(found),
        _ => return Err("安装状态或来源已变化，请重新检查 Codex CLI".into()),
    };
    if let Some(found) = current
        && found.source != "独立安装"
    {
        if file.is_some() {
            return Err("此命令由包管理器维护，请从原渠道更新，不能覆盖安装独立包。".into());
        }
        let latest = channel_version(found.source)?;
        if newer(&found.version, &latest) != Some(true) {
            return Err("当前安装渠道没有可用更新。".into());
        }
        let (program, args) = managers::command(found, &latest)?;
        return Ok(Plan::new(
            action,
            &latest,
            format!("通过 {} 更新 Codex CLI", found.source),
            format!(
                "当前版本 {}，渠道版本 {latest}。\n将通过 {} 更新现有安装。",
                found.version,
                program.display()
            ),
            PlanKind::Command { program, args },
        ));
    }
    archive::prepare(action, file, progress, installed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skip_bundled_app_and_find_the_active_standalone_release() {
        let temp = tempfile::tempdir().unwrap();
        let app = temp.path().join("app/resources/codex-cli");
        let cli = temp.path().join(format!(
            "standalone/releases/0.108.2-{}/bin",
            archive::target().unwrap()
        ));
        for dir in [&app, &cli] {
            fs::create_dir_all(dir).unwrap();
            fs::write(
                dir.join(if cfg!(windows) { "codex.exe" } else { "codex" }),
                b"fixture",
            )
            .unwrap();
        }
        assert!(local(vec![app.clone()]).is_none());
        let installed = local(vec![app, cli]).unwrap();
        assert_eq!(
            (installed.source, installed.version.as_str()),
            ("独立安装", "0.108.2")
        );
    }

    #[test]
    fn npm_version_belongs_to_the_command_and_the_expected_package() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("node_modules/@openai/codex");
        let script = root.join("bin/codex.js");
        fs::create_dir_all(root.join("bin")).unwrap();
        fs::write(&script, b"fixture").unwrap();
        let manifest = root.join("package.json");
        fs::write(&manifest, r#"{"name":"codex","version":"10.0.0"}"#).unwrap();
        assert_eq!(installation(&script).unwrap().1, "");
        fs::write(&manifest, r#"{"name":"@openai/codex","version":"0.101.0"}"#).unwrap();
        assert_eq!(installation(&script), Some(("npm", "0.101.0".into())));
    }
}
