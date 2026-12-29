//! Check the unified ChatGPT/Codex app without launching its bundled CLI.
use super::newer;
#[cfg(any(windows, target_os = "macos"))]
use super::{Action, Plan, PlanKind, Progress, Report, Tone, get, run};

#[cfg(windows)]
pub(super) mod history;
#[cfg(any(target_os = "macos", test))]
mod macos;
#[cfg(windows)]
pub(super) mod store;
#[cfg(any(windows, test))]
mod windows;

#[cfg(target_os = "macos")]
pub(super) use macos::{Installer, prepare};
#[cfg(windows)]
pub(super) use windows::{Installer, prepare, prepare_rollback};

fn check_version(installed: &Installed, candidate: &str) -> Result<(), String> {
    if !valid_version(candidate) {
        return Err("无法核实 ChatGPT 安装包版本。".into());
    }
    if let Installed::Desktop(current) = installed {
        match newer(current, candidate) {
            Some(true) => (),
            Some(false) => {
                return Err(format!(
                    "安装包 {candidate} 不高于当前版本 {current}，请选用新版。"
                ));
            }
            None => return Err("无法比较桌面版本，请重新检查。".into()),
        }
    }
    Ok(())
}

#[derive(Debug, Default, PartialEq, Eq)]
enum Installed {
    #[default]
    Missing,
    Classic,
    Desktop(String),
}

impl Installed {
    // Classic can coexist with the unified app. Never compare the two channels.
    fn record(&mut self, id: &str, version: &str) -> Result<(), ()> {
        match id.to_ascii_lowercase().as_str() {
            "openai.codex_2p2nqsd0c76g0" | "com.openai.codex" => {
                if !valid_version(version)
                    || matches!(self, Self::Desktop(v) if v.as_str() != version)
                {
                    return Err(());
                }
                *self = Self::Desktop(version.to_owned());
            }
            "openai.chatgpt-desktop_2p2nqsd0c76g0" | "com.openai.chat"
                if *self == Self::Missing =>
            {
                *self = Self::Classic;
            }
            _ => {}
        }
        Ok(())
    }
}

fn valid_version(version: &str) -> bool {
    matches!(version.split('.').count(), 3 | 4)
        && version
            .split('.')
            .all(|part| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit()))
}

#[cfg(any(windows, target_os = "macos"))]
pub(super) fn inspect(online: bool) -> Report {
    let version = match local() {
        Ok(Installed::Desktop(v)) => v,
        Ok(Installed::Classic) => {
            return Report::new(
                "",
                "仅有旧版",
                "检测到 ChatGPT Classic，可另装含 Codex 的桌面版",
                Tone::Normal,
            )
            .action(Action::Install);
        }
        Ok(Installed::Missing) => {
            return Report::new("", "未检测到", LOCATION, Tone::Normal).action(Action::Install);
        }
        Err(()) => {
            return Report::new(
                "",
                "无法确认",
                "无法读取安装信息，或有多个不同版本",
                Tone::Attention,
            );
        }
    };
    if !online {
        return Report::new(version, "已安装", LOCATION, Tone::Normal);
    }
    let Some((latest, available)) =
        remote().and_then(|latest| newer(&version, &latest).map(|available| (latest, available)))
    else {
        return Report::new(version, "检查未完成", FALLBACK, Tone::Attention);
    };
    if available {
        Report::update(&version, &latest, CHANNEL)
    } else {
        Report::new(version, "未发现更新", LOCATION, Tone::Good)
    }
}

#[cfg(windows)]
const LOCATION: &str = "Microsoft Store · 当前用户";
#[cfg(windows)]
const CHANNEL: &str = "Microsoft Store · 当前用户";
#[cfg(windows)]
const FALLBACK: &str = "未能核实官方版本，请在 Microsoft Store 中检查";

#[cfg(windows)]
fn local() -> Result<Installed, ()> {
    // Query the current user's registered main packages, including other drives.
    let script = r#"$ErrorActionPreference='Stop'
Get-AppxPackage -Name 'OpenAI.*' -PackageTypeFilter Main | ForEach-Object {
    $_.PackageFamilyName + ' ' + $_.Version.ToString()
}"#;
    let out = windows::powershell(script, 6).map_err(|_| ())?;
    if !out.status.success() {
        return Err(());
    }
    let mut result = Installed::default();
    for line in std::str::from_utf8(&out.stdout).map_err(|_| ())?.lines() {
        let (id, version) = line.trim().split_once(' ').ok_or(())?;
        result.record(id, version)?;
    }
    Ok(result)
}

#[cfg(any(windows, test))]
fn store_version(bytes: &[u8]) -> Option<String> {
    let data: serde_json::Value = serde_json::from_slice(bytes).ok()?;
    // releaseVersion is the product release number, NOT the MSIX package version.
    if data["schemaVersion"] != 1
        || data["packageIdentity"] != "OpenAI.Codex"
        || data["storeProductId"] != windows::STORE_ID
    {
        return None;
    }
    let build = data["buildVersion"].as_str()?;
    (build.split('.').count() == 4 && build.split('.').all(|part| part.parse::<u32>().is_ok()))
        .then(|| build.to_owned())
}

#[cfg(windows)]
fn remote() -> Option<String> {
    store_version(
        &get("https://persistent.oaistatic.com/codex-app-prod/windows-store-update.json").ok()?,
    )
}

#[cfg(target_os = "macos")]
const LOCATION: &str = "系统与用户的「应用程序」目录";
#[cfg(target_os = "macos")]
const CHANNEL: &str = "OpenAI 官方磁盘映像";
#[cfg(target_os = "macos")]
const FALLBACK: &str = "未能核实官方版本，请在 ChatGPT 菜单中检查";

#[cfg(target_os = "macos")]
fn local() -> Result<Installed, ()> {
    local_install().map(|(installed, _)| installed)
}

#[cfg(target_os = "macos")]
fn local_install() -> Result<(Installed, Option<std::path::PathBuf>), ()> {
    let mut result = Installed::default();
    let mut location = None;
    let roots = std::iter::once(std::path::PathBuf::from("/Applications"))
        .chain(std::env::home_dir().map(|home| home.join("Applications")));
    for root in roots {
        for app in ["ChatGPT.app", "Codex.app", "ChatGPT Classic.app"] {
            let plist = root.join(app).join("Contents/Info.plist");
            if !plist.try_exists().map_err(|_| ())? {
                continue;
            }
            let info = macos::info(&plist)?;
            let id = info["CFBundleIdentifier"].as_str().ok_or(())?;
            if id == "com.openai.codex" && location.replace(root.join(app)).is_some() {
                return Err(());
            }
            result.record(
                id,
                info["CFBundleShortVersionString"]
                    .as_str()
                    .unwrap_or_default(),
            )?;
        }
    }
    Ok((result, location))
}

#[cfg(any(target_os = "macos", test))]
fn mac_version(bytes: &[u8], arch: &str) -> Option<String> {
    // Only accept a short version paired with the matching full package. The
    // other Sparkle version is a build counter, and deltas are not new releases.
    let xml = std::str::from_utf8(bytes).ok()?;
    let item = xml.split_once("<item>")?.1.split_once("</item>")?.0;
    let version = item
        .split_once("<sparkle:shortVersionString>")?
        .1
        .split_once("</sparkle:shortVersionString>")?
        .0
        .trim();
    let enclosure = item.split_once("<enclosure ")?.1.split_once('>')?.0;
    if !valid_version(version) {
        return None;
    }
    let expected = format!(
        "url=\"https://persistent.oaistatic.com/codex-app-prod/ChatGPT-darwin-{arch}-{version}.zip\""
    );
    enclosure.contains(&expected).then(|| version.to_owned())
}

#[cfg(target_os = "macos")]
fn remote() -> Option<String> {
    let (url, arch) = match std::env::consts::ARCH {
        "aarch64" => (
            "https://persistent.oaistatic.com/codex-app-prod/appcast.xml",
            "arm64",
        ),
        "x86_64" => (
            "https://persistent.oaistatic.com/codex-app-prod/appcast-x64.xml",
            "x64",
        ),
        _ => return None,
    };
    mac_version(&get(url).ok()?, arch)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn local_package_requires_an_identifiable_newer_version() {
        let current = Installed::Desktop("26.10.5".into());
        assert!(check_version(&current, "26.9.15").is_err());
        assert!(check_version(&current, "26.10.5").is_err());
        assert!(check_version(&current, "26.10.6").is_ok());
        assert!(check_version(&Installed::Classic, "26.10.6").is_ok());
        assert!(check_version(&Installed::Missing, "unverified").is_err());
    }

    #[test]
    fn classic_does_not_hide_or_replace_the_unified_desktop_app() {
        let mut local = Installed::default();
        local
            .record("OpenAI.Codex_otherpublisher", "99.1.1.0")
            .unwrap();
        assert_eq!(local, Installed::Missing);
        local
            .record("OpenAI.ChatGPT-Desktop_2p2nqsd0c76g0", "2025.1.2.0")
            .unwrap();
        assert_eq!(local, Installed::Classic);
        local
            .record("OpenAI.Codex_2p2nqsd0c76g0", "26.3.2.0")
            .unwrap();
        assert_eq!(local, Installed::Desktop("26.3.2.0".to_owned()));
        let mut mac = Installed::default();
        mac.record("com.openai.codex", "26.3.2").unwrap();
        mac.record("com.openai.chat", "2025.1.2").unwrap();
        assert_eq!(mac, Installed::Desktop("26.3.2".to_owned()));
        assert!(mac.record("com.openai.codex", "26.3.3").is_err());
    }

    #[test]
    fn windows_uses_store_build_only_for_the_matching_product() {
        let mut data = serde_json::json!({"schemaVersion":1, "packageIdentity":"OpenAI.Codex",
            "storeProductId":"9PLM9XGG6VKS", "buildVersion":"26.3.2.0", "releaseVersion":"26.3.31772"});
        assert_eq!(
            store_version(data.to_string().as_bytes()).as_deref(),
            Some("26.3.2.0")
        );
        data["storeProductId"] = "other".into();
        assert!(store_version(data.to_string().as_bytes()).is_none());
    }

    #[test]
    fn mac_checks_short_version_against_arch_specific_release() {
        let xml = br#"<item><sparkle:version>45005</sparkle:version>
        <sparkle:shortVersionString>26.9.12</sparkle:shortVersionString>
        <enclosure url="https://persistent.oaistatic.com/codex-app-prod/ChatGPT-darwin-arm64-26.9.12.zip"/>
        </item>"#;
        assert_eq!(mac_version(xml, "arm64").as_deref(), Some("26.9.12"));
        assert!(mac_version(xml, "x64").is_none());
    }
}
