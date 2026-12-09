//! The optional checks and per-command permissions shared with the Xshell script.
use super::CHECKS;
use crate::desktop::transaction;
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeSet, path::Path};

const LEGACY_EXTRAS: &[&str] = &[
    "ls", "ls -l", "ls -a", "ls -la", "ls -al", "ls -lh", "ls -lah", "uname -s", "uname -r",
    "uname -m", "whoami", "date",
];
const LEGACY_SIMPLE: &[&str] = &["arch", "nproc", "nproc --all", "df", "free", "uname"];
// Only for old saved policies and running scripts. New policies use exact user entries.
pub(super) const LEGACY_FLAGS: &[(&str, &str)] = &[
    ("ls", "1alhSt"),
    ("df", "hHTiPk"),
    ("free", "bhkmgtw"),
    ("uname", "asnrvm"),
    ("id", "ugGn"),
    ("date", "u"),
    ("pwd", "PL"),
    ("uptime", "ps"),
];

fn legacy_extra_allowed(command: &str) -> bool {
    if LEGACY_EXTRAS.contains(&command) || LEGACY_SIMPLE.contains(&command) {
        return true;
    }
    if command.len() > 96 {
        return false;
    }
    let Some((name, tail)) = command.split_once(' ') else {
        return false;
    };
    let Some((_, flags)) = LEGACY_FLAGS.iter().find(|(family, _)| *family == name) else {
        return false;
    };
    tail.split(' ').all(|arg| {
        arg.strip_prefix('-')
            .is_some_and(|s| !s.is_empty() && s.bytes().all(|c| flags.as_bytes().contains(&c)))
    })
}
const FILE: &str = "check-policy.json";
const LEGACY: &str = "approve-built-in-checks";
const CUSTOM_PREFIX: &str = "custom:";
const MAX_COMMAND_BYTES: usize = 1024;

#[cfg(feature = "gui")]
pub(super) fn legacy_catalog_commands() -> Vec<&'static str> {
    LEGACY_EXTRAS
        .iter()
        .chain(LEGACY_SIMPLE.iter())
        .copied()
        .collect()
}

pub(super) fn legacy_script_supports(key: &str, batch: bool) -> bool {
    builtin(key).is_some()
        || if batch {
            legacy_extra_allowed(key)
        } else {
            LEGACY_EXTRAS.contains(&key)
        }
}

fn reserved_key(value: &str) -> bool {
    value == "screen" || builtin(value).is_some() || value.starts_with(CUSTOM_PREFIX)
}

fn valid_command(command: &str) -> bool {
    !command.is_empty()
        && command.len() <= MAX_COMMAND_BYTES
        && command.trim() == command
        && !command
            .chars()
            .any(|c| c.is_control() || matches!(c, ';' | '；' | '\u{2028}' | '\u{2029}'))
}

fn extra_command(key: &str) -> Option<&str> {
    let command = match key.strip_prefix(CUSTOM_PREFIX) {
        Some(command) if reserved_key(command) => command,
        None if !reserved_key(key) => key,
        _ => return None,
    };
    valid_command(command).then_some(command)
}

#[derive(Clone, Default, Serialize, Deserialize)]
pub(crate) struct Policy {
    pub(crate) approved: BTreeSet<String>,
    extra: BTreeSet<String>,
    // An old setting must not gain permissions for entries its writer rejected.
    #[serde(default)]
    custom_checks: bool,
}

fn builtin(key: &str) -> Option<&'static str> {
    CHECKS
        .iter()
        .find(|(name, _)| *name == key)
        .map(|(_, cmd)| *cmd)
}

impl Policy {
    pub(super) fn command<'a>(&self, key: &'a str) -> Option<&'a str> {
        builtin(key).or_else(|| {
            if self.extra.contains(key) {
                extra_command(key)
            } else {
                None
            }
        })
    }

    #[cfg(feature = "gui")]
    pub(crate) fn batch_display(&self) -> (String, String) {
        (
            self.approved
                .iter()
                .filter_map(|k| self.command(k))
                .collect::<Vec<_>>()
                .join("; "),
            self.extra
                .difference(&self.approved)
                .filter_map(|k| extra_command(k))
                .collect::<Vec<_>>()
                .join("; "),
        )
    }

    #[cfg(feature = "gui")]
    pub(crate) fn from_batch(auto: &str, ask: &str) -> Result<Self> {
        let mut next = Self {
            custom_checks: true,
            ..Self::default()
        };
        for (name, field, approved) in [("自动同意", auto, true), ("每次询问", ask, false)]
        {
            for (index, raw) in field.split([';', '；', '\n']).enumerate() {
                let cmd = raw.trim();
                if cmd.is_empty() {
                    continue;
                }
                anyhow::ensure!(
                    valid_command(cmd),
                    "「{name}」第 {} 项含控制字符或超过 {MAX_COMMAND_BYTES} 字节，请修改后再保存。",
                    index + 1
                );
                if let Some((key, _)) = CHECKS.iter().find(|(_, body)| *body == cmd) {
                    if approved {
                        next.approved.insert((*key).to_owned());
                    }
                } else {
                    let key = if reserved_key(cmd) {
                        format!("{CUSTOM_PREFIX}{cmd}")
                    } else {
                        cmd.to_owned()
                    };
                    next.extra.insert(key.clone());
                    if approved {
                        next.approved.insert(key);
                    }
                }
            }
        }
        Ok(next)
    }

    pub(crate) fn load(root: &Path) -> Result<Self> {
        if let Some(bytes) = transaction::read(&root.join(FILE))? {
            let mut policy: Self =
                serde_json::from_slice(&bytes).context("无法读取巡检命令设置")?;
            let custom = policy.custom_checks;
            policy.extra.retain(|k| {
                if custom {
                    extra_command(k).is_some()
                } else {
                    legacy_extra_allowed(k)
                }
            });
            policy
                .approved
                .retain(|k| builtin(k).is_some() || policy.extra.contains(k));
            return Ok(policy);
        }
        let mut policy = Self::default();
        if transaction::read(&root.join(LEGACY))?.as_deref() == Some(b"true") {
            policy
                .approved
                .extend(CHECKS.iter().map(|(k, _)| (*k).to_owned()));
        }
        Ok(policy)
    }

    #[cfg(feature = "gui")]
    pub(crate) fn save(&self, root: &Path) -> Result<()> {
        crate::desktop::prepare_private_directory(root)?;
        // Older running scripts only understand the all-six marker. Never leave it
        // granting a command after the user saves a narrower selection.
        let old = root.join(LEGACY);
        if transaction::read(&old)?.as_deref() == Some(b"true") {
            transaction::atomic_write(&old, b"false")?;
        }
        transaction::atomic_write(&root.join(FILE), &serde_json::to_vec(self)?)
    }

    pub(super) fn extra_keys(&self) -> impl Iterator<Item = &str> {
        self.extra.iter().map(String::as_str)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[cfg(feature = "gui")]
    #[test]
    fn mixed_batch_preserves_exact_project_commands_and_ask_only_rules() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let project = "./ops inspect \"web  service\" --format json";
        let p = Policy::from_batch(
            &format!("  pwd； df -h;\r\n {project}; {project}; host; screen;"),
            "systemctl status example.service --no-pager; host",
        )
        .unwrap();
        p.save(root).unwrap();
        let loaded = Policy::load(root).unwrap();
        for key in ["directory", "disk", project, "custom:host", "custom:screen"] {
            assert!(loaded.approved.contains(key));
        }
        let ask = "systemctl status example.service --no-pager";
        assert!(!loaded.approved.contains(ask));
        assert_eq!(loaded.command(ask), Some(ask));
        assert_eq!(loaded.command(project), Some(project));
        assert_eq!(loaded.command("host"), Some("hostname"));
        assert_eq!(loaded.command("custom:host"), Some("host"));
        assert_eq!(loaded.command("custom:screen"), Some("screen"));
        assert_eq!(loaded.command("screen"), None);
        assert_eq!(
            loaded.command("./ops inspect \"web service\" --format json"),
            None
        );
        let (a, b) = loaded.batch_display();
        let again = Policy::from_batch(&a, &b).unwrap();
        assert_eq!(p.extra, again.extra);
        assert_eq!(p.approved, again.approved);
        assert!(Policy::from_batch("date; ls\x1b[3~", "").is_err());
        assert!(Policy::from_batch(&"a".repeat(MAX_COMMAND_BYTES + 1), "").is_err());
    }

    #[test]
    fn legacy_approval_cannot_grant_extras_or_override_a_broken_new_policy() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        fs::write(root.join(LEGACY), b"true").unwrap();
        let legacy = Policy::load(root).unwrap();
        assert!(legacy.approved.contains("identity"));
        assert_eq!(legacy.command("ls -l"), None);
        fs::write(root.join(FILE), br#"{"approved":["host"]}"#).unwrap();
        assert!(Policy::load(root).is_err());
        let failed = Policy::load(root).unwrap_or_default();
        assert!(failed.approved.is_empty());
        assert_eq!(failed.command("host"), Some("hostname"));
        assert!(failed.extra.is_empty());
    }

    #[test]
    fn old_policy_does_not_grant_new_commands_and_approval_requires_registration() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        fs::write(root.join(FILE), br#"{"extra":["ls -l","date","ls -l /tmp","ls;pwd"],"approved":["date","whoami","ls;pwd","ls -l /tmp","directory"]}"#).unwrap();
        let loaded = Policy::load(root).unwrap();
        assert_eq!(loaded.extra_keys().collect::<Vec<_>>(), ["date", "ls -l"]);
        assert_eq!(loaded.command("ls -l"), Some("ls -l"));
        assert!(!loaded.approved.contains("ls -l"));
        assert!(loaded.approved.contains("date"));
        assert!(loaded.approved.contains("directory"));
        for key in ["whoami", "ls;pwd", "ls -l /tmp", "ls\npwd", ""] {
            assert!(loaded.command(key).is_none());
            assert!(!loaded.approved.contains(key));
        }
    }

    #[cfg(feature = "gui")]
    #[test]
    fn saving_a_narrower_policy_revokes_the_old_all_six_grant() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        fs::write(root.join(LEGACY), b"true").unwrap();
        let mut p = Policy::load(root).unwrap();
        p.approved.remove("host");
        p.save(root).unwrap();
        assert_eq!(fs::read(root.join(LEGACY)).unwrap(), b"false");
        let saved = Policy::load(root).unwrap();
        assert!(!saved.approved.contains("host"));
        assert!(saved.approved.contains("identity"));
    }
}
