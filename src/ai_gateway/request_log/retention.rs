//! Automatic retention is driven by the daemon, not by an open log window.
use super::RequestLogStore;
use crate::app_state::SharedState;
use rusqlite::{Connection, Result};
use std::time::Duration;
use tokio::sync::watch;

const MIB: u64 = 1024 * 1024;
const INTERVAL: Duration = Duration::from_secs(24 * 60 * 60);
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

fn delete_batch(conn: &Connection, target: u64) -> Result<usize> {
    let tx = conn.unchecked_transaction()?;
    let (_, before) = size(&tx)?;
    if before <= target {
        return Ok(0);
    }
    // One old request can be larger than the entire amount to reclaim.
    // Only select keys. Check actual freed pages between rows, never fetch
    // request/response bodies into the daemon to estimate their lengths.
    let ids = tx.prepare(
        "SELECT id FROM ai_gateway_request_logs INDEXED BY idx_ai_gateway_request_logs_created
         WHERE status IN ('completed','success','failed','error','cancelled','canceled','incomplete')
           AND id != (SELECT id FROM ai_gateway_request_logs
                      ORDER BY created_at_ms DESC, id DESC LIMIT 1)
         ORDER BY created_at_ms, id LIMIT ?1",
    )?.query_map([MAX_ROWS as i64], |row| row.get::<_, i64>(0))?
      .collect::<Result<Vec<_>>>()?;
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

fn trim(store: &RequestLogStore, max_mb: u32, still_enabled: impl Fn() -> bool) -> Result<usize> {
    if max_mb == 0 {
        return Ok(0);
    }
    let limit = u64::from(max_mb) * MIB;
    let (allocated, used) = store.with_conn(size)?;
    if allocated <= limit {
        return Ok(0);
    }
    let target = limit * 4 / 5;
    let mut deleted = 0;
    if used > limit {
        // Return the writer to queued requests after each short transaction.
        // An intervening manual clear or configuration change can stop the pass.
        while still_enabled() {
            let n = store.run_maintenance(move |conn| delete_batch(conn, target))?;
            if n == 0 {
                break;
            }
            deleted += n;
            if store.with_conn(size)?.1 <= target {
                break;
            }
        }
    }
    if (deleted > 0 || (used <= limit && used < allocated)) && still_enabled() {
        // Reclaim space once per pass, including after an interrupted cleanup.
        store.run_maintenance(move |conn| {
            if size(conn)?.0 > limit {
                reclaim(conn)?;
            }
            Ok(0)
        })?;
    }
    Ok(deleted)
}

async fn check(state: &SharedState, shutdown: watch::Receiver<bool>) -> anyhow::Result<()> {
    let limit = state.config.lock().await.ai_gateway.request_log_max_mb;
    if limit == 0 {
        return Ok(());
    }
    let store = state.ai_gateway_request_logs.clone();
    let current = state.clone();
    let deleted = tokio::task::spawn_blocking(move || {
        trim(&store, limit, move || {
            // Wait for concurrent settings saves outside the log writer.
            let max_mb = current.config.blocking_lock().ai_gateway.request_log_max_mb;
            !*shutdown.borrow() && max_mb == limit
        })
    })
    .await??;
    if deleted > 0 {
        state
            .push_event(
                "info",
                "request_log_auto_cleanup",
                format!("请求日志超过 {limit} MB，已自动清理 {deleted} 条旧记录。"),
            )
            .await;
    }
    Ok(())
}

pub(crate) async fn monitor(state: SharedState, mut shutdown: watch::Receiver<bool>) {
    // Once at startup, then a full day between passes, including after errors.
    while !*shutdown.borrow() {
        if let Err(error) = check(&state, shutdown.clone()).await {
            tracing::warn!(%error, "automatic request log cleanup failed");
            state
                .push_event(
                    "warn",
                    "request_log_auto_cleanup_failed",
                    "请求日志自动清理失败，请检查磁盘可用空间。下次启动或 24 小时后再检查。",
                )
                .await;
        }
        tokio::select! {
            _ = shutdown.changed() => return,
            _ = tokio::time::sleep(INTERVAL) => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ai_gateway::request_log::{RequestLogUpdate, desktop::LogFilter};
    use rusqlite::params;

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
    fn retention_reclaims_disk_and_keeps_recent_and_in_flight_requests() {
        let dir = tempfile::tempdir().unwrap();
        let store = RequestLogStore::new(dir.path().join("fixture.sqlite"));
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
        assert_eq!(trim(&store, 0, || true).unwrap(), 0);
        assert_eq!(trim(&store, 2, || true).unwrap(), 0);
        assert_eq!(trim(&store, 1, || false).unwrap(), 0);
        assert_eq!(ids(&store), [5, 1, 4, 3, 2]);
        assert_eq!(trim(&store, 1, || true).unwrap(), 1);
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
        assert!(trim(&store, 1, || true).unwrap() > 0);
        assert!(physical() <= MIB);
        assert_eq!(ids(&store), [6, 5]);
        assert_eq!(trim(&store, 1, || true).unwrap(), 0);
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
        check(&state, rx.clone()).await.unwrap();
        assert_eq!(ids(store), [3, 2, 1]);
        state.config.lock().await.ai_gateway.request_log_max_mb = 1;
        check(&state, rx.clone()).await.unwrap();
        check(&state, rx).await.unwrap();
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
