//! Only interrupted network transfers are published as .part files. Claim a
//! prefix by renaming it to a private staging name before opening it for writes.
use super::{Package, strong_tag};
use crate::desktop::transaction::reject_links;
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File},
    io,
    path::{Path, PathBuf},
    time::{Duration, SystemTime},
};
use tempfile::NamedTempFile;

const MAX_AGE: Duration = Duration::from_secs(7 * 24 * 60 * 60);
const BUDGET: u64 = 4 * 1024 * 1024 * 1024;

pub(super) struct Stage {
    pub file: NamedTempFile,
    pub offset: u64,
    pub tag: Option<String>,
    key: Option<String>,
}

impl Stage {
    pub fn open(directory: &Path, package: &Package<'_>) -> io::Result<Self> {
        let mut builder = tempfile::Builder::new();
        builder.prefix("Hub-download-").suffix(package.suffix);
        if reject_links(directory).is_err() || fs::create_dir_all(directory).is_err() {
            return Ok(Self {
                file: builder.tempfile()?,
                offset: 0,
                tag: None,
                key: None,
            });
        }
        let identity = format!(
            "{}\n{}\n{:?}\n{}",
            package.url,
            package.suffix,
            package.size,
            package.sha256.unwrap_or_default().to_ascii_lowercase()
        );
        let key = hex::encode(Sha256::digest(identity));
        let prefix = find(directory, &key, package.sha256.is_some());
        if let Some((path, tag)) = prefix {
            // Rename (not copy) in the same directory. Another process can win
            // this race; in that case start an independent, fresh transfer.
            let private = builder.tempfile_in(directory)?.into_temp_path();
            if fs::rename(&path, &private).is_ok()
                && reject_links(&private).is_ok()
                && let Ok(file) = File::options().read(true).write(true).open(&private)
                && single_link(&file)
            {
                let offset = file.metadata()?.len();
                if offset > 0 && offset < package.size.unwrap_or(package.limit) {
                    return Ok(Self {
                        file: NamedTempFile::from_parts(file, private),
                        offset,
                        tag,
                        key: Some(key),
                    });
                }
            }
        }
        Ok(Self {
            file: builder.tempfile_in(directory)?,
            offset: 0,
            tag: None,
            key: Some(key),
        })
    }

    pub fn save(self, done: u64, sha_known: bool) -> u64 {
        let Some(key) = self.key.filter(|_| done > 0) else {
            return 0;
        };
        let marker = if sha_known {
            "sha".to_owned()
        } else if let Some(tag) = self.tag {
            hex::encode(tag)
        } else {
            return 0;
        };
        let path = self
            .file
            .path()
            .with_file_name(format!("{key}.{marker}.part"));
        if self.file.persist_noclobber(path).is_ok() {
            done
        } else {
            0
        }
    }
}

// Never prune staged/verified installers or follow arbitrary directory entries.
// Only the original package identity hash and (for mutable URLs) a bounded
// strong ETag are used; never persist a redirected URL or its signed query.
fn find(directory: &Path, key: &str, sha_known: bool) -> Option<(PathBuf, Option<String>)> {
    let mut entries = Vec::new();
    for entry in fs::read_dir(directory).ok()?.flatten() {
        let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
            continue;
        };
        let Some((id, marker)) = name.strip_suffix(".part").and_then(|s| s.split_once('.')) else {
            continue;
        };
        if id.len() != 64 || !id.bytes().all(|b| b.is_ascii_hexdigit()) {
            continue;
        }
        let tag = if marker == "sha" {
            None
        } else {
            let Some(tag) = (marker.len() <= 160)
                .then(|| hex::decode(marker).ok())
                .flatten()
                .and_then(|v| String::from_utf8(v).ok())
                .filter(|tag| strong_tag(tag))
            else {
                continue;
            };
            Some(tag)
        };
        let Ok(meta) = entry.metadata() else { continue };
        if !meta.is_file() || reject_links(&entry.path()).is_err() {
            continue;
        }
        let Ok(time) = meta.modified() else { continue };
        entries.push((
            time,
            meta.len(),
            entry.path(),
            id == key && sha_known == tag.is_none(),
            tag,
        ));
    }
    entries.sort_unstable_by_key(|item| std::cmp::Reverse(item.0));
    let mut used = 0;
    let mut selected = None;
    for (time, bytes, path, matches, tag) in entries {
        if SystemTime::now().duration_since(time).unwrap_or_default() > MAX_AGE
            || bytes > BUDGET - used
            || (matches && selected.is_some())
        {
            let _ = fs::remove_file(path);
        } else {
            used += bytes;
            if matches {
                selected = Some((path, tag));
            }
        }
    }
    selected
}

#[cfg(windows)]
fn single_link(file: &File) -> bool {
    use std::os::windows::io::AsRawHandle;
    use windows_sys::Win32::Storage::FileSystem::{
        BY_HANDLE_FILE_INFORMATION, GetFileInformationByHandle,
    };
    let mut info: BY_HANDLE_FILE_INFORMATION = unsafe { std::mem::zeroed() };
    unsafe {
        GetFileInformationByHandle(file.as_raw_handle(), &mut info) != 0 && info.nNumberOfLinks == 1
    }
}

#[cfg(unix)]
fn single_link(file: &File) -> bool {
    use std::os::unix::fs::MetadataExt;
    file.metadata().is_ok_and(|meta| meta.nlink() == 1)
}
