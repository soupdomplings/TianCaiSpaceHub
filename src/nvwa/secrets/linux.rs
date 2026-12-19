//! Secret Service stores the value. Only a hashed lookup key is passed in argv.
use anyhow::{Context, Result, bail, ensure};
use base64::{Engine, engine::general_purpose::STANDARD};
use std::{
    io::Write,
    process::{Command, Stdio},
};

const KEYRING: &str = "无法访问系统钥匙环，请确认已登录图形桌面、解锁钥匙环并安装 libsecret-tools";

fn run(action: &str, name: &str, value: Option<&[u8]>) -> Result<Option<Vec<u8>>> {
    let mut command = Command::new("/usr/bin/secret-tool");
    command.arg(action);
    if value.is_some() {
        command.arg("--label=TianCaiSpaceHub");
    }
    let mut child = command
        .args(["application", "TianCaiSpaceHub", "key", name])
        .stdin(if value.is_some() { Stdio::piped() } else { Stdio::null() })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .context(KEYRING)?;
    if let Some(value) = value {
        let mut pipe = child.stdin.take().context(KEYRING)?;
        if pipe.write_all(STANDARD.encode(value).as_bytes()).is_err() {
            drop(pipe);
            let _ = child.wait_with_output();
            bail!("{KEYRING}");
        }
    }
    let output = child.wait_with_output().context(KEYRING)?;
    // A lookup/clear miss is silent. A locked or unavailable keyring must not
    // be mistaken for an empty account or lead to plaintext persistence.
    if value.is_none() && output.status.code() == Some(1) && output.stderr.is_empty() {
        return Ok(None);
    }
    ensure!(output.status.success(), "{KEYRING}");
    if action == "lookup" {
        return decode(&output.stdout).map(Some);
    }
    Ok(None)
}

fn decode(raw: &[u8]) -> Result<Vec<u8>> {
    let data = STANDARD.decode(raw.trim_ascii()).context("系统凭据内容无效，请重新登录")?;
    ensure!((1..=65536).contains(&data.len()), "系统凭据长度无效");
    Ok(data)
}

pub(super) fn get(name: &str) -> Result<Option<Vec<u8>>> {
    run("lookup", name, None)
}

pub(super) fn set(name: &str, value: &[u8]) -> Result<()> {
    run("store", name, Some(value)).map(|_| ())
}

pub(super) fn delete(name: &str) -> Result<()> {
    run("clear", name, None).map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn binary_sessions_preserve_line_endings_and_reject_bad_records() {
        assert_eq!(decode(b"AP8NCg==\n").unwrap(), b"\0\xff\r\n");
        assert!(decode(b"").is_err());
        assert!(decode(b"!!").is_err());
        assert!(decode(STANDARD.encode([0; 65537]).as_bytes()).is_err());
    }
}
