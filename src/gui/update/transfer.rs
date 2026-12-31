//! Update downloads run on a dedicated worker. The UI can interrupt both the
//! initial HTTP request and a stalled response without waiting for a timeout.
use super::*;
use crate::gui::download::{self, Failure};
use tokio::sync::watch;

#[derive(Debug)]
pub(super) enum DownloadError {
    Retry(UpdateDownload, u64),
    Failed(String),
}

impl From<String> for DownloadError {
    fn from(message: String) -> Self {
        Self::Failed(message)
    }
}

pub(super) struct DownloadProgress {
    pub(super) downloaded: AtomicU64,
    pub(super) resumed: AtomicBool,
    pub(super) total: u64,
    pub(super) result: Mutex<Option<Result<DownloadedUpdate, DownloadError>>>,
    cancel: watch::Sender<bool>,
}

impl DownloadProgress {
    pub(super) fn new(total: u64) -> Self {
        Self {
            downloaded: AtomicU64::new(0),
            resumed: AtomicBool::new(false),
            total,
            result: Mutex::new(None),
            cancel: watch::Sender::new(false),
        }
    }

    pub(super) fn cancel(&self) {
        // Retain early cancellation, including before the worker subscribes.
        self.cancel.send_replace(true);
    }

    pub(super) fn cancelled(&self) -> bool {
        *self.cancel.borrow()
    }
}

pub(super) fn download_update(
    text: GuiText,
    download: &UpdateDownload,
    progress: &DownloadProgress,
) -> Result<DownloadedUpdate, DownloadError> {
    if progress.cancelled() {
        return Err(text.update_download_cancelled().to_owned().into());
    }
    let path = crate::gui::daemon_config_path().unwrap_or_else(crate::gui::app_support_config_path);
    let config = crate::config::AppConfig::load_or_default(&path).map_err(|err| err.to_string())?;
    let builder = crate::outbound_http::apply_async_proxy(
        reqwest::Client::builder().https_only(true),
        &config.outbound_proxy,
        config.local_listen_port(),
    )
    .map_err(|err| err.to_string())?;
    run_download(text, download, progress, builder, &download::directory())
}

fn run_download(
    text: GuiText,
    download: &UpdateDownload,
    progress: &DownloadProgress,
    builder: reqwest::ClientBuilder,
    directory: &Path,
) -> Result<DownloadedUpdate, DownloadError> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|err| text.update_client_failed(&update_error_details(&err)))?;
    let mut cancel = progress.cancel.subscribe();
    let result = runtime.block_on(async {
        let transfer = async {
            let client = builder
                .connect_timeout(CHECK_TIMEOUT)
                .read_timeout(DOWNLOAD_STALL_TIMEOUT)
                .user_agent("TianCaiSpaceHub")
                .no_gzip()
                .no_deflate()
                .no_brotli()
                .no_zstd()
                .redirect(update_redirect_policy())
                .build()
                .map_err(|err| text.update_client_failed(&update_error_details(&err)))?;
            let package = download::Package {
                url: &download.url,
                suffix: &format!(".{}", download.platform.asset().1),
                size: Some(download.size),
                sha256: Some(&download.sha256),
                limit: MAX_UPDATE_BYTES,
            };
            let report = |done, _, resumed| {
                progress.resumed.store(resumed, Ordering::Relaxed);
                progress.downloaded.store(done, Ordering::Relaxed);
            };
            let path = package
                .fetch(&client, directory, || progress.cancelled(), report)
                .await
                .map_err(|error| match error {
                    Failure::Interrupted(saved) => DownloadError::Retry(download.clone(), saved),
                    Failure::Http(status, saved) if saved > 0 || status.is_server_error() => {
                        DownloadError::Retry(download.clone(), saved)
                    }
                    Failure::Http(status, _) => text
                        .update_download_http_failed(&download.url, &status.to_string())
                        .into(),
                    Failure::Cancelled => text.update_download_cancelled().to_owned().into(),
                    Failure::Io(err) => text
                        .update_download_failed(&download.url, &update_error_details(&err))
                        .into(),
                    Failure::Size(expected, actual) => text.update_size_mismatch(expected, actual).into(),
                    Failure::Checksum(actual) => text
                        .update_checksum_mismatch(&download.sha256, &actual)
                        .into(),
                })?;
            Ok(DownloadedUpdate { path, url: download.url.clone() })
        };
        // Dropping the losing future closes its response and removes any
        // partially written NamedTempFile before the worker reports completion.
        tokio::select! {
            biased;
            _ = cancel.wait_for(|cancelled| *cancelled) => Err(text.update_download_cancelled().to_owned().into()),
            result = transfer => result,
        }
    });
    // In particular, do not wait for an outstanding blocking DNS lookup.
    runtime.shutdown_background();
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gui::text::GuiLocale;
    use sha2::{Digest, Sha256};
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    const BYTES: &[u8] = b"synthetic installer payload";

    fn fixture(url: String) -> UpdateDownload {
        UpdateDownload {
            url,
            sha256: format!("{:x}", Sha256::digest(BYTES)),
            size: BYTES.len() as u64,
            platform: Platform::Windows,
        }
    }

    #[tokio::test]
    async fn retry_reuses_only_verified_installer_bytes_and_rejects_bad_size_or_digest() {
        let (url, requests) = download::tests::serve(vec![
            "200 OK\r\nContent-Length: 8\r\n\r\nabc",
            "206 Partial Content\r\nContent-Range: bytes 3-7/8\r\nContent-Length: 5\r\n\r\ndefgh",
            "200 OK\r\nContent-Length: 7\r\n\r\nabcdefg",
            "200 OK\r\nContent-Length: 9\r\n\r\nabcdefghi",
            "200 OK\r\nContent-Length: 8\r\n\r\nBADBYTES",
        ])
        .await;
        tokio::task::spawn_blocking(move || {
            let dir = download::tests::temporary_directory();
            let text = GuiText::new(GuiLocale::EnUs);
            let download = UpdateDownload {
                url,
                size: 8,
                sha256: hex::encode(Sha256::digest(b"abcdefgh")),
                platform: Platform::Windows,
            };
            let fetch = |item: &UpdateDownload, progress: &DownloadProgress| {
                run_download(text, item, progress, reqwest::Client::builder().no_proxy(), dir.path())
            };
            let Err(DownloadError::Retry(retry, 3)) = fetch(&download, &DownloadProgress::new(8)) else {
                panic!("missing retry")
            };
            let progress = DownloadProgress::new(8);
            let update = fetch(&retry, &progress).unwrap();
            assert!(progress.resumed.load(Ordering::Relaxed));
            assert_eq!(progress.downloaded.load(Ordering::Relaxed), 8);
            assert_eq!(fs::read(&update.path).unwrap(), b"abcdefgh");
            drop(update);
            for reason in ["size", "size", "SHA256"] {
                let result = fetch(&download, &DownloadProgress::new(8));
                assert!(matches!(result,
                    Err(DownloadError::Failed(message)) if message.contains(reason)
                ));
                assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 0);
            }
        }).await.unwrap();
        assert!(requests.await.unwrap()[1].contains("range: bytes=3-"));
    }

    #[tokio::test]
    async fn cancellation_interrupts_stalled_headers_and_body_and_discards_partial_file() {
        use tokio::time::timeout;

        for partial_body in [false, true] {
            let text = GuiText::new(GuiLocale::EnUs);
            let dir = download::tests::temporary_directory();
            let directory = dir.path().to_owned();
            let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
            let download = fixture(format!(
                "http://{}/test.msi",
                listener.local_addr().unwrap()
            ));
            let progress = Arc::new(DownloadProgress::new(download.size));
            let worker = progress.clone();
            let (done, result) = tokio::sync::oneshot::channel();
            thread::spawn(move || {
                let result = run_download(
                    text,
                    &download,
                    &worker,
                    reqwest::Client::builder().no_proxy(),
                    &directory,
                );
                let _ = done.send(result);
            });
            let mut socket = timeout(Duration::from_secs(5), async {
                let (mut socket, _) = listener.accept().await.unwrap();
                let mut request = [0; 2048];
                assert!(socket.read(&mut request).await.unwrap() > 0);
                if partial_body {
                    let first = format!(
                        "HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\nabc",
                        BYTES.len()
                    );
                    socket.write_all(first.as_bytes()).await.unwrap();
                    while progress.downloaded.load(Ordering::Relaxed) == 0 {
                        tokio::time::sleep(Duration::from_millis(5)).await;
                    }
                    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
                }
                socket
            })
            .await
            .expect("worker must reach the stalled request");
            // The peer stays connected. No further bytes or EOF can wake the worker.
            progress.cancel();
            let error = timeout(Duration::from_secs(2), result)
                .await
                .expect("cancel must not wait for the download timeout")
                .unwrap()
                .unwrap_err();
            assert!(
                matches!(error, DownloadError::Failed(message) if message == text.update_download_cancelled())
            );
            assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
            let _ = socket.shutdown().await;
        }
    }
}
