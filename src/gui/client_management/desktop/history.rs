//! WinGet indexes the desktop MSIX, not the Rust CLI published by openai/codex.
//! Fetch one directory listing, then only the manifest the user selected.
use super::super::{Progress, get};
use serde::Deserialize;

const INDEX: &str =
    "https://api.github.com/repos/microsoft/winget-pkgs/contents/manifests/o/OpenAI/ChatGPT";
const RAW: &str =
    "https://raw.githubusercontent.com/microsoft/winget-pkgs/master/manifests/o/OpenAI/ChatGPT/";
const MANIFEST: &str = "/OpenAI.ChatGPT.installer.yaml";

fn version(s: &str) -> Option<[u16; 4]> {
    let mut fields = s.split('.');
    let mut parts = [0; 4];
    for part in &mut parts {
        let field = fields.next()?;
        *part = field.parse().ok()?;
        if field != part.to_string() {
            return None;
        }
    }
    fields.next().is_none().then_some(parts)
}

pub(in crate::gui::client_management) fn is_metadata(url: &str) -> bool {
    url == INDEX
        || url
            .strip_prefix(RAW)
            .and_then(|s| s.strip_suffix(MANIFEST))
            .and_then(version)
            .is_some()
}

#[derive(Deserialize)]
struct Entry {
    name: String,
    #[serde(rename = "type")]
    kind: String,
}

fn parse_versions(bytes: &[u8], current: &str) -> Result<Vec<String>, String> {
    let current = version(current).ok_or("无法识别本机桌面版版本")?;
    let entries: Vec<Entry> = serde_json::from_slice(bytes).map_err(|_| "无法读取历史版本目录")?;
    let mut builds = entries
        .into_iter()
        .filter(|entry| entry.kind == "dir")
        .filter_map(|entry| Some((version(&entry.name)?, entry.name)))
        .filter(|(id, _)| *id < current)
        .collect::<Vec<_>>();
    builds.sort_unstable_by(|a, b| b.0.cmp(&a.0));
    builds.dedup();
    Ok(builds.into_iter().map(|(_, name)| name).collect())
}

pub(in crate::gui::client_management) fn versions(current: &str) -> Result<Vec<String>, String> {
    let bytes = get(INDEX).map_err(|_| "无法从 GitHub 获取历史版本，请稍后重试。")?;
    parse_versions(&bytes, current)
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Manifest {
    package_identifier: String,
    package_version: String,
    package_family_name: String,
    installer_type: String,
    manifest_type: String,
    installers: Vec<Package>,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Package {
    architecture: String,
    installer_url: String,
    installer_sha256: String,
}

fn package(bytes: &[u8], target: &str, arch: &str) -> Option<Package> {
    let manifest: Manifest = serde_yaml_ng::from_slice(bytes).ok()?;
    if manifest.package_identifier != "OpenAI.ChatGPT"
        || manifest.package_family_name != "OpenAI.Codex_2p2nqsd0c76g0"
        || manifest.package_version != target
        || manifest.installer_type != "msix"
        || manifest.manifest_type != "installer"
        || !matches!(arch, "x64" | "arm64")
    {
        return None;
    }
    let mut candidates = manifest
        .installers
        .into_iter()
        .filter(|p| p.architecture == arch);
    let file = candidates.next()?;
    let expected = format!(
        "https://persistent.oaistatic.com/codex-app-prod/releases/{target}/ChatGPT-{arch}.msix"
    );
    (candidates.next().is_none()
        && file.installer_url == expected
        && file.installer_sha256.len() == 64
        && file.installer_sha256.bytes().all(|b| b.is_ascii_hexdigit()))
    .then_some(file)
}

pub(super) fn download(
    current: &str,
    target: &str,
    arch: &str,
    progress: &Progress,
) -> Result<tempfile::TempPath, String> {
    if !matches!((version(current), version(target)), (Some(from), Some(to)) if to < from) {
        return Err("请选择低于当前版本的 Windows 桌面版。".into());
    }
    progress.stage("正在核对历史版本…");
    let bytes = get(&format!("{RAW}{target}{MANIFEST}"))
        .map_err(|_| "无法获取此版本的安装清单，请稍后再试。")?;
    let file = package(&bytes, target, arch).ok_or("此版本没有与本机匹配的可验证安装包。")?;
    progress.download(
        &file.installer_url,
        ".msix",
        None,
        Some(&file.installer_sha256),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gui::client_management::transfer::trusted;

    #[test]
    fn index_is_numeric_unique_and_strictly_older_than_the_registered_build() {
        let index = br#"[
            {"type":"dir","name":".validation"},
            {"type":"dir","name":"26.12.10.0"},
            {"type":"file","name":"26.12.8.0"},
            {"type":"dir","name":"26.12.9.0"},
            {"type":"dir","name":"26.12.11.0"},
            {"type":"dir","name":"26.12.14.0"},
            {"type":"dir","name":"26.12.9.0"},
            {"type":"dir","name":"26.12.3.0/other"},
            {"type":"dir","name":"26.12.02.0"},
            {"type":"dir","name":"26.11.70000.0"}
        ]"#;
        assert_eq!(
            parse_versions(index, "26.12.11.0").unwrap(),
            ["26.12.10.0", "26.12.9.0"]
        );
        assert!(parse_versions(index, "26.1.1.0").unwrap().is_empty());
        assert!(parse_versions(index, "26.12").is_err());
        assert!(parse_versions(br#"{"error":"rate limited"}"#, "26.12.11.0").is_err());
    }

    #[test]
    fn metadata_permissions_do_not_allow_other_repos_or_payloads() {
        let yaml = format!("{RAW}26.12.10.0{MANIFEST}");
        for url in [INDEX, &yaml] {
            let url = reqwest::Url::parse(url).unwrap();
            assert!(trusted(&url, false));
            assert!(!trusted(&url, true));
        }
        for url in [
            yaml.replace("microsoft/", "other/"),
            yaml.replace("master/", "other/"),
            yaml.replace(".yaml", ".exe"),
            format!("{INDEX}/other"),
        ] {
            assert!(!trusted(&reqwest::Url::parse(&url).unwrap(), false));
        }
    }

    #[test]
    fn only_the_selected_desktop_msix_for_the_registered_arch_is_eligible() {
        // Relevant fields from microsoft/winget-pkgs (OpenAI.ChatGPT 26.1215.2850.0).
        let yaml = r#"PackageIdentifier: OpenAI.ChatGPT
PackageVersion: 26.1215.2850.0
InstallerType: msix
PackageFamilyName: OpenAI.Codex_2p2nqsd0c76g0
Installers:
- Architecture: x64
  InstallerUrl: https://persistent.oaistatic.com/codex-app-prod/releases/26.1215.2850.0/ChatGPT-x64.msix
  InstallerSha256: C784CD8F3C195F21E593A54F6B918727A4B257AF7B148655E08D5ADA595D0BF4
- Architecture: arm64
  InstallerUrl: https://persistent.oaistatic.com/codex-app-prod/releases/26.1215.2850.0/ChatGPT-arm64.msix
  InstallerSha256: 0B848043E46A3EB009CB0B6F9529F3F542B3F7F1019C259EDF95AD64EA07AE8A
ManifestType: installer"#;
        let target = "26.1215.2850.0";
        for arch in ["x64", "arm64"] {
            let pkg = package(yaml.as_bytes(), target, arch).unwrap();
            assert!(pkg.installer_url.ends_with(&format!("ChatGPT-{arch}.msix")));
        }
        assert!(package(yaml.as_bytes(), "26.1212.5555.0", "x64").is_none());
        for (key, other) in [
            ("OpenAI.ChatGPT", "OpenAI.Codex"),
            ("OpenAI.Codex_", "OpenAI.ChatGPT-Desktop_"),
            ("persistent.oaistatic.com", "example.org"),
            ("Architecture: arm64", "Architecture: x64"),
            ("ChatGPT-x64.msix", "ChatGPT-arm64.msix"),
            ("C784CD8F", "invalid"),
            ("InstallerType: msix", "InstallerType: exe"),
        ] {
            assert!(
                package(yaml.replace(key, other).as_bytes(), target, "x64").is_none(),
                "{key}"
            );
        }
    }
}
