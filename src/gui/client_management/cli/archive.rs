//! Only OpenAI's complete, architecture-specific CLI archives. No shell
//! installers, embedded desktop binaries or user-provided checksum files.
use super::{
    Action, Installed, Path, PathBuf, Plan, PlanKind, Progress, env, fs, get, newer, stable,
};
use anyhow::{Context, Result, ensure};
use serde_json::Value;
use std::{collections::HashSet, io::Read, sync::Mutex};
use tempfile::TempPath;

#[path = "activate.rs"]
mod activate;
pub(super) use activate::Layout;

const API: &str = "https://api.github.com/repos/openai/codex/releases/latest";
const DOWNLOAD: &str = "https://github.com/openai/codex/releases/download";
const MAX_SIZE: u64 = 384 * 1024 * 1024;
const BAD_RELEASE: &str = "无法核实与本机匹配的 Codex CLI 官方完整包。";

pub(super) fn target() -> Option<&'static str> {
    match (env::consts::OS, env::consts::ARCH) {
        ("windows", "x86_64") => Some("x86_64-pc-windows-msvc"),
        ("windows", "aarch64") => Some("aarch64-pc-windows-msvc"),
        ("macos", "x86_64") => Some("x86_64-apple-darwin"),
        ("macos", "aarch64") => Some("aarch64-apple-darwin"),
        ("linux", "x86_64") => Some("x86_64-unknown-linux-musl"),
        ("linux", "aarch64") => Some("aarch64-unknown-linux-musl"),
        _ => None,
    }
}

// The six SHA-256 digests published by OpenAI for the complete gzip packages
// at github.com/openai/codex/releases/tag/rust-v0.179.0. This makes a first
// install possible entirely offline; other versions require trusted metadata.
const OFFLINE_VERSION: &str = "0.179.0";
fn offline_digest(target: &str) -> Option<&'static str> {
    Some(match target {
        "x86_64-pc-windows-msvc" => {
            "8de841b1c6a3615a95f573ea20825d8b1f7f3c545a8dc6ebc5c1e0fcb0c1cf16"
        }
        "aarch64-pc-windows-msvc" => {
            "0e5247554fdec87255c6c3d660e9f73ed5ed2d5728480d93fc808a7c3778ce6c"
        }
        "x86_64-apple-darwin" => "5010d99ff76640592280ef1a9af4b784ea7dd035baddca03894bc32892c03f61",
        "aarch64-apple-darwin" => {
            "f5ddaf7d46079c0129c96a7f338aaa45720dc01ff0c27354c211e7beeecc9333"
        }
        "x86_64-unknown-linux-musl" => {
            "415bdd1152999b6d54c36986fb8f0b6fcf0ed6dfd1fdeab6f3137273cf1eb3cf"
        }
        "aarch64-unknown-linux-musl" => {
            "2e03124a73bd05e332fca1d82beccdcdc05890ec3629fba919aa4044bec7d179"
        }
        _ => return None,
    })
}

pub(super) struct Release {
    pub(super) version: String,
    url: String,
    sha256: String,
    size: u64,
}
static CHECKED: Mutex<Option<(String, String)>> = Mutex::new(None);

fn parse_release(data: &[u8], target: &str) -> Option<Release> {
    let release: Value = serde_json::from_slice(data).ok()?;
    let tag = release["tag_name"].as_str()?;
    let version = tag.strip_prefix("rust-v")?;
    if !stable(version) || release["draft"] != false || release["prerelease"] != false {
        return None;
    }
    let name = format!("codex-package-{target}.tar.gz");
    let asset = release["assets"]
        .as_array()?
        .iter()
        .find(|a| a["name"] == name)?;
    let url = format!("{DOWNLOAD}/{tag}/{name}");
    let digest = asset["digest"].as_str()?.strip_prefix("sha256:")?;
    let size = asset["size"].as_u64()?;
    (asset["state"] == "uploaded"
        && asset["browser_download_url"] == url
        && (1..=MAX_SIZE).contains(&size)
        && digest.len() == 64
        && digest.bytes().all(|b| b.is_ascii_hexdigit()))
    .then(|| Release {
        version: version.to_owned(),
        url,
        sha256: digest.to_ascii_lowercase(),
        size,
    })
}

pub(super) fn latest() -> Result<Release, String> {
    let release = parse_release(&get(API)?, target().ok_or(BAD_RELEASE)?).ok_or(BAD_RELEASE)?;
    if let Ok(mut last) = CHECKED.lock() {
        *last = Some((release.sha256.clone(), release.version.clone()));
    }
    Ok(release)
}

fn imported_version(digest: &str) -> Result<String, String> {
    if target().and_then(offline_digest) == Some(digest) {
        return Ok(OFFLINE_VERSION.into());
    }
    if let Ok(last) = CHECKED.lock()
        && let Some((hash, version)) = last.as_ref()
        && hash == digest
    {
        return Ok(version.clone());
    }
    let release = latest().map_err(|_| {
        format!("未能在线核验安装包。离线可用本机架构的官方 {OFFLINE_VERSION} 完整包，或本次已检查的版本。")
    })?;
    if release.sha256 != digest {
        return Err("文件与官方完整包不符。请选择本机架构的稳定版 codex-package-*.tar.gz。".into());
    }
    Ok(release.version)
}

pub(in crate::gui::client_management) struct Archive {
    input: fs::File,
    _temp: TempPath,
    layout: Layout,
    version: String,
    installed: Option<Installed>,
}

fn check_version(current: Option<&Installed>, version: &str) -> Result<(), String> {
    if current.is_some_and(|i| newer(&i.version, version) != Some(true)) {
        return Err("所选 Codex CLI 版本不高于当前版本，未覆盖原安装。".into());
    }
    Ok(())
}

pub(super) fn prepare(
    action: Action,
    file: Option<&Path>,
    progress: &Progress,
    installed: Option<Installed>,
) -> Result<Plan, String> {
    let layout = Layout::current().map_err(|e| e.to_string())?;
    layout
        .check(installed.as_ref())
        .map_err(|e| e.to_string())?;
    progress.stage("正在核对 Codex CLI 安装包…");
    let (temp, version) = if let Some(path) = file {
        if !path.is_absolute()
            || !path.file_name().is_some_and(|s| {
                s.to_string_lossy()
                    .to_ascii_lowercase()
                    .ends_with(".tar.gz")
            })
            || !path
                .symlink_metadata()
                .is_ok_and(|m| m.is_file() && (1..=MAX_SIZE).contains(&m.len()))
        {
            return Err("请选择本机架构的 Codex CLI 官方完整包（.tar.gz）。".into());
        }
        let (temp, digest) = progress.stage_local(path, ".tar.gz")?;
        let version = imported_version(&digest)?;
        check_version(installed.as_ref(), &version)?;
        (temp, version)
    } else {
        let release = latest()?;
        check_version(installed.as_ref(), &release.version)?;
        let temp = progress.download(
            &release.url,
            ".tar.gz",
            Some(release.size),
            Some(&release.sha256),
        )?;
        (temp, release.version)
    };
    if progress.cancelled() {
        return Err("已取消准备 Codex CLI。".into());
    }
    // Retain the verified file, not a path that is reopened after the dialog.
    let mut options = fs::File::options();
    options.read(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        options.share_mode(1);
    }
    let input = options
        .open(&temp)
        .map_err(|_| "无法保留已核验的安装包。")?;
    let detail = format!(
        "官方独立版 · 已核对 SHA-256\n安装目录：{}\n命令目录：{}\n{}",
        layout.root.display(),
        layout.bin.display(),
        layout.path_message()
    );
    Ok(Plan::new(
        action,
        version.clone(),
        format!("{} Codex CLI {version}", action.label()),
        detail,
        PlanKind::Archive(Archive {
            input,
            _temp: temp,
            layout,
            version,
            installed,
        }),
    ))
}

impl Archive {
    pub(in crate::gui::client_management) fn apply(self) -> Result<String, String> {
        self.layout
            .install(self.input, &self.version, self.installed.as_ref())
            .map_err(|e| e.to_string())
    }
}

// No package-supplied paths are passed to a general-purpose tar extractor.
// Permit only the complete CLI layout published in OpenAI's build scripts.
fn unpack(input: impl Read, directory: &Path, version: &str, target: &str) -> Result<()> {
    let mut archive = tar::Archive::new(flate2::read::GzDecoder::new(input));
    let suffix = if target.contains("-windows-") {
        ".exe"
    } else {
        ""
    };
    let entrypoint = format!("bin/codex{suffix}");
    let executor = format!("bin/codex-exec-server{suffix}");
    let mut required = vec![
        "codex-package.json".to_owned(),
        entrypoint.clone(),
        executor.clone(),
        format!("bin/codex-code-mode-host{suffix}"),
        format!("codex-path/rg{suffix}"),
    ];
    if !suffix.is_empty() {
        required.extend([
            "codex-resources/codex-command-runner.exe".into(),
            "codex-resources/codex-windows-sandbox-setup.exe".into(),
        ]);
    }
    let mut files = HashSet::new();
    let mut total = 0u64;
    for dir in ["bin", "codex-path", "codex-resources"] {
        fs::create_dir(directory.join(dir))?;
    }
    for entry in archive.entries()? {
        let mut entry = entry?;
        let name = entry
            .path()?
            .to_str()
            .context("Codex CLI 安装包文件名无效")?
            .to_owned();
        let kind = entry.header().entry_type();
        if kind.is_dir()
            && matches!(
                name.trim_end_matches('/'),
                "bin" | "codex-path" | "codex-resources"
            )
        {
            continue;
        }
        ensure!(
            kind.is_file()
                && (required.contains(&name)
                    || (target.contains("-linux-") && name == "codex-resources/bwrap"))
                && files.insert(name.clone()),
            "安装包存在不支持的文件、链接或重复项。"
        );
        total = total
            .checked_add(entry.size())
            .context("Codex CLI 安装包容量异常")?;
        ensure!(
            entry.size() > 0
                && total <= 1536 * 1024 * 1024
                && (name != "codex-package.json" || entry.size() <= 64 * 1024),
            "Codex CLI 安装包容量异常。"
        );
        let mut output = fs::File::create_new(directory.join(&name))?;
        ensure!(
            std::io::copy(&mut entry, &mut output)? == entry.size(),
            "归档中的程序不完整。"
        );
        #[cfg(unix)]
        if name != "codex-package.json" {
            use std::os::unix::fs::PermissionsExt;
            output.set_permissions(fs::Permissions::from_mode(0o755))?;
        }
    }
    ensure!(
        required.iter().all(|name| files.contains(name)),
        "Codex CLI 完整包缺少必要组件。"
    );
    let manifest: Value = serde_json::from_slice(&fs::read(directory.join("codex-package.json"))?)?;
    ensure!(
        manifest["layoutVersion"] == 1
            && manifest["target"] == target
            && manifest["variant"] == "codex"
            && manifest["version"] == version
            && manifest["entrypoint"] == entrypoint
            && manifest["execServer"] == executor
            && manifest["resourcesDir"] == "codex-resources"
            && manifest["pathDir"] == "codex-path",
        "Codex CLI 包的版本、布局或架构不匹配。"
    );
    #[cfg(unix)]
    std::os::unix::fs::symlink("bin/codex", directory.join("codex"))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn github_package_must_be_the_official_stable_asset_for_this_processor() {
        let target = "x86_64-pc-windows-msvc";
        let file = format!("codex-package-{target}.tar.gz");
        let mut release = serde_json::json!({
            "tag_name":"rust-v0.179.0", "draft":false, "prerelease":false,
            "assets":[{"name":file,"state":"uploaded","size":500,
                "browser_download_url":format!("{DOWNLOAD}/rust-v0.179.0/{file}"),
                "digest":format!("sha256:{}",offline_digest(target).unwrap())}]
        });
        let parse = |value: &Value, t: &str| parse_release(value.to_string().as_bytes(), t);
        assert_eq!(parse(&release, target).unwrap().version, "0.179.0");
        assert!(parse(&release, "aarch64-pc-windows-msvc").is_none());
        release["prerelease"] = true.into();
        assert!(parse(&release, target).is_none());
        release["prerelease"] = false.into();
        release["assets"][0]["browser_download_url"] = "https://example.invalid/codex".into();
        assert!(parse(&release, target).is_none());
    }

    #[test]
    fn verifies_archive_layout_before_exposing_an_entry_point() -> Result<()> {
        let target = "x86_64-unknown-linux-musl";
        let manifest=serde_json::json!({"layoutVersion":1,"target":target,
            "variant":"codex","version":"0.1.0","entrypoint":"bin/codex",
            "execServer":"bin/codex-exec-server","resourcesDir":"codex-resources","pathDir":"codex-path"}).to_string();
        for extra in [None, Some("bin/untrusted"), Some("bin/codex")] {
            let mut tar = tar::Builder::new(flate2::write::GzEncoder::new(
                Vec::new(),
                flate2::Compression::fast(),
            ));
            for path in [
                "codex-package.json",
                "bin/codex",
                "bin/codex-code-mode-host",
                "bin/codex-exec-server",
                "codex-path/rg",
            ]
            .into_iter()
            .chain(extra)
            {
                let bytes = if path == "codex-package.json" {
                    manifest.as_bytes()
                } else {
                    b"fixture"
                };
                let mut header = tar::Header::new_gnu();
                header.set_size(bytes.len() as u64);
                header.set_mode(0o644);
                header.set_cksum();
                tar.append_data(&mut header, path, bytes)?;
            }
            let bytes = tar.into_inner()?.finish()?;
            let temp = tempfile::tempdir()?;
            let result = unpack(bytes.as_slice(), temp.path(), "0.1.0", target);
            if extra.is_none() {
                result?;
            } else {
                assert!(result.is_err());
            }
            assert!(!temp.path().join("bin/untrusted").exists());
        }
        Ok(())
    }
}
