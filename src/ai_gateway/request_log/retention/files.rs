//! Only runtime files owned by Hub. SQLite and its sidecars are never mutated here.
use super::MIB;
use std::{
    fs::{self, File, OpenOptions},
    io::{self, BufRead, BufReader, Read, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

struct LogFile {
    path: PathBuf,
    bytes: u64,
    modified: SystemTime,
    archive: bool,
}

pub(super) struct Inventory {
    files: Vec<LogFile>,
    pub bytes: u64,
}

fn owned(name: &str) -> Option<bool> {
    let (base, suffix) = name.split_once(".log")?;
    if !matches!(
        base,
        "codexhub-daemon-startup"
            | "codexhub-chain"
            | "codexhub-client-restart"
            | "codexhub-update"
            | "codexhub-ai-gateway"
    ) {
        return None;
    }
    if suffix.is_empty() {
        Some(false)
    } else {
        suffix
            .strip_prefix('.')?
            .parse::<u32>()
            .ok()
            .filter(|n| *n > 0)
            .map(|_| true)
    }
}

fn regular(meta: &fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if meta.file_attributes() & 0x400 != 0 {
            return false;
        }
    }
    meta.is_file() && !meta.file_type().is_symlink()
}

fn db_file_bytes(path: PathBuf) -> io::Result<u64> {
    match fs::symlink_metadata(path) {
        Ok(meta) if regular(&meta) => Ok(meta.len()),
        Ok(_) => Err(io::Error::other("invalid log database path")),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(0),
        Err(e) => Err(e),
    }
}

pub(super) fn database_bytes(path: &Path) -> io::Result<u64> {
    super::super::companion_database_paths(path)
        .into_iter()
        .map(db_file_bytes)
        .sum()
}

pub(super) fn shared_memory_bytes(path: &Path) -> io::Result<u64> {
    let [_, _, shm] = super::super::companion_database_paths(path);
    db_file_bytes(shm)
}

impl Inventory {
    pub fn read(dir: &Path) -> anyhow::Result<Self> {
        let mut files = vec![];
        let mut bytes = 0;
        if dir.try_exists()? {
            crate::desktop::transaction::reject_links(dir)?;
            for item in fs::read_dir(dir)? {
                let item = item?;
                let Some(archive) = item.file_name().to_str().and_then(owned) else {
                    continue;
                };
                let meta = match item.metadata() {
                    Ok(meta) => meta,
                    Err(e) if e.kind() == io::ErrorKind::NotFound => continue,
                    Err(e) => return Err(e.into()),
                };
                if regular(&meta) && meta.len() > 0 && single_link(&File::open(item.path())?) {
                    bytes += meta.len();
                    files.push(LogFile {
                        path: item.path(),
                        bytes: meta.len(),
                        modified: meta.modified()?,
                        archive,
                    });
                }
            }
        }
        Ok(Self { files, bytes })
    }

    pub fn prune(
        &mut self,
        cutoff: Option<i64>,
        target: u64,
        enabled: &impl Fn() -> bool,
    ) -> anyhow::Result<u64> {
        // Drop old archives before disturbing active logs. Trim the largest
        // live file first so that one noisy process doesn't erase every file.
        self.files.sort_by_key(|file| {
            (
                !file.archive,
                if file.archive {
                    file.modified
                } else {
                    UNIX_EPOCH
                },
                std::cmp::Reverse(file.bytes),
            )
        });
        let before = self.bytes;
        for entry in &self.files {
            if !enabled() || (cutoff.is_none() && self.bytes <= target) {
                break;
            }
            let keep = target.saturating_sub(self.bytes.saturating_sub(entry.bytes));
            let removed =
                crate::chain_log::maintain(&entry.path, || entry.trim(cutoff, keep, enabled))?;
            self.bytes = self.bytes.saturating_sub(removed);
        }
        Ok(before.saturating_sub(self.bytes))
    }
}

impl LogFile {
    fn trim(
        &self,
        cutoff: Option<i64>,
        keep: u64,
        enabled: &impl Fn() -> bool,
    ) -> anyhow::Result<u64> {
        let mut opts = OpenOptions::new();
        opts.read(true).write(true);
        #[cfg(windows)]
        {
            use std::os::windows::fs::OpenOptionsExt;
            opts.custom_flags(
                windows_sys::Win32::Storage::FileSystem::FILE_FLAG_OPEN_REPARSE_POINT,
            );
        }
        #[cfg(target_os = "macos")]
        {
            use std::os::unix::fs::OpenOptionsExt;
            opts.custom_flags(libc::O_NOFOLLOW);
        }
        let mut file = match opts.open(&self.path) {
            Ok(f) => f,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(0),
            Err(e) => return Err(e.into()),
        };
        let meta = file.metadata()?;
        if !regular(&meta) || !single_link(&file) || meta.len() < self.bytes {
            return Ok(0);
        }
        let len = meta.len();
        let offset = if let Some(ms) = cutoff {
            let modified = meta
                .modified()?
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default();
            // Windows can defer mtime updates while an append handle is
            // open. Trust record headers over the directory timestamp.
            expired_prefix(&mut file, len, ms, enabled)?.unwrap_or_else(|| {
                if modified.as_millis() < ms.max(0) as u128 {
                    len
                } else {
                    0
                }
            })
        } else if self.archive {
            len
        } else {
            // Retain the requested budget, with a small diagnostic tail.
            let start = len.saturating_sub(keep.max(64 * 1024));
            if start == 0 {
                return Ok(0);
            }
            file.seek(SeekFrom::Start(start - 1))?;
            let mut tail = BufReader::new((&mut file).take(len - start + 1));
            let next = start - 1 + tail.skip_until(b'\n')? as u64;
            if next == len { start } else { next }
        };
        if offset == 0 || !enabled() {
            return Ok(0);
        }
        if offset == len && self.archive && file.metadata()?.len() == len {
            drop(file);
            fs::remove_file(&self.path)?;
        } else {
            shift_tail(&mut file, offset)?;
        }
        Ok(offset)
    }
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

#[cfg(not(windows))]
fn single_link(file: &File) -> bool {
    use std::os::unix::fs::MetadataExt;
    file.metadata().is_ok_and(|meta| meta.nlink() == 1)
}

fn timestamp(line: &[u8]) -> Option<i64> {
    if let Some(rest) = line
        .strip_prefix(b"[ts_ms=")
        .or_else(|| line.strip_prefix(b"===== codexhub start ts_ms="))
    {
        let end = rest.iter().position(|b| !b.is_ascii_digit())?;
        return std::str::from_utf8(&rest[..end]).ok()?.parse().ok();
    }
    // tracing_subscriber's UTC format. Never match dates inside a message.
    if line.get(10) != Some(&b'T') {
        return None;
    }
    let end = line.iter().position(|b| *b == b'Z')?;
    let iso = std::str::from_utf8(&line[..=end]).ok()?;
    Some(
        chrono::DateTime::parse_from_rfc3339(iso)
            .ok()?
            .timestamp_millis(),
    )
}

/// Log records are appended in time order. Continuation lines belong to
/// the previous header. Stop at the first retained record, including its body.
fn expired_prefix(
    file: &mut File,
    len: u64,
    cutoff: i64,
    enabled: &impl Fn() -> bool,
) -> io::Result<Option<u64>> {
    let mut reader = BufReader::with_capacity(128 * 1024, file.take(len));
    let mut head = Vec::with_capacity(96);
    let mut pos = 0u64;
    let mut next_check = 16 * MIB;
    let mut seen_old = false;
    while pos < len {
        head.clear();
        let n = reader.by_ref().take(96).read_until(b'\n', &mut head)?;
        if n == 0 {
            break;
        }
        if let Some(time) = timestamp(&head) {
            if time >= cutoff {
                return Ok(Some(if seen_old { pos } else { 0 }));
            }
            seen_old = true;
        }
        pos += n as u64;
        if !head.ends_with(b"\n") {
            pos += reader.skip_until(b'\n')? as u64;
        }
        if !seen_old && pos >= MIB {
            return Ok(None);
        }
        if pos >= next_check {
            if !enabled() {
                return Ok(Some(0));
            }
            next_check = pos + 16 * MIB;
        }
    }
    Ok(seen_old.then_some(pos))
}

/// Keep the file identity: daemon stdout and stderr already hold append
/// handles. Move forward in bounded chunks and include new writes at EOF.
fn shift_tail(file: &mut File, offset: u64) -> io::Result<()> {
    let mut buf = vec![0u8; 256 * 1024];
    let mut read_at = offset;
    let mut move_to_end = || -> io::Result<()> {
        let end = file.metadata()?.len();
        while read_at < end {
            let n = (end - read_at).min(buf.len() as u64) as usize;
            file.seek(SeekFrom::Start(read_at))?;
            file.read_exact(&mut buf[..n])?;
            file.seek(SeekFrom::Start(read_at - offset))?;
            file.write_all(&buf[..n])?;
            read_at += n as u64;
        }
        Ok(())
    };
    move_to_end()?;
    let _out = io::stdout().lock();
    let _err = io::stderr().lock();
    move_to_end()?;
    file.set_len(read_at - offset)
}
