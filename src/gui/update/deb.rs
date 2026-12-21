//! Debian packages are attached to the release separately. Only announce an
//! uploaded package for this desktop; never pass one to the MSI/DMG installer.
use super::{Availability, GuiText, PROJECT_HOME_URL, parse_stable_version};
use serde::Deserialize;

pub(super) type Target = (&'static str, &'static str);

// Same targets as packaging/linux/preinst.in. Read fields, never execute the file.
pub(super) fn target(release: &str, arch: &str) -> Option<Target> {
    let (mut id, mut version) = ("", "");
    for line in release.lines() {
        let Some((key, raw)) = line.trim().split_once('=') else {
            continue;
        };
        let value = raw.trim_matches(['"', '\'']);
        match key {
            "ID" => id = value,
            "VERSION_ID" => version = value.strip_prefix(['v', 'V']).unwrap_or(value),
            "NAME" | "PRETTY_NAME" | "VARIANT_ID" | "VARIANT" | "VERSION" | "VERSION_US" => {
                if value.to_ascii_lowercase().contains("server") || value.contains("服务器") {
                    return None;
                }
            }
            _ => {}
        }
    }
    let major = match version.split_once('.') {
        Some((major, rest)) if rest.starts_with(|c: char| c.is_ascii_digit()) => major,
        _ => version,
    };
    let system = match (id, major) {
        ("kylin", "10") => "Kylin-V10",
        ("uos", "20") => "UOS-V20",
        _ => return None,
    };
    let architecture = match arch {
        "x86_64" => "amd64",
        "aarch64" => "arm64",
        _ => return None,
    };
    Some((system, architecture))
}

#[cfg(target_os = "linux")]
pub(super) fn check(text: GuiText, target: Target) -> Result<Availability, String> {
    // Run system probes only on the worker, after the user requests a check.
    let matches = |program: &str, arg: &str, expected: &str| {
        crate::gui::client_management::run(program, &[arg], 3).is_ok_and(|o| {
            o.status.success() && String::from_utf8_lossy(&o.stdout).trim() == expected
        })
    };
    if !matches("/usr/bin/dpkg", "--print-architecture", target.1)
        || !matches("/bin/uname", "-m", std::env::consts::ARCH)
    {
        return Err(text.deb_arch_mismatch().into());
    }
    let client = super::update_client(text, super::CHECK_TIMEOUT)?;
    let body = super::fetch_update_text(
        text,
        &client,
        "https://api.github.com/repos/soupdomplings/TianCaiSpaceHub/releases/latest",
    )?;
    check_release(text, &body, target, env!("CARGO_PKG_VERSION"))
}

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    draft: bool,
    prerelease: bool,
    assets: Vec<Asset>,
}

#[derive(Deserialize)]
struct Asset {
    name: String,
    browser_download_url: String,
    state: String,
    size: u64,
}

fn check_release(
    text: GuiText,
    body: &str,
    (system, arch): Target,
    current: &str,
) -> Result<Availability, String> {
    let release: Release = serde_json::from_str(body)
        .map_err(|error| text.update_manifest_parse_failed(&error.to_string()))?;
    let version = release.tag_name;
    if release.draft || release.prerelease || !version.starts_with('v') {
        return Err(text.update_manifest_parse_failed("GitHub Latest"));
    }
    let latest = parse_stable_version(text, &version)?;
    let package = format!("TianCaiSpaceHub-{}-{system}-{arch}.deb", &version[1..]);
    let url = format!("{PROJECT_HOME_URL}/releases/download/{version}/{package}");
    if !release.assets.iter().any(|asset| {
        asset.name == package
            && asset.browser_download_url == url
            && asset.state == "uploaded"
            && asset.size > 0
    }) {
        return Err(text.missing_deb(&version, &package));
    }
    if latest <= parse_stable_version(text, current)? {
        return Ok(Availability::Current(version));
    }
    Ok(Availability::Deb { version, package })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gui::text::GuiLocale;
    use serde_json::json;

    #[test]
    fn accepts_only_the_supported_desktop_series_and_architectures() {
        let kylin = "ID=\"kylin\"\nVERSION_ID='V10.1'\nNAME=Kylin";
        let uos = "ID=uos\nVERSION_ID=20\nPRETTY_NAME=\"UOS Desktop\"";
        for (arch, package) in [("x86_64", "amd64"), ("aarch64", "arm64")] {
            assert_eq!(target(kylin, arch), Some(("Kylin-V10", package)));
            assert_eq!(target(uos, arch), Some(("UOS-V20", package)));
        }
        assert!(target(kylin, "loongarch64").is_none());
        for unsupported in [
            format!("{kylin}\nVARIANT_ID=Server"),
            format!("{uos}\nNAME=统信服务器"),
            kylin.replace("V10.1", "V11"),
            uos.replace("20", "200"),
            uos.replace("uos", "debian"),
        ] {
            assert!(target(&unsupported, "x86_64").is_none());
        }
    }

    #[test]
    fn expects_a_published_deb_for_the_exact_release_and_target() {
        let text = GuiText::new(GuiLocale::ZhCn);
        let target = ("Kylin-V10", "arm64");
        let package = "TianCaiSpaceHub-1.1.2-Kylin-V10-arm64.deb";
        let url = format!("{PROJECT_HOME_URL}/releases/download/v1.1.2/{package}");
        let release = json!({
            "tag_name": "v1.1.2", "draft": false, "prerelease": false,
            "assets": [{"name": package, "browser_download_url": url, "state": "uploaded", "size": 42}]
        });
        let body = release.to_string();
        assert!(matches!(
            check_release(text, &body, target, "1.1.1"),
            Ok(Availability::Deb { version, package: found }) if version == "v1.1.2" && found == package
        ));
        for current in ["1.1.2", "1.2.0"] {
            assert!(matches!(
                check_release(text, &body, target, current),
                Ok(Availability::Current(_))
            ));
        }
        for wrong in [("Kylin-V10", "amd64"), ("UOS-V20", "arm64")] {
            assert!(check_release(text, &body, wrong, "1.1.1").is_err());
        }
        for (pointer, value) in [
            ("/draft", json!(true)),
            ("/prerelease", json!(true)),
            ("/tag_name", json!("v1.1.2-beta")),
            ("/assets", json!([])),
            ("/assets/0/state", json!("starter")),
            ("/assets/0/size", json!(0)),
            (
                "/assets/0/browser_download_url",
                json!(url.replace("v1.1.2", "v1.1.1")),
            ),
        ] {
            let mut invalid = release.clone();
            *invalid.pointer_mut(pointer).unwrap() = value;
            assert!(check_release(text, &invalid.to_string(), target, "1.1.1").is_err());
        }
    }
}
