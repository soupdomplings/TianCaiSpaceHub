//! Upgrade only the active global installation. A project-local npm dependency,
//! a lookalike command or a different package manager must never be overwritten.
use super::{Installed, Path, PathBuf, env, stable};
#[cfg(any(windows, test))]
use std::fs;

pub(super) fn cask_version(text: &str) -> Option<String> {
    if !text.starts_with("cask \"codex\" do")
        || !text.contains("https://github.com/openai/codex/releases/download/rust-v")
    {
        return None;
    }
    let value = text
        .lines()
        .find_map(|line| line.trim().strip_prefix("version \"")?.strip_suffix('"'))?;
    stable(value).then(|| value.to_owned())
}

pub(super) fn command(found: &Installed, latest: &str) -> Result<(PathBuf, Vec<String>), String> {
    if !stable(latest) || !found.path.is_absolute() {
        return Err("Codex CLI 的更新版本或安装位置无效。".into());
    }
    match found.source {
        "npm" => npm(&found.path, latest),
        #[cfg(unix)]
        "Homebrew" => {
            let resolved = found.path.canonicalize().ok();
            for prefix in ["/opt/homebrew", "/usr/local", "/home/linuxbrew/.linuxbrew"] {
                let base = Path::new(prefix);
                let root = base.join("Caskroom/codex").join(&found.version);
                let brew = base.join("bin/brew");
                if resolved
                    .as_ref()
                    .is_some_and(|path| path.starts_with(&root))
                    && brew.is_file()
                {
                    return Ok((
                        brew,
                        vec!["upgrade".into(), "--cask".into(), "codex".into()],
                    ));
                }
            }
            Err("无法确认原 Homebrew 安装位置，请在终端使用 brew upgrade --cask codex。".into())
        }
        _ => Err("无法确认原安装渠道，请使用原工具更新。".into()),
    }
}

const NPM_HELP: &str =
    "无法确认全局 npm 安装位置，请在原终端运行 npm install -g @openai/codex@latest。";

#[cfg(windows)]
fn npm_source(path: &Path) -> Option<(PathBuf, PathBuf, PathBuf)> {
    // npm on Windows creates .cmd and .ps1 shims next to the global node_modules.
    // Read the shim only to verify its destination. Invoke the bundled npm CLI
    // through its absolute node.exe, never through cmd, PowerShell, or PATH.
    let prefix = PathBuf::from(env::var_os("APPDATA")?).join("npm");
    if !prefix.is_absolute()
        || path.parent()? != prefix
        || !matches!(path.extension()?.to_str()?, "cmd" | "ps1")
    {
        return None;
    }
    let script = prefix.join("node_modules/@openai/codex/bin/codex.js");
    if !script.is_file()
        || path.symlink_metadata().ok()?.len() > 16 * 1024
        || !fs::read_to_string(path)
            .ok()?
            .replace('\\', "/")
            .contains("node_modules/@openai/codex/bin/codex.js")
    {
        return None;
    }
    let node = PathBuf::from(env::var_os("ProgramFiles")?).join("nodejs");
    Some((
        prefix,
        node.join("node.exe"),
        node.join("node_modules/npm/bin/npm-cli.js"),
    ))
}

#[cfg(unix)]
fn npm_source(path: &Path) -> Option<(PathBuf, PathBuf, PathBuf)> {
    let resolved = path.canonicalize().ok()?;
    if !resolved.ends_with("lib/node_modules/@openai/codex/bin/codex.js") {
        return None;
    }
    let prefix = resolved.ancestors().nth(6)?.to_owned();
    let mut roots: Vec<PathBuf> = ["/usr", "/usr/local", "/opt/homebrew"]
        .map(PathBuf::from)
        .into();
    if let Some(home) = env::home_dir() {
        if prefix.parent() == Some(home.join(".nvm/versions/node").as_path())
            && prefix
                .file_name()?
                .to_str()?
                .strip_prefix('v')
                .is_some_and(stable)
        {
            roots.insert(0, prefix.clone());
        } else if !(prefix == home.join(".local")
            || prefix == home.join(".npm-global")
            || roots.contains(&prefix))
        {
            return None;
        }
    } else if !roots.contains(&prefix) {
        return None;
    }
    roots.sort_by_key(|root| *root != prefix);
    for root in roots {
        let node = root.join("bin/node");
        let npm = root.join("bin/npm");
        if !node.is_file() || !npm.is_file() {
            continue;
        }
        let cli = npm.canonicalize().ok()?;
        if cli.starts_with(&root) && cli.ends_with("npm/bin/npm-cli.js") {
            return Some((prefix, node, cli));
        }
    }
    None
}

fn npm(path: &Path, latest: &str) -> Result<(PathBuf, Vec<String>), String> {
    let (prefix, node, cli) = npm_source(path).ok_or(NPM_HELP)?;
    if !node.is_absolute() || !node.is_file() || !cli.is_file() {
        return Err(NPM_HELP.into());
    }
    Ok((
        node,
        vec![
            cli.to_str().ok_or(NPM_HELP)?.into(),
            "install".into(),
            "--global".into(),
            format!("--prefix={}", prefix.to_str().ok_or(NPM_HELP)?),
            "--registry=https://registry.npmjs.org/".into(),
            "--@openai:registry=https://registry.npmjs.org/".into(),
            "--ignore-scripts".into(),
            "--include=optional".into(),
            "--no-audit".into(),
            "--no-fund".into(),
            format!("@openai/codex@{latest}"),
        ],
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cask_version_must_belong_to_openai_and_be_stable() {
        let cask = "cask \"codex\" do\n  version \"0.178.0\"\n  url \"https://github.com/openai/codex/releases/download/rust-v...\"";
        assert_eq!(cask_version(cask).as_deref(), Some("0.178.0"));
        assert!(cask_version(&cask.replace("openai", "fork")).is_none());
        assert!(cask_version(&cask.replace("0.178.0", "0.178.0-rc")).is_none());
    }

    #[test]
    fn never_invokes_a_manager_from_a_project_or_a_version_with_options() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("node_modules/@openai/codex/bin/codex.js");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, b"fixture").unwrap();
        for source in ["npm", "Homebrew", "本机命令"] {
            let found = Installed {
                path: path.clone(),
                source,
                version: "0.1.0".into(),
            };
            assert!(command(&found, "0.2.0").is_err());
            assert!(command(&found, "0.2.0 --force").is_err());
        }
    }
}
