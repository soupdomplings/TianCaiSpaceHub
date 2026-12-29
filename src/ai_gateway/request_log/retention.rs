//! Automatic retention is driven by the daemon, not by an open log window.
use super::RequestLogStore;
use crate::{
    app_state::SharedState,
    config::{LogPolicies, LogPolicy},
};
use rusqlite::{Connection, Result};
use std::{
    path::PathBuf,
    sync::Mutex,
    time::{Duration, Instant},
};
use tokio::sync::{Notify, watch};

mod files;

#[derive(Debug, Clone, Copy, serde::Serialize, serde::Deserialize)]
pub(crate) struct Usage {
    pub database: u64,
    pub runtime: u64,
}

pub(crate) struct Monitor {
    dir: PathBuf,
    pub changed: Notify,
    usage: Mutex<Option<Usage>>,
}
impl Monitor {
    pub fn new(dir: PathBuf) -> Self {
        Self {
            dir,
            changed: Notify::new(),
            usage: Mutex::new(None),
        }
    }
    pub fn usage(&self) -> Option<Usage> {
        *self.usage.lock().unwrap_or_else(|e| e.into_inner())
    }
}

const MIB: u64 = 1024 * 1024;
const INTERVAL: Duration = Duration::from_secs(60);
const AGE_INTERVAL: Duration = Duration::from_secs(60 * 60);
const MAX_ROWS: usize = 512;
const BATCH_BYTES: u64 = 16 * MIB;

/// Read page counters, including committed WAL changes, without scanning the
/// log table. Unused pages are reclaimable without deleting another record.
fn size(conn: &Connection) -> Result<(u64, u64)> {
    conn.query_row(
        "SELECT page_size * page_count, page_size * (page_count - freelist_count)
         FROM pragma_page_size, pragma_page_count, pragma_freelist_count",
        [],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )
}

fn delete_batch(conn: &Connection, target: u64, cutoff: Option<i64>) -> Result<usize> {
    let tx = conn.unchecked_transaction()?;
    let (_, before) = size(&tx)?;
    if before <= target {
        return Ok(0);
    }
    // One old request can be larger than the entire amount to reclaim.
    // Only select keys. Check actual freed pages between rows, never fetch
    // request/response bodies into the daemon to estimate their lengths.
    let mut select = tx.prepare(
        "SELECT id FROM ai_gateway_request_logs INDEXED BY idx_ai_gateway_request_logs_created
         WHERE status IN ('completed','success','failed','error','cancelled','canceled','incomplete')
           AND created_at_ms < ?2
           AND (?3 OR id != (SELECT id FROM ai_gateway_request_logs
                      ORDER BY created_at_ms DESC, id DESC LIMIT 1))
         ORDER BY created_at_ms, id LIMIT ?1",
    )?;
    let ids = select
        .query_map(
            rusqlite::params![
                MAX_ROWS as i64,
                cutoff.unwrap_or(i64::MAX),
                cutoff.is_some()
            ],
            |row| row.get::<_, i64>(0),
        )?
        .collect::<Result<Vec<_>>>()?;
    drop(select);
    let mut deleted = 0;
    {
        let mut delete = tx.prepare("DELETE FROM ai_gateway_request_logs WHERE id = ?1")?;
        let mut used = tx.prepare(
            "SELECT page_size * (page_count - freelist_count)
             FROM pragma_page_size, pragma_page_count, pragma_freelist_count",
        )?;
        let stop_at = target.max(before.saturating_sub(BATCH_BYTES));
        for id in ids {
            deleted += delete.execute([id])?;
            if used.query_row([], |row| row.get::<_, u64>(0))? <= stop_at {
                break;
            }
        }
    }
    tx.commit()?;
    Ok(deleted)
}

fn reclaim(conn: &Connection) -> Result<()> {
    // Convert legacy databases once, after pruning, so subsequent passes
    // can release free pages without rewriting the entire retained history.
    let mode: i64 = conn.query_row("PRAGMA auto_vacuum", [], |r| r.get(0))?;
    conn.execute_batch("PRAGMA wal_checkpoint(TRUNCATE)")?;
    if mode == 0 {
        conn.execute_batch("PRAGMA auto_vacuum=INCREMENTAL; VACUUM;")?;
    } else if mode == 2 {
        let mut release = conn.prepare("PRAGMA incremental_vacuum")?;
        let mut pages = release.query([])?;
        while pages.next()?.is_some() {}
    }
    conn.execute_batch("PRAGMA wal_checkpoint(TRUNCATE)")
}

fn prune_db(
    store: &RequestLogStore,
    target: u64,
    cutoff: Option<i64>,
    still_enabled: &impl Fn() -> bool,
) -> Result<usize> {
    let mut deleted = 0;
    while still_enabled() {
        let n = store.run_maintenance(move |conn| delete_batch(conn, target, cutoff))?;
        if n == 0 {
            break;
        }
        deleted += n;
        if cutoff.is_none() && store.with_conn(size)?.1 <= target {
            break;
        }
    }
    if deleted > 0 && still_enabled() {
        store.run_maintenance(|conn| {
            reclaim(conn)?;
            Ok(0)
        })?;
    }
    Ok(deleted)
}

fn maintain_requests(
    store: &RequestLogStore,
    bytes: u64,
    policy: LogPolicy,
    by_age: bool,
    enabled: &impl Fn() -> bool,
) -> anyhow::Result<usize> {
    if bytes == 0 || !enabled() {
        return Ok(0);
    }
    match policy {
        LogPolicy::Days(days) if by_age && days > 0 => {
            Ok(prune_db(store, 0, Some(cutoff(days)), enabled)?)
        }
        LogPolicy::Size(mb) if mb > 0 && bytes > u64::from(mb) * MIB => {
            let limit = u64::from(mb) * MIB;
            // Never treat unmerged WAL pages held by a reader as history.
            let busy = store.run_maintenance(|conn| {
                conn.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |r| r.get(0))
            })?;
            if busy != 0 || !enabled() {
                return Ok(0);
            }
            let (allocated, used) = store.with_conn(size)?;
            let overhead = files::shared_memory_bytes(store.db_path())?;
            if used + overhead > limit {
                let target = (limit * 4 / 5).saturating_sub(overhead);
                let deleted = prune_db(store, target, None, enabled)?;
                if deleted > 0 {
                    return Ok(deleted);
                }
            }
            if allocated + overhead > limit && allocated > used && enabled() {
                store.run_maintenance(|conn| {
                    reclaim(conn)?;
                    Ok(0)
                })?;
            }
            Ok(0)
        }
        _ => Ok(0),
    }
}

fn cutoff(days: u32) -> i64 {
    super::now_ms().saturating_sub(i64::from(days) * 86_400_000)
}

fn maintain(
    state: &SharedState,
    policy: LogPolicies,
    by_age: bool,
    enabled: impl Fn() -> bool,
) -> anyhow::Result<(usize, u64)> {
    let store = &state.ai_gateway_request_logs;
    let monitor = &state.log_retention;
    let db = files::database_bytes(store.db_path());
    let inventory = files::Inventory::read(&monitor.dir);
    let publish = |database, runtime| {
        *monitor.usage.lock().unwrap_or_else(|e| e.into_inner()) =
            Some(Usage { database, runtime });
    };
    if let (Ok(bytes), Ok(logs)) = (&db, &inventory) {
        publish(*bytes, logs.bytes);
    } else {
        *monitor.usage.lock().unwrap_or_else(|e| e.into_inner()) = None;
    }
    // Independent budgets and error handling: a locked text file must not
    // prevent request retention, nor can a large text file evict a request.
    let requests = db.map_err(anyhow::Error::from).and_then(|bytes| {
        let deleted = maintain_requests(store, bytes, policy.requests, by_age, &enabled)?;
        let checked = matches!(policy.requests, LogPolicy::Size(mb) if bytes > u64::from(mb) * MIB);
        let remaining = if deleted > 0 || checked {
            files::database_bytes(store.db_path())?
        } else {
            bytes
        };
        Ok((deleted, remaining))
    });
    let runtime = inventory.and_then(|mut logs| {
        let freed = match policy.runtime {
            LogPolicy::Days(days) if by_age && days > 0 => {
                logs.prune(Some(cutoff(days)), 0, &enabled)?
            }
            LogPolicy::Size(mb) if mb > 0 && logs.bytes > u64::from(mb) * MIB => {
                logs.prune(None, u64::from(mb) * MIB * 4 / 5, &enabled)?
            }
            _ => 0,
        };
        Ok((freed, logs.bytes))
    });
    let (deleted, database) = requests?;
    let (freed, runtime) = runtime?;
    publish(database, runtime);
    Ok((deleted, freed))
}

async fn check(
    state: &SharedState,
    shutdown: watch::Receiver<bool>,
    by_age: bool,
) -> anyhow::Result<()> {
    let policy = state.config.lock().await.log_policy();
    let current = state.clone();
    let (deleted, freed) = tokio::task::spawn_blocking(move || {
        maintain(&current, policy, by_age, || {
            !*shutdown.borrow() && current.config.blocking_lock().log_policy() == policy
        })
    })
    .await??;
    if deleted > 0 || freed > 0 {
        state
            .push_event(
                "info",
                "request_log_auto_cleanup",
                format!(
                    "已自动清理 {deleted} 条旧请求，释放运行日志空间 {:.2} MB。",
                    freed as f64 / MIB as f64
                ),
            )
            .await;
    }
    Ok(())
}

pub(crate) async fn monitor(state: SharedState, mut shutdown: watch::Receiver<bool>) {
    let mut next_age = Instant::now();
    while !*shutdown.borrow() {
        let due = Instant::now() >= next_age;
        if let Err(error) = check(&state, shutdown.clone(), due).await {
            tracing::warn!(%error, "automatic Hub log cleanup failed");
            state
                .push_event(
                    "warn",
                    "request_log_auto_cleanup_failed",
                    "日志自动清理未完成，请检查磁盘空间或日志目录权限。",
                )
                .await;
        }
        if due {
            next_age = Instant::now() + AGE_INTERVAL;
        }
        tokio::select! {
            _ = shutdown.changed() => return,
            _ = state.log_retention.changed.notified() => next_age = Instant::now(),
            _ = tokio::time::sleep(INTERVAL) => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ai_gateway::request_log::{RequestLogUpdate, desktop::LogFilter};
    use LogPolicy::{Days, Off, Size};
    use rusqlite::params;
    use std::{fs, io::Write};

    fn rules(requests: LogPolicy, runtime: LogPolicy) -> LogPolicies {
        LogPolicies { requests, runtime }
    }

    fn seed(store: &RequestLogStore, rows: &[(i64, &str, usize)]) {
        store.with_conn(|conn| {
            let tx = conn.unchecked_transaction()?;
            for (time, status, kib) in rows {
                tx.execute(
                    "INSERT INTO ai_gateway_request_logs
                     (request_id, model_id, channel, stream, provider_type, created_at_ms, status, response_json)
                     VALUES ('fixture', 'model', 'channel', 0, 'responses', ?1, ?2, ?3)",
                    params![time, status, "x".repeat(kib * 1024)],
                )?;
            }
            tx.commit()?;
            conn.execute_batch("PRAGMA wal_checkpoint(TRUNCATE)")
        }).unwrap();
    }

    fn ids(store: &RequestLogStore) -> Vec<i64> {
        store
            .list_recent(20)
            .unwrap()
            .iter()
            .map(|entry| entry.id)
            .collect()
    }

    #[test]
    fn days_remove_expired_records_and_preserve_new_multiline_output_and_open_writer() {
        let (_dir, state) = crate::remote_sessions::test_state();
        let store = &state.ai_gateway_request_logs;
        let now = super::super::now_ms();
        let old = now - 4 * 86_400_000;
        seed(
            store,
            &[
                (old, "failed", 1),
                (old, "running", 1),
                (now, "completed", 1),
            ],
        );
        let logs = &state.log_retention.dir;
        fs::create_dir_all(logs).unwrap();
        let path = logs.join("codexhub-daemon-startup.log");
        let old_text = format!("[ts_ms={old}] old\n2020-01-01T00:00:00.000Z old\ncontinued\n");
        let recent = format!(
            "{} INFO recent\n  details\n[ts_ms={now}] recent\n",
            chrono::DateTime::from_timestamp_millis(now)
                .unwrap()
                .to_rfc3339_opts(chrono::SecondsFormat::Micros, true)
        );
        fs::write(&path, format!("{old_text}{recent}")).unwrap();
        let mut writer = fs::OpenOptions::new().append(true).open(&path).unwrap();
        let archive = logs.join("codexhub-chain.log.1");
        fs::write(
            &archive,
            format!("===== codexhub start ts_ms={old} =====\n"),
        )
        .unwrap();
        let keep = logs.join("codexhub-client-restart.log");
        fs::write(&keep, "undated recent data").unwrap();
        for (policy, due) in [
            (LogPolicy::Off, true),
            (LogPolicy::Days(3), false),
            (LogPolicy::Days(5), true),
        ] {
            assert_eq!(
                maintain(&state, rules(policy, policy), due, || true).unwrap(),
                (0, 0)
            );
        }
        assert_eq!(
            maintain(&state, rules(Days(3), Days(5)), true, || true)
                .unwrap()
                .0,
            1
        );
        assert_eq!(ids(store), [3, 2]);
        assert!(archive.exists());
        assert_eq!(
            fs::read_to_string(&path).unwrap(),
            format!("{old_text}{recent}")
        );
        writer
            .set_modified(std::time::UNIX_EPOCH + Duration::from_secs((old / 1000) as u64))
            .unwrap();
        assert!(
            maintain(&state, rules(Off, Days(3)), true, || true)
                .unwrap()
                .1
                > 0
        );
        assert!(!archive.exists());
        assert_eq!(fs::read_to_string(keep).unwrap(), "undated recent data");
        writeln!(writer, "after").unwrap();
        assert_eq!(
            fs::read_to_string(path).unwrap(),
            format!("{recent}after\n")
        );
        // Time retention also expires the last finished entry.
        assert_eq!(prune_db(store, 0, Some(now), &|| true).unwrap(), 0);
        assert_eq!(prune_db(store, 0, Some(now + 1), &|| true).unwrap(), 1);
        assert_eq!(ids(store), [2]);
    }

    #[test]
    fn independent_size_limits_never_evict_one_category_to_make_room_for_the_other() {
        let (_dir, state) = crate::remote_sessions::test_state();
        let store = &state.ai_gateway_request_logs;
        seed(store, &[(1, "completed", 200), (2, "completed", 200)]);
        let logs = &state.log_retention.dir;
        fs::create_dir_all(logs).unwrap();
        let active = logs.join("codexhub-daemon-startup.log");
        let archive = logs.join("codexhub-client-restart.log.1");
        let unrelated = logs.join("another.log");
        fs::write(&active, "abcd\n".repeat(145_000)).unwrap();
        fs::write(&archive, "old").unwrap();
        fs::write(&unrelated, vec![0; MIB as usize]).unwrap();
        fs::hard_link(&unrelated, logs.join("codexhub-update.log")).unwrap();
        let limits = rules(Size(1), Size(1));
        assert_eq!(maintain(&state, limits, true, || true).unwrap(), (0, 0));
        let before = state.log_retention.usage().unwrap();
        assert!(
            before.database < MIB && before.runtime < MIB && before.database + before.runtime > MIB
        );
        fs::write(&active, "abcd\n".repeat(260_000)).unwrap();
        assert_eq!(
            maintain(&state, rules(Size(1), Off), true, || true).unwrap(),
            (0, 0)
        );
        assert_eq!(maintain(&state, limits, false, || false).unwrap(), (0, 0));
        let (rows, freed) = maintain(&state, limits, false, || true).unwrap();
        assert_eq!(rows, 0);
        assert!(freed > 0 && !archive.exists());
        assert_eq!(ids(store), [2, 1]);
        let after = state.log_retention.usage().unwrap();
        assert_eq!(after.runtime, fs::metadata(&active).unwrap().len());
        assert!(after.runtime > 0 && after.runtime <= MIB);
        seed(store, &[(3, "completed", 800)]);
        let (rows, freed) = maintain(&state, limits, false, || true).unwrap();
        assert!(rows > 0);
        assert_eq!(freed, 0);
        assert_eq!(fs::metadata(&active).unwrap().len(), after.runtime);
        assert_eq!(fs::metadata(unrelated).unwrap().len(), MIB);
    }

    #[test]
    fn retention_reclaims_disk_and_keeps_recent_and_in_flight_requests() {
        let (_dir, state) = crate::remote_sessions::test_state();
        let store = state.ai_gateway_request_logs.clone();
        let trim = |mb, enabled: fn() -> bool| {
            maintain(&state, rules(Size(mb), Off), false, enabled).map(|v| v.0)
        };
        seed(
            &store,
            &[
                (300, "completed", 200),
                (50, "running", 80),
                (100, "failed", 400),
                (100, "cancelled", 200),
                (500, "completed", 200),
            ],
        );
        let physical = || std::fs::metadata(store.db_path()).unwrap().len();
        assert!(physical() > MIB);
        assert_eq!(trim(0, || true).unwrap(), 0);
        assert_eq!(trim(2, || true).unwrap(), 0);
        assert_eq!(trim(1, || false).unwrap(), 0);
        assert_eq!(ids(&store), [5, 1, 4, 3, 2]);
        assert_eq!(trim(1, || true).unwrap(), 1);
        assert_eq!(ids(&store), [5, 1, 4, 2]);
        assert!(physical() <= MIB);
        assert!(store.get_detail(3).unwrap().is_none());
        assert_eq!(
            store.desktop_page(&LogFilter::default()).unwrap()["total"],
            4
        );
        store
            .update_record(
                2,
                &RequestLogUpdate {
                    status: Some("completed".into()),
                    ..Default::default()
                },
            )
            .unwrap();
        assert_eq!(
            store.get_detail(2).unwrap().unwrap().summary.status,
            "completed"
        );
        // A second pass exercises incremental space reclamation on the same open store.
        seed(&store, &[(600, "completed", 420)]);
        assert!(physical() > MIB);
        assert!(trim(1, || true).unwrap() > 0);
        assert!(physical() <= MIB);
        assert_eq!(ids(&store), [6, 5]);
        assert_eq!(trim(1, || true).unwrap(), 0);
    }

    #[tokio::test]
    async fn saved_rules_wake_the_daemon_without_waiting_for_the_hourly_pass() {
        let (_dir, state) = crate::remote_sessions::test_state();
        let store = &state.ai_gateway_request_logs;
        seed(store, &[(1, "completed", 1)]);
        let dir = &state.log_retention.dir;
        fs::create_dir_all(dir).unwrap();
        let path = dir.join("codexhub-daemon-startup.log");
        fs::write(&path, "[ts_ms=1] old\n").unwrap();
        state.config.lock().await.set_log_policy(rules(Off, Off));
        let (stop, rx) = watch::channel(false);
        let worker = tokio::spawn(monitor(state.clone(), rx));
        tokio::time::timeout(Duration::from_secs(5), async {
            while state.log_retention.usage().is_none() {
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
            state
                .config
                .lock()
                .await
                .set_log_policy(rules(Off, Days(3)));
            state.log_retention.changed.notify_one();
            while state.log_retention.usage().unwrap().runtime != 0 {
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
            assert_eq!(ids(store), [1]);
            assert_eq!(fs::metadata(&path).unwrap().len(), 0);
            state
                .config
                .lock()
                .await
                .set_log_policy(rules(Days(3), Off));
            state.log_retention.changed.notify_one();
            while !ids(store).is_empty() {
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        })
        .await
        .unwrap();
        stop.send(true).unwrap();
        worker.await.unwrap();
    }

    #[tokio::test]
    async fn retention_honors_runtime_changes_and_protects_oversized_latest_log() {
        let (_dir, state) = crate::remote_sessions::test_state();
        let store = &state.ai_gateway_request_logs;
        let (_stop, rx) = watch::channel(false);
        seed(
            store,
            &[
                (1, "completed", 50),
                (2, "running", 20),
                (3, "completed", 1200),
            ],
        );
        state.config.lock().await.ai_gateway.request_log_max_mb = 0;
        check(&state, rx.clone(), true).await.unwrap();
        assert_eq!(ids(store), [3, 2, 1]);
        state.config.lock().await.ai_gateway.request_log_max_mb = 1;
        check(&state, rx.clone(), true).await.unwrap();
        check(&state, rx, true).await.unwrap();
        assert_eq!(ids(store), [3, 2]);
        assert_eq!(
            state
                .events
                .lock()
                .await
                .iter()
                .filter(|event| event.kind == "request_log_auto_cleanup")
                .count(),
            1
        );
    }
}
