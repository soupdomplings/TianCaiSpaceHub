//! Update downloads run on a dedicated worker. The UI can interrupt both the
//! initial HTTP request and a stalled response without waiting for a timeout.
use super::*;
use sha2::{Digest, Sha256};
use std::io::Write;
use tokio::sync::watch;

pub(super) struct DownloadProgress {
    pub(super) downloaded: AtomicU64,
    pub(super) total: u64,
    pub(super) result: Mutex<Option<Result<DownloadedUpdate, String>>>,
    cancel: watch::Sender<bool>,
}

impl DownloadProgress {
    pub(super) fn new(total: u64) -> Self {
        Self {
            downloaded: AtomicU64::new(0),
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
) -> Result<DownloadedUpdate, String> {
    if progress.cancelled() {
        return Err(text.update_download_cancelled().into());
    }
    let path = crate::gui::daemon_config_path().unwrap_or_else(crate::gui::app_support_config_path);
    let config = crate::config::AppConfig::load_or_default(&path).map_err(|err| err.to_string())?;
    let builder = crate::outbound_http::apply_async_proxy(
        reqwest::Client::builder().https_only(true),
        &config.outbound_proxy,
        config.local_listen_port(),
    )
    .map_err(|err| err.to_string())?;
    run_download(text, download, progress, builder, &std::env::temp_dir())
}

fn run_download(
    text: GuiText,
    download: &UpdateDownload,
    progress: &DownloadProgress,
    builder: reqwest::ClientBuilder,
    directory: &Path,
) -> Result<DownloadedUpdate, String> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|err| text.update_client_failed(&update_error_details(&err)))?;
    let mut cancel = progress.cancel.subscribe();
    let result = runtime.block_on(async {
        let transfer = async {
            let client = builder
                .connect_timeout(CHECK_TIMEOUT)
                .timeout(DOWNLOAD_TIMEOUT)
                .redirect(update_redirect_policy())
                .build()
                .map_err(|err| text.update_client_failed(&update_error_details(&err)))?;
            let url = &download.url;
            let response = client
                .get(url)
                .header("User-Agent", "TianCaiSpaceHub")
                .send()
                .await
                .map_err(|err| text.update_download_failed(url, &update_error_details(&err)))?;
            if !response.status().is_success() {
                return Err(text.update_download_http_failed(url, &response.status().to_string()));
            }
            let mut file = tempfile::Builder::new()
                .prefix("TianCaiSpaceHub-update-")
                .suffix(&format!(".{}", download.platform.asset().1))
                .tempfile_in(directory)
                .map_err(|err| text.update_download_failed(url, &update_error_details(&err)))?;
            verify_download(text, download, progress, response, &mut file).await?;
            Ok(DownloadedUpdate {
                path: file.into_temp_path(),
                url: url.clone(),
            })
        };
        // Dropping the losing future closes its response and removes any
        // partially written NamedTempFile before the worker reports completion.
        tokio::select! {
            biased;
            _ = cancel.wait_for(|cancelled| *cancelled) => Err(text.update_download_cancelled().into()),
            result = transfer => result,
        }
    });
    // In particular, do not wait for an outstanding blocking DNS lookup.
    runtime.shutdown_background();
    result
}

async fn verify_download(
    text: GuiText,
    download: &UpdateDownload,
    progress: &DownloadProgress,
    mut response: reqwest::Response,
    mut target: impl Write,
) -> Result<(), String> {
    let error = |error: &(dyn Error + 'static)| {
        text.update_download_failed(&download.url, &update_error_details(error))
    };
    let mut hasher = Sha256::new();
    let mut downloaded = 0;
    while let Some(chunk) = response.chunk().await.map_err(|err| error(&err))? {
        // The stream may have buffered many chunks without yielding to select.
        if progress.cancelled() {
            return Err(text.update_download_cancelled().into());
        }
        downloaded += chunk.len() as u64;
        if downloaded > download.size {
            return Err(text.update_size_mismatch(download.size, downloaded));
        }
        target.write_all(&chunk).map_err(|err| error(&err))?;
        hasher.update(&chunk);
        progress.downloaded.store(downloaded, Ordering::Relaxed);
    }
    if progress.cancelled() {
        return Err(text.update_download_cancelled().into());
    }
    if downloaded != download.size {
        return Err(text.update_size_mismatch(download.size, downloaded));
    }
    let actual = format!("{:x}", hasher.finalize());
    if actual != download.sha256 {
        return Err(text.update_checksum_mismatch(&download.sha256, &actual));
    }
    target.flush().map_err(|err| error(&err))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gui::text::GuiLocale;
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

    fn response(bytes: &[u8]) -> reqwest::Response {
        axum::http::Response::new(reqwest::Body::from(bytes.to_vec())).into()
    }

    #[tokio::test]
    async fn checks_received_file_size_and_sha_before_it_can_be_kept() {
        let text = GuiText::new(GuiLocale::EnUs);
        let download = fixture("https://example.invalid/test.msi".into());
        let progress = DownloadProgress::new(download.size);
        let mut staged = Vec::new();
        verify_download(text, &download, &progress, response(BYTES), &mut staged)
            .await
            .unwrap();
        assert_eq!(staged, BYTES);
        for (invalid, reason) in [
            (BYTES[1..].to_vec(), "size"),
            ([BYTES, b"!"].concat(), "size"),
            (vec![b'a'; BYTES.len()], "SHA256"),
        ] {
            let error = verify_download(text, &download, &progress, response(&invalid), Vec::new())
                .await
                .unwrap_err();
            assert!(error.contains(reason), "{error}");
        }
        progress.cancel();
        staged.clear();
        assert!(
            verify_download(text, &download, &progress, response(BYTES), &mut staged)
                .await
                .is_err()
        );
        assert!(staged.is_empty());
    }

    #[tokio::test]
    async fn cancellation_interrupts_stalled_headers_and_body_and_discards_partial_file() {
        use tokio::time::timeout;

        for partial_body in [false, true] {
            let text = GuiText::new(GuiLocale::EnUs);
            let dir = tempfile::tempdir().unwrap();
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
            assert_eq!(error, text.update_download_cancelled());
            assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
            let _ = socket.shutdown().await;
        }
    }
}
