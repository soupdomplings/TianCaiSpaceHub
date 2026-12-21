//! Native ChatGPT packages for Kylin and UOS. Every APT transaction requires
//! preflight and system authorization, including single-click updates.
use super::{Action, Report, Tone};
#[cfg(target_os = "linux")]
use super::{Plan, PlanKind, Progress, get, run};
#[cfg(target_os = "linux")]
use std::io::Write;
#[cfg(target_os = "linux")]
use std::path::Path;
#[cfg(target_os = "linux")]
use tempfile::TempPath;

#[cfg(target_os = "linux")]
const REPO: &str = "https://persistent.oaistatic.com/codex-app-prod/linux/deb";

pub(super) struct PackageInfo {
    version: String,
    depends: String,
    download: Option<Download>,
    #[cfg(target_os = "linux")]
    staged: Option<std::path::PathBuf>,
}

struct Download {
    filename: String,
    size: u64,
    sha256: String,
}

#[cfg(target_os = "linux")]
pub(super) fn inspect(online: bool, arch: &str) -> (Report, Report) {
    let local = installed(arch);
    let latest = online.then(|| published(arch)).flatten();
    let mut app = match (&local, &latest) {
        (Err(reason), _) => Report::new("", "无法确认安装状态", *reason, Tone::Attention),
        (Ok(None), Some(pkg)) => Report::new(
            "",
            "未安装",
            format!("OpenAI 发布版本 {}", pkg.version),
            Tone::Normal,
        )
        .action(Action::Install),
        (Ok(None), None) if online => {
            Report::new("", "未安装", "未能获取 OpenAI 版本信息", Tone::Attention)
        }
        (Ok(None), None) => {
            Report::new("", "未安装", "OpenAI 官方 DEB", Tone::Normal).action(Action::Install)
        }
        (Ok(Some(pkg)), None) if online => Report::new(
            &pkg.version,
            "检查失败",
            "未能获取 OpenAI 版本信息",
            Tone::Attention,
        ),
        (Ok(Some(pkg)), None) => Report::new(&pkg.version, "已安装", "DEB 软件包", Tone::Normal),
        (Ok(Some(pkg)), Some(remote)) => match newer(&pkg.version, &remote.version) {
            Some(true) => Report::update(&pkg.version, &remote.version, "OpenAI 软件源"),
            Some(false) => Report::new(&pkg.version, "无需更新", "OpenAI 软件源", Tone::Good),
            None => Report::new(
                &pkg.version,
                "无法比较版本",
                format!("发布版本 {}", remote.version),
                Tone::Attention,
            ),
        },
    };

    let target = latest.as_ref().or_else(|| local.as_ref().ok()?.as_ref());
    let deps = match target {
        Some(package) => match dependencies(package) {
            Some(report) => {
                if report.tone == Tone::Attention && report.action.is_none() {
                    app.action = None;
                }
                report
            }
            // Old APT without dpkg-dev can still simulate a specific DEB.
            None => Report::new(
                "",
                "无法核实",
                format!(
                    "ChatGPT {} · 请检查 APT 状态，安装前会再次核对",
                    package.version
                ),
                Tone::Attention,
            ),
        },
        None if !online => Report::new("", "待检查", "点“检查更新”获取官方依赖清单", Tone::Normal),
        None => Report::new("", "无法核实", "未能读取 ChatGPT 依赖清单", Tone::Attention),
    };

    (app, deps)
}

#[cfg(target_os = "linux")]
fn newer(installed: &str, candidate: &str) -> Option<bool> {
    if installed == candidate {
        return Some(false);
    }
    match run(
        "/usr/bin/dpkg",
        &["--compare-versions", installed, "lt", candidate],
        2,
    )
    .ok()?
    .status
    .code()?
    {
        0 => Some(true),
        1 => Some(false),
        _ => None,
    }
}

#[cfg(target_os = "linux")]
fn installed(arch: &str) -> Result<Option<PackageInfo>, &'static str> {
    let out = run(
        "/usr/bin/dpkg-query",
        &["--status", &format!("chatgpt:{arch}")],
        3,
    )
    .map_err(|_| "无法读取 dpkg 软件包信息")?;
    if !out.status.success() {
        let error = String::from_utf8_lossy(&out.stderr);
        return if out.status.code() == Some(1) && error.contains("is not installed") {
            Ok(None)
        } else {
            Err("dpkg 查询失败")
        };
    }
    let data = String::from_utf8_lossy(&out.stdout);
    match field(&data, "Status:").split_whitespace().last() {
        Some("config-files" | "not-installed") => Ok(None),
        Some("installed") if field(&data, "Status:").ends_with(" ok installed") => {
            package(&data, arch)
                .map(Some)
                .ok_or("未能确认 OpenAI 软件包信息")
        }
        _ => Err("请检查 ChatGPT 软件包的配置状态"),
    }
}

#[cfg(target_os = "linux")]
fn published(arch: &str) -> Option<PackageInfo> {
    let url = format!("{REPO}/dists/stable/main/binary-{arch}/Packages");
    let bytes = get(&url).ok()?;
    let index = std::str::from_utf8(&bytes).ok()?.replace("\r\n", "\n");
    let current = release(&index, arch)?;
    current.download.as_ref()?;
    Some(current)
}

fn release(index: &str, arch: &str) -> Option<PackageInfo> {
    let mut entries = index
        .split("\n\n")
        .filter_map(|record| package(record, arch));
    let current = entries.next()?;
    // Do not infer a candidate by file order if the stable feed changes.
    entries.next().is_none().then_some(current)
}

fn field<'a>(record: &'a str, name: &str) -> &'a str {
    let mut entries = record.lines().filter_map(|line| line.strip_prefix(name));
    let first = entries.next().unwrap_or_default();
    if entries.next().is_none() {
        first.trim()
    } else {
        ""
    }
}

fn package(data: &str, arch: &str) -> Option<PackageInfo> {
    let version = field(data, "Version:");
    if !matches!(arch, "amd64" | "arm64")
        || field(data, "Package:") != "chatgpt"
        || field(data, "Architecture:") != arch
        || field(data, "Maintainer:") != "OpenAI <support@openai.com>"
        || !valid_version(version)
    {
        return None;
    }
    let record = data.replace("\n ", " ").replace("\n\t", " ");
    let depends = [field(&record, "Pre-Depends:"), field(&record, "Depends:")]
        .into_iter()
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(", ");
    if !depends.starts_with(|c: char| c.is_ascii_alphanumeric())
        || depends.len() > 16384
        || !depends
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b" .+-:~,()|<>=".contains(&b))
    {
        return None;
    }
    let filename = field(&record, "Filename:");
    let size = field(&record, "Size:").parse::<u64>().unwrap_or_default();
    let sha256 = field(&record, "SHA256:");
    let download = (filename == format!("pool/main/c/chatgpt/chatgpt_{version}_{arch}.deb")
        && (1..=2_147_483_648).contains(&size)
        && sha256.len() == 64
        && sha256.bytes().all(|c| c.is_ascii_hexdigit()))
    .then(|| Download {
        filename: filename.into(),
        size,
        sha256: sha256.to_ascii_lowercase(),
    });
    Some(PackageInfo {
        version: version.into(),
        depends,
        download,
        #[cfg(target_os = "linux")]
        staged: None,
    })
}

fn valid_version(version: &str) -> bool {
    version.len() <= 128
        && version.starts_with(|c: char| c.is_ascii_digit())
        && version
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b".+-:~".contains(&b))
}

#[cfg(target_os = "linux")]
const APT: &str = "/usr/bin/apt-get";
#[cfg(target_os = "linux")]
const COMMON: &[&str] = &[
    "--no-remove",
    "--no-install-recommends",
    "--no-install-suggests",
];

#[cfg(target_os = "linux")]
fn simulate(args: &[&str]) -> Result<(bool, String), String> {
    let out = run(APT, &[&["-s"][..], COMMON, args].concat(), 15)?;
    Ok((
        out.status.success(),
        format!(
            "{}\n{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        ),
    ))
}

#[cfg(target_os = "linux")]
fn solve(deps: &str) -> Result<(bool, String), String> {
    let (ok, output) = simulate(&["satisfy", deps])?;
    if !output.contains("Invalid operation satisfy")
        && !output.contains("is not understood in combination with the other options")
    {
        return Ok((ok, output));
    }
    // APT 1.x has no 'satisfy'. If dpkg-dev is already installed, query
    // unmet dependencies, then let APT plan only those names.
    let mut control = tempfile::NamedTempFile::new().map_err(|_| "无法创建临时依赖检查文件。")?;
    writeln!(
        control,
        "Source: tiancaispacehub-preflight\nBuild-Depends: {deps}\n"
    )
    .map_err(|_| "无法写入临时依赖检查文件。")?;
    let control_path = control.path().to_str().ok_or("临时依赖检查路径无效。")?;
    let check = run("/usr/bin/dpkg-checkbuilddeps", &["-I", control_path], 6)?;
    if check.status.success() {
        return Ok((true, "0 upgraded, 0 newly installed, 0 to remove".into()));
    }
    let text = String::from_utf8_lossy(&check.stderr);
    let (_, missing) = text
        .split_once("Unmet build dependencies: ")
        .ok_or("当前 APT 不支持预检依赖，请检查系统包管理器。")?;
    let mut names = vec!["install"];
    for clause in deps.split(',') {
        if let Some(name) = clause.split_whitespace().next()
            && missing.split_whitespace().any(|token| token == name)
            && valid_name(name)
        {
            names.push(name);
        }
    }
    if names.len() == 1 {
        return Err("无法取得缺失依赖，请检查系统包管理器。".into());
    }
    simulate(&names)
}

#[cfg(target_os = "linux")]
fn dependencies(pkg: &PackageInfo) -> Option<Report> {
    let target = format!("ChatGPT {}", pkg.version);
    solve(&pkg.depends)
        .ok()
        .and_then(|(ok, output)| simulation(&target, ok, &output))
}

fn simulation(target: &str, success: bool, result: &str) -> Option<Report> {
    if !success {
        let missing = result
            .lines()
            .filter_map(|line| {
                line.split_once("Depends: ")
                    .or_else(|| line.split_once(" Depends "))
            })
            .filter_map(|(_, dep)| dep.split_whitespace().next())
            .filter(|name| valid_name(name))
            .collect::<Vec<_>>();
        return (!missing.is_empty()).then(|| {
            Report::new(
                "",
                "依赖未满足",
                format!("{target} · {}", missing.join("、")),
                Tone::Attention,
            )
        });
    }
    match additions(result, None) {
        Ok(deps) if deps.is_empty() => Some(Report::new("", "依赖已满足", target, Tone::Good)),
        Ok(deps) => {
            let names = deps
                .iter()
                .map(|p| p.split('=').next().unwrap_or_default())
                .collect::<Vec<_>>();
            Some(
                Report::new(
                    target.strip_prefix("ChatGPT ").unwrap_or(target),
                    format!("需补装 {} 项", names.len()),
                    names.join("、"),
                    Tone::Attention,
                )
                .action(Action::Repair),
            )
        }
        Err(message) if !message.is_empty() => Some(Report::new(
            "",
            "依赖未满足",
            format!("{target} · {message}"),
            Tone::Attention,
        )),
        _ => None,
    }
}

fn valid_name(name: &str) -> bool {
    let base = name.split_once(':').map_or(name, |(base, arch)| {
        if matches!(arch, "amd64" | "arm64" | "all") {
            base
        } else {
            ""
        }
    });
    base.len() <= 128
        && base.starts_with(|c: char| c.is_ascii_alphanumeric())
        && base
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b".+-".contains(&b))
}

// Limit the transaction to one verified app and *new* native dependencies.
// Capture exact package versions for the privileged command. Never feed it
// unparsed Depends text, arbitrary apt options, or a user-selected filename.
fn additions(output: &str, expected: Option<&str>) -> Result<Vec<String>, String> {
    let mut deps = Vec::new();
    let mut install = false;
    let mut seen = Vec::new();
    for line in output.lines() {
        if line.starts_with("Remv ")
            || line.starts_with("Purg ")
            || line.contains("DOWNGRADED")
            || line.contains("held packages will be changed")
        {
            return Err("系统需要移除、降级或改变保留包，已停止。".into());
        }
        let Some(entry) = line.strip_prefix("Inst ") else {
            continue;
        };
        let (name, spec) = entry.split_once(' ').ok_or_else(String::new)?;
        let version = spec
            .split_once('(')
            .and_then(|(_, version)| version.split_whitespace().next())
            .map(|v| v.trim_end_matches(')'))
            .ok_or_else(String::new)?;
        if !valid_name(name) || !valid_version(version) || seen.contains(&name) {
            return Err(String::new());
        }
        seen.push(name);
        let base = name.split(':').next().unwrap_or_default();
        if base == "chatgpt" {
            if expected != Some(version) || install {
                return Err("ChatGPT 安装版本与预检不一致。".into());
            }
            install = true;
        } else if spec.starts_with('[')
            || matches!(base, "libc6" | "systemd" | "dpkg" | "apt" | "base-files")
            || base.starts_with("linux-image")
        {
            return Err(format!("请先通过系统管理器处理 {base}。"));
        } else {
            deps.push(format!("{name}={version}"));
        }
    }
    if expected.is_some() != install
        || output.lines().any(|line| {
            line.strip_prefix("Conf ")
                .and_then(|s| s.split_whitespace().next())
                .is_some_and(|name| !seen.contains(&name))
        })
    {
        return Err(String::new());
    }
    if seen.is_empty()
        && !output
            .lines()
            .any(|s| s.starts_with("0 upgraded, 0 newly installed, 0 to remove"))
    {
        return Err(String::new());
    }
    Ok(deps)
}

// Embedded digests for the exact OpenAI preview available when Hub 1.1.1
// shipped. This enables a first offline import without trusting a sidecar.
fn offline_version(arch: &str, size: u64, sha256: &str) -> Option<&'static str> {
    let verified = matches!(
        (arch, size, sha256),
        (
            "amd64",
            538_519_154,
            "35f490c7ccc48228f34078d1f226149cd768b306c2015d8e0538b11101041ba1"
        ) | (
            "arm64",
            523_695_978,
            "aba6d3a47e8504842e1a7ffa415648bc511c50ae81ec0b784f1fbec8d42a1c93"
        )
    );
    verified.then_some("26.1215.41732")
}

fn verified_version(info: &PackageInfo, size: u64, hash: &str) -> Option<String> {
    let item = info.download.as_ref()?;
    (item.size == size && item.sha256 == hash).then(|| info.version.clone())
}

#[cfg(target_os = "linux")]
fn local_version(arch: &str, size: u64, hash: &str) -> Result<String, String> {
    if let Some(version) = offline_version(arch, size, hash) {
        return Ok(version.into());
    }
    // Accept a previously acquired OpenAI list from the system APT store,
    // never arbitrary checksums or packages found next to the imported file.
    for suffix in ["lz4", "xz", "gz", ""] {
        let path = format!(
            "/var/lib/apt/lists/persistent.oaistatic.com_codex-app-prod_linux_deb_dists_stable_main_binary-{arch}_Packages{}",
            if suffix.is_empty() {
                String::new()
            } else {
                format!(".{suffix}")
            }
        );
        if Path::new(&path).is_file()
            && let Ok(output) = run("/usr/lib/apt/apt-helper", &["cat-file", &path], 5)
            && output.status.success()
            && let Some(package) = release(&String::from_utf8_lossy(&output.stdout), arch)
            && let Some(version) = verified_version(&package, size, hash)
        {
            return Ok(version);
        }
    }
    let info = published(arch).ok_or("离线清单未收录此包，请联网核对 OpenAI 官方版本。")?;
    verified_version(&info, size, hash)
        .ok_or_else(|| "文件大小或 SHA-256 与本机架构的 OpenAI 官方 DEB 不符。".into())
}

// Only inspect a private staged file after its digest matched a trusted entry.
#[cfg(target_os = "linux")]
pub(super) fn inspect_package(path: &Path, arch: &str) -> Result<PackageInfo, String> {
    let path = path
        .to_str()
        .filter(|s| s.starts_with('/') && s.ends_with(".deb"))
        .ok_or("DEB 路径无效。")?;
    let out = run("/usr/bin/dpkg-deb", &["--field", path], 12)?;
    if out.status.success()
        && let Some(info) = package(&String::from_utf8_lossy(&out.stdout), arch)
    {
        return Ok(info);
    }
    Err("无法确认 ChatGPT 包名、维护者、依赖或架构。".into())
}

#[cfg(target_os = "linux")]
pub(super) fn prepare(
    action: Action,
    local: Option<&Path>,
    arch: &str,
    expected: &str,
    progress: &Progress,
) -> Result<Plan, String> {
    if !matches!(arch, "amd64" | "arm64") {
        return Err("此架构没有 ChatGPT DEB。".into());
    }
    let current = installed(arch)?;
    if action == Action::Repair {
        // Use the requirements of the version the user actually inspected.
        progress.stage("正在核对依赖变更…");
        let info = current
            .filter(|pkg| pkg.version == expected)
            .or_else(|| published(arch).filter(|pkg| pkg.version == expected))
            .ok_or("未能确认所选版本的依赖，请重新检查更新。")?;
        return Ok(apt_plan(&info, true)?.confirmation(action, &info.version));
    }
    let (mut info, staged) = if let Some(path) = local {
        if !path
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("deb"))
        {
            return Err("请选择 OpenAI 的 .deb 文件。".into());
        }
        let (staged, hash) = progress.stage_local(path, ".deb")?;
        progress.stage("正在核对本地包来源…");
        let size = staged.metadata().map_err(|_| "无法读取暂存包。")?.len();
        let expected = local_version(arch, size, &hash)?;
        let info = inspect_package(&staged, arch)?;
        if info.version != expected {
            return Err("DEB 控制信息与清单中的版本不符。".into());
        }
        (info, Some(staged))
    } else {
        progress.stage("正在获取 OpenAI 官方清单…");
        let info = published(arch).ok_or("无法取得 OpenAI 官方版本及校验信息。")?;
        (info, None)
    };
    let action = if let Some(current) = current {
        let current_version = current.version;
        if newer(&current_version, &info.version) != Some(true) {
            return Err(format!(
                "安装包 {} 不高于当前版本 {}，请选用新版。",
                info.version, current_version
            ));
        }
        Action::Update
    } else {
        Action::Install
    };
    let staged = if staged.is_some() {
        staged
    } else {
        let asset = info.download.as_ref().ok_or("官方清单缺少安装包信息。")?;
        let file = progress.download(
            &format!("{REPO}/{}", asset.filename),
            ".deb",
            Some(asset.size),
            Some(&asset.sha256),
        )?;
        let actual = inspect_package(&file, arch)?;
        if actual.version != info.version || actual.depends != info.depends {
            return Err("DEB 版本或依赖与官方清单不符。".into());
        }
        Some(file)
    };
    info.staged = staged.as_ref().map(|p| p.to_path_buf());
    progress.stage("正在核对安装计划…");
    let mut apt = apt_plan(&info, false)?;
    apt.file = staged;
    Ok(apt.confirmation(action, &info.version))
}

#[cfg(target_os = "linux")]
pub(super) struct AptPlan {
    file: Option<TempPath>,
    stamp: Option<(u64, std::time::SystemTime, u64)>,
    additional: Vec<String>,
}

#[cfg(target_os = "linux")]
fn stamp(path: &Path) -> Result<(u64, std::time::SystemTime, u64), String> {
    use std::os::unix::fs::MetadataExt;
    let meta = path.symlink_metadata().map_err(|_| "暂存 DEB 已丢失。")?;
    if !meta.is_file() || meta.mode() & 0o022 != 0 {
        return Err("暂存 DEB 的类型或写入权限不安全。".into());
    }
    Ok((
        meta.ino(),
        meta.modified().map_err(|_| "无法核对 DEB 修改时间。")?,
        meta.len(),
    ))
}

#[cfg(target_os = "linux")]
pub(super) fn apt_plan(info: &PackageInfo, repair: bool) -> Result<AptPlan, String> {
    let (stamp, (success, output)) = if repair {
        (None, solve(&info.depends)?)
    } else {
        let path = info.staged.as_deref().ok_or("缺少已校验的 DEB。")?;
        (
            Some(stamp(path)?),
            simulate(&["install", path.to_str().ok_or("暂存 DEB 路径无效。")?])?,
        )
    };
    if !success {
        let reason = simulation("ChatGPT", false, &output)
            .map(|r| format!("无法满足：{}", r.detail))
            .unwrap_or_else(|| "APT 无法完成预检，请检查软件源或现有包冲突。".to_owned());
        return Err(reason);
    }
    let additional =
        additions(&output, (!repair).then_some(info.version.as_str())).map_err(|err| {
            if err.is_empty() {
                "无法确认 APT 变更范围，请检查系统包状态。".to_owned()
            } else {
                err
            }
        })?;
    if repair && additional.is_empty() {
        return Err("已满足本次依赖，无需补装。".into());
    }
    Ok(AptPlan {
        file: None,
        stamp,
        additional,
    })
}

#[cfg(target_os = "linux")]
impl AptPlan {
    fn confirmation(self, action: Action, version: &str) -> Plan {
        let summary = if action == Action::Repair {
            format!("补装 ChatGPT {version} 的依赖")
        } else {
            format!("{} ChatGPT {version}", action.label())
        };
        let mut detail = if self.file.is_some() {
            "OpenAI 官方 DEB 已校验。安装包会配置官方更新源。".to_owned()
        } else {
            "本次只补装依赖。".to_owned()
        };
        if !self.additional.is_empty() {
            detail.push_str(&format!(
                "\n新增 {} 个软件包：{}。",
                self.additional.len(),
                self.additional.join("、")
            ));
        }
        detail.push_str("\n继续后由系统请求管理员授权。");
        Plan::new(action, version, summary, detail, PlanKind::Apt(self))
    }

    pub(super) fn apply(self) -> Result<String, String> {
        use std::process::{Command, Stdio};
        let mut command = Command::new("/usr/bin/pkexec");
        // Explicitly list every approved package and version. The fixed
        // command has no shell, no arbitrary options and no remove/downgrade
        // override; GUI confirmation precedes this native authorization.
        command
            .args(["--disable-internal-agent", APT])
            .args(COMMON)
            // All expected changes are named. Any further implicit packages
            // would require a fresh prompt, which --trivial-only rejects.
            .args(["--trivial-only", "install"]);
        if let Some(file) = &self.file {
            if Some(stamp(file)?) != self.stamp {
                return Err("暂存 DEB 已变化，请重新选择安装包。".into());
            }
            command.arg(file.as_os_str());
        } else if self.stamp.is_some() || self.additional.is_empty() {
            return Err("缺少已确认的软件包。".into());
        }
        // Do not kill an in-flight dpkg transaction on the metadata timeout.
        let code = command
            .args(&self.additional)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map_err(|_| "无法启动系统授权服务，请检查 PolicyKit。")?
            .code();
        match code {
            Some(0) if self.file.is_some() => Ok("ChatGPT 安装完成。".into()),
            Some(0) => Ok("已补装 ChatGPT 依赖。".into()),
            Some(126) => Err("已取消系统授权。".into()),
            Some(127) => Err("系统未授权，请检查图形授权服务。".into()),
            _ => Err("APT 未完成操作，请检查软件源、包管理器占用或系统变更。".into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_metadata_keeps_versions_alternatives_and_pre_depends() {
        let amd = "Package: chatgpt\nVersion: 26.7.101\nArchitecture: amd64\nMaintainer: OpenAI <support@openai.com>\nDepends: libx11-6";
        let arm = "Package: chatgpt\nVersion: 26.7.103\nArchitecture: arm64\nMaintainer: OpenAI <support@openai.com>\nPre-Depends: libc6 (>= 2.28)\nDepends: libssl3 (>= 3),\n liba | libb\nRecommends: git";
        let pkg = release(&format!("{amd}\n\n{arm}"), "arm64").unwrap();
        assert_eq!(pkg.version, "26.7.103");
        assert_eq!(pkg.depends, "libc6 (>= 2.28), libssl3 (>= 3), liba | libb");
        assert!(release(amd, "arm64").is_none());
        assert!(release(&amd.replace("OpenAI", "Third party"), "amd64").is_none());
        assert!(release(&format!("{amd}\n\n{amd}"), "amd64").is_none());
    }

    #[test]
    fn apt_simulation_distinguishes_satisfied_missing_and_unresolvable_packages() {
        let ok = "0 upgraded, 0 newly installed, 0 to remove and 8 not upgraded.";
        assert_eq!(simulation("26.7", true, ok).unwrap().tone, Tone::Good);
        let pending = simulation("ChatGPT 26.7", true,
            "Inst libssl3 (3.0.1 stable [arm64])\nConf libssl3 (3.0.1 stable [arm64])\nInst libx11-6 (1.1 stable [arm64])").unwrap();
        assert_eq!(pending.tone, Tone::Attention);
        assert_eq!(pending.version, "26.7");
        assert_eq!(pending.action, Some(Action::Repair));
        assert!(pending.status.contains('2'));
        assert!(pending.detail.contains("libssl3、libx11-6"));
        let broken = simulation(
            "26.7",
            false,
            "satisfy:command-line : Depends: libssl3 (>= 3) but it is not installable",
        )
        .unwrap();
        assert!(broken.detail.contains("libssl3"));
        assert_ne!(broken.status, pending.status);
        assert!(simulation("26.7", false, ok).is_none());
        assert!(simulation("26.7", true, "Reading package lists…").is_none());
        assert!(simulation("26.7", true, &format!("{ok}\nConf broken-package")).is_none());
    }

    #[test]
    fn only_official_architecture_hash_size_and_pool_path_can_be_staged() {
        let record = format!(
            "Package: chatgpt\nVersion: 26.7.101\nArchitecture: amd64\nMaintainer: OpenAI <support@openai.com>\nDepends: libx11-6\nFilename: pool/main/c/chatgpt/chatgpt_26.7.101_amd64.deb\nSize: 254\nSHA256: {}",
            "a".repeat(64)
        );
        let info = release(&record, "amd64").unwrap();
        let download = info.download.as_ref().unwrap();
        assert_eq!(
            download.filename,
            "pool/main/c/chatgpt/chatgpt_26.7.101_amd64.deb"
        );
        assert_eq!(
            verified_version(&info, 254, &"a".repeat(64)).as_deref(),
            Some("26.7.101")
        );
        assert!(verified_version(&info, 254, &"b".repeat(64)).is_none());
        assert!(verified_version(&info, 255, &"a".repeat(64)).is_none());
        assert!(
            offline_version(
                "arm64",
                538_519_154,
                "35f490c7ccc48228f34078d1f226149cd768b306c2015d8e0538b11101041ba1"
            )
            .is_none()
        );
        assert!(
            package(
                &record.replace("support@openai.com", "support@example.invalid"),
                "amd64"
            )
            .is_none()
        );
        assert!(package(&record.replace("libx11-6", "--allow-downgrades"), "amd64").is_none());
        assert!(
            package(&record.replace("pool/main", "pool/.."), "amd64")
                .unwrap()
                .download
                .is_none()
        );
        assert!(
            package(
                &record.replace("Version: 26.7.101", "Version: 26.1\nVersion: 26.7.101"),
                "amd64"
            )
            .is_none()
        );
    }

    #[test]
    fn transaction_keeps_exact_versions_and_rejects_unsafe_or_unrelated_changes() {
        let plan = "Inst libssl3:arm64 (3.0.3-1 stable [arm64])\nInst chatgpt [26.7] (26.8 local-deb [arm64])\nConf chatgpt (26.8 local-deb [arm64])";
        assert_eq!(
            additions(plan, Some("26.8")).unwrap(),
            ["libssl3:arm64=3.0.3-1"]
        );
        assert!(additions(plan, Some("26.9")).is_err());
        assert!(additions(plan, None).is_err());
        for line in [
            "Remv editor [1.0]",
            "Purg libfoo [1.2]",
            "Inst libc6 (1 [arm64])",
            "Inst libcairo2 [1.0] (1.1 [arm64])",
            "Inst -o (1 [arm64])",
            "Inst libx (1;echo [arm64])",
            "Conf pending (1 [arm64])",
            "The following packages will be DOWNGRADED:",
        ] {
            assert!(
                additions(&format!("{plan}\n{line}"), Some("26.8")).is_err(),
                "{line}"
            );
        }
    }
}
