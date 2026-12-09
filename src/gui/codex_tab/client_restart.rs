//! Quit the registered Windows desktop application after local confirmation.
use anyhow::{Context, Result, bail, ensure};
use std::{
    collections::{HashMap, HashSet},
    ffi::OsString,
    os::windows::{
        ffi::OsStringExt,
        io::{AsRawHandle, FromRawHandle, OwnedHandle},
    },
    path::{Path, PathBuf},
    ptr::null_mut,
    time::{Duration, Instant},
};
use windows_sys::Win32::{
    Foundation::*,
    Security::{
        GetLengthSid, GetTokenInformation, TOKEN_QUERY, TOKEN_USER, TokenSessionId, TokenUser,
    },
    Storage::Packaging::Appx::{
        GetPackageFullName, GetPackagePathByFullName, GetPackagesByPackageFamily,
    },
    System::{Diagnostics::ToolHelp::*, Threading::*},
    UI::WindowsAndMessaging::*,
};

const FAMILY: &str = "OpenAI.Codex_2p2nqsd0c76g0";
const CHECK_INTERVAL: Duration = Duration::from_millis(250);

struct Trace {
    attempt: uuid::Uuid,
    start: Instant,
}
impl Trace {
    fn event(&self, event: &str, details: impl std::fmt::Display) {
        crate::gui::daemon::write_client_restart_log(&format!(
            "[codex_client_restart] event={event} attempt={} action=quit elapsed_ms={} {details}",
            self.attempt,
            self.start.elapsed().as_millis()
        ));
    }
}

pub(super) fn log_observation(attempt: uuid::Uuid) {
    let trace = Trace {
        attempt,
        start: Instant::now(),
    };
    let observe = || -> Result<()> {
        let packages = registered_packages()?;
        let caller = login(unsafe { GetCurrentProcess() })?;
        let processes = desktop_processes(&packages, &caller, false)?;
        let (summary, _) = observe_windows(&processes)?;
        trace.event("observation", summary);
        Ok(())
    };
    if let Err(e) = observe() {
        trace.event("observation_failed", e);
    }
}

pub(super) fn quit(attempt: uuid::Uuid) -> Result<(), String> {
    let trace = Trace {
        attempt,
        start: Instant::now(),
    };
    trace.event("confirmed", "");
    let _guard = crate::codex_access::repair().map_err(|err| {
        trace.event("failed", "stage=lock");
        format!("{err:#}")
    })?;
    let result = run(&trace);
    match &result {
        Ok(()) => trace.event("finished", "outcome=exited"),
        Err(err) => trace.event("failed", format_args!("detail={err}")),
    }
    result.map_err(|e| format!("{e:#}"))
}

// Notice and confirmation are shown by the caller before taking the lock.
fn run(trace: &Trace) -> Result<()> {
    trace.event("lookup", "target=registered_desktop");
    let packages = registered_packages()?;
    let caller = login(unsafe { GetCurrentProcess() })?;
    let old = desktop_processes(&packages, &caller, true)?;
    let (snapshot, windows) = observe_windows(&old)?;
    trace.event("initial", snapshot);
    let mut posted = 0;
    let mut failed = 0;
    for (window, _) in windows {
        if !window.still_owned() {
            continue;
        }
        if unsafe { PostMessageW(window.hwnd, WM_CLOSE, 0, 0) } != 0 {
            posted += 1;
        } else {
            failed += 1;
        }
    }
    trace.event(
        "close_requested",
        format_args!("posted={posted} failed={failed}"),
    );
    // Keep the inspected handles: PID reuse or a newly opened desktop must
    // never expand the set eligible for the confirmed forced shutdown.
    let all_exited = || -> Result<bool> {
        for p in &old {
            if !p.exited()? {
                return Ok(false);
            }
        }
        Ok(true)
    };
    finish_quit(
        |ms| wait_for(ms, all_exited),
        || {
            let mut forced = 0;
            for p in &old {
                if p.exited()? {
                    continue;
                }
                forced += 1;
                if unsafe { TerminateProcess(p.handle.as_raw_handle(), 1) } == 0 {
                    let error = std::io::Error::last_os_error();
                    if !p.exited()? {
                        trace.event(
                            "forced_exit_failed",
                            format_args!(
                                "attempted={forced} win32={}",
                                error.raw_os_error().unwrap_or(0)
                            ),
                        );
                        bail!("Windows 未允许退出当前桌面客户端，请手动退出后再试（{error}）。");
                    }
                }
            }
            trace.event("forced_exit", format_args!("processes={forced}"));
            Ok(())
        },
        || {
            // Packages and process identities may change if the user opens an
            // updated client during shutdown. This snapshot is always read-only.
            let current = desktop_processes(&registered_packages()?, &caller, false)?;
            let mut live = 0;
            for process in current {
                if !process.exited()? {
                    live += 1;
                }
            }
            trace.event("exit_check", format_args!("processes={live}"));
            Ok(live)
        },
        || std::thread::sleep(Duration::from_millis(650)),
    )
}

fn finish_quit(
    mut exited: impl FnMut(Duration) -> Result<bool>,
    force: impl FnOnce() -> Result<()>,
    mut current_count: impl FnMut() -> Result<usize>,
    settle: impl FnOnce(),
) -> Result<()> {
    if !exited(Duration::from_secs(5))? {
        force()?;
        ensure!(
            exited(Duration::from_secs(4))?,
            "桌面客户端仍在退出，请稍后再试。"
        );
    }
    let recheck = |count| -> Result<()> {
        ensure!(
            count == 0,
            "检测到新出现的 ChatGPT 桌面进程。请退出新实例后再试。"
        );
        Ok(())
    };
    recheck(current_count()?)?;
    settle();
    recheck(current_count()?)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum WindowState {
    NoProcess,
    NoMainWindow,
    Hidden,
    Cloaked,
    Offscreen,
    Unknown,
    Hung,
    Minimized,
    Visible,
    Foreground,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Summary {
    processes: usize,
    windows: usize,
    state: WindowState,
}
impl std::fmt::Display for Summary {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "processes={} windows={} state={:?}",
            self.processes, self.windows, self.state
        )
    }
}
#[derive(Clone, Copy)]
struct AppWindow {
    hwnd: HWND,
    pid: u32,
}
impl AppWindow {
    fn still_owned(self) -> bool {
        let mut current = 0;
        unsafe { GetWindowThreadProcessId(self.hwnd, &mut current) };
        self.pid == current && current != 0
    }
}

fn summarize(processes: usize, windows: &[(AppWindow, WindowState)]) -> Summary {
    let state = windows
        .iter()
        .map(|(_, state)| *state)
        .max()
        .unwrap_or(if processes == 0 {
            WindowState::NoProcess
        } else {
            WindowState::NoMainWindow
        });
    Summary {
        processes,
        windows: windows.len(),
        state,
    }
}
#[derive(Clone, Copy)]
struct WindowSignals {
    hung: bool,
    visible: bool,
    iconic: bool,
    cloaked: Option<bool>,
    on_screen: Option<bool>,
    foreground: bool,
}
impl WindowSignals {
    fn classify(self) -> WindowState {
        match self {
            Self { hung: true, .. } => WindowState::Hung,
            Self { visible: false, .. } => WindowState::Hidden,
            Self { iconic: true, .. } => WindowState::Minimized,
            Self {
                cloaked: Some(true),
                ..
            } => WindowState::Cloaked,
            Self { cloaked: None, .. }
            | Self {
                on_screen: None, ..
            } => WindowState::Unknown,
            Self {
                on_screen: Some(false),
                ..
            } => WindowState::Offscreen,
            Self {
                foreground: true, ..
            } => WindowState::Foreground,
            _ => WindowState::Visible,
        }
    }
}
fn window_state(window: HWND) -> WindowState {
    unsafe {
        let mut cloaked = 0u32;
        let hr = DwmGetWindowAttribute(window, 14, (&mut cloaked as *mut u32).cast(), 4);
        let mut rect: RECT = std::mem::zeroed();
        let valid_rect = GetWindowRect(window, &mut rect) != 0
            && rect.right > rect.left
            && rect.bottom > rect.top;
        WindowSignals {
            hung: IsHungAppWindow(window) != 0,
            visible: IsWindowVisible(window) != 0,
            iconic: IsIconic(window) != 0,
            cloaked: (hr >= 0).then_some(cloaked != 0),
            on_screen: valid_rect.then(|| !MonitorFromWindow(window, 0).is_null()),
            foreground: GetForegroundWindow() == window,
        }
        .classify()
    }
}
fn observe_windows(
    processes: &[DesktopProcess],
) -> Result<(Summary, Vec<(AppWindow, WindowState)>)> {
    let mut pids = HashSet::new();
    for process in processes {
        if !process.exited()? {
            pids.insert(process.pid);
        }
    }
    let windows = if pids.is_empty() {
        Vec::new()
    } else {
        app_windows(&pids)?
            .into_iter()
            .filter(|window| window.still_owned())
            .map(|window| (window, window_state(window.hwnd)))
            .collect()
    };
    Ok((summarize(pids.len(), &windows), windows))
}
#[link(name = "user32")]
unsafe extern "system" {
    fn MonitorFromWindow(hwnd: HWND, flags: u32) -> *mut std::ffi::c_void;
}

#[link(name = "dwmapi")]
unsafe extern "system" {
    fn DwmGetWindowAttribute(hwnd: HWND, attr: u32, out: *mut std::ffi::c_void, size: u32) -> i32;
}

fn wait_for(duration: Duration, mut ready: impl FnMut() -> Result<bool>) -> Result<bool> {
    let until = Instant::now() + duration;
    loop {
        if ready()? {
            return Ok(true);
        }
        if Instant::now() >= until {
            return Ok(false);
        }
        std::thread::sleep(CHECK_INTERVAL);
    }
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}
fn registered_packages() -> Result<HashMap<String, PathBuf>> {
    let family = wide(FAMILY);
    let (mut count, mut len) = (0, 0);
    let rc = unsafe {
        GetPackagesByPackageFamily(
            family.as_ptr(),
            &mut count,
            null_mut(),
            &mut len,
            null_mut(),
        )
    };
    ensure!(
        rc == ERROR_INSUFFICIENT_BUFFER && count > 0 && len > 0,
        "未能在当前 Windows 用户下找到已注册的 ChatGPT / Codex 桌面应用（{rc}）。"
    );
    let mut names = vec![null_mut(); count as usize];
    let mut buffer = vec![0; len as usize];
    let rc = unsafe {
        GetPackagesByPackageFamily(
            family.as_ptr(),
            &mut count,
            names.as_mut_ptr(),
            &mut len,
            buffer.as_mut_ptr(),
        )
    };
    ensure!(rc == ERROR_SUCCESS, "读取桌面应用的注册信息失败（{rc}）。");
    let mut packages = HashMap::new();
    for name in names.into_iter().take(count as usize) {
        let offset = (name as usize)
            .checked_sub(buffer.as_ptr() as usize)
            .context("桌面应用注册信息无效。")?;
        let slice = buffer.get(offset / 2..).context("桌面应用注册信息无效。")?;
        let end = slice
            .iter()
            .position(|c| *c == 0)
            .context("桌面包名无效。")?;
        let full_name = String::from_utf16(&slice[..end])?;
        let mut path = vec![0u16; 32_768];
        let mut len = path.len() as u32;
        let rc = unsafe { GetPackagePathByFullName(name, &mut len, path.as_mut_ptr()) };
        ensure!(
            rc == ERROR_SUCCESS,
            "Windows 无法核对当前用户已注册桌面应用的安装位置（{rc}）。"
        );
        let end = path
            .iter()
            .position(|c| *c == 0)
            .context("桌面安装路径无效。")?;
        packages.insert(full_name, PathBuf::from(OsString::from_wide(&path[..end])));
    }
    ensure!(
        !packages.is_empty(),
        "Windows 尚未提供桌面应用的安装位置，请检查应用安装状态。"
    );
    Ok(packages)
}

#[derive(Debug, Eq, PartialEq)]
struct Login {
    sid: Vec<u8>,
    session: u32,
}

fn login(process: HANDLE) -> Result<Login> {
    let mut token = null_mut();
    ensure!(
        unsafe { OpenProcessToken(process, TOKEN_QUERY, &mut token) } != 0,
        "无法核对桌面进程的登录身份。"
    );
    let token = unsafe { OwnedHandle::from_raw_handle(token) };
    let mut session = 0u32;
    let mut len = 0;
    ensure!(
        unsafe {
            GetTokenInformation(
                token.as_raw_handle(),
                TokenSessionId,
                (&mut session as *mut u32).cast(),
                4,
                &mut len,
            )
        } != 0,
        "无法核对桌面会话。"
    );
    // TOKEN_USER contains a pointer and must be suitably aligned.
    let mut user = [0usize; 32];
    ensure!(
        unsafe {
            GetTokenInformation(
                token.as_raw_handle(),
                TokenUser,
                user.as_mut_ptr().cast(),
                std::mem::size_of_val(&user) as u32,
                &mut len,
            )
        } != 0,
        "无法核对桌面用户。"
    );
    let sid = unsafe { (*user.as_ptr().cast::<TOKEN_USER>()).User.Sid };
    let sid = unsafe { std::slice::from_raw_parts(sid.cast::<u8>(), GetLengthSid(sid) as usize) }
        .to_owned();
    Ok(Login { sid, session })
}

struct DesktopProcess {
    pid: u32,
    handle: OwnedHandle,
}
impl DesktopProcess {
    fn exited(&self) -> Result<bool> {
        match unsafe { WaitForSingleObject(self.handle.as_raw_handle(), 0) } {
            WAIT_OBJECT_0 => Ok(true),
            WAIT_TIMEOUT => Ok(false),
            _ => bail!("无法核对桌面客户端是否已经退出。"),
        }
    }
}

fn exe_name(s: &str) -> bool {
    s.eq_ignore_ascii_case("Codex.exe") || s.eq_ignore_ascii_case("ChatGPT.exe")
}

fn matches_desktop(
    image: &Path,
    package: &str,
    installed: &HashMap<String, PathBuf>,
    login: &Login,
    caller: &Login,
) -> bool {
    let Some(root) = installed.get(package) else {
        return false;
    };
    // Compare full registered paths, not just a recognisable package or filename.
    // Native Win32 and package registration both return absolute DOS paths.
    login == caller && registered_desktop_image(image, root)
}

fn registered_desktop_image(image: &Path, root: &Path) -> bool {
    image
        .file_name()
        .and_then(|n| n.to_str())
        .is_some_and(exe_name)
        && image.parent().is_some_and(|dir| {
            dir.as_os_str()
                .eq_ignore_ascii_case(root.join("app").as_os_str())
        })
}

fn desktop_processes(
    packages: &HashMap<String, PathBuf>,
    caller: &Login,
    stopping: bool,
) -> Result<Vec<DesktopProcess>> {
    let raw = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) };
    ensure!(raw != INVALID_HANDLE_VALUE, "读取 Windows 进程列表失败。");
    let snapshot = unsafe { OwnedHandle::from_raw_handle(raw) };
    let mut entry: PROCESSENTRY32W = unsafe { std::mem::zeroed() };
    entry.dwSize = std::mem::size_of_val(&entry) as u32;
    let mut found = Vec::new();
    let mut ok = unsafe { Process32FirstW(snapshot.as_raw_handle(), &mut entry) };
    while ok != 0 {
        let end = entry
            .szExeFile
            .iter()
            .position(|c| *c == 0)
            .unwrap_or(entry.szExeFile.len());
        if exe_name(&String::from_utf16_lossy(&entry.szExeFile[..end])) {
            if let Some(process) = identify(entry.th32ProcessID, packages, caller, stopping)? {
                found.push(process);
            }
        }
        ok = unsafe { Process32NextW(snapshot.as_raw_handle(), &mut entry) };
    }
    ensure!(
        unsafe { GetLastError() } == ERROR_NO_MORE_FILES,
        "读取桌面进程列表未完成。"
    );
    Ok(found)
}

fn identify(
    pid: u32,
    packages: &HashMap<String, PathBuf>,
    caller: &Login,
    stopping: bool,
) -> Result<Option<DesktopProcess>> {
    let rights = PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_SYNCHRONIZE;
    let mut raw = if stopping {
        unsafe { OpenProcess(rights | PROCESS_TERMINATE, 0, pid) }
    } else {
        null_mut()
    };
    if raw.is_null() {
        raw = unsafe { OpenProcess(rights, 0, pid) };
    }
    if raw.is_null() {
        let err = unsafe { GetLastError() };
        if err == ERROR_INVALID_PARAMETER {
            return Ok(None); // Process exited after snapshot.
        }
        let mut session = 0;
        if unsafe { ProcessIdToSessionId(pid, &mut session) } != 0 && session != caller.session {
            return Ok(None);
        }
        bail!("Windows 无法核对同名后台进程的身份，无法确认 ChatGPT 已完全退出（{err}）。");
    }
    let handle = unsafe { OwnedHandle::from_raw_handle(raw) };
    let mut image = vec![0u16; 32_768];
    let mut len = image.len() as u32;
    if unsafe { QueryFullProcessImageNameW(raw, 0, image.as_mut_ptr(), &mut len) } == 0 {
        if unsafe { WaitForSingleObject(raw, 0) } == WAIT_OBJECT_0 {
            return Ok(None);
        }
        bail!("Windows 无法核对已注册桌面应用的程序路径。");
    }
    let image = PathBuf::from(OsString::from_wide(&image[..len as usize]));
    if !packages
        .values()
        .any(|root| registered_desktop_image(&image, root))
    {
        return Ok(None); // Includes bundled CLI and app-server processes.
    }
    let owner = match login(raw) {
        Ok(identity) => identity,
        Err(_) if unsafe { WaitForSingleObject(raw, 0) } == WAIT_OBJECT_0 => return Ok(None),
        Err(err) => return Err(err),
    };
    if &owner != caller {
        return Ok(None);
    }
    let mut full = [0u16; 256]; // PACKAGE_FULL_NAME_MAX_LENGTH is below 256.
    let mut len = full.len() as u32;
    let rc = unsafe { GetPackageFullName(raw, &mut len, full.as_mut_ptr()) };
    if rc != ERROR_SUCCESS {
        if unsafe { WaitForSingleObject(raw, 0) } == WAIT_OBJECT_0 {
            return Ok(None);
        }
        bail!("无法核对桌面程序的应用包身份，无法确认 ChatGPT 已完全退出（{rc}）。");
    }
    let full = String::from_utf16_lossy(&full[..len.saturating_sub(1) as usize]);
    ensure!(
        packages.contains_key(&full),
        "桌面程序的包注册已变化，请重新核对 ChatGPT 状态。"
    );
    Ok(matches_desktop(&image, &full, packages, &owner, caller)
        .then_some(DesktopProcess { pid, handle }))
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn ProcessIdToSessionId(pid: u32, session: *mut u32) -> BOOL;
}

fn app_windows(pids: &HashSet<u32>) -> Result<Vec<AppWindow>> {
    struct Visit<'a> {
        pids: &'a HashSet<u32>,
        windows: Vec<AppWindow>,
    }
    unsafe extern "system" fn visit(hwnd: HWND, param: LPARAM) -> BOOL {
        let visit = unsafe { &mut *(param as *mut Visit<'_>) };
        let mut pid = 0;
        unsafe { GetWindowThreadProcessId(hwnd, &mut pid) };
        if visit.pids.contains(&pid)
            && unsafe { GetWindow(hwnd, GW_OWNER) }.is_null()
            && unsafe { GetWindowLongW(hwnd, GWL_EXSTYLE) as u32 } & WS_EX_TOOLWINDOW == 0
        {
            let mut class = [0u16; 80];
            let n = unsafe { GetClassNameW(hwnd, class.as_mut_ptr(), class.len() as i32) };
            if n > 0 && String::from_utf16_lossy(&class[..n as usize]) == "Chrome_WidgetWin_1" {
                visit.windows.push(AppWindow { hwnd, pid });
            }
        }
        1
    }
    let mut visit_state = Visit {
        pids,
        windows: Vec::new(),
    };
    ensure!(
        unsafe { EnumWindows(Some(visit), (&mut visit_state as *mut Visit<'_>) as LPARAM) } != 0,
        "无法核对桌面客户端窗口。"
    );
    Ok(visit_state.windows)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn desktop_identity_requires_registered_package_exact_image_and_same_login() {
        let root = PathBuf::from(r"D:\Apps\OpenAI.Codex_fixture");
        let packages = HashMap::from([("fixture".to_owned(), root.clone())]);
        let me = Login {
            sid: vec![1, 2],
            session: 1,
        };
        let desktop = root.join(r"app\ChatGPT.exe");
        assert!(matches_desktop(&desktop, "fixture", &packages, &me, &me));
        assert!(matches_desktop(
            &root.join(r"App\Codex.exe"),
            "fixture",
            &packages,
            &me,
            &me
        ));
        for image in [
            root.join(r"app\resources\codex.exe"),
            root.join(r"app\cli.exe"),
            PathBuf::from(r"C:\Other\app\ChatGPT.exe"),
        ] {
            assert!(!matches_desktop(&image, "fixture", &packages, &me, &me));
        }
        assert!(!matches_desktop(&desktop, "foreign", &packages, &me, &me));
        for other in [
            Login {
                sid: vec![9],
                session: 1,
            },
            Login {
                sid: vec![1, 2],
                session: 4,
            },
        ] {
            assert!(!matches_desktop(
                &desktop, "fixture", &packages, &other, &me
            ));
        }
    }

    #[test]
    fn quit_requires_original_handles_to_exit_and_two_clean_observations() {
        use std::cell::Cell;
        for (waits, forces, expected) in [
            (vec![true], 0, true),
            (vec![false, true], 1, true),
            (vec![false, false], 1, false),
        ] {
            let mut waits = waits.into_iter();
            let actual_forces = Cell::new(0);
            let checks = Cell::new(0);
            let settled = Cell::new(false);
            let result = finish_quit(
                |_| Ok(waits.next().unwrap()),
                || {
                    actual_forces.set(actual_forces.get() + 1);
                    Ok(())
                },
                || {
                    if checks.get() == 1 {
                        assert!(settled.get());
                    }
                    checks.set(checks.get() + 1);
                    Ok(0)
                },
                || settled.set(true),
            );
            assert_eq!(result.is_ok(), expected);
            assert_eq!(actual_forces.get(), forces);
            assert_eq!(checks.get(), if expected { 2 } else { 0 });
        }
        assert!(
            finish_quit(
                |_| Ok(false),
                || bail!("access denied"),
                || unreachable!(),
                || unreachable!()
            )
            .is_err()
        );
    }

    #[test]
    fn quit_rejects_new_background_instance_or_unverifiable_scan_without_stopping_it() {
        for scans in [
            vec![Some(1)],
            vec![Some(0), Some(1)],
            vec![Some(0), None],
            vec![None],
        ] {
            let mut scans = scans.into_iter();
            let result = finish_quit(
                |_| Ok(true),
                || panic!("must never terminate new instances"),
                || scans.next().unwrap().context("unverifiable"),
                || {},
            );
            assert!(result.is_err());
            assert!(scans.next().is_none());
        }
    }
    #[test]
    fn window_diagnostics_distinguish_hidden_background_and_foreground() {
        let window = AppWindow {
            hwnd: std::ptr::null_mut(),
            pid: 42,
        };
        assert_eq!(summarize(0, &[]).state, WindowState::NoProcess);
        assert_eq!(summarize(2, &[]).state, WindowState::NoMainWindow);
        let front = WindowSignals {
            hung: false,
            visible: true,
            iconic: false,
            cloaked: Some(false),
            on_screen: Some(true),
            foreground: true,
        };
        for (signals, expected) in [
            (
                WindowSignals {
                    visible: false,
                    ..front
                },
                WindowState::Hidden,
            ),
            (
                WindowSignals {
                    cloaked: Some(true),
                    ..front
                },
                WindowState::Cloaked,
            ),
            (
                WindowSignals {
                    on_screen: Some(false),
                    ..front
                },
                WindowState::Offscreen,
            ),
            (
                WindowSignals {
                    cloaked: None,
                    ..front
                },
                WindowState::Unknown,
            ),
            (
                WindowSignals {
                    on_screen: None,
                    ..front
                },
                WindowState::Unknown,
            ),
            (
                WindowSignals {
                    hung: true,
                    ..front
                },
                WindowState::Hung,
            ),
            (
                WindowSignals {
                    iconic: true,
                    ..front
                },
                WindowState::Minimized,
            ),
            (
                WindowSignals {
                    foreground: false,
                    ..front
                },
                WindowState::Visible,
            ),
            (front, WindowState::Foreground),
        ] {
            let state = signals.classify();
            assert_eq!(state, expected);
            let summary = summarize(2, &[(window, WindowState::Hidden), (window, state)]);
            assert_eq!(summary.state, state);
            assert_eq!(
                summary.to_string(),
                format!("processes=2 windows=2 state={state:?}")
            );
        }
    }
}
