//! Store activation and Store deployment are independent: neither proves the
//! version changed. The view verifies the registered package on return.
use super::{
    Action,
    windows::{STORE_ID, open},
};
use std::{
    io::Read,
    os::windows::{ffi::OsStrExt, process::CommandExt},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::mpsc,
    thread,
};

pub(in crate::gui::client_management) enum Event {
    Progress(u8),
    Finished { opened: bool, submitted: bool },
}

pub(in crate::gui::client_management) fn show() -> bool {
    open(&format!("ms-windows-store://pdp/?ProductId={STORE_ID}"))
        || open(&format!("https://apps.microsoft.com/detail/{STORE_ID}"))
}

pub(in crate::gui::client_management) fn start(action: Action) -> mpsc::Receiver<Event> {
    let (send, receive) = mpsc::channel();
    thread::spawn(move || {
        let opened = show();
        let submitted = submit(action, &send);
        let _ = send.send(Event::Finished { opened, submitted });
    });
    receive
}

// Never run a similarly named command from PATH or the current directory.
// Require an App Execution Alias under the named Microsoft package family.
fn alias(relative: &str) -> Option<PathBuf> {
    let base = PathBuf::from(std::env::var_os("LOCALAPPDATA")?);
    let path = base.join(r"Microsoft\WindowsApps").join(relative);
    (path.is_absolute() && is_execution_alias(&path)).then_some(path)
}

fn is_execution_alias(path: &Path) -> bool {
    use windows_sys::Win32::{
        Foundation::INVALID_HANDLE_VALUE,
        Storage::FileSystem::{FindClose, FindFirstFileW, WIN32_FIND_DATAW},
    };
    const IO_REPARSE_TAG_APPEXECLINK: u32 = 0x8000001b;
    let wide: Vec<_> = path.as_os_str().encode_wide().chain(Some(0)).collect();
    // SAFETY: wide is NUL-terminated; the result is initialized on success.
    unsafe {
        let mut data = std::mem::zeroed::<WIN32_FIND_DATAW>();
        let handle = FindFirstFileW(wide.as_ptr(), &mut data);
        if handle == INVALID_HANDLE_VALUE {
            return false;
        }
        FindClose(handle);
        data.dwReserved0 == IO_REPARSE_TAG_APPEXECLINK
    }
}

#[derive(Clone, Copy)]
enum Client {
    Store,
    WinGet,
}

impl Client {
    fn args(self, action: Action) -> Vec<&'static str> {
        let update = action == Action::Update;
        match self {
            // Store CLI preview uses --apply for a single installed package.
            Self::Store if update => vec!["update", "OpenAI.Codex_2p2nqsd0c76g0", "--apply"],
            Self::Store => vec!["install", STORE_ID],
            Self::WinGet => vec![
                if update { "upgrade" } else { "install" },
                "--id",
                STORE_ID,
                "--exact",
                "--source",
                "msstore",
                "--disable-interactivity",
            ],
        }
    }
}

fn submit(action: Action, send: &mpsc::Sender<Event>) -> bool {
    let clients = [
        (
            Client::Store,
            r"Microsoft.WindowsStore_8wekyb3d8bbwe\store.exe",
        ),
        (
            Client::WinGet,
            r"Microsoft.DesktopAppInstaller_8wekyb3d8bbwe\winget.exe",
        ),
    ];
    for (client, relative) in clients {
        let Some(exe) = alias(relative) else { continue };
        let Ok(mut child) = Command::new(exe)
            .args(client.args(action))
            .creation_flags(0x08000000)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
        else {
            continue;
        };
        // WinGet can print unrelated index download progress. Use only Store's
        // single-product progress stream, and never pass command output to the UI.
        if let Some(mut out) = child.stdout.take() {
            if matches!(client, Client::Store) {
                read_progress(out, |p| {
                    let _ = send.send(Event::Progress(p));
                });
            } else {
                let _ = std::io::copy(&mut out, &mut std::io::sink());
            }
        }
        // Never retry with another manager once an operation has started.
        return child.wait().is_ok_and(|s| s.success());
    }
    false
}

// Accept integer percentages across read boundaries. A terminal 100% still
// needs a registered-version check and is never itself a completion signal.
fn read_progress(input: impl Read, mut report: impl FnMut(u8)) {
    let mut digits = 0u16;
    let mut last = 0;
    for byte in std::io::BufReader::new(input).bytes().map_while(Result::ok) {
        match byte {
            b'0'..=b'9' => digits = (digits * 10 + (byte - b'0') as u16).min(101),
            0 => continue, // UTF-16 console output
            b'.' | b',' if digits > 0 => digits = 101,
            b'%' if (1..=100).contains(&digits) && digits != last => {
                last = digits;
                report(digits as u8);
                digits = 0;
            }
            _ => digits = 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_one_store_product_is_requested_and_no_agreements_are_accepted() {
        for client in [Client::Store, Client::WinGet] {
            let args = client.args(Action::Update);
            assert!(args.contains(&"9PLM9XGG6VKS") || args.contains(&"OpenAI.Codex_2p2nqsd0c76g0"));
            assert!(!args.iter().any(|s| s.contains("accept-") || *s == "--all"));
        }
        assert!(
            Client::WinGet
                .args(Action::Update)
                .windows(2)
                .any(|s| s == ["--source", "msstore"])
        );
    }

    #[test]
    fn store_progress_does_not_invent_percentages_or_forward_other_output() {
        let mut updates = Vec::new();
        read_progress(
            &b"Ready: 0%\r\nDownloading: 21%\r21%\r99\0%\0\n100%\n200%\n42.5%\nexit 0"[..],
            |p| updates.push(p),
        );
        assert_eq!(updates, [21, 99, 100]);
    }
}
