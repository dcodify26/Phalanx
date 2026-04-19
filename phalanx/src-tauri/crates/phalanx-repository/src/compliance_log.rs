//! Append-only compliance audit log.
//!
//! Every event that has Compliance + Legal significance — disclaimer
//! acknowledgement, demo-broker designation, future forward-test
//! demo-verification checks — writes one row here. The table is created
//! in migration 0001; Plan 05 wires the first two writers from the
//! onboarding command surface.
//!
//! Rows are immutable in practice — there is no UPDATE / DELETE here.
//! Reading is on-demand from Settings → Audit Trail (Phase 6) or for
//! ad-hoc forensic queries via the `tauri-plugin-sql` JS path.
//!
//! ID format: UUID v7 (time-sortable) so a chronological scan of
//! `ORDER BY id` matches `ORDER BY created_at` without an extra index.

use sqlx::SqlitePool;
use uuid::Uuid;

use crate::RepositoryError;

/// Insert one event row. Returns the freshly-minted UUID v7 so callers
/// can correlate the audit entry with their own logs / telemetry if
/// needed.
///
/// `event_type` is a short snake_case identifier — `disclaimer_ack`,
/// `demo_broker_designated`, etc. The set of legal values is documented
/// in `.planning/phases/00-foundation-compliance-gates/00-RESEARCH.md`
/// §5.1 + §4.5; we don't enforce an enum at the type level so future
/// phases can add new event types via migration without touching this
/// function.
///
/// `payload` is a free-shape JSON value. Standard convention is an
/// object containing whatever context Compliance needs to reconstruct
/// the event (`disclaimer_version`, `account_id` + `server`, etc.).
pub async fn record(
    pool: &SqlitePool,
    event_type: &str,
    payload: serde_json::Value,
) -> Result<Uuid, RepositoryError> {
    let id = Uuid::now_v7();
    sqlx::query("INSERT INTO compliance_log (id, event_type, payload) VALUES (?1, ?2, ?3)")
        .bind(id.to_string())
        .bind(event_type)
        .bind(payload.to_string())
        .execute(pool)
        .await?;
    Ok(id)
}

/// Count how many rows match `event_type`. Used by tests to assert that
/// `acknowledge_disclaimer` and `confirm_demo_broker` write exactly one
/// row each.
pub async fn count_by_event_type(
    pool: &SqlitePool,
    event_type: &str,
) -> Result<i64, RepositoryError> {
    let row: (i64,) =
        sqlx::query_as("SELECT COUNT(*) FROM compliance_log WHERE event_type = ?1")
            .bind(event_type)
            .fetch_one(pool)
            .await?;
    Ok(row.0)
}

/// Fetch the most recent payload for a given event type, decoded from
/// the stored JSON string. Useful for tests that need to assert the
/// payload shape (e.g., `disclaimer_version` is in the latest ack
/// payload).
pub async fn latest_payload(
    pool: &SqlitePool,
    event_type: &str,
) -> Result<Option<serde_json::Value>, RepositoryError> {
    let row: Option<(String,)> = sqlx::query_as(
        "SELECT payload FROM compliance_log
         WHERE event_type = ?1
         ORDER BY id DESC
         LIMIT 1",
    )
    .bind(event_type)
    .fetch_optional(pool)
    .await?;
    match row {
        Some((s,)) => Ok(Some(
            serde_json::from_str(&s).map_err(|e| {
                RepositoryError::Sqlx(sqlx::Error::Decode(Box::new(e)))
            })?,
        )),
        None => Ok(None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::init_database;
    use tempfile::TempDir;

    fn rt() -> tokio::runtime::Runtime {
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap()
    }

    #[test]
    fn record_inserts_and_returns_uuid_v7() {
        rt().block_on(async {
            let dir = TempDir::new().unwrap();
            let pool = init_database(dir.path()).await.unwrap();

            let id = record(
                &pool,
                "disclaimer_ack",
                serde_json::json!({ "disclaimer_version": 1 }),
            )
            .await
            .expect("record");

            // UUID v7 has version nibble == 7.
            assert_eq!(id.get_version_num(), 7, "expected UUID v7");

            assert_eq!(count_by_event_type(&pool, "disclaimer_ack").await.unwrap(), 1);
            assert_eq!(count_by_event_type(&pool, "demo_broker_designated").await.unwrap(), 0);
        });
    }

    #[test]
    fn latest_payload_returns_most_recent() {
        rt().block_on(async {
            let dir = TempDir::new().unwrap();
            let pool = init_database(dir.path()).await.unwrap();

            record(&pool, "disclaimer_ack", serde_json::json!({ "disclaimer_version": 1 }))
                .await
                .unwrap();
            // UUID v7 is millisecond-timestamped; sleep briefly so the second
            // row sorts after the first when ordered by id.
            std::thread::sleep(std::time::Duration::from_millis(2));
            record(&pool, "disclaimer_ack", serde_json::json!({ "disclaimer_version": 2 }))
                .await
                .unwrap();

            let payload = latest_payload(&pool, "disclaimer_ack").await.unwrap().unwrap();
            assert_eq!(payload["disclaimer_version"], 2);
        });
    }
}
