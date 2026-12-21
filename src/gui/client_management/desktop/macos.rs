//! Stage a signed application beside its destination, or reveal it in Finder.
#[cfg(target_os = "macos")]
use super::super::Execution;
#[cfg(target_os = "macos")]
use super::{Action, Installed, Plan, PlanKind, Progress, check_version, local_install, run};
use std::path::{Path, PathBuf};

// Same full DMG endpoints and signing requirement as OpenAI's desktop_app/mac.rs.
fn release(arch: &str) -> Option<(&'static str, &'static str)> {
    match arch {
        "aarch64" => Some((
            "arm64",
            "https://persistent.oaistatic.com/codex-app-prod/Codex.dmg",
        )),
        "x86_64" => Some((
            "x86_64",
            "https://persistent.oaistatic.com/codex-app-prod/Codex-latest-x64.dmg",
        )),
        _ => None,
    }
}

#[cfg(target_os = "macos")]
pub(super) fn info(plist: &Path) -> Result<serde_json::Value, ()> {
    let output = run(
        "/usr/bin/plutil",
        &["-convert", "json", "-o", "-", plist.to_str().ok_or(())?],
        2,
    )
    .map_err(|_| ())?;
    if !output.status.success() {
        return Err(());
    }
    serde_json::from_slice(&output.stdout).map_err(|_| ())
}

#[cfg(target_os = "macos")]
pub(in crate::gui::client_management) struct Installer {
    _image: tempfile::TempPath,
    root: PathBuf,
    app: PathBuf,
    handed_off: bool,
    original: Option<(PathBuf, String)>,
}

#[cfg(target_os = "macos")]
impl Drop for Installer {
    fn drop(&mut self) {
        if !self.handed_off
            && let Some(root) = self.root.to_str()
        {
            // Never force an eject or recursively delete a still-attached volume.
            let _ = run("/usr/bin/hdiutil", &["detach", root], 15);
            let _ = std::fs::remove_dir(&self.root);
        }
    }
}

#[cfg(target_os = "macos")]
pub(in crate::gui::client_management) fn prepare(
    _action: Action,
    source: Option<&Path>,
    progress: &Progress,
) -> Result<Plan, String> {
    let (arch, url) = release(std::env::consts::ARCH).ok_or("没有适用的 macOS 安装包。")?;
    let image = if let Some(path) = source {
        if !path
            .extension()
            .is_some_and(|s| s.eq_ignore_ascii_case("dmg"))
        {
            return Err("请选择含 ChatGPT 桌面版的完整 DMG。".into());
        }
        progress.stage_local(path, ".dmg")?.0
    } else {
        progress.download(url, ".dmg", None, None)?
    };
    progress.stage("正在验证 OpenAI 应用签名…");
    let root = tempfile::Builder::new()
        .prefix("ChatGPT-")
        .tempdir()
        .map_err(|_| "无法准备镜像挂载目录")?
        .keep();
    let mut installer = Installer {
        _image: image,
        root,
        app: PathBuf::new(),
        handed_off: false,
        original: None,
    };
    let mount = installer.root.to_str().ok_or("挂载路径无效")?;
    let image = installer._image.to_str().ok_or("安装包路径无效")?;
    let output = run(
        "/usr/bin/hdiutil",
        &[
            "attach",
            "-readonly",
            "-nobrowse",
            "-noautoopen",
            "-mountpoint",
            mount,
            image,
        ],
        90,
    )?;
    if !output.status.success() {
        return Err("无法以只读方式打开 DMG，请检查镜像。".into());
    }
    if progress.cancelled() {
        return Err("已取消".into());
    }
    let mut apps = ["ChatGPT.app", "Codex.app"]
        .into_iter()
        .map(|name| installer.root.join(name))
        .filter(|app| app.is_dir() && !app.is_symlink());
    let app = apps
        .next()
        .ok_or("镜像中没有完整的 ChatGPT 桌面版，请使用官方完整 DMG。")?;
    if apps.next().is_some() {
        return Err("镜像包含多个桌面应用，无法确定安装对象。".into());
    }
    verify(&app)?;
    if progress.cancelled() {
        return Err("已取消".into());
    }
    let meta = info(&app.join("Contents/Info.plist")).map_err(|_| "无法读取应用信息")?;
    let (version, exe) = identity(&meta).ok_or("应用与 ChatGPT 桌面版不符。")?;
    let binary = app.join("Contents/MacOS").join(exe);
    let file = run(
        "/usr/bin/file",
        &["-b", binary.to_str().ok_or("无法读取应用路径")?],
        5,
    )?;
    if !file.status.success() || !native(&String::from_utf8_lossy(&file.stdout), arch) {
        return Err("镜像与本机芯片不兼容。".into());
    }
    let (installed, location) =
        local_install().map_err(|_| "未能核实本机应用版本，请重新检查。")?;
    check_version(&installed, version)?;
    let action = if let Installed::Desktop(old) = installed {
        installer.original = Some((location.ok_or("无法确定原安装位置。")?, old));
        Action::Update
    } else {
        Action::Install
    };
    installer.app = app;
    Ok(Plan::new(
        action,
        version,
        format!("{} ChatGPT {version}", action.label()),
        "已验证 OpenAI 签名。将安装至「应用程序」或更新原位置的应用。",
        PlanKind::Desktop(installer),
    ))
}

#[cfg(target_os = "macos")]
fn verify(app: &Path) -> Result<(), String> {
    let requirement = r#"identifier "com.openai.codex" and anchor apple generic and certificate leaf[subject.OU] = "2DC432GLL2""#;
    let requirement = format!("-R={requirement}");
    let signed = run(
        "/usr/bin/codesign",
        &[
            "--verify",
            "--strict",
            "--deep",
            requirement.as_str(),
            app.to_str().ok_or("无法读取应用路径")?,
        ],
        90,
    )?;
    if !signed.status.success() {
        return Err("应用身份或 OpenAI 开发者签名无效。".into());
    }
    Ok(())
}

fn identity(info: &serde_json::Value) -> Option<(&str, &str)> {
    if info["CFBundleIdentifier"] != "com.openai.codex" {
        return None;
    }
    let executable = info["CFBundleExecutable"].as_str()?;
    if !matches!(executable, "ChatGPT" | "Codex") {
        return None;
    }
    Some((info["CFBundleShortVersionString"].as_str()?, executable))
}

fn native(file: &str, arch: &str) -> bool {
    file.contains("Mach-O")
        && file
            .split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
            .any(|token| token == arch)
}

#[cfg(target_os = "macos")]
fn idle() -> bool {
    let query = r#"ObjC.import('AppKit'); $.NSRunningApplication.runningApplicationsWithBundleIdentifier('com.openai.codex').count.toString()"#;
    run("/usr/bin/osascript", &["-l", "JavaScript", "-e", query], 5)
        .is_ok_and(|out| out.status.success() && out.stdout.trim_ascii() == b"0")
}

#[cfg(target_os = "macos")]
fn replace(staged: &Path, target: &Path, update: bool) -> bool {
    use std::{ffi::CString, os::unix::ffi::OsStrExt};
    let path = |p: &Path| CString::new(p.as_os_str().as_bytes());
    let (Ok(from), Ok(to)) = (path(staged), path(target)) else {
        return false;
    };
    let flag = if update {
        libc::RENAME_SWAP
    } else {
        libc::RENAME_EXCL
    };
    // SAFETY: both C strings outlive renamex_np. New installations must
    // never overwrite a file that appeared while the copy was being made.
    unsafe { libc::renamex_np(from.as_ptr(), to.as_ptr(), flag) == 0 }
}

fn same_install(
    original: &Option<(PathBuf, String)>,
    found: &super::Installed,
    location: Option<&Path>,
) -> bool {
    match (original, found) {
        (None, super::Installed::Missing | super::Installed::Classic) => location.is_none(),
        (Some((path, version)), super::Installed::Desktop(v)) => {
            location == Some(path.as_path()) && v == version
        }
        _ => false,
    }
}

#[cfg(target_os = "macos")]
impl Installer {
    fn install_direct(&self) -> Result<bool, String> {
        let update = self.original.is_some();
        let name = self.app.file_name().ok_or("安装包中的应用名无效。")?;
        let destination = self
            .original
            .as_ref()
            .map(|(path, _)| path.clone())
            .unwrap_or_else(|| Path::new("/Applications").join(name));
        let parent = destination.parent().ok_or("安装目录无效。")?;
        if parent.is_symlink() || destination.is_symlink() {
            return Err("安装位置是链接，请检查原应用。".into());
        }
        if !update && destination.try_exists().map_err(|_| "无法检查安装位置。")? {
            return Err("已有其他同名应用，请先核对「应用程序」目录。".into());
        }
        if update && !idle() {
            return Ok(false);
        }
        // Keep the signed copy on the same volume. When the application
        // directory isn't writable we leave authorization to Finder.
        let Ok(stage) = tempfile::Builder::new()
            .prefix(".hub-chatgpt-")
            .tempdir_in(parent)
        else {
            return Ok(false);
        };
        let copy = stage.path().join(name);
        let copied = run(
            "/usr/bin/ditto",
            &[
                self.app.to_str().ok_or("无法读取应用路径")?,
                copy.to_str().ok_or("安装路径无效")?,
            ],
            180,
        )?;
        if !copied.status.success() {
            return Err("无法复制应用，请检查可用空间及目录权限。".into());
        }
        verify(&copy)?;
        if update {
            verify(&destination)?;
            if !idle() {
                return Ok(false);
            }
        }
        let (found, location) = local_install().map_err(|_| "请先核对现有应用的位置。")?;
        if !same_install(&self.original, &found, location.as_deref())
            || parent.is_symlink()
            || destination.is_symlink()
        {
            return Err("现有应用已变化，请重新检查更新。".into());
        }
        // On success the old bundle is in the private staging directory.
        // Failure leaves the old bundle in place and Finder can take over.
        Ok(replace(&copy, &destination, update))
    }

    pub(in crate::gui::client_management) fn apply(mut self) -> Result<Execution, String> {
        if self.install_direct()? {
            return Ok(Execution::CheckLocal(String::new()));
        }
        let select = run(
            "/usr/bin/open",
            &["-R", self.app.to_str().ok_or("无法读取应用路径")?],
            10,
        )?;
        if !select.status.success() {
            return Err("未能在 Finder 中选中已验证的应用。".into());
        }
        // Finder now owns the mounted image. The staged file can be unlinked;
        // macOS retains its open backing file until the volume is ejected.
        self.handed_off = true;
        Ok(Execution::Finder)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn never_swap_if_the_app_moved_or_another_update_finished_first() {
        use super::super::Installed;
        let path = Path::new("/Applications/ChatGPT.app");
        let original = Some((path.to_path_buf(), "26.1.1".into()));
        let old = Installed::Desktop("26.1.1".into());
        assert!(same_install(&original, &old, Some(path)));
        assert!(!same_install(
            &original,
            &old,
            Some(Path::new("/Applications/Codex.app"))
        ));
        assert!(!same_install(
            &original,
            &Installed::Desktop("26.2.2".into()),
            Some(path)
        ));
        assert!(!same_install(&original, &Installed::Missing, None));
        assert!(!same_install(&None, &old, Some(path)));
    }
    #[test]
    fn mac_dmg_uses_native_architecture_and_unified_app_only() {
        assert!(release("x86_64").unwrap().1.ends_with("-x64.dmg"));
        assert!(release("aarch64").unwrap().1.ends_with("/Codex.dmg"));
        assert!(release("loongarch64").is_none());
        assert!(native("Mach-O 64-bit executable arm64", "arm64"));
        assert!(!native("Mach-O 64-bit executable x86_64", "arm64"));
        let mut plist = serde_json::json!({"CFBundleIdentifier":"com.openai.codex",
            "CFBundleShortVersionString":"26.1.2", "CFBundleExecutable":"ChatGPT"});
        assert_eq!(identity(&plist), Some(("26.1.2", "ChatGPT")));
        plist["CFBundleIdentifier"] = "com.openai.chat".into();
        assert!(identity(&plist).is_none());
    }
}
