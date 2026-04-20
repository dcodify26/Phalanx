//! Repository layer for `audit_log`.
//!
//! Plan 02-03 Task 2 — overwrites the Plan 02-01 placeholder.
//!
//! The `audit_log` table is append-only: every score computation, every
//! gate decision, every season state transition, every top-3 selection,
//! and every registry reload writes a row here.  This is how TOURN-10
//! ("full audit trail") is implemented — one table, one mechanism, no
//! separate hooks layer.
//!
//! `append_audit` is the ONLY write path.  `list_audit` provides a
//! paginated reader (newest first) for the UI's audit panel.
//!
//! The `kind` column is NOT constrained to a closed enum in the SQL
//! schema — Phase 5 will introduce new `AuditEventKind` variants, and a
//! CHECK constraint would require a schema migration just to add a variant.
//! The Rust enum is the authoritative contract; SQL accepts any string.
//!
//! All queries use runtime `sqlx::query(...)` — the `.sqlx/` offline
//! cache stays empty until later phases opt into `sqlx::query!` macros.

use sqlx::{Row, SqlitePool};
use uuid::Uuid;

use crate::RepositoryError;

// ─── Row (read) ───────────────────────────────────────────────────────

/// One row from `audit_log`.
#[derive(Debug, Clone)]
pub struct AuditRow {
    pub id: String,
    /// ISO-8601 timestamp (when the event occurred, not when it was written).
    pub at: String,
    /// `"user"` or `"system"`.
    pub actor: String,
    pub formula_version: i64,
    /// `AuditEventKind` tag in snake_case.
    pub kind: String,
    /// Full `AuditEventKind` payload as JSON.
    pub detail_json: String,
    pub created_at: String,
}

// ─── Input (write) ───────────────────────────────────────────────────

/// Input for one audit entry.
pub struct AuditInput<'a> {
    pub at: &'a str,
    pub actor: &'a str,
    pub formula_version: i64,
    pub kind: &'a str,
    pub detail_json: &'a str,
}

// ─── Functions ───────────────────────────────────────────────────────

/// Append one audit event. Returns the new row's UUID.
pub async fn append_audit(
    pool: &SqlitePool,
    input: AuditInput<'_>,
) -> Result<String, RepositoryError> {
    let id = Uuid::now_v7().to_string();

    sqlx::query(
        "INSERT INTO audit_log (id, at, actor, formula_version, kind, detail_json)
         VALUES (?, ?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(input.at)
    .bind(input.actor)
    .bind(input.formula_version)
    .bind(input.kind)
    .bind(input.detail_json)
    .execute(pool)
    .await?;

    Ok(id)
}

/// Paginated reader — returns `limit` rows starting at `offset`, newest first.
///
/// Typical UI usage: `list_audit(&pool, 50, 0)` for the first page,
/// `list_audit(&pool, 50, 50)` for the second, etc.
pub async fn list_audit(
    pool: &SqlitePool,
    limit: u32,
    offset: u32,
) -> Result<Vec<AuditRow>, RepositoryError> {
    let rows = sqlx::query(
        "SELECT id, at, actor, formula_version, kind, detail_json, created_at
         FROM audit_log
         ORDER BY at DESC
         LIMIT ? OFFSET ?",
    )
    .bind(limit)
    .bind(offset)
    .fetch_all(pool)
    .await?
    .iter()
    .map(|r| AuditRow {
        id: r.get("id"),
        at: r.get("at"),
        actor: r.get("actor"),
        formula_version: r.get("formula_version"),
        kind: r.get("kind"),
        detail_json: r.get("detail_json"),
        created_at: r.get("created_at"),
    })
    .collect();

    Ok(rows)
}

// ─── Tests ───────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    async fn test_pool() -> (SqlitePool, TempDir) {
        let dir = TempDir::new().unwrap();
        let pool = crate::init_database(dir.path()).await.unwrap();
        (pool, dir)
    }

    fn mk_input(at: &'static str, kind: &'static str) -> AuditInput<'static> {
        AuditInput {
            at,
            actor: "system",
            formula_version: 1,
            kind,
            detail_json: r#"{"run_id":"abc","final_score":0.75}"#,
        }
    }

    #[test]
    fn append_then_list_audit_paginated() {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        rt.block_on(async {
            let (pool, _dir) = test_pool().await;

            // Insert 3 rows.
            append_audit(&pool, mk_input("2024-01-01T00:00:00Z", "score_computed"))
                .await
                .unwrap();
            append_audit(&pool, mk_input("2024-01-02T00:00:00Z", "gate_decision"))
                .await
                .unwrap();
            append_audit(&pool, mk_input("2024-01-03T00:00:00Z", "season_advanced"))
                .await
                .unwrap();

            // Page 1: limit 2, offset 0 — should return the 2 newest.
            let page1 = list_audit(&pool, 2, 0).await.unwrap();
            assert_eq!(page1.len(), 2);
            // Newest first.
            assert_eq!(page1[0].kind, "season_advanced");
            assert_eq!(page1[1].kind, "gate_decision");

            // Page 2: limit 2, offset 2 — should return 1 row.
            let page2 = list_audit(&pool, 2, 2).await.unwrap();
            assert_eq!(page2.len(), 1);
            assert_eq!(page2[0].kind, "score_computed");
        });
    }

    #[test]
    fn list_audit_orders_by_at_desc() {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        rt.block_on(async {
            let (pool, _dir) = test_pool().await;

            // Insert in reverse order to ensure SQL sorts, not insertion order.
            append_audit(&pool, mk_input("2024-03-01T00:00:00Z", "top_3_selected"))
                .await
                .unwrap();
            append_audit(&pool, mk_input("2024-01-01T00:00:00Z", "score_computed"))
                .await
                .unwrap();
            append_audit(&pool, mk_input("2024-02-01T00:00:00Z", "gate_decision"))
                .await
                .unwrap();

            let rows = list_audit(&pool, 10, 0).await.unwrap();
            assert_eq!(rows.len(), 3);
            // Newest at[0].
            assert_eq!(rows[0].at, "2024-03-01T00:00:00Z");
            assert_eq!(rows[2].at, "2024-01-01T00:00:00Z");
        });
    }

    /// The `kind` column has no CHECK constraint — verify that arbitrary
    /// kind strings are accepted (so Phase 5 can introduce new variants
    /// without a migration).
    #[test]
    fn audit_kind_check_constraint_lacks_in_v1() {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        rt.block_on(async {
            let (pool, _dir) = test_pool().await;
            // Insert a kind value that is NOT in the current AuditEventKind enum.
            let result = append_audit(
                &pool,
                AuditInput {
                    at: "2024-01-01T00:00:00Z",
                    actor: "system",
                    formula_version: 1,
                    kind: "future_phase_5_event_kind",
                    detail_json: "{}",
                },
            )
            .await;
            assert!(
                result.is_ok(),
                "schema must NOT constrain kind to a closed set; got error: {result:?}"
            );
        });
    }
}
