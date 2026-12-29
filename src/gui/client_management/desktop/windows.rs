//! The Store channel and offline packages identify the same OpenAI.Codex app.
#[cfg(windows)]
use super::{Action, Installed, Plan, PlanKind, Progress, check_version, local, run};
#[cfg(windows)]
use std::{os::windows::fs::OpenOptionsExt, path::Path};

pub(super) const STORE_ID: &str = "9PLM9XGG6VKS";
const PUBLISHER: &str = "CN=50BDFD77-8903-4850-9FFE-6E8522F64D5B";

#[cfg(windows)]
pub(super) fn powershell(script: &str, timeout: u64) -> Result<std::process::Output, String> {
    let shell = std::env::var_os("SystemRoot")
        .map(std::path::PathBuf::from)
        .filter(|path| path.is_absolute())
        .ok_or("找不到 Windows 系统目录")?
        .join("System32/WindowsPowerShell/v1.0/powershell.exe");
    run(
        shell.to_str().ok_or("无法读取系统路径")?,
        &[
            "-NoProfile",
            "-NoLogo",
            "-NonInteractive",
            "-Command",
            script,
        ],
        timeout,
    )
}

#[cfg(windows)]
pub(in crate::gui::client_management) struct Installer {
    // Keep the temporary copy read-only until Windows finishes installing.
    _guard: std::fs::File,
    package: tempfile::TempPath,
    rollback_from: Option<String>,
}

#[cfg(windows)]
pub(in crate::gui::client_management) fn prepare(
    _action: Action,
    source: Option<&Path>,
    progress: &Progress,
) -> Result<Plan, String> {
    let source = source.ok_or("请选择本地安装包。")?;
    let suffix = match source.extension().and_then(|s| s.to_str()) {
        Some(ext) if ext.eq_ignore_ascii_case("msix") => ".msix",
        Some(ext) if ext.eq_ignore_ascii_case("msixbundle") => ".msixbundle",
        _ => return Err("请选择 ChatGPT 的 MSIX 或 MSIXBUNDLE 安装包。".into()),
    };
    let (package, _) = progress.stage_local(source, suffix)?;
    let arch = match std::env::consts::ARCH {
        "x86_64" => "x64",
        "aarch64" => "arm64",
        _ => return Err("此处理器没有适用的桌面安装包。".into()),
    };
    let (installer, version) = verify(package, arch, progress)?;
    let installed = local().map_err(|_| "未能核实当前桌面版本，请重新检查。")?;
    check_version(&installed, &version)?;
    let action = if matches!(installed, Installed::Desktop(_)) {
        Action::Update
    } else {
        Action::Install
    };
    Ok(Plan::new(
        action,
        &version,
        format!("{} ChatGPT {version}", action.label()),
        format!(
            "已验证安装包签名与 OpenAI 发布者 · {arch}。关闭 ChatGPT 后，由 Windows 为当前用户{}。",
            action.label()
        ),
        PlanKind::Desktop(installer),
    ))
}

#[cfg(windows)]
fn verify(
    package: tempfile::TempPath,
    arch: &str,
    progress: &Progress,
) -> Result<(Installer, String), String> {
    progress.stage("正在核验 Windows 安装包…");
    let guard = std::fs::File::options()
        .read(true)
        .share_mode(windows_sys::Win32::Storage::FileSystem::FILE_SHARE_READ)
        .open(&package)
        .map_err(|_| "无法锁定暂存包，请重新选择文件。")?;
    let out = powershell(&script(&package, VERIFY)?, 90)?;
    if progress.cancelled() {
        return Err("已取消".into());
    }
    if !out.status.success() {
        return Err("Windows 无法验证此包的签名或安装清单。".into());
    }
    let version = verified_version(&out.stdout, arch)?;
    Ok((
        Installer {
            _guard: guard,
            package,
            rollback_from: None,
        },
        version,
    ))
}

#[cfg(windows)]
const REGISTERED: &str = r#"$apps = @(Get-AppxPackage -Name 'OpenAI.Codex' -PackageTypeFilter Main | Where-Object {
    $_.PackageFamilyName -eq 'OpenAI.Codex_2p2nqsd0c76g0'
})
if ($apps.Count -ne 1) { exit 3 }
$registered = $apps[0].Version.ToString() + ' ' + $apps[0].Architecture.ToString().ToLowerInvariant()"#;

#[cfg(windows)]
pub(in crate::gui::client_management) fn prepare_rollback(
    current: &str,
    target: &str,
    progress: &Progress,
) -> Result<Plan, String> {
    // Follow the registered package even if the Hub process itself is emulated.
    let out = powershell(
        &format!("$ErrorActionPreference='Stop'\n{REGISTERED}\n$registered"),
        6,
    )?;
    let registered = String::from_utf8_lossy(&out.stdout);
    let Some((from, arch @ ("x64" | "arm64"))) = registered.trim().split_once(' ') else {
        return Err("无法确认当前桌面版和架构，请重新检查。".into());
    };
    if !out.status.success() || from != current {
        return Err("本机版本已变化，请重新检查后再回退。".into());
    }
    let package = super::history::download(current, target, arch, progress)?;
    let (mut installer, version) = verify(package, arch, progress)?;
    if version != target {
        return Err("下载包与所选的回退版本不一致。".into());
    }
    installer.rollback_from = Some(format!("{from} {arch}"));
    Ok(Plan::new(
        Action::Rollback,
        target,
        format!("回退至 {target}"),
        format!("ChatGPT {current} → {target}"),
        PlanKind::Desktop(installer),
    ))
}

#[cfg(windows)]
fn script(file: &Path, operation: &str) -> Result<String, String> {
    use base64::{Engine, engine::general_purpose::STANDARD};
    let encoded = STANDARD.encode(file.to_str().ok_or("无法读取暂存路径")?);
    Ok(format!(
        r#"$ErrorActionPreference='Stop'
$file=[Text.Encoding]::UTF8.GetString([Convert]::FromBase64String('{encoded}'))
{operation}"#
    ))
}

// Read just the signed manifest. For bundles the applicable *application*
// package determines the installed version, not the resource/bundle version.
#[cfg(windows)]
const VERIFY: &str = r#"
$sig = Get-AuthenticodeSignature -LiteralPath $file
if ($sig.Status -ne 'Valid') { exit 1 }
Add-Type -AssemblyName System.IO.Compression.FileSystem
$zip = [IO.Compression.ZipFile]::OpenRead($file)
try {
    $bundle = $file.EndsWith('.msixbundle')
    $name = if ($bundle) { 'AppxMetadata/AppxBundleManifest.xml' } else { 'AppxManifest.xml' }
    $entry = $zip.GetEntry($name)
    if (!$entry -or $entry.Length -gt 1048576) { exit 2 }
    $reader = [Xml.XmlReader]::Create($entry.Open())
    try {
        $xml = New-Object Xml.XmlDocument
        $xml.XmlResolver = $null
        $xml.Load($reader)
    } finally { $reader.Dispose() }
    $root = $xml.DocumentElement
    $id = $root.Identity
    $items = if ($bundle -and $root.LocalName -eq 'Bundle') {
        foreach ($pkg in $root.Packages.Package) {
            if ($pkg.Type -eq 'application' -and $zip.GetEntry($pkg.FileName)) {
                @{ arch=$pkg.Architecture; version=$pkg.Version }
            }
        }
    } elseif (!$bundle -and $root.LocalName -eq 'Package') {
        @{ arch=$id.ProcessorArchitecture; version=$id.Version }
    }
    @{ signer=$sig.SignerCertificate.Subject; name=$id.Name; publisher=$id.Publisher;
       packages=@($items) } | ConvertTo-Json -Depth 4 -Compress
} finally { $zip.Dispose() }
"#;

fn verified_version(report: &[u8], arch: &str) -> Result<String, String> {
    let data: serde_json::Value =
        serde_json::from_slice(report).map_err(|_| "无法读取安装包信息。")?;
    // Microsoft Store can re-sign MSIX submissions. Windows has already
    // validated the signature; the manifest must still be the exact PFN.
    let microsoft =
        "CN=Microsoft Corporation, O=Microsoft Corporation, L=Redmond, S=Washington, C=US";
    if (data["signer"] != PUBLISHER && data["signer"] != microsoft)
        || data["name"] != "OpenAI.Codex"
        || data["publisher"] != PUBLISHER
    {
        return Err("安装包与 OpenAI 的 ChatGPT 桌面版身份不符。".into());
    }
    let mut matches = data["packages"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|p| {
            p["arch"]
                .as_str()
                .is_some_and(|a| a.eq_ignore_ascii_case(arch))
        });
    let version = matches.next().ok_or("安装包与本机架构不符。")?["version"]
        .as_str()
        .unwrap_or_default();
    if matches.next().is_some()
        || version.split('.').count() != 4
        || !version.split('.').all(|n| n.parse::<u32>().is_ok())
    {
        return Err("无法确定安装包的唯一版本。".into());
    }
    Ok(version.into())
}

#[cfg(windows)]
impl Installer {
    pub(in crate::gui::client_management) fn apply(self) -> Result<String, String> {
        let operation = if let Some(from) = self.rollback_from {
            // The original numeric build and architecture were checked before downloading.
            format!(
                "{REGISTERED}\nif ($registered -ne '{from}') {{ exit 3 }}\nAdd-AppxPackage -Path $file -ForceUpdateFromAnyVersion -ErrorAction Stop"
            )
        } else {
            "Add-AppxPackage -Path $file -ErrorAction Stop".into()
        };
        let out = powershell(&script(&self.package, &operation)?, 240)?;
        if out.status.code() == Some(3) {
            return Err("本机版本已变化，请重新检查后再回退。".into());
        }
        if !out.status.success() {
            return Err("Windows 未能安装。请关闭 ChatGPT，检查系统安装策略后重试。".into());
        }
        Ok(String::new())
    }
}

#[cfg(windows)]
pub(super) fn open(uri: &str) -> bool {
    use std::ptr::{null, null_mut};
    use windows_sys::Win32::{
        System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoUninitialize},
        UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL},
    };
    let uri: Vec<_> = uri.encode_utf16().chain(Some(0)).collect();
    // The operation runs on a worker thread. Initialize COM for protocol
    // handlers; both call sites use fixed product URIs, never shell commands.
    unsafe {
        let initialized = CoInitializeEx(null(), COINIT_APARTMENTTHREADED as u32) >= 0;
        let result = ShellExecuteW(
            null_mut(),
            null(),
            uri.as_ptr(),
            null(),
            null(),
            SW_SHOWNORMAL,
        );
        if initialized {
            CoUninitialize();
        }
        result as isize > 32
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_the_signed_desktop_payload_for_this_architecture_is_eligible() {
        let mut data = serde_json::json!({
            "signer": PUBLISHER, "name": "OpenAI.Codex", "publisher": PUBLISHER,
            "packages": [{"arch":"x64","version":"26.1.2.0"},{"arch":"ARM64","version":"26.1.3.0"}]
        });
        let verify = |d: &serde_json::Value| verified_version(d.to_string().as_bytes(), "arm64");
        assert_eq!(verify(&data).unwrap(), "26.1.3.0");
        for key in ["name", "publisher", "signer"] {
            let mut other = data.clone();
            other[key] = "other".into();
            assert!(verify(&other).is_err());
        }
        data["packages"][1]["arch"] = "x64".into();
        assert!(verify(&data).is_err());
        assert!(verified_version(data.to_string().as_bytes(), "x64").is_err());
    }
}
