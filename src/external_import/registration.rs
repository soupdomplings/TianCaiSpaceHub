#[cfg(target_os = "macos")]
mod macos;

#[cfg(windows)]
pub fn show_startup_error(message: &str) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{MB_ICONERROR, MB_OK, MessageBoxW};
    let body: Vec<u16> = message.encode_utf16().chain(Some(0)).collect();
    let title: Vec<u16> = "TianCaiSpaceHub".encode_utf16().chain(Some(0)).collect();
    unsafe {
        MessageBoxW(
            std::ptr::null_mut(),
            body.as_ptr(),
            title.as_ptr(),
            MB_OK | MB_ICONERROR,
        );
    }
}

#[cfg(target_os = "macos")]
pub fn show_startup_error(message: &str) {
    // The message is an argument, never interpolated into AppleScript source.
    // Callers pass only redacted local errors, never URLs or remote response text.
    let result = std::process::Command::new("/usr/bin/osascript")
        .arg("-e")
        .arg("on run argv\n display alert \"TianCaiSpaceHub\" message (item 1 of argv) as critical\nend run")
        .arg(message)
        .output();
    if !result.is_ok_and(|output| output.status.success()) {
        eprintln!("{message}");
    }
}

#[cfg(any(windows, test))]
pub fn command_for(executable: &std::path::Path) -> Result<String, String> {
    let path = executable
        .to_str()
        .ok_or("程序路径无法编码 / Invalid executable path")?;
    if path.contains('"') || path.chars().any(char::is_control) || !executable.is_absolute() {
        return Err("程序路径无效 / Invalid executable path".into());
    }
    Ok(format!("\"{path}\" import-url \"%1\""))
}

/// The MSI owns the machine registration. Only an exact, user-owned entry
/// can be removed from Settings; a registered scheme is not a browser test.
#[cfg(all(windows, feature = "gui"))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Association {
    User,
    Installer,
    OtherHub,
    Absent,
    Unknown,
}

#[cfg(all(windows, feature = "gui"))]
fn association_in(
    user: &winreg::RegKey,
    machine: &winreg::RegKey,
    command: &str,
) -> std::io::Result<Association> {
    use std::io::ErrorKind::NotFound;
    let choice =
        r"Software\Microsoft\Windows\Shell\Associations\UrlAssociations\tiancaispacehub\UserChoice";
    match user.open_subkey(choice) {
        Ok(key) => {
            let prog_id: String = key.get_value("ProgId")?;
            if !prog_id.eq_ignore_ascii_case("tiancaispacehub") {
                return Ok(Association::Unknown);
            }
        }
        Err(e) if e.kind() == NotFound => {}
        Err(e) => return Err(e),
    }
    for (root, source) in [(user, Association::User), (machine, Association::Installer)] {
        let key = match root.open_subkey(r"Software\Classes\tiancaispacehub") {
            Ok(key) => key,
            Err(e) if e.kind() == NotFound => continue,
            Err(e) => return Err(e),
        };
        let _: String = key.get_value("URL Protocol")?;
        let owner: String = key.get_value("TianCaiSpaceHubOwner")?;
        let actual: String = key.open_subkey(r"shell\open\command")?.get_value("")?;
        return Ok(if owner.is_empty() || owner != actual {
            Association::Unknown
        } else if owner == command {
            source
        } else {
            Association::OtherHub
        });
    }
    Ok(Association::Absent)
}

#[cfg(all(windows, feature = "gui"))]
pub(crate) fn association() -> Association {
    use winreg::{
        RegKey,
        enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE},
    };
    let Some(command) = std::env::current_exe()
        .ok()
        .and_then(|path| command_for(&path).ok())
    else {
        return Association::Unknown;
    };
    association_in(
        &RegKey::predef(HKEY_CURRENT_USER),
        &RegKey::predef(HKEY_LOCAL_MACHINE),
        &command,
    )
    .unwrap_or(Association::Unknown)
}

#[cfg(all(test, windows, feature = "gui"))]
#[test]
fn web_import_distinguishes_user_registration_from_installer_and_conflicts() {
    use winreg::{RegKey, enums::HKEY_CURRENT_USER};
    let parent = RegKey::predef(HKEY_CURRENT_USER);
    let path = format!(r"Software\TianCaiSpaceHubTests\{}", uuid::Uuid::new_v4());
    let (tmp, _) = parent.create_subkey(&path).unwrap();
    let user = tmp.create_subkey("user").unwrap().0;
    let machine = tmp.create_subkey("machine").unwrap().0;
    let command = command_for(std::path::Path::new(
        r"C:\Program Files\Hub\TianCaiSpaceHub.exe",
    ))
    .unwrap();
    let register_in = |root: &RegKey, owner: &str, actual: &str| {
        let key = root
            .create_subkey(r"Software\Classes\tiancaispacehub")
            .unwrap()
            .0;
        key.set_value("URL Protocol", &"").unwrap();
        key.set_value("TianCaiSpaceHubOwner", &owner).unwrap();
        key.create_subkey(r"shell\open\command")
            .unwrap()
            .0
            .set_value("", &actual)
            .unwrap();
    };
    let read = || association_in(&user, &machine, &command).unwrap();
    assert_eq!(read(), Association::Absent);
    register_in(&machine, &command, &command);
    assert_eq!(read(), Association::Installer);
    register_in(&user, "old", "old");
    assert_eq!(read(), Association::OtherHub);
    register_in(&user, &command, "changed");
    assert_eq!(read(), Association::Unknown);
    register_in(&user, &command, &command);
    assert_eq!(read(), Association::User);
    parent.delete_subkey_all(&path).unwrap();
}

pub fn register() -> Result<(), String> {
    #[cfg(windows)]
    {
        use winreg::{RegKey, enums::HKEY_CURRENT_USER};
        let exe =
            std::env::current_exe().map_err(|_| "无法读取程序位置 / Cannot locate executable")?;
        let command = command_for(&exe)?;
        let root = RegKey::predef(HKEY_CURRENT_USER);
        let (key, _) = root
            .create_subkey(r"Software\Classes\tiancaispacehub")
            .map_err(|_| "无法注册网页导入 / Registration failed")?;
        let write = || -> std::io::Result<()> {
            key.set_value("", &"URL:TianCaiSpaceHub Import")?;
            key.set_value("URL Protocol", &"")?;
            key.set_value("TianCaiSpaceHubOwner", &command)?;
            key.create_subkey("DefaultIcon")?
                .0
                .set_value("", &format!("\"{}\",0", exe.display()))?;
            key.create_subkey(r"shell\open\command")?
                .0
                .set_value("", &command)?;
            Ok(())
        };
        return write().map_err(|_| "无法写入网页导入注册项 / Registration failed".into());
    }
    #[cfg(target_os = "macos")]
    {
        macos::register()
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    Err("当前仅支持 Windows 网页导入注册 / Windows registration only".into())
}

pub fn unregister() -> Result<(), String> {
    #[cfg(windows)]
    {
        use winreg::{RegKey, enums::HKEY_CURRENT_USER};
        let command = command_for(
            &std::env::current_exe().map_err(|_| "无法读取程序位置 / Cannot locate executable")?,
        )?;
        let root = RegKey::predef(HKEY_CURRENT_USER);
        let key = match root.open_subkey(r"Software\Classes\tiancaispacehub") {
            Ok(key) => key,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            Err(_) => return Err("无法读取注册项 / Cannot read registration".into()),
        };
        let owner: String = key.get_value("TianCaiSpaceHubOwner").unwrap_or_default();
        let actual: String = key
            .open_subkey(r"shell\open\command")
            .and_then(|k| k.get_value(""))
            .unwrap_or_default();
        if owner != command || actual != command {
            return Err("当前网页导入关联属于其他安装位置，已保留 / Registration belongs to another installation".into());
        }
        return root
            .delete_subkey_all(r"Software\Classes\tiancaispacehub")
            .map_err(|_| "无法解除注册 / Unregistration failed".into());
    }
    #[cfg(target_os = "macos")]
    {
        Err("macOS 由系统管理 App 的协议关联；退出并移除不再使用的 App 副本，或在保留的版本中重新注册 / macOS manages app URL associations".into())
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    Err("当前仅支持 Windows 网页导入注册 / Windows registration only".into())
}
