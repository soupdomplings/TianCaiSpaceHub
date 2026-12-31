//! Temporary, cancellable transfers of client installers. Hub updates have
//! their own release policy and do not inherit these hosts or package types.
use crate::gui::download::{self, Failure};
use reqwest::{Url, redirect};
use sha2::{Digest, Sha256};
use std::{
    fs::File,
    io::{Read, Write},
    path::Path,
    sync::Mutex,
    time::Duration,
};
use tempfile::{NamedTempFile, TempPath};
use tokio::sync::watch;

const LIMIT: u64 = 1024 * 1024 * 1024;
const CANCELLED: &str = "已取消";

fn package_limit(suffix: &str) -> Result<u64, String> {
    match suffix {
        ".msix" | ".msixbundle" => Ok(3 * LIMIT),
        ".tar.gz" | ".dmg" | ".deb" => Ok(LIMIT),
        _ => Err("不支持的安装包格式".into()),
    }
}

pub(super) fn trusted(url: &Url, assets: bool) -> bool {
    if url.scheme() != "https"
        || url.port().is_some()
        || !url.username().is_empty()
        || url.password().is_some()
    {
        return false;
    }
    #[cfg(windows)]
    if !assets && super::desktop::history::is_metadata(url.as_str()) {
        return true;
    }
    match url.host_str().unwrap_or_default() {
        "persistent.oaistatic.com" => url.path().starts_with("/codex-app-prod/"),
        "github.com" => url.path().starts_with("/openai/codex/releases/download/"),
        "release-assets.githubusercontent.com" | "objects.githubusercontent.com" => true,
        "api.github.com" => !assets && url.path().starts_with("/repos/openai/codex/releases/"),
        "registry.npmjs.org" | "formulae.brew.sh" => !assets,
        "raw.githubusercontent.com" => {
            !assets && url.path().starts_with("/Homebrew/homebrew-cask/")
        }
        _ => false,
    }
}

pub(super) fn redirects(assets: bool) -> redirect::Policy {
    redirect::Policy::custom(move |next| {
        if next.previous().len() < 6 && trusted(next.url(), assets) {
            next.follow()
        } else {
            next.error("安装源地址无效")
        }
    })
}

#[derive(Default)]
struct Status {
    stage: String,
    done: u64,
    total: Option<u64>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Preparing,
    Cancelled,
    Applying,
}

pub(super) struct Progress {
    phase: watch::Sender<Phase>,
    status: Mutex<Status>,
}

impl Progress {
    pub(super) fn new() -> Self {
        Self {
            phase: watch::Sender::new(Phase::Preparing),
            status: Mutex::default(),
        }
    }

    pub(super) fn cancel(&self) {
        self.advance(Phase::Cancelled);
    }
    pub(super) fn cancelled(&self) -> bool {
        *self.phase.borrow() == Phase::Cancelled
    }
    pub(super) fn begin_apply(&self) -> bool {
        self.advance(Phase::Applying)
    }
    pub(super) fn applying(&self) -> bool {
        *self.phase.borrow() == Phase::Applying
    }
    // Only one of Cancel and the handoff to a system installer may win.
    fn advance(&self, next: Phase) -> bool {
        self.phase.send_if_modified(|phase| {
            if *phase != Phase::Preparing {
                return false;
            }
            *phase = next;
            true
        })
    }
    pub(super) fn stage(&self, stage: &str) {
        *self.status.lock().unwrap() = Status {
            stage: stage.into(),
            ..Status::default()
        };
    }
    pub(super) fn message(&self) -> String {
        let s = self.status.lock().unwrap();
        if self.cancelled() {
            return "正在取消…".into();
        }
        if s.done == 0 {
            return s.stage.clone();
        }
        let mb = s.done as f64 / 1_048_576.;
        if let Some(total) = s.total {
            format!(
                "{}  {}%  ·  {:.1} / {:.1} MB",
                s.stage,
                100 * s.done / total,
                mb,
                total as f64 / 1_048_576.
            )
        } else {
            format!("{}  {:.1} MB", s.stage, mb)
        }
    }
    pub(super) fn stage_local(
        &self,
        path: &Path,
        suffix: &str,
    ) -> Result<(TempPath, String), String> {
        if !path.is_file() {
            return Err("请选择完整的安装文件".into());
        }
        let mut input = File::open(path).map_err(|_| "无法打开所选文件")?;
        let bytes = input.metadata().map_err(|_| "无法读取文件大小")?.len();
        let mut file = Staging::new(self, suffix, "正在核验本地包", Some(bytes))?;
        let mut chunk = vec![0; 128 * 1024];
        loop {
            let n = input.read(&mut chunk).map_err(|_| "读取文件失败")?;
            if n == 0 {
                break;
            }
            file.append(&chunk[..n])?;
        }
        file.finish(None)
    }

    pub(super) fn download(
        &self,
        url: &str,
        suffix: &str,
        size: Option<u64>,
        sha256: Option<&str>,
    ) -> Result<TempPath, String> {
        let url = Url::parse(url)
            .ok()
            .filter(|u| trusted(u, true))
            .ok_or("安装包来源不受支持")?;
        if self.cancelled() {
            return Err(CANCELLED.into());
        }
        self.stage("正在连接下载源…");
        let path =
            crate::gui::daemon_config_path().unwrap_or_else(crate::gui::app_support_config_path);
        let config =
            crate::config::AppConfig::load_or_default(&path).map_err(|_| "无法读取出站网络设置")?;
        let client = crate::outbound_http::apply_async_proxy(
            reqwest::Client::builder().https_only(true),
            &config.outbound_proxy,
            config.local_listen_port(),
        )
        .map_err(|_| "请检查出站代理设置")?
        .user_agent(concat!("TianCaiSpaceHub/", env!("CARGO_PKG_VERSION")))
        .no_gzip()
        .no_deflate()
        .no_brotli()
        .no_zstd()
        .redirect(if suffix == ".msix" {
            redirect::Policy::none()
        } else {
            redirects(true)
        })
        .connect_timeout(Duration::from_secs(20))
        .read_timeout(Duration::from_secs(60))
        .timeout(Duration::from_secs(1800))
        .build()
        .map_err(|_| "无法连接下载源")?;
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .map_err(|_| "无法启动下载")?;
        let mut stop = self.phase.subscribe();
        let result = rt.block_on(async {
            let package = download::Package {
                url: url.as_str(),
                suffix,
                size,
                sha256,
                limit: package_limit(suffix)?,
            };
            let directory = download::directory();
            let transfer = async {
                package
                    .fetch(
                        &client,
                        &directory,
                        || self.cancelled(),
                        |done, total, resumed| {
                            let mut status = self.status.lock().unwrap();
                            let stage = if resumed {
                                "正在续传"
                            } else {
                                "正在下载"
                            };
                            if status.stage != stage {
                                status.stage = stage.into()
                            }
                            status.done = done;
                            status.total = total;
                        },
                    )
                    .await
                    .map_err(|error| match error {
                        Failure::Interrupted(0) => "下载中断，请检查网络后重试".to_owned(),
                        Failure::Http(status, 0) => {
                            format!("安装包下载失败（HTTP {}）", status.as_u16())
                        }
                        Failure::Interrupted(saved) | Failure::Http(_, saved) => format!(
                            "下载中断，已保留 {}，重试同一版本可续传。",
                            download::format_download_bytes(saved)
                        ),
                        Failure::Size(..) => "安装包大小与发布信息不符或超过上限".into(),
                        Failure::Checksum(_) => "安装包校验失败，请重新获取官方原包".into(),
                        Failure::Cancelled => CANCELLED.into(),
                        Failure::Io(_) => "无法保存安装包，请检查可用空间".into(),
                    })
            };
            tokio::select! {
                biased;
                _=stop.wait_for(|p|*p == Phase::Cancelled)=>Err(CANCELLED.into()),
                result=transfer=>result,
            }
        });
        rt.shutdown_background();
        if result.is_ok() {
            self.stage("正在核对安装信息…");
        }
        result
    }
}

struct Staging<'a> {
    progress: &'a Progress,
    file: NamedTempFile,
    digest: Sha256,
    done: u64,
    total: Option<u64>,
}

impl<'a> Staging<'a> {
    fn new(
        progress: &'a Progress,
        suffix: &str,
        stage: &str,
        total: Option<u64>,
    ) -> Result<Self, String> {
        if progress.cancelled() {
            return Err(CANCELLED.into());
        }
        let limit = package_limit(suffix)?;
        if total.is_some_and(|t| t == 0 || t > limit) {
            return Err(format!("安装包为空或超过 {} GB", limit / LIMIT));
        }
        let file = tempfile::Builder::new()
            .prefix("Hub-client-")
            .suffix(suffix)
            .tempfile()
            .map_err(|_| "无法创建临时文件")?;
        *progress.status.lock().unwrap() = Status {
            stage: stage.into(),
            done: 0,
            total,
        };
        Ok(Self {
            progress,
            file,
            digest: Sha256::new(),
            done: 0,
            total,
        })
    }
    fn append(&mut self, chunk: &[u8]) -> Result<(), String> {
        if self.progress.cancelled() {
            return Err(CANCELLED.into());
        }
        self.done += chunk.len() as u64;
        if self.done > self.total.unwrap_or(LIMIT) {
            return Err("安装包大于预期".into());
        }
        self.file
            .write_all(chunk)
            .map_err(|_| "无法保存安装包，请检查可用空间")?;
        self.digest.update(chunk);
        self.progress.status.lock().unwrap().done = self.done;
        Ok(())
    }
    fn finish(mut self, sha256: Option<&str>) -> Result<(TempPath, String), String> {
        if self.progress.cancelled() {
            return Err(CANCELLED.into());
        }
        if self.done == 0 || self.total.is_some_and(|size| size != self.done) {
            return Err("安装包不完整".into());
        }
        let actual = hex::encode(self.digest.finalize());
        if sha256.is_some_and(|expected| !expected.eq_ignore_ascii_case(&actual)) {
            return Err("安装包校验失败，请重新获取官方原包".into());
        }
        self.file.flush().map_err(|_| "保存安装包失败")?;
        self.progress.stage("正在核对安装信息…");
        Ok((self.file.into_temp_path(), actual))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn transfers_reject_wrong_hosts_truncation_and_substitution() {
        let trusted_url = |s| trusted(&Url::parse(s).unwrap(), true);
        assert!(trusted_url(
            "https://github.com/openai/codex/releases/download/rust-v0.1.0/package.tar.gz"
        ));
        assert!(trusted_url(
            "https://persistent.oaistatic.com/codex-app-prod/linux/deb/a.deb"
        ));
        for s in [
            "http://github.com/openai/codex/releases/download/a/b",
            "https://github.com/another/tool/releases/download/a/b",
            "https://persistent.oaistatic.com.example/codex-app-prod/Codex.dmg",
            "https://a@persistent.oaistatic.com/codex-app-prod/a.deb",
        ] {
            assert!(!trusted_url(s));
        }
        let progress = Progress::new();
        for (count, expected) in [(2, None), (3, Some("invalid")), (4, None)] {
            let mut file = Staging::new(&progress, ".tar.gz", "", Some(3)).unwrap();
            let path = file.file.path().to_path_buf();
            assert!(
                file.append(&[0; 4][..count])
                    .and_then(|_| file.finish(expected))
                    .is_err()
            );
            assert!(!path.exists());
        }
    }
    #[test]
    fn cancel_cleans_staged_files_without_modifying_input() {
        let progress = Progress::new();
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("input.deb");
        std::fs::write(&path, b"fixture").unwrap();
        let (copy, digest) = progress.stage_local(&path, ".deb").unwrap();
        assert_eq!(digest, hex::encode(Sha256::digest(b"fixture")));
        assert_ne!(copy.to_path_buf(), path);
        let staged = copy.to_path_buf();
        drop(copy);
        assert!(!staged.exists());
        let mut file = Staging::new(&progress, ".deb", "", Some(3)).unwrap();
        file.append(b"ab").unwrap();
        let partial = file.file.path().to_owned();
        progress.cancel();
        assert!(file.append(b"c").is_err());
        assert!(file.finish(None).is_err());
        assert!(!partial.exists());
        assert!(progress.stage_local(&path, ".deb").is_err());
        assert_eq!(std::fs::read(path).unwrap(), b"fixture");
    }
}
