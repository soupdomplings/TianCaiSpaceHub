//! Activate a verified release through the official standalone layout.
//! Only switch the managed "current" link. Unix command directories are shared.
use super::{Installed, Path, PathBuf, env, fs};
use crate::desktop::transaction::reject_links;
use anyhow::{Context, Result, ensure};

pub(in crate::gui::client_management::cli) struct Layout {
    pub(in crate::gui::client_management::cli) root: PathBuf,
    pub(in crate::gui::client_management::cli) bin: PathBuf,
}

impl Layout {
    pub(in crate::gui::client_management::cli) fn current() -> Result<Self> {
        let home = env::var_os("CODEX_HOME")
            .map(PathBuf::from)
            .or_else(|| env::home_dir().map(|p| p.join(".codex")))
            .context("无法确定 Codex CLI 数据目录")?;
        let bin = env::var_os("CODEX_INSTALL_DIR")
            .map(PathBuf::from)
            .or_else(|| {
                #[cfg(windows)]
                {
                    env::var_os("LOCALAPPDATA")
                        .map(|p| PathBuf::from(p).join("Programs/OpenAI/Codex/bin"))
                }
                #[cfg(unix)]
                {
                    env::home_dir().map(|p| p.join(".local/bin"))
                }
            })
            .context("无法确定 Codex CLI 命令目录")?;
        let root = home.join("packages/standalone");
        for path in [&root, &bin] {
            ensure!(
                path.is_absolute()
                    && !path
                        .components()
                        .any(|c| c == std::path::Component::ParentDir),
                "Codex CLI 安装目录必须是完整路径"
            );
        }
        Ok(Self { root, bin })
    }

    fn command_links(&self) -> Vec<(PathBuf, PathBuf)> {
        let target = self.root.join("current/bin");
        #[cfg(windows)]
        {
            vec![(self.bin.clone(), target)]
        }
        #[cfg(unix)]
        {
            ["codex", "codex-code-mode-host"]
                .into_iter()
                .map(|name| (self.bin.join(name), target.join(name)))
                .collect()
        }
    }

    pub(super) fn check(&self, installed: Option<&Installed>) -> Result<()> {
        let current = self.root.join("current");
        let releases = self.root.join("releases");
        reject_links(&releases)?;
        if let Some(found) = installed {
            let expected = releases.join(format!(
                "{}-{}",
                found.version,
                super::target().context("此架构没有独立包")?
            ));
            reject_links(&expected)?;
            let selected = expected.canonicalize().context("找不到当前独立安装目录")?;
            ensure!(
                found.source == "独立安装"
                    && fs::read_link(&current).is_ok()
                    && current.canonicalize()? == selected
                    && found.path.canonicalize()?.starts_with(&selected),
                "命令与当前独立安装不一致，请检查原安装位置。"
            );
        } else {
            ensure!(missing(&current)?, "当前版本入口已存在，无法确认其归属。");
        }
        for (link, target) in self.command_links() {
            reject_links(link.parent().context("无法确定命令目录")?)?;
            if !missing(&link)? {
                let dest = fs::read_link(&link).context("命令位置已被占用，未覆盖原文件。")?;
                let actual = link.parent().unwrap().join(dest);
                ensure!(
                    installed.is_some()
                        && (actual == target
                            || (cfg!(unix)
                                && target.ends_with("bin/codex")
                                && actual == current.join("codex"))
                            || (cfg!(windows)
                                && actual.canonicalize()? == target.canonicalize()?)),
                    "命令位置不属于当前独立安装。"
                );
            }
        }
        Ok(())
    }

    pub(super) fn path_message(&self) -> String {
        if env::split_paths(&env::var_os("PATH").unwrap_or_default()).any(|p| p == self.bin) {
            "更新后请重新打开终端。".to_owned()
        } else {
            "如需在终端使用 codex，请将命令目录加入当前用户的 PATH。".to_owned()
        }
    }

    pub(super) fn install(
        &self,
        input: fs::File,
        version: &str,
        installed: Option<&Installed>,
    ) -> Result<String> {
        let target = super::target().context("本机没有受支持的 Codex CLI 架构")?;
        self.check(installed)?;
        let releases = self.root.join("releases");
        fs::create_dir_all(&releases)?;
        let lock = self.root.join("install.lock");
        reject_links(&lock)?;
        let mut options = fs::File::options();
        #[cfg(windows)]
        {
            use std::os::windows::fs::OpenOptionsExt;
            options.share_mode(0);
        }
        let guard = options
            .create(true)
            .write(true)
            .truncate(false)
            .open(lock)
            .context("无法锁定安装目录，请稍后再试。")?;
        guard.try_lock().context("另一个 Codex 安装正在进行。")?;
        ensure!(
            missing(&self.root.join("install.lock.d"))?,
            "另一个 Codex 安装正在进行。"
        );
        let release = releases.join(format!("{version}-{target}"));
        ensure!(missing(&release)?, "目标版本目录已存在，请检查原安装。");
        let staging = tempfile::tempdir_in(&releases)?;
        super::unpack(input, staging.path(), version, target)?;
        self.check(installed)?;
        fs::rename(staging.path(), &release)?;
        if let Err(error) = self.select(&release, installed.is_some()) {
            // Retract only the new directory we just created. Never recurse
            // through an old command directory or a junction.
            if self.root.join("current").canonicalize().ok() != release.canonicalize().ok() {
                let _ = fs::rename(&release, staging.path());
            }
            return Err(error);
        }
        Ok(format!(
            "已安装 Codex CLI {version}。命令目录：{}。{}",
            self.bin.display(),
            self.path_message()
        ))
    }

    fn select(&self, release: &Path, updating: bool) -> Result<()> {
        let current = self.root.join("current");
        let work = tempfile::tempdir_in(&self.root)?;
        let new = work.path().join("new");
        let previous = work.path().join("previous");
        create_link(&new, release)?;
        if updating {
            fs::rename(&current, &previous).context("无法切换当前版本，请关闭正在使用的终端。")?;
        }
        let mut added = Vec::new();
        let mut switched = false;
        let result = (|| -> Result<()> {
            fs::rename(&new, &current)?;
            switched = true;
            for (link, target) in self.command_links() {
                if missing(&link)? {
                    fs::create_dir_all(link.parent().context("命令路径无效")?)?;
                    create_link(&link, &target)?;
                    added.push(link.clone());
                }
                ensure!(
                    link.canonicalize()? == target.canonicalize()?,
                    "命令入口与目标版本不一致。"
                );
            }
            Ok(())
        })();
        if result.is_err() {
            for link in added {
                let _ = remove_link(&link);
            }
            if switched {
                remove_link(&current)?;
            }
            if updating {
                fs::rename(&previous, &current).context("请检查旧版命令入口。")?;
            }
        } else if updating {
            let _ = remove_link(&previous);
        }
        result
    }
}

fn missing(path: &Path) -> std::io::Result<bool> {
    match path.symlink_metadata() {
        Ok(_) => Ok(false),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(true),
        Err(e) => Err(e),
    }
}

fn remove_link(link: &Path) -> std::io::Result<()> {
    fs::read_link(link)?;
    #[cfg(windows)]
    {
        fs::remove_dir(link)
    }
    #[cfg(unix)]
    {
        fs::remove_file(link)
    }
}

#[cfg(unix)]
fn create_link(link: &Path, target: &Path) -> Result<()> {
    std::os::unix::fs::symlink(target, link)?;
    Ok(())
}

#[cfg(windows)]
fn create_link(link: &Path, target: &Path) -> Result<()> {
    use std::os::windows::process::CommandExt;
    let powershell = env::var_os("SystemRoot")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .context("无法读取系统路径")?
        .join("System32/WindowsPowerShell/v1.0/powershell.exe");
    let status=std::process::Command::new(powershell).creation_flags(0x08000000)
        .args(["-NoProfile","-NonInteractive","-Command",
            "$ErrorActionPreference='Stop'; New-Item -ItemType Junction -Path $env:HUB_CLI_LINK -Target $env:HUB_CLI_DEST | Out-Null"])
        .env("HUB_CLI_LINK",link).env("HUB_CLI_DEST",target)
        .stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).status()?;
    ensure!(
        status.success() && fs::read_link(link).is_ok(),
        "无法创建 Windows 命令入口，请检查目录权限。"
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn updates_the_visible_path_but_preserves_unmanaged_commands() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let layout = Layout {
            root: temp.path().join("packages/standalone"),
            bin: temp.path().join("my tools/bin"),
        };
        let setup = |v: &str| -> Result<PathBuf> {
            let path = layout
                .root
                .join(format!("releases/{v}-{}", super::super::target().unwrap()));
            fs::create_dir_all(path.join("bin"))?;
            for name in ["codex", "codex-code-mode-host"] {
                fs::write(
                    path.join("bin")
                        .join(format!("{name}{}", env::consts::EXE_SUFFIX)),
                    v,
                )?;
            }
            Ok(path)
        };
        let first = setup("0.1.0")?;
        let second = setup("0.2.0")?;
        let entry = layout.bin.join(format!("codex{}", env::consts::EXE_SUFFIX));
        let other = layout.bin.join("unrelated");
        #[cfg(unix)]
        {
            fs::create_dir_all(&layout.bin)?;
            fs::write(&other, b"keep")?;
        }
        layout.check(None)?;
        layout.select(&first, false)?;
        let found = Installed {
            version: "0.1.0".into(),
            source: "独立安装",
            path: entry.clone(),
        };
        layout.check(Some(&found))?;
        assert_eq!(fs::read_to_string(&entry)?, "0.1.0");
        let incomplete = layout.root.join("releases/incomplete");
        fs::create_dir(&incomplete)?;
        assert!(layout.select(&incomplete, true).is_err());
        assert_eq!(fs::read_to_string(&entry)?, "0.1.0");
        layout.select(&second, true)?;
        assert_eq!(fs::read_to_string(&entry)?, "0.2.0");
        assert!(layout.check(Some(&found)).is_err());
        #[cfg(unix)]
        assert_eq!(fs::read_to_string(other)?, "keep");
        #[cfg(windows)]
        {
            remove_link(&layout.bin)?;
            fs::create_dir(&layout.bin)?;
            fs::write(&other, b"keep")?;
            assert!(
                layout
                    .check(Some(&Installed {
                        version: "0.2.0".into(),
                        source: "独立安装",
                        path: layout.root.join("current/bin/codex.exe")
                    }))
                    .is_err()
            );
            assert_eq!(fs::read_to_string(other)?, "keep");
        }
        Ok(())
    }
}
