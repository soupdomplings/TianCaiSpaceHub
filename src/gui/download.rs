//! Shared byte transfer only. Each caller supplies its own source restrictions,
//! proxy, timeouts and package policy. Installation stays with the caller.
mod cache;
#[cfg(test)]
pub(in crate::gui) mod tests;

use cache::Stage;
use reqwest::{Client, Response, StatusCode, header};
use sha2::{Digest, Sha256};
use std::{
    io::{self, Read, Seek, Write},
    path::{Path, PathBuf},
};
use tempfile::TempPath;

pub(super) fn directory() -> PathBuf {
    super::app_support_config_path().with_file_name("download-cache")
}

pub(super) fn format_download_bytes(bytes: u64) -> String {
    const MIB: f64 = 1024.0 * 1024.0;
    const KIB: f64 = 1024.0;
    let bytes_f = bytes as f64;
    if bytes_f >= MIB {
        format!("{:.1} MB", bytes_f / MIB)
    } else if bytes_f >= KIB {
        format!("{:.0} KB", bytes_f / KIB)
    } else {
        format!("{bytes} B")
    }
}

pub(super) struct Package<'a> {
    pub url: &'a str,
    pub suffix: &'a str,
    pub size: Option<u64>,
    pub sha256: Option<&'a str>,
    pub limit: u64,
}

#[derive(Debug)]
pub(super) enum Failure {
    Interrupted(u64),
    Http(StatusCode, u64),
    Cancelled,
    Size(u64, u64),
    Checksum(String),
    Io(io::Error),
}

impl From<io::Error> for Failure {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

fn strong_tag(s: &str) -> bool {
    (2..=80).contains(&s.len())
        && s.starts_with('"')
        && s.ends_with('"')
        && s.as_bytes()[1..s.len() - 1]
            .iter()
            .all(|&b| b == b'!' || (b'#'..=b'~').contains(&b))
}

fn etag(response: &Response) -> Option<&str> {
    response
        .headers()
        .get(header::ETAG)?
        .to_str()
        .ok()
        .filter(|s| strong_tag(s))
}

fn identity(response: &Response) -> bool {
    response
        .headers()
        .get_all(header::CONTENT_ENCODING)
        .iter()
        .all(|v| v.as_bytes().eq_ignore_ascii_case(b"identity"))
}

impl Package<'_> {
    fn range_total(&self, response: &Response, stage: &Stage) -> Option<u64> {
        let mut values = response.headers().get_all(header::CONTENT_RANGE).iter();
        let value = values.next()?.to_str().ok()?.strip_prefix("bytes ")?;
        let (span, total) = value.split_once('/')?;
        let (start, end) = span.split_once('-')?;
        let total = total.parse::<u64>().ok()?;
        (values.next().is_none()
            && stage.offset > 0
            && stage.offset < total
            && total <= self.limit
            && start.parse::<u64>().ok()? == stage.offset
            && end.parse::<u64>().ok()? == total - 1
            && self.size.is_none_or(|s| s == total)
            && response
                .content_length()
                .is_none_or(|s| s == total - stage.offset)
            && (self.sha256.is_some()
                || (stage.tag.is_some() && stage.tag.as_deref() == etag(response)))
            && identity(response))
        .then_some(total)
    }

    pub async fn fetch(
        &self,
        client: &Client,
        directory: &Path,
        cancelled: impl Fn() -> bool,
        progress: impl Fn(u64, Option<u64>, bool),
    ) -> Result<TempPath, Failure> {
        if let Some(size) = self.size
            && (size == 0 || size > self.limit)
        {
            return Err(Failure::Size(self.limit, size));
        }
        let mut stage = Stage::open(directory, self)?;
        let sha_known = self.sha256.is_some();
        let (mut response, total) = loop {
            if cancelled() {
                return Err(Failure::Cancelled);
            }
            let mut request = client
                .get(self.url)
                .header(header::ACCEPT_ENCODING, "identity");
            if stage.offset > 0 {
                request = request.header(header::RANGE, format!("bytes={}-", stage.offset));
                if let Some(tag) = &stage.tag {
                    request = request.header(header::IF_RANGE, tag);
                }
            }
            let offset = stage.offset;
            let Ok(response) = request.send().await else {
                return Err(Failure::Interrupted(stage.save(offset, sha_known)));
            };
            let status = response.status();
            if status == StatusCode::PARTIAL_CONTENT
                && let Some(total) = self.range_total(&response, &stage)
            {
                break (response, Some(total));
            }
            if offset > 0
                && matches!(
                    status,
                    StatusCode::RANGE_NOT_SATISFIABLE | StatusCode::PARTIAL_CONTENT
                )
            {
                // A stale or malformed range gets exactly one fresh request.
                stage.file.as_file().set_len(0)?;
                stage.offset = 0;
                stage.tag = None;
                continue;
            }
            if !status.is_success() {
                return Err(Failure::Http(status, stage.save(offset, sha_known)));
            }
            if status != StatusCode::OK
                || !identity(&response)
                || response.headers().contains_key(header::CONTENT_RANGE)
            {
                return Err(Failure::Interrupted(stage.save(offset, sha_known)));
            }
            // A server ignoring Range already sent a fresh body. Reuse it.
            if offset > 0 {
                stage.file.as_file().set_len(0)?;
                stage.offset = 0;
            }
            if !sha_known {
                stage.tag = etag(&response).map(str::to_owned)
            }
            let length = response.content_length();
            if let Some(len) = length
                && (len == 0 || len > self.limit || self.size.is_some_and(|s| s != len))
            {
                return Err(Failure::Size(self.size.unwrap_or(self.limit), len));
            }
            break (response, self.size.or(length));
        };

        let mut hash = Sha256::new();
        let mut done = stage.offset;
        let resumed = done > 0;
        progress(done, total, resumed);
        if resumed && sha_known {
            let mut buffer = vec![0; 128 * 1024];
            let mut remaining = done;
            while remaining > 0 {
                if cancelled() {
                    return Err(Failure::Cancelled);
                }
                let n = remaining.min(buffer.len() as u64) as usize;
                stage.file.read_exact(&mut buffer[..n])?;
                hash.update(&buffer[..n]);
                remaining -= n as u64;
            }
        } else if resumed {
            stage.file.seek(io::SeekFrom::Start(done))?;
        }
        loop {
            if cancelled() {
                return Err(Failure::Cancelled);
            }
            let chunk = match response.chunk().await {
                Ok(Some(chunk)) => chunk,
                Ok(None) if done > 0 && total.is_none_or(|size| size == done) => break,
                _ => {
                    if total == Some(done) {
                        return Err(Failure::Interrupted(0));
                    }
                    return Err(Failure::Interrupted(stage.save(done, sha_known)));
                }
            };
            done += chunk.len() as u64;
            if done > total.unwrap_or(self.limit) {
                return Err(Failure::Size(total.unwrap_or(self.limit), done));
            }
            stage.file.write_all(&chunk)?;
            if sha_known {
                hash.update(&chunk)
            }
            progress(done, total, resumed);
        }
        if cancelled() {
            return Err(Failure::Cancelled);
        }
        if let Some(expected) = self.sha256 {
            let actual = hex::encode(hash.finalize());
            if !expected.eq_ignore_ascii_case(&actual) {
                return Err(Failure::Checksum(actual));
            }
        }
        stage.file.flush()?;
        Ok(stage.file.into_temp_path())
    }
}
