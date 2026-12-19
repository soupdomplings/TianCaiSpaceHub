//! Desktop paths on Kylin and UOS. CODEXHUB_HOME and explicit config files
//! retain their existing precedence in main.rs.
use std::{ffi::OsString, path::PathBuf};

pub(crate) fn config_path(home: Option<OsString>, xdg: Option<OsString>) -> PathBuf {
    let home = home.map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."));
    let path = xdg
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .unwrap_or_else(|| home.join(".config"))
        .join("TianCaiSpaceHub/config.toml");
    let legacy = home.join("Library/Application Support/CodexHub/config.toml");
    if !path.exists() && legacy.is_file() { legacy } else { path }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn existing_linux_users_keep_their_config_and_new_users_follow_xdg() {
        let root = tempfile::tempdir().unwrap();
        let home = || Some(root.path().as_os_str().to_owned());
        let xdg = root.path().join("config dir");
        let configured = || config_path(home(), Some(xdg.clone().into_os_string()));
        assert_eq!(
            config_path(home(), Some("relative".into())),
            root.path().join(".config/TianCaiSpaceHub/config.toml")
        );
        let old = root.path().join("Library/Application Support/CodexHub/config.toml");
        std::fs::create_dir_all(old.parent().unwrap()).unwrap();
        std::fs::write(&old, "").unwrap();
        assert_eq!(configured(), old);
        let new = xdg.join("TianCaiSpaceHub/config.toml");
        std::fs::create_dir_all(new.parent().unwrap()).unwrap();
        std::fs::write(&new, "").unwrap();
        assert_eq!(configured(), new);
    }
}
