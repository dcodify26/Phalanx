//! Plan 03-04 Task 1 — generate service tests.
//!
//! Six tests per plan spec, exercising the service layer directly
//! (not via `tauri::State<AppState>` — follows Plan 02-01 methodology.rs
//! test pattern: direct service calls against in-memory AppState).
//!
//! Uses a real in-memory SQLite pool (with all migrations applied),
//! a real MagicAllocator, a real Tera instance (loaded from the bundled
//! templates dir), and the donchian-breakout-baseline methodology.
//!
//! The fixture trader name "Alice" + methodology "donchian-breakout-baseline"
//! is the canonical Phase 3 vertical-slice test case.

use std::collections::BTreeMap;
use std::sync::Arc;

use phalanx_app_lib::app_state::AppState;
use phalanx_app_lib::services::generate;
use phalanx_methodology::MethodologyRegistry;
use phalanx_repository::MagicAllocator;
use tempfile::TempDir;

// ── Fixture paths resolved at compile-time ──────────────────────────────────
// CARGO_MANIFEST_DIR for `phalanx-app` is `phalanx/src-tauri/src`.
// Going ../../ from there reaches `phalanx/` where methodologies/ lives.
const METHODOLOGIES_DIR: &str =
    concat!(env!("CARGO_MANIFEST_DIR"), "/../../methodologies");
const TEMPLATES_DIR: &str =
    concat!(env!("CARGO_MANIFEST_DIR"), "/../../templates/mql4");

fn rt() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
}

/// Build a minimal in-memory AppState for the generate tests.
/// - Real SQLite pool (in-memory) with all migrations applied.
/// - Real MagicAllocator wrapping the same pool.
/// - Real Tera loaded from the project templates dir.
/// - Real MethodologyRegistry loaded from the project methodologies dir.
/// - MT4 experts dir set to `experts_dir` in the `app_settings` row.
async fn build_test_state(experts_dir: std::path::PathBuf) -> AppState {
    use phalanx_app_lib::config::Config;
    use sqlx::sqlite::SqlitePoolOptions;
    use tokio::sync::Semaphore;

    // In-memory pool with all migrations applied.
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .expect("in-memory pool");
    phalanx_repository::migrate::run(&pool)
        .await
        .expect("migrate");

    // Persist the experts_dir in app_settings so services::generate can read it.
    let experts_dir_str = experts_dir.to_string_lossy().into_owned();
    // The settings row already exists after migration 0001; we UPDATE it.
    sqlx::query(
        "UPDATE app_settings SET mt4_experts_dir = ?1 WHERE id = 1",
    )
    .bind(&experts_dir_str)
    .execute(&pool)
    .await
    .expect("set mt4_experts_dir in app_settings");

    let allocator = MagicAllocator::new(pool.clone());

    let tera = phalanx_mql4_gen::build_tera(std::path::Path::new(TEMPLATES_DIR))
        .expect("build tera from templates dir");

    let registry = MethodologyRegistry::load_from_dir(
        std::path::PathBuf::from(METHODOLOGIES_DIR),
    )
    .await
    .expect("load methodology registry");

    let config = Config::default();

    // Dummy log guard — tests don't need the non-blocking writer.
    let (_writer, guard) = tracing_appender::non_blocking(std::io::sink());

    AppState {
        db: pool.clone(),
        config,
        registry: Arc::new(registry),
        magic_allocator: Arc::new(allocator),
        tera: Arc::new(tera),
        scoring_semaphore: Arc::new(Semaphore::new(4)),
        _log_guard: guard,
    }
}

/// Minimal param_values for donchian-breakout-baseline.
/// All 5 required parameters set to their YAML defaults.
fn donchian_params() -> BTreeMap<String, serde_json::Value> {
    let mut m = BTreeMap::new();
    m.insert("channel_period".to_string(), serde_json::json!(20));
    m.insert("atr_period".to_string(), serde_json::json!(14));
    m.insert("atr_mult".to_string(), serde_json::json!(2.0));
    m.insert("risk_pct".to_string(), serde_json::json!(1.0));
    m.insert("entry_shift".to_string(), serde_json::json!(1));
    m
}

// ── Test 1: generate_preview happy path ─────────────────────────────────────

#[test]
fn generate_preview_happy_path() {
    let experts_dir = TempDir::new().unwrap();
    rt().block_on(async {
        let state = build_test_state(experts_dir.path().to_path_buf()).await;
        let preview = generate::generate_preview(
            &state,
            "00000000-0000-7000-8000-000000000001".to_string(),
            "Alice".to_string(),
            "donchian-breakout-baseline".to_string(),
            donchian_params(),
        )
        .await
        .expect("generate_preview should succeed");

        // Magic should be in namespace.
        assert!(
            preview.magic_number >= 8_000_000,
            "magic below namespace min: {}",
            preview.magic_number
        );
        assert!(
            preview.magic_number <= 8_999_999,
            "magic above namespace max: {}",
            preview.magic_number
        );

        // Write size should reflect actual content.
        assert!(preview.write_size_bytes > 0, "write_size_bytes must be > 0");
        assert_eq!(
            preview.write_size_bytes as usize,
            preview.rendered_mql4.len(),
            "write_size_bytes must match rendered content length"
        );

        // Fingerprint must be a 64-char hex string (SHA-256).
        assert_eq!(
            preview.fingerprint.len(),
            64,
            "fingerprint must be 64 chars: {}",
            preview.fingerprint
        );
        assert!(
            preview.fingerprint.chars().all(|c| c.is_ascii_hexdigit()),
            "fingerprint must be lowercase hex: {}",
            preview.fingerprint
        );

        // Absolute path must include the EA filename.
        assert!(
            preview.absolute_write_path.contains("EA_Alice_donchian-breakout-baseline.mq4"),
            "absolute path must include EA filename: {}",
            preview.absolute_write_path
        );

        // No file written yet (preview only).
        let target = std::path::Path::new(&preview.absolute_write_path);
        assert!(
            !target.exists(),
            "generate_preview must NOT write a file, but found one at {}",
            target.display()
        );

        // Revoke the magic (cleanup for shared in-memory DB).
        generate::generate_cancel(&state, preview.magic_number)
            .await
            .expect("cleanup cancel");
    });
}

// ── Test 2: generate_preview passes lint ────────────────────────────────────

#[test]
fn generate_preview_passes_lint() {
    let experts_dir = TempDir::new().unwrap();
    rt().block_on(async {
        let state = build_test_state(experts_dir.path().to_path_buf()).await;
        let preview = generate::generate_preview(
            &state,
            "00000000-0000-7000-8000-000000000001".to_string(),
            "Alice".to_string(),
            "donchian-breakout-baseline".to_string(),
            donchian_params(),
        )
        .await
        .expect("generate_preview should succeed");

        // Defense-in-depth: re-run lint on rendered output.
        let findings = phalanx_mql4_lint::lint_template(
            &preview.rendered_mql4,
            std::path::Path::new(&preview.absolute_write_path),
        );
        assert!(
            findings.is_empty(),
            "Rendered EA must pass all lint rules, but got {} finding(s): {:?}",
            findings.len(),
            findings
        );

        // Cleanup.
        generate::generate_cancel(&state, preview.magic_number)
            .await
            .expect("cleanup cancel");
    });
}

// ── Test 3: generate_confirm writes atomically ───────────────────────────────

#[test]
fn generate_confirm_writes_atomically() {
    let experts_dir = TempDir::new().unwrap();
    rt().block_on(async {
        let state = build_test_state(experts_dir.path().to_path_buf()).await;
        let preview = generate::generate_preview(
            &state,
            "00000000-0000-7000-8000-000000000001".to_string(),
            "Alice".to_string(),
            "donchian-breakout-baseline".to_string(),
            donchian_params(),
        )
        .await
        .expect("generate_preview should succeed");

        let magic = preview.magic_number;
        let expected_path = preview.absolute_write_path.clone();
        let expected_content = preview.rendered_mql4.clone();
        let expected_size = preview.write_size_bytes;
        let ea_filename = "EA_Alice_donchian-breakout-baseline.mq4".to_string();

        let _row_id = generate::generate_confirm(
            &state,
            preview,
            "00000000-0000-7000-8000-000000000001".to_string(),
            "donchian-breakout-baseline".to_string(),
            ea_filename.clone(),
        )
        .await
        .expect("generate_confirm should succeed");

        // File must exist and content must match byte-for-byte.
        let written_content = std::fs::read_to_string(&expected_path)
            .expect("written .mq4 file must be readable");
        assert_eq!(
            written_content, expected_content,
            "written file content must match rendered_mql4 byte-for-byte"
        );

        // ea_files row must have been inserted with the correct fields.
        let row: (i64, String, String, i64) = sqlx::query_as(
            "SELECT magic_number, trader_id, methodology_id, write_size_bytes \
             FROM ea_files WHERE ea_filename = ?",
        )
        .bind(&ea_filename)
        .fetch_one(&state.db)
        .await
        .expect("ea_files row must exist after confirm");

        assert_eq!(row.0, magic, "ea_files.magic_number mismatch");
        assert_eq!(
            row.1, "00000000-0000-7000-8000-000000000001",
            "ea_files.trader_id mismatch"
        );
        assert_eq!(
            row.2, "donchian-breakout-baseline",
            "ea_files.methodology_id mismatch"
        );
        assert_eq!(row.3, expected_size, "ea_files.write_size_bytes mismatch");
    });
}

// ── Test 4: generate_cancel rolls back magic (no reuse) ─────────────────────

#[test]
fn generate_cancel_rolls_back_magic() {
    let experts_dir = TempDir::new().unwrap();
    rt().block_on(async {
        let state = build_test_state(experts_dir.path().to_path_buf()).await;

        // First preview — allocates magic M.
        let preview1 = generate::generate_preview(
            &state,
            "00000000-0000-7000-8000-000000000001".to_string(),
            "Alice".to_string(),
            "donchian-breakout-baseline".to_string(),
            donchian_params(),
        )
        .await
        .expect("first preview should succeed");

        let magic1 = preview1.magic_number;

        // Cancel — revokes magic M.
        generate::generate_cancel(&state, magic1)
            .await
            .expect("generate_cancel should succeed");

        // Second preview — must allocate M+1, never M.
        let preview2 = generate::generate_preview(
            &state,
            "00000000-0000-7000-8000-000000000001".to_string(),
            "Alice".to_string(),
            "donchian-breakout-baseline".to_string(),
            donchian_params(),
        )
        .await
        .expect("second preview should succeed");

        assert_eq!(
            preview2.magic_number,
            magic1 + 1,
            "after cancel, next magic must be M+1 (never-reclaim invariant). Got {}, expected {}",
            preview2.magic_number,
            magic1 + 1
        );

        // Revoke the second preview's magic too (cleanup).
        generate::generate_cancel(&state, preview2.magic_number)
            .await
            .expect("cleanup cancel should succeed");
    });
}

// ── Test 5: generate_confirm overwrites existing file (save_atomic) ──────────

#[test]
fn generate_confirm_handles_file_already_exists() {
    let experts_dir = TempDir::new().unwrap();
    rt().block_on(async {
        let state = build_test_state(experts_dir.path().to_path_buf()).await;

        // First preview + confirm — writes the file.
        let preview1 = generate::generate_preview(
            &state,
            "00000000-0000-7000-8000-000000000001".to_string(),
            "Alice".to_string(),
            "donchian-breakout-baseline".to_string(),
            donchian_params(),
        )
        .await
        .expect("first preview should succeed");

        let target_path = preview1.absolute_write_path.clone();

        generate::generate_confirm(
            &state,
            preview1,
            "00000000-0000-7000-8000-000000000001".to_string(),
            "donchian-breakout-baseline".to_string(),
            "EA_Alice_donchian-breakout-baseline.mq4".to_string(),
        )
        .await
        .expect("first confirm should succeed");

        assert!(
            std::path::Path::new(&target_path).exists(),
            "file must exist after first confirm"
        );

        // Pre-write a DIFFERENT content to the target path to prove overwrite.
        std::fs::write(&target_path, b"old content -- should be overwritten")
            .expect("pre-write old content");

        // Second preview + confirm — should OVERWRITE the existing file.
        let preview2 = generate::generate_preview(
            &state,
            "00000000-0000-7000-8000-000000000001".to_string(),
            "Alice".to_string(),
            "donchian-breakout-baseline".to_string(),
            donchian_params(),
        )
        .await
        .expect("second preview should succeed");

        let new_content = preview2.rendered_mql4.clone();

        generate::generate_confirm(
            &state,
            preview2,
            "00000000-0000-7000-8000-000000000001".to_string(),
            "donchian-breakout-baseline".to_string(),
            "EA_Alice_donchian-breakout-baseline.mq4".to_string(),
        )
        .await
        .expect("second confirm (overwrite) should succeed");

        let written = std::fs::read_to_string(&target_path)
            .expect("written file must be readable after overwrite");
        assert_eq!(
            written, new_content,
            "file content must equal the new render, not the old sentinel"
        );
        assert!(
            !written.contains("old content"),
            "old content must be fully replaced"
        );
    });
}

// ── Test 6: AppError maps RepositoryError::MagicNamespaceExhausted → MagicExhausted ──

#[test]
fn app_error_maps_repository_magic_exhausted() {
    use phalanx_app_lib::error::AppError;
    use phalanx_repository::RepositoryError;

    let repo_err = RepositoryError::MagicNamespaceExhausted;
    let app_err = AppError::from(repo_err);

    assert!(
        matches!(app_err, AppError::MagicExhausted),
        "MagicNamespaceExhausted must map to AppError::MagicExhausted, got: {app_err:?}"
    );

    let conflict_err = RepositoryError::MagicAllocationConflict { attempts: 10 };
    let app_conflict = AppError::from(conflict_err);
    assert!(
        !matches!(app_conflict, AppError::MagicExhausted),
        "MagicAllocationConflict must NOT map to AppError::MagicExhausted"
    );

    let not_found_err = RepositoryError::MagicNotFound { magic: 8_000_042 };
    let app_not_found = AppError::from(not_found_err);
    assert!(
        !matches!(app_not_found, AppError::MagicExhausted),
        "MagicNotFound must NOT map to AppError::MagicExhausted"
    );
}
