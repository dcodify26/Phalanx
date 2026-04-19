# Phase 0: Foundation + Compliance Gates — Research

**Researched:** 2026-04-19
**Domain:** Tauri 2 desktop scaffold; Rust workspace with sqlx + tracing + Figment + Tera; first-run compliance gates; methodology JSON Schema freeze; Windows-first onboarding wizard; CI/test infrastructure on Windows runners
**Confidence:** HIGH on Tauri 2 scaffold, sqlx, Tera, tracing, Figment, OneDrive detection, test infra; MEDIUM-HIGH on tauri-specta v2 stability + Tauri 2 dynamic FS scope; MEDIUM on jsonschema crate vs schemars-derive trade-off; HIGH on demo-only compile-time invariant pattern.

---

<user_constraints>
## User Constraints (from CONTEXT.md)

### Locked Decisions

**MQL4 Template Engine**
- **Tera (runtime templates)**, not askama. New methodology = edit YAML + ship a new `.tera` file, no Rust recompile required. Critical for the in-app methodology editor (METHOD-06 in Phase 2) and for the user-editable YAML registry (METHOD-01).
- **Templates live in `templates/mql4/` in the repo**, versioned in git, bundled in app install. Not user-editable. Schema-validated at startup.
- **1:1 binding** — each methodology YAML declares a `template:` field referencing exactly one `.tera` file. No family defaults, no composable fragments. Simple, explicit, debuggable.
- **Look-ahead lint runs in BOTH CI and runtime.** CI catches regressions in checked-in templates on every commit. Runtime catches anything weird from user-edited methodologies or rendering edge cases. The lint pass itself is built in Phase 0 as part of the test infrastructure (so it's ready when Phase 3 generator phase begins).

**Onboarding UX**
- **Strict first-run gate.** User cannot reach the main app until: (1) disclaimer acknowledged, (2) MT4 paths confirmed via assisted scan + user accept, (3) demo broker designated (live accounts rejected at this gate), (4) sample fixture imported (one-click).
- **Tickstory + Dukascopy wizard fires on first Tournament-mode use, not at first run.** Lab mode is fully usable with whatever tick quality MT4 has. Tournament mode cannot proceed without the wizard completing.
- **No skip ever** on disclaimer or demo-broker designation. Both are non-skippable, re-shown on every reset/migration. Cannot operate the app without them.
- **One-click sample fixture import** during onboarding. Bundle one representative `.htm` (single-broker, well-formed) so the user lands in the populated Lab view within seconds of finishing onboarding.

**MT4 Path Detection**
- **Assisted scan** of known locations: `C:/Program Files (x86)/`, `%APPDATA%/MetaQuotes/Terminal/`, `%USERPROFILE%/AppData/Roaming/MetaQuotes/`. Detected installs presented as cards for user to confirm or reject. Manual file-picker fallback always available.
- **One primary MT4 install** for v1. User picks one during onboarding. Multi-install support deferred.
- **Strict path validation** when user confirms: `Experts/` folder writable, `tester/files/` exists, `terminal.exe` present, MT4 build version readable. Reject with actionable error if any check fails.
- **Detect-on-launch path drift.** Validate stored paths every app launch. If broken, show notification + 'Reconfigure MT4' link in Settings.

**Window Chrome**
- **Frameless + custom Phalanx titlebar.** `decorations: false` in tauri.conf.json + custom titlebar component with drag region.
- **1600×1000 default**, resizable, persist position + size across launches. Min 1280×800.
- **No system tray.** Closing the window quits the app.
- **Single window.** All views in one window with internal navigation.

### Claude's Discretion

- Exact custom-titlebar component design (drag-region size, button styles) within Phalanx visual identity
- Specific Tera template syntax conventions
- Tracing log format and rotation specifics (within "daily rotation" constraint)
- Cargo workspace internal structure beyond the seven crates already specified
- CI workflow file layout (GitHub Actions assumed)
- Test fixture file format details for parser snapshot tests (insta defaults assumed)
- MetaEditor EULA review write-up format — deliverable is a sign-off note in `.planning/`, exact format up to planner

### Deferred Ideas (OUT OF SCOPE)

- Multi-MT4-install profiles
- System tray with quick actions / forward-test status indicator
- Detached chart-compare window for multi-monitor
- User-editable templates in `%APPDATA%/Phalanx/templates/`
- Sample fixture gallery (3–5 fixtures across broker locales)
- Auto-update wiring in Phase 0 (planned as Phase 6)
</user_constraints>

<phase_requirements>
## Phase Requirements

| ID | Description | Research Support |
|----|-------------|------------------|
| FOUND-01 | Tauri 2.10+ desktop app scaffold for Windows 11 with React 19 + Vite 7 + TypeScript strict | §2.1 Scaffolding command sequence; §2.4 strict TS config |
| FOUND-02 | Cargo workspace structured as pure-domain crates plus thin Tauri service layer | §2.5 workspace layout; ARCHITECTURE.md §Project Structure |
| FOUND-03 | SQLite store via sqlx with timestamped migrations; UUID primary keys, `created_at`/`updated_at`/`deleted_at` columns from migration 0001 | §3.1 sqlx migration template; §3.2 UUIDv7 + timestamp columns |
| FOUND-04 | Default storage at `%LOCALAPPDATA%/Phalanx/`; refuse to initialise database in OneDrive/Dropbox synced folders | §7.1 OneDrive/Dropbox detection pattern (known-folders crate + env var probe) |
| FOUND-05 | Structured logging via `tracing` to `%APPDATA%/Phalanx/logs/` with daily rotation | §7.2 tracing-appender daily rotation + tauri-plugin-log avoid-double-init |
| FOUND-06 | Configuration via Figment (TOML + env overrides) for MT4 paths, scoring weights, demo broker settings | §7.3 Figment layered loader |
| FOUND-07 | Typed Rust↔TypeScript IPC via `tauri-specta` — no untyped string command names | §1.1 tauri-specta v2 setup; collect_commands! + Events |
| ONBOARD-01 | First-run wizard guides user through MT4 install detection (no auto-discovery — user confirms paths) | §4.3 Assisted scan + manual confirm; §4.4 path validation |
| ONBOARD-02 | First-run "not financial advice" disclaimer modal with explicit acknowledgement | §5.1 disclaimer pattern + persistence |
| ONBOARD-03 | First-run demo-broker enrollment — live accounts rejected at this gate | §4.5 Phase 0 minimum demo check (full multi-source verification = Phase 5) |
| ONBOARD-04 | Tickstory + Dukascopy tick-data setup wizard (non-skippable for Tournament; skippable for Lab) | §4.6 Tournament-click trigger pattern |
| ONBOARD-05 | Sample fixture import flow — bundled sample `.htm` reports | §4.7 bundling strategy + Tauri resources |
| COMPL-01 | First-run "not financial advice" disclaimer with explicit acknowledgement (cannot bypass) | §5.1 disclaimer modal + timestamp persistence + re-show on reset |
| COMPL-03 | Demo-only enforcement is a code-level invariant — no source path connects to a live broker (compile-time absent) | §5.2 feature-flag pattern; live module never compiled in v1 |
| COMPL-05 | MetaEditor auto-compile EULA review completed before GEN-09 ships | §5.3 EULA review template + sign-off doc |
| QUAL-01 | Pure-domain crates have unit tests; full suite runs <1s | §6.1 cargo nextest setup |
| QUAL-02 | Property-based tests (proptest) on scoring + generator | §6.2 proptest baseline structure ready for Phase 2 |
| QUAL-03 | Integration test — fixture report → parsed → scored → leaderboard updated end-to-end | §6.3 integration test scaffold (smoke test for Phase 0; expanded in later phases) |
| QUAL-04 | Snapshot tests (insta) on parser output for every broker-locale fixture | §6.4 insta config + .gitignore patterns |
| QUAL-05 | CI runs `cargo nextest`, `cargo deny`, frontend `vitest`, generator lint pass on every commit | §6.5 GitHub Actions workflow on Windows runner |
</phase_requirements>

---

## 1. Implementation Approach Summary

Phase 0 is a **scaffold + freeze + gate** phase. There is no business logic. The deliverable is an app that launches, shows the Phalanx-branded frameless titlebar, walks a new user through four non-skippable onboarding steps (disclaimer → MT4 paths → demo enrollment → sample fixture), drops them into a Lab view containing one populated backtest row, and proves the entire CI matrix is green on a Windows runner. Every architectural decision that the next six phases consume — workspace layout, IPC type system, schema versioning mechanism, demo-only compile-time invariant, OneDrive refusal, log rotation, config layering — is locked here. The keystone artifact is `methodologies/_schema.json`: it must be FROZEN at Phase 0 exit because Phase 2's methodology registry, Phase 3's generator, and Phase 4's trader pool all consume it directly.

The dominant integration risks are concentrated in three Tauri-2-specific areas already flagged at the project level. **First**, `tauri-specta` v2 is the mandatory typed-IPC layer (FOUND-07 forbids untyped commands), and while it supports Tauri 2 it requires Specta v2 with version-pinned co-evolution. **Second**, `tauri-plugin-sql` is sqlx-backed and the `bundled` feature on `libsqlite3-sys` must be the **single** linker source — adding a parallel `rusqlite` with a different `bundled` flavour, or pulling in `sqlx` directly with mismatched features, will produce native-link conflicts. The recommendation is to use `tauri-plugin-sql` for the JS-side `Database.load()` reads and the *same* sqlx (transitively) for Rust-side writes — one connection-string convention, one libsqlite3, no double-link. **Third**, Tauri 2 made the FS-scope API explicitly Rust-side: `app_handle.fs_scope().allow_directory(path, recurse)` is the documented runtime extension, called from the onboarding command after the user confirms an MT4 path. Capability JSON declares only the *known-at-build-time* paths (`%LOCALAPPDATA%/Phalanx/`, `%APPDATA%/Phalanx/`, the bundled resources directory).

The demo-only enforcement (COMPL-03) is the most consequential code-level decision. The pattern is **feature-flag absence**: `Cargo.toml` declares no `live_unsafe` feature; the `live::` module exists only inside `#[cfg(feature = "live_unsafe")]` blocks; the v1 build never enables it; therefore the symbols never exist in the shipped binary. Audit is `cargo expand` + `nm` on the release binary. This is non-trivially stronger than a runtime boolean — a flipped boolean is a one-line attack surface; a missing symbol is a build-time invariant. The matching disclaimer (COMPL-01) persists `disclaimer_acknowledged_at` as a timestamp in the SQLite `app_settings` table, with a `disclaimer_version` column so the modal re-fires when copy is materially updated.

The onboarding state machine is best modelled as a Rust-side enum (`OnboardingStep::{Disclaimer, Mt4Paths, DemoBroker, SampleFixture, Complete}`) persisted to the same `app_settings` table. The frontend reads `get_onboarding_state` on launch and routes accordingly. Each step's "complete" command (e.g., `acknowledge_disclaimer`, `confirm_mt4_paths`) advances the state atomically. The Tickstory wizard is a *separate* state machine triggered by the first click of a Tournament-mode action — Phase 0 ships only the entry gate (a "Tournament needs tick data setup" modal that defers to Phase 5's wizard implementation). For Phase 0, the deferred wizard is one read-only screen with copy + a "Set this up later" button.

The QUAL-01..05 test infrastructure must be **runnable on a Windows GitHub Actions runner from day one**, even though scoring/parser tests are stubs. CI green from day one is the discipline. The recommended stack: `cargo nextest run --profile ci` for Rust (with `.config/nextest.toml` setting `fail-fast = false` and `slow-timeout = 60s`), `cargo deny check advisories bans licenses` (will already catch the RUSTSEC-2025-0068 trap on serde_yml if anyone re-adds it), `pnpm vitest run` for the frontend, `pnpm playwright test` against `tauri-driver` (Edge WebDriver matching the runner's Edge build) for one smoke test that asserts "the app launches and the disclaimer modal renders." The generator lint pass (a Rust binary in `crates/phalanx-mql4-gen/src/bin/lint.rs`) walks `templates/mql4/**.tera` and AST-checks for the forbidden tokens — Phase 0 ships the binary even though there are no production templates yet, so Phase 3 inherits a working enforcement contract.

---

## 2. Standard Stack & Scaffolding

### 2.1 Scaffold command sequence

```bash
# Baseline scaffold (creates phalanx/, Tauri 2 + React + TS + Vite)
pnpm create tauri-app@latest phalanx --template react-ts
cd phalanx

# Pin Node + Rust toolchain
echo '20.19.0' > .nvmrc
cat > rust-toolchain.toml <<EOF
[toolchain]
channel = "1.81.0"
components = ["rustfmt", "clippy"]
EOF
```

What the baseline gives you and what to swap immediately:
- **Keep**: `src-tauri/`, Vite 7 config, React 19 + TS 5.7, basic `tauri.conf.json`, default `Cargo.toml`.
- **Swap**: TypeScript config to strict + `noUncheckedIndexedAccess`; ESLint default to **Biome 1.9** (one config, faster); single-crate `src-tauri/Cargo.toml` to **workspace root** with seven member crates (see §2.5).
- **Add**: Tailwind v4 via `@tailwindcss/vite`, shadcn/ui via `pnpm dlx shadcn@latest init` (Vite + Tailwind v4 path), Zustand 5, TanStack Query 5, Lightweight Charts 5, Recharts 2, react-hook-form, zod.
- **Reconfigure**: `tauri.conf.json` to `decorations: false`, default 1600×1000 with min 1280×800, persist via `tauri-plugin-window-state`.

**Confidence: HIGH** — verified against [shadcn/ui Vite + Tailwind v4 install path](https://ui.shadcn.com/docs/installation/vite) and Tauri 2 scaffold templates.

### 2.2 Tailwind v4 + shadcn/ui on Tauri+Vite

Tailwind v4 uses the **Vite plugin**, NOT the v3 PostCSS chain. In `vite.config.ts`:

```ts
import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";
import tailwindcss from "@tailwindcss/vite";

export default defineConfig({
  plugins: [react(), tailwindcss()],
  // Tauri expects:
  clearScreen: false,
  server: { port: 1420, strictPort: true, host: "127.0.0.1" },
  envPrefix: ["VITE_", "TAURI_ENV_*"],
  build: { target: "esnext", minify: !process.env.TAURI_ENV_DEBUG && "esbuild" },
});
```

In `src/styles/app.css`:
```css
@import "tailwindcss";
@theme {
  --color-phalanx-gold: #C9A84A;
  --font-display: "Cormorant Garamond", "Spectral", serif;
  /* austere dark palette tokens here */
}
```

Then `pnpm dlx shadcn@latest init` and pick the **Tailwind v4** path. shadcn copies components into `src/components/ui/` — *you own the source*, which is required because Phalanx serif-italic + gold identity is locked.

**Confidence: HIGH** — verified against [shadcn/ui Tailwind v4 docs](https://ui.shadcn.com/docs/tailwind-v4).

### 2.3 sqlx CLI + initial migration template

Install: `cargo install sqlx-cli --no-default-features --features sqlite,native-tls`.

Layout:
```
src-tauri/
├── migrations/
│   └── 20260420000000_init.sql       # baseline: app_settings + schema_versions
└── .sqlx/                             # offline query cache (gitignored: NO — commit this)
```

Use **sqlx offline mode** so CI builds don't need a live DB:
```bash
DATABASE_URL=sqlite://./dev.db cargo sqlx prepare --workspace
git add .sqlx/
```

In `Cargo.toml` set `SQLX_OFFLINE=true` for CI.

**Confidence: HIGH** — sqlx offline mode is the canonical pattern for compile-time-checked queries without a runtime DB.

### 2.4 TypeScript strict config

`tsconfig.json` (strict baseline for v1, prevents the trade-array indexing class of bugs):
```json
{
  "compilerOptions": {
    "target": "ES2022",
    "lib": ["ES2022", "DOM", "DOM.Iterable"],
    "module": "ESNext",
    "moduleResolution": "bundler",
    "strict": true,
    "noUncheckedIndexedAccess": true,
    "noImplicitOverride": true,
    "noFallthroughCasesInSwitch": true,
    "exactOptionalPropertyTypes": true,
    "verbatimModuleSyntax": true,
    "isolatedModules": true,
    "jsx": "react-jsx"
  },
  "include": ["src"]
}
```

### 2.5 Cargo workspace layout (seven crates)

```
src-tauri/
├── Cargo.toml                         # WORKSPACE root
├── crates/
│   ├── phalanx-domain/                # leaf: shared types, NO deps on sibling crates
│   ├── phalanx-methodology/           # YAML loader + JSON Schema validator + registry
│   ├── phalanx-mt4-parser/            # .htm → BacktestReport (stub in Phase 0)
│   ├── phalanx-scoring/               # composite score (stub in Phase 0)
│   ├── phalanx-tournament/            # state machine (stub in Phase 0)
│   ├── phalanx-mql4-gen/              # Tera template render + lint binary
│   └── phalanx-repository/            # sqlx queries, migration runner, soft-delete helpers
└── src/                               # The Tauri host crate (binary, depends on all members)
    ├── main.rs
    ├── app_state.rs
    ├── config.rs
    ├── error.rs
    ├── commands/
    └── services/
```

Workspace `Cargo.toml`:
```toml
[workspace]
resolver = "2"
members = ["crates/*", "src"]

[workspace.package]
edition = "2021"
rust-version = "1.81"

[workspace.dependencies]
serde = { version = "1", features = ["derive"] }
serde_json = "1"
serde_norway = "0.9"
thiserror = "1"
uuid = { version = "1.11", features = ["v7", "serde"] }
chrono = { version = "0.4", features = ["serde"] }
sqlx = { version = "0.8", default-features = false, features = ["runtime-tokio", "sqlite", "macros", "uuid", "chrono"] }
tracing = "0.1"
```

**Critical**: Pin `sqlx` features to `tauri-plugin-sql`'s expectations — both go through the **same** `libsqlite3-sys` (default `bundled` via `sqlx` feature). Do **NOT** add `rusqlite` to the workspace in Phase 0; it's not needed yet, and adding it later requires careful feature alignment to avoid double-link. See §3.3.

**Confidence: HIGH** — workspace pattern verified across Tauri 2 community projects; sqlx version 0.8 + feature alignment verified against tauri-plugin-sql 2.4.0 docs.

---

## 3. Methodology JSON Schema (FROZEN at Phase 0 exit)

### 3.1 Schema design — fields that satisfy METHOD-03

This schema is the architectural keystone. Phase 2 freezes it, but Phase 0 must ship a **draft 1** that already covers METHOD-03's required shape so Phase 1's parser doesn't accidentally encode incompatible assumptions.

`methodologies/_schema.json`:
```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "$id": "phalanx.dev/methodology/v1",
  "title": "Phalanx Methodology",
  "type": "object",
  "required": ["schema_version", "id", "name", "family", "description", "symbols",
               "timeframes", "parameters", "template", "citations"],
  "properties": {
    "schema_version": { "type": "integer", "const": 1 },
    "id": { "type": "string", "pattern": "^[a-z0-9][a-z0-9-]*$" },
    "name": { "type": "string", "minLength": 1, "maxLength": 80 },
    "family": {
      "type": "string",
      "enum": ["smc", "ict", "snr-mtf-tl", "wyckoff", "donchian",
               "bollinger-mr", "ema-ribbon", "harmonic", "stat-arb",
               "engulfing", "gap-go"]
    },
    "description": { "type": "string", "minLength": 1, "maxLength": 2000 },
    "symbols": {
      "type": "array", "minItems": 1,
      "items": { "type": "string", "pattern": "^[A-Z0-9]{3,12}$" }
    },
    "timeframes": {
      "type": "array", "minItems": 1,
      "items": { "enum": ["M1","M5","M15","M30","H1","H4","D1","W1","MN1"] }
    },
    "parameters": {
      "type": "array",
      "items": {
        "type": "object",
        "required": ["name", "kind", "default"],
        "properties": {
          "name": { "type": "string", "pattern": "^[a-z][a-z0-9_]*$" },
          "kind": { "enum": ["int", "float", "bool", "enum"] },
          "default": {},
          "min": { "type": "number" },
          "max": { "type": "number" },
          "values": { "type": "array" },
          "description": { "type": "string" }
        }
      }
    },
    "template": {
      "type": "string",
      "pattern": "^[a-z0-9][a-z0-9-]*\\.v[0-9]+\\.tera$",
      "description": "Filename in templates/mql4/ — 1:1 binding"
    },
    "citations": {
      "type": "array", "minItems": 1,
      "items": {
        "type": "object",
        "required": ["title", "url"],
        "properties": {
          "title": { "type": "string" },
          "url": { "type": "string", "format": "uri" },
          "author": { "type": "string" },
          "kind": { "enum": ["video", "book", "article", "pdf", "thread"] }
        }
      }
    },
    "risk_hints": {
      "type": "object",
      "properties": {
        "expected_trades_per_month": { "type": "object",
          "properties": { "min": { "type": "integer" }, "max": { "type": "integer" } } },
        "expected_drawdown_pct": { "type": "object",
          "properties": { "max": { "type": "number" } } }
      }
    }
  },
  "additionalProperties": false
}
```

**Confidence: HIGH** — directly satisfies METHOD-03's enumerated field list; `additionalProperties: false` is critical to surface schema drift loudly.

### 3.2 Validator crate choice — `jsonschema` over `schemars`

Two viable patterns:

| Approach | Pro | Con | Pick? |
|----------|-----|-----|-------|
| **A. `jsonschema` 0.18+** validates raw `serde_json::Value` against `_schema.json` | Schema is the source of truth (data-only file, human-readable, frontend Monaco editor can use it directly for autocomplete) | Need to deserialize into Rust structs separately via serde | **YES** |
| B. `schemars` 0.8+ derives schema from Rust structs | Single source of truth in Rust types | Schema drifts unless re-emitted on every change; harder for the YAML editor to autocomplete from a generated artifact | No |

**Recommendation: A.** Use `jsonschema` to validate, then `serde_norway::from_str::<Methodology>(...)` to deserialize. The schema file ships with the app and is also served to the Monaco editor in Phase 2 for inline schema-aware autocomplete.

```rust
// crates/phalanx-methodology/src/validator.rs
use jsonschema::JSONSchema;
use serde_json::Value;

pub struct MethodologyValidator { schema: JSONSchema }

impl MethodologyValidator {
    pub fn from_embedded() -> Result<Self, MethodologyError> {
        const SCHEMA: &str = include_str!("../../../methodologies/_schema.json");
        let schema_value: Value = serde_json::from_str(SCHEMA)?;
        let schema = JSONSchema::options()
            .with_draft(jsonschema::Draft::Draft202012)
            .compile(&schema_value)
            .map_err(|e| MethodologyError::SchemaCompile(e.to_string()))?;
        Ok(Self { schema })
    }

    pub fn validate(&self, yaml_text: &str) -> Result<Methodology, MethodologyError> {
        let value: Value = serde_norway::from_str(yaml_text)?;
        if let Err(errors) = self.schema.validate(&value) {
            let formatted: Vec<String> = errors
                .map(|e| format!("at {}: {}", e.instance_path, e))
                .collect();
            return Err(MethodologyError::SchemaViolation(formatted));
        }
        Ok(serde_json::from_value(value)?)
    }
}
```

**Confidence: HIGH** — `jsonschema` crate is the canonical pure-Rust JSON Schema validator with Draft 2020-12 support.

### 3.3 schema_version + forward-migration mechanism

The migration mechanism design (deferred concern flagged in STATE.md) for v1:

- `schema_version` is **required** and **const: 1** in v1's schema.
- Future migrations live in `crates/phalanx-methodology/src/migrate.rs` as a `match` on the *file's* declared `schema_version` before validation:
```rust
pub fn migrate_to_current(yaml_text: &str) -> Result<String, MethodologyError> {
    let raw: serde_json::Value = serde_norway::from_str(yaml_text)?;
    let v = raw.get("schema_version").and_then(|v| v.as_u64()).unwrap_or(0);
    let migrated = match v {
        1 => raw,                     // current
        // future:
        // 0 => migrate_v0_to_v1(raw)?,
        _ => return Err(MethodologyError::UnknownSchemaVersion(v)),
    };
    Ok(serde_norway::to_string(&migrated)?)
}
```
Phase 0 ships the function with only the v=1 arm. The pattern is in place; the next bump just adds an arm + re-runs migration on every file at startup behind a transactional rewrite (write to `.tmp` → fsync → rename).

**Confidence: HIGH** — standard forward-migration pattern; the only Phase 0 deliverable is the *shape* (function signature + match arm + file-rewrite helper), not actual migrations.

---

## 4. First-Run Wizard Flow

### 4.1 Onboarding state machine (Rust-side authority)

```rust
// crates/phalanx-domain/src/onboarding.rs
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[sqlx(rename_all = "snake_case")]
pub enum OnboardingStep {
    Disclaimer,
    Mt4Paths,
    DemoBroker,
    SampleFixture,
    Complete,
}
```

Persisted in `app_settings` (one-row table with all settings). Loaded at startup; the `App` component routes:
- `Disclaimer` → `<DisclaimerGate />` (NO close button, NO skip)
- `Mt4Paths` → `<Mt4PathWizard />` (assisted scan + manual fallback)
- `DemoBroker` → `<DemoBrokerEnrollment />` (Phase 0 = "designate demo intent"; Phase 5 = full multi-source verify)
- `SampleFixture` → `<SampleFixtureImport />` (one button)
- `Complete` → `<MainApp />`

**Confidence: HIGH** — server-authoritative onboarding state in SQLite is the standard pattern; eliminates "user closed devtools and skipped a step" bug class.

### 4.2 Enforcing "no skip" on disclaimer + demo-broker

Two flags in `app_settings`:
```sql
disclaimer_acknowledged_at  TEXT NULL,   -- ISO 8601 UTC
disclaimer_version          INTEGER NULL, -- bump triggers re-show
demo_broker_designated_at   TEXT NULL,
demo_broker_account_id      TEXT NULL    -- e.g., "12345" + Server="ICMarkets-Demo"
```

The `enter_main_app` command on the Rust side **refuses** to advance if either is null:
```rust
#[tauri::command]
async fn enter_main_app(state: State<'_, AppState>) -> Result<(), AppError> {
    let s = repository::settings::load(&state.db).await?;
    if s.disclaimer_acknowledged_at.is_none() {
        return Err(AppError::OnboardingIncomplete("disclaimer".into()));
    }
    if s.demo_broker_designated_at.is_none() {
        return Err(AppError::OnboardingIncomplete("demo_broker".into()));
    }
    Ok(())
}
```

The frontend cannot bypass this — the `<MainApp />` component awaits this command on mount and re-routes to onboarding on `OnboardingIncomplete`. Resetting the app (Settings → Reset onboarding) clears both columns and the state machine reverts.

**Re-show triggers**:
- `disclaimer_version` bumped in code → modal re-shows on next launch (compare stored version to compiled-in `DISCLAIMER_VERSION` constant).
- After any DB migration that touches compliance tables.

**Confidence: HIGH** — gate-on-Rust pattern is the only safe place; frontend cannot be trusted.

### 4.3 MT4 install discovery — assisted scan

```rust
// services/mt4_discovery.rs
pub fn scan_known_locations() -> Vec<Mt4InstallCandidate> {
    let mut found = vec![];
    let candidates = [
        env::var("ProgramFiles(x86)").ok().map(|p| PathBuf::from(p).join("MetaTrader 4")),
        env::var("ProgramFiles").ok().map(|p| PathBuf::from(p).join("MetaTrader 4")),
        // %APPDATA%/MetaQuotes/Terminal/<HASH>/ — MT4's per-portable-instance dir
        env::var("APPDATA").ok().map(|p| PathBuf::from(p).join("MetaQuotes/Terminal")),
    ];
    for base in candidates.into_iter().flatten() {
        if base.file_name().map(|n| n == "Terminal").unwrap_or(false) {
            // Walk one level into hashed subdirs
            if let Ok(entries) = fs::read_dir(&base) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    if let Some(c) = inspect_install(&path) { found.push(c); }
                }
            }
        } else if let Some(c) = inspect_install(&base) {
            found.push(c);
        }
    }
    found
}

fn inspect_install(root: &Path) -> Option<Mt4InstallCandidate> {
    let terminal = root.join("terminal.exe");
    let experts = root.join("MQL4/Experts");          // installed-mode
    let experts_alt = root.join("Experts");           // portable-mode
    let tester_files = root.join("tester/files");
    let experts_dir = if experts.is_dir() { Some(experts) }
                      else if experts_alt.is_dir() { Some(experts_alt) }
                      else { None }?;
    Some(Mt4InstallCandidate {
        root: root.to_path_buf(),
        terminal_exe: terminal.is_file().then_some(terminal),
        experts_dir,
        tester_files_dir: tester_files.is_dir().then_some(tester_files),
        broker_label: extract_broker_label(root),  // from accounts.ini Server= or origin.txt
    })
}
```

Surface as cards in UI. User confirms → `confirm_mt4_paths` command persists + extends FS scope (§4.4).

**Confidence: MEDIUM-HIGH** — known MT4 install patterns; the per-broker `%APPDATA%/MetaQuotes/Terminal/<HASH>/` portable layout is the modern default since MT4 build 600.

### 4.4 Strict path validation + dynamic FS scope extension

After user confirms, validate strictly:
```rust
fn validate_mt4_paths(c: &Mt4InstallCandidate) -> Result<ValidatedMt4Paths, AppError> {
    let experts = c.experts_dir.clone();
    let tester_files = c.tester_files_dir.clone()
        .ok_or(AppError::Mt4PathInvalid("tester/files missing".into()))?;
    let terminal = c.terminal_exe.clone()
        .ok_or(AppError::Mt4PathInvalid("terminal.exe missing".into()))?;
    // Writability test: create + remove a tmp marker
    let probe = experts.join(".phalanx-write-probe");
    fs::write(&probe, b"phalanx").map_err(|e|
        AppError::Mt4PathInvalid(format!("Experts/ not writable: {e}")))?;
    let _ = fs::remove_file(&probe);
    // Build version: read terminal.exe version info via Windows API or a stub line
    let build = read_terminal_build(&terminal).unwrap_or(0);
    if build == 0 { tracing::warn!("could not read MT4 build version"); }
    Ok(ValidatedMt4Paths { experts, tester_files, terminal, build })
}
```

Then **extend FS scope at runtime** so the Tauri capability system permits subsequent reads/writes:
```rust
// Tauri 2 dynamic FS scope — Rust-side API
use tauri::Manager;
use tauri_plugin_fs::FsExt;

pub fn extend_scope(app: &tauri::AppHandle, paths: &ValidatedMt4Paths) -> Result<(), AppError> {
    let scope = app.fs_scope();
    scope.allow_directory(&paths.experts, true)?;       // recurse = true
    scope.allow_directory(&paths.tester_files, true)?;
    Ok(())
}
```

The capability JSON (`src-tauri/capabilities/default.json`) declares only build-time-known scopes:
```json
{
  "identifier": "default",
  "windows": ["main"],
  "permissions": [
    "core:default",
    "core:window:allow-start-dragging",
    {
      "identifier": "fs:allow-read-text-file",
      "allow": [
        { "path": "$LOCALDATA/Phalanx/**" },
        { "path": "$APPDATA/Phalanx/**" },
        { "path": "$RESOURCE/**" }
      ]
    },
    {
      "identifier": "fs:allow-write-file",
      "allow": [
        { "path": "$LOCALDATA/Phalanx/**" },
        { "path": "$APPDATA/Phalanx/**" }
      ]
    }
  ]
}
```

User-confirmed MT4 paths get added at runtime via `allow_directory` after validation passes.

**Confidence: MEDIUM-HIGH** — `app_handle.fs_scope().allow_directory(path, recurse)` is the documented Rust-side API; verify exact import path against current `tauri-plugin-fs` 2.x release in scaffold step.

### 4.5 Demo-broker designation in Phase 0 (minimum viable)

Phase 5 ships full multi-source verification (`accounts.ini Server=` + `ACCOUNT_TRADE_MODE` via file bridge + broker-name dictionary). **Phase 0 ships only the enrollment intent + the simplest of the three checks**:

1. User enters their MT4 demo account ID (e.g., `52731234`) and selects the broker from a dropdown populated by parsing `<MT4>/config/accounts.ini` (or all accounts.ini files across discovered installs).
2. Phalanx parses the matching `accounts.ini` `Server=` field.
3. **Phase 0 minimum check**: `Server` value must contain a substring from the demo dictionary (`["demo", "Demo", "TEST", "Practice", "Sandbox", "-DEMO-"]`).
4. Persist `demo_broker_account_id` + `demo_broker_server` + `demo_broker_designated_at`.

The cards in the UI display the three sources Phalanx will use (per CONTEXT.md `<specifics>`):
- `accounts.ini Server=` (Phase 0 ✓)
- `ACCOUNT_TRADE_MODE` via file bridge (Phase 5)
- Broker-name dictionary cross-check (Phase 5)

Phase 0 marks the latter two as "Will be verified at first forward-test attempt." This is honest UX about the layered verification model.

**Confidence: HIGH** — three-source verification design comes directly from PITFALLS.md §5; Phase 0 minimum ships the cheapest of the three.

### 4.6 Tickstory wizard — defer trigger to first Tournament click

Phase 0 deliverable is a **stub trigger**, not the wizard itself:
```typescript
// src/routes/Tournament.tsx  (or wherever Tournament-mode buttons live)
function StartTournamentButton() {
  const { tickDataConfigured } = useOnboardingStatus();
  const [showWizard, setShowWizard] = useState(false);
  const onClick = () => {
    if (!tickDataConfigured) { setShowWizard(true); return; }
    startTournament();
  };
  return <>
    <Button onClick={onClick}>Start Tournament Run</Button>
    <TickDataWizardModal open={showWizard} onClose={() => setShowWizard(false)} />
  </>;
}
```

The `<TickDataWizardModal />` in Phase 0 is a **single read-only screen** explaining Tickstory + Dukascopy with links to their docs and a "I'll set this up later" button. The full wizard (download links, fixture import, bar-by-bar progress) is Phase 5 work.

Lab mode is fully usable without this — the gate triggers ONLY when a Tournament action is clicked.

**Confidence: HIGH** — defer-the-wizard pattern is explicit user decision in CONTEXT.md.

### 4.7 Sample fixture bundling strategy

Bundle one well-formed `.htm` file as a Tauri resource:

`tauri.conf.json`:
```json
{
  "bundle": {
    "resources": [
      "../resources/sample-fixtures/icmarkets-xauusd-2024-12.htm",
      "../resources/sample-methodologies/donchian-breakout-baseline.v1.yaml",
      "../resources/sample-templates/donchian-breakout-baseline.v1.tera"
    ]
  }
}
```

At runtime resolve via `app_handle.path().resource_dir()`. Onboarding step copies the file into the user's data dir and triggers the (Phase 1-stubbed) parser to insert one `backtest_run` row. Phase 0 ships a **placeholder parser** that writes a hardcoded row for the bundled fixture's hash — Phase 1 replaces it with the real parser.

**Selection criteria** (per CONTEXT.md `<specifics>`): well-known broker (IC Markets or similar), decimal-dot locale, ~500 trades, smooth-ish equity curve, clearly labeled "demo / sample".

**Confidence: HIGH** — Tauri resources + `resource_dir()` is the canonical bundling path.

---

## 5. Compliance Pieces

### 5.1 COMPL-01 — Disclaimer modal

```rust
// In phalanx-domain
pub const DISCLAIMER_VERSION: i32 = 1;
pub const DISCLAIMER_TEXT: &str = include_str!("../../../resources/disclaimer/v1.md");
```

Schema:
```sql
CREATE TABLE app_settings (
  id INTEGER PRIMARY KEY CHECK (id = 1),     -- single-row enforcement
  disclaimer_acknowledged_at TEXT,
  disclaimer_version INTEGER,
  -- ... other columns
);
INSERT INTO app_settings (id) VALUES (1);
```

Modal logic: if `disclaimer_acknowledged_at IS NULL OR disclaimer_version < DISCLAIMER_VERSION`, render the modal. Acknowledgement command:
```rust
#[tauri::command]
async fn acknowledge_disclaimer(state: State<'_, AppState>) -> Result<(), AppError> {
    repository::settings::set_disclaimer_acknowledged(
        &state.db, Utc::now(), DISCLAIMER_VERSION).await?;
    Ok(())
}
```

Re-show triggers:
- `DISCLAIMER_VERSION` bumped → next launch re-shows
- On every onboarding reset (Settings → Reset onboarding)
- Optional: yearly re-acknowledgement (defer config → revisit in Phase 6)

Language: short, plain English. "Phalanx is a research tool for analysing trading strategies. Backtest results are not predictive of future performance. Phalanx does not provide financial advice and supports demo accounts only — no live broker integration exists in this release. By continuing, you confirm you understand these limits." (Final copy → Compliance review at Phase 0 sign-off.)

**Confidence: HIGH**.

### 5.2 COMPL-03 — Demo-only as compile-time invariant

The strongest possible enforcement: **the live-broker code path does not exist in the shipped binary**. Implementation pattern:

`src-tauri/Cargo.toml`:
```toml
[features]
default = []
# DELIBERATELY NOT DEFINED in v1: no `live_unsafe` feature exists.
# A future v2 release that wants to ship live trading must:
#   1. Add a `live_unsafe = []` feature here.
#   2. Pass a separate Compliance + Legal review (LIVE-01..04 requirements).
#   3. Add UI affordances and re-verification gates.
# CI runs `cargo deny check bans` with `multiple-versions = "deny"` plus a
# repo-level grep that blocks any PR introducing `feature = "live_unsafe"`
# or `cfg(feature = "live_unsafe")` until that review happens.
```

The `live::` module pattern (across **every** crate that might touch broker connectivity):
```rust
// crates/phalanx-domain/src/account.rs
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AccountKind {
    Demo,
    // Live variant deliberately absent in v1.
    // Adding it requires the COMPL-03 release sign-off.
}

// services/forward_test_service.rs
pub async fn attach_account(account: &Account) -> Result<(), AppError> {
    // No need for `if account.kind == Live { return Err(...) }` —
    // the variant doesn't exist. The match is exhaustive on Demo only.
    match account.kind {
        AccountKind::Demo => proceed_with_demo(account).await,
    }
}
```

**Audit checklist** (built as a Phase 0 deliverable, runs in CI):
1. `grep -rn 'live\|Live\|LIVE' src-tauri/src crates/ | grep -v test | grep -v comment` — flag any reference to live trading outside tests/comments.
2. `cargo expand` on the release binary — no expansion under any `cfg(feature = "live*")`.
3. Compile-fail test: a `tests/compile_fail/no_live_kind.rs` that tries to construct `AccountKind::Live` and asserts it does NOT compile (via `trybuild` crate).

**Confidence: HIGH** — feature-flag absence + missing-enum-variant is meaningfully stronger than runtime config; matches the COMPL-03 wording ("compile-time absent, not config-disabled").

### 5.3 COMPL-05 — MetaEditor EULA review

Deliverable per CONTEXT.md `<specifics>`: a written analysis at `.planning/compliance/metaeditor-eula-review.md` (template proposed below) with sign-off date, before GEN-09 (Phase 3) ships.

Template:
```markdown
# MetaEditor Auto-Compile EULA Review

**Reviewed by:** [name + role]
**Reviewed on:** [date]
**EULA source:** [URL or file path of the EULA text reviewed]
**EULA last-modified date:** [as stated by MetaQuotes]
**EULA version reviewed:** [number/hash]

## Question
Does Phalanx invoking `metaeditor.exe /compile <file.mq4>` from a Rust
subprocess to compile a generated Expert Advisor source file constitute
a permitted use under the MetaEditor EULA?

## Findings
1. **Distribution clause:** [quote + analysis]
2. **Automation / scripting clause:** [quote + analysis]
3. **Output ownership clause:** [quote + analysis — does the generated .ex4
   carry any restriction back to MetaQuotes?]
4. **Reverse-engineering clause:** [quote + analysis]
5. **Commercial use clause:** [quote + analysis]

## Risk Assessment
| Risk | Likelihood | Severity | Mitigation |
|------|------------|----------|------------|
| ... | ... | ... | ... |

## Conclusion
[ ] APPROVED — Phalanx may invoke metaeditor.exe /compile under the
    documented constraints below.
[ ] APPROVED-WITH-CONDITIONS — see Conditions section.
[ ] BLOCKED — alternative approach required.

## Conditions (if any)
- ...

## Alternative if blocked
- Document the manual user-driven compile flow as the only supported path
  (user opens MetaEditor, presses F7 — Phalanx surfaces the .log file).

## Sign-off
- Compliance & Legal Specialist: [name, date]
- Trading Systems Engineer: [name, date]
```

**Confidence: HIGH** — format is a deliverable shape; the actual legal analysis is the Compliance role's responsibility during Phase 0 execution.

---

## 6. Test Infrastructure (QUAL-01..05)

### 6.1 cargo nextest config

`.config/nextest.toml` (workspace root):
```toml
[profile.default]
slow-timeout = { period = "5s", terminate-after = 2 }
fail-fast = true

[profile.ci]
slow-timeout = { period = "60s", terminate-after = 2 }
fail-fast = false
retries = { backoff = "exponential", count = 2, delay = "1s", jitter = true }
failure-output = "immediate-final"
junit = { path = "target/nextest/junit.xml" }
```

Local: `cargo nextest run`. CI: `cargo nextest run --profile ci`.

**Confidence: HIGH** — verified against [cargo-nextest configuration docs](https://nexte.st/book/configuration.html).

### 6.2 proptest baseline

Phase 0 ships *empty harnesses* for the not-yet-built crates so Phase 2/3 inherit working scaffolding:

`crates/phalanx-scoring/tests/properties.rs`:
```rust
use proptest::prelude::*;

proptest! {
    // Phase 2 will replace this with real composite-score invariants.
    #[test]
    fn placeholder_until_phase_2(seed in 0u64..1000) {
        prop_assert!(seed < u64::MAX);
    }
}
```

`crates/phalanx-mql4-gen/tests/properties.rs` — analogous placeholder. The point is Phase 0 proves proptest is wired into nextest and runs in CI.

**Confidence: HIGH**.

### 6.3 insta snapshot test setup

`Cargo.toml` per crate that wants snapshots:
```toml
[dev-dependencies]
insta = { version = "1.40", features = ["yaml", "redactions"] }
```

`.gitignore` patterns:
```
**/snapshots/*.snap.new        # working drafts — never commit
**/.insta/                     # local pending-snapshot review
```

Commit the `*.snap` files; ignore `*.snap.new`.

Workflow: `cargo insta review` locally, then commit. CI runs `cargo insta test --check` which fails on mismatch (no auto-update in CI).

**Confidence: HIGH** — `*.snap.new` ignore + `cargo insta test --check` is the canonical CI/local split.

### 6.4 cargo deny config

`deny.toml` (workspace root):
```toml
[graph]
targets = [
  { triple = "x86_64-pc-windows-msvc" },
  { triple = "x86_64-unknown-linux-gnu" },  # CI dual-target
]

[advisories]
db-path = "~/.cargo/advisory-db"
db-urls = ["https://github.com/rustsec/advisory-db"]
yanked = "deny"
ignore = []
# Block any future re-introduction of the unsound serde_yml:
[bans]
multiple-versions = "warn"
deny = [
  { name = "serde_yml" },          # RUSTSEC-2025-0068
  { name = "openssl-sys" },        # prefer rustls
]

[licenses]
unlicensed = "deny"
allow = [
  "MIT", "Apache-2.0", "Apache-2.0 WITH LLVM-exception",
  "BSD-2-Clause", "BSD-3-Clause", "ISC", "Zlib", "Unicode-3.0",
  "MPL-2.0",
]
copyleft = "deny"
confidence-threshold = 0.93
exceptions = []

[sources]
unknown-registry = "warn"
unknown-git = "warn"
allow-git = []
```

CI: `cargo deny --all-features check advisories bans licenses sources`.

**Confidence: HIGH** — verified against [cargo-deny config docs](https://embarkstudios.github.io/cargo-deny/).

### 6.5 Vitest + Playwright + tauri-driver

**Vitest** (`vitest.config.ts`):
```ts
import { defineConfig } from "vitest/config";
import react from "@vitejs/plugin-react";

export default defineConfig({
  plugins: [react()],
  test: {
    environment: "jsdom",
    setupFiles: ["./test/setup.ts"],
    coverage: { provider: "v8", reporter: ["text", "lcov"], thresholds: { lines: 60 } },
  },
});
```

`test/setup.ts` mocks `@tauri-apps/api/core`'s `invoke` so component tests run without a Tauri host.

**Playwright + tauri-driver** for one Phase 0 smoke test:
1. Install `tauri-driver` Rust binary: `cargo install tauri-driver --locked`.
2. Install Microsoft Edge WebDriver matching the runner's Edge build (GH Actions windows-latest typically tracks Edge stable; check `msedgedriver --version` against `microsoft-edge --version` and bail if mismatched — this is the #1 source of "WebDriver hangs").
3. `playwright.config.ts` configures a custom `webdriver` browser pointing at `tauri-driver`'s port.
4. The smoke test: launch the app, assert the disclaimer modal renders, click acknowledge, assert it closes.

**Confidence: MEDIUM-HIGH** on Playwright + tauri-driver — `tauri-driver` is the official Tauri E2E path; community recipe `Haprog/tauri-wdio-win-test` shows working GH Actions windows-latest setup. Validate the exact Playwright wiring during scaffold (WebdriverIO is Tauri's blessed alternative if Playwright integration proves brittle).

### 6.6 GitHub Actions CI workflow

`.github/workflows/ci.yml`:
```yaml
name: CI
on: [push, pull_request]

jobs:
  rust:
    runs-on: windows-latest
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
        with: { components: rustfmt, clippy }
      - uses: Swatinem/rust-cache@v2
      - name: Install nextest
        uses: taiki-e/install-action@nextest
      - name: Install cargo-deny
        uses: taiki-e/install-action@cargo-deny
      - run: cargo fmt --all --check
      - run: cargo clippy --workspace --all-targets -- -D warnings
        env: { SQLX_OFFLINE: "true" }
      - run: cargo nextest run --profile ci --workspace
        env: { SQLX_OFFLINE: "true" }
      - run: cargo deny --all-features check advisories bans licenses sources
      - name: Generator template lint pass
        run: cargo run -p phalanx-mql4-gen --bin lint -- templates/mql4

  frontend:
    runs-on: windows-latest
    steps:
      - uses: actions/checkout@v4
      - uses: pnpm/action-setup@v4
        with: { version: 9 }
      - uses: actions/setup-node@v4
        with: { node-version: 20, cache: "pnpm" }
      - run: pnpm install --frozen-lockfile
      - run: pnpm biome check .
      - run: pnpm vitest run --coverage
      - run: pnpm tsc --noEmit

  e2e-smoke:
    runs-on: windows-latest
    needs: [rust, frontend]
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
      - uses: pnpm/action-setup@v4
        with: { version: 9 }
      - uses: actions/setup-node@v4
        with: { node-version: 20, cache: "pnpm" }
      - run: pnpm install --frozen-lockfile
      - name: Install tauri-driver
        run: cargo install tauri-driver --locked
      - name: Match Edge driver to runner Edge
        run: |
          $edgeVer = (Get-AppxPackage Microsoft.Edge*).Version
          # download matching msedgedriver, place on PATH
        shell: pwsh
      - name: Build Tauri app
        run: pnpm tauri build --debug
      - name: Run smoke test
        run: pnpm playwright test --project=tauri-smoke
```

**Confidence: HIGH** for Rust + frontend job shape; **MEDIUM-HIGH** for E2E job — verify Edge/msedgedriver step against the Haprog reference repo at scaffold time.

---

## 7. Phase-0-Specific Pitfalls & Patterns

### 7.1 SQLite WAL + OneDrive corruption — detection + refusal

`%LOCALAPPDATA%/Phalanx/` is the **default**, not just the suggestion. Detection runs at startup and any time the user picks a different location.

```rust
// services/storage_safety.rs
use known_folders::{get_known_folder_path, KnownFolder};

pub fn is_path_in_synced_folder(path: &Path) -> Option<SyncedFolderKind> {
    let canonical = path.canonicalize().ok()?;
    let canonical_str = canonical.to_string_lossy().to_lowercase();

    // OneDrive: env vars set by the OneDrive client
    for var in ["OneDrive", "OneDriveCommercial", "OneDriveConsumer"] {
        if let Ok(v) = env::var(var) {
            if let Ok(p) = PathBuf::from(v).canonicalize() {
                if canonical.starts_with(&p) {
                    return Some(SyncedFolderKind::OneDrive);
                }
            }
        }
    }

    // Dropbox: %APPDATA%/Dropbox/info.json points at the install dir
    if let Ok(appdata) = env::var("APPDATA") {
        let info = PathBuf::from(appdata).join("Dropbox/info.json");
        if let Ok(json) = fs::read_to_string(&info) {
            if let Ok(v) = serde_json::from_str::<serde_json::Value>(&json) {
                for key in ["personal", "business"] {
                    if let Some(p) = v.get(key).and_then(|o| o.get("path")).and_then(|s| s.as_str()) {
                        if let Ok(p) = PathBuf::from(p).canonicalize() {
                            if canonical.starts_with(&p) {
                                return Some(SyncedFolderKind::Dropbox);
                            }
                        }
                    }
                }
            }
        }
    }

    // Google Drive (defensive): default install path
    if canonical_str.contains("\\google drive\\") || canonical_str.contains("\\google drivefs\\") {
        return Some(SyncedFolderKind::GoogleDrive);
    }

    None
}

pub fn require_safe_storage_dir(path: &Path) -> Result<(), AppError> {
    if let Some(kind) = is_path_in_synced_folder(path) {
        return Err(AppError::UnsafeStorageDir { path: path.to_path_buf(), kind });
    }
    Ok(())
}
```

Default location resolution:
```rust
pub fn default_storage_dir(app: &tauri::AppHandle) -> Result<PathBuf, AppError> {
    // Prefer LOCALAPPDATA via Tauri's path API
    let dir = app.path().app_local_data_dir()?;  // -> %LOCALAPPDATA%/com.phalanx.dev
    require_safe_storage_dir(&dir)?;             // belt-and-braces
    Ok(dir)
}
```

UI error if user picks a synced folder: "Phalanx refuses to install in OneDrive — SQLite's WAL files corrupt under cloud sync. Choose a non-synced folder. Default: `%LOCALAPPDATA%/Phalanx/`."

**Confidence: HIGH** — `OneDrive` env var + Dropbox `info.json` are documented detection patterns; `known-folders` crate is the safe SHGetKnownFolderPath wrapper.

SQLite init pragmas (also Phase 0):
```sql
PRAGMA journal_mode = WAL;
PRAGMA synchronous = NORMAL;
PRAGMA wal_autocheckpoint = 1000;
PRAGMA foreign_keys = ON;
PRAGMA busy_timeout = 5000;
```

### 7.2 tracing + tauri-plugin-log — avoid double-init

The trap: `tauri-plugin-log` initialises a global subscriber; `tracing-subscriber::registry()` initialises another; a stray `tracing_subscriber::fmt::init()` somewhere makes both fight, often silently dropping spans.

**Recommendation: use ONE subscriber.** Wire `tracing-appender` directly and skip `tauri-plugin-log` for the file appender. (Use `tauri-plugin-log` only if you also want the JS-side `console.log` mirror to a file — for Phalanx that's an in-app diagnostics pane and is a Phase 4+ concern.)

```rust
// src/logging.rs
use tracing_appender::rolling::{RollingFileAppender, Rotation};
use tracing_subscriber::{fmt, layer::SubscriberExt, util::SubscriberInitExt, EnvFilter};

pub fn init(app_data_dir: &Path) -> Result<tracing_appender::non_blocking::WorkerGuard, AppError> {
    let log_dir = app_data_dir.join("logs");
    fs::create_dir_all(&log_dir)?;

    let file_appender = RollingFileAppender::builder()
        .rotation(Rotation::DAILY)
        .filename_prefix("phalanx")
        .filename_suffix("log")
        .max_log_files(14)              // 14-day retention
        .build(&log_dir)?;
    let (nb, guard) = tracing_appender::non_blocking(file_appender);

    let env_filter = EnvFilter::try_from_env("PHALANX_LOG")
        .unwrap_or_else(|_| EnvFilter::new("info,phalanx=debug,sqlx::query=warn"));

    tracing_subscriber::registry()
        .with(env_filter)
        .with(fmt::layer()
            .with_writer(nb)
            .with_ansi(false)
            .json())                    // JSON for files
        .with(fmt::layer()
            .with_writer(std::io::stderr)
            .with_target(false))        // pretty for stderr in dev
        .init();

    Ok(guard)
}
```

Hold the `WorkerGuard` in `AppState` so it lives for the app's lifetime (drop = flush). Default level INFO; ERROR for any demo-only-violation attempt or parser failure.

**Confidence: HIGH** — `RollingFileAppender::builder().max_log_files()` is the canonical 14-day-retention pattern.

### 7.3 Figment layered config

```rust
// src/config.rs
use figment::{Figment, providers::{Format, Toml, Env, Serialized}};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Config {
    pub paths: PathsConfig,
    pub scoring: ScoringConfig,
    pub forward_test: ForwardTestConfig,
    pub logging: LoggingConfig,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ScoringConfig {
    pub weights: ScoringWeights,
}

impl Default for Config { /* ... defaults match the project-level TOML example ... */ }

pub fn load(app: &tauri::AppHandle) -> Result<Config, AppError> {
    let user_config = app.path().app_config_dir()?.join("phalanx.toml");
    Figment::new()
        .merge(Serialized::defaults(Config::default()))   // 1. compiled defaults
        .merge(Toml::file(&user_config))                  // 2. user TOML if present
        .merge(Env::prefixed("PHALANX__").split("__"))    // 3. env overrides
        .extract()
        .map_err(AppError::ConfigLoad)
}
```

Env override examples: `PHALANX__SCORING__WEIGHTS__LOG_R2=0.4`, `PHALANX__LOGGING__LEVEL=debug`.

The `forward_test.demo_only` field exists in the struct but is **read-and-ignored** in v1 — the function literally has no live code path (see §5.2). Documented in code:
```rust
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ForwardTestConfig {
    /// In v1, this field is READ AND IGNORED. The live code path
    /// does not exist (see COMPL-03). Setting `demo_only = false` has
    /// no effect; the runtime still refuses non-demo accounts because
    /// the AccountKind::Live variant is not defined.
    pub demo_only: bool,                 // Always conceptually true in v1
    pub poll_interval_secs: u64,
    pub statement_dir: Option<PathBuf>,
}
```

**Confidence: HIGH** — Figment's `merge` order (defaults → file → env) is the documented layered-config recipe.

### 7.4 Frameless titlebar — Windows 11 quirks

The known issues to budget for (per CONTEXT.md "~1 day for resize/snap/multi-monitor edge cases"):
1. **Repositioning bug** ([tauri-apps/tauri#11345](https://github.com/tauri-apps/tauri/issues/11345)) — repositioning may misbehave on Win11 with `decorations: false`. Mitigation: explicit `setPosition` after drag; test on a dual-monitor setup.
2. **Snap-to-edge** — Win11's Snap Layouts (hover-to-snap on the maximize button) only appear on system-drawn titlebars. Phalanx's frameless titlebar must implement its own maximize button + a long-hover detector OR document the loss. Recommendation: ship without Snap Layouts in v1, document as known limitation, revisit if asked.
3. **Border radius** ([#10401](https://github.com/tauri-apps/tauri/issues/10401)) — frameless windows on Win11 don't get rounded corners by default; CSS `border-radius` on the root div helps but is imperfect against dark backgrounds.

Required capability:
```json
{ "identifier": "core:window:allow-start-dragging" }
```

Drag region pattern (React + Tailwind v4):
```tsx
// src/components/Titlebar.tsx
import { Window } from "@tauri-apps/api/window";

export function Titlebar() {
  const win = Window.getCurrent();
  return (
    <div
      data-tauri-drag-region
      className="h-9 flex items-center justify-between bg-neutral-950 select-none border-b border-phalanx-gold/20"
    >
      <div data-tauri-drag-region className="flex items-center gap-2 px-3">
        <PhalanxLogo className="h-5 w-5" />
        <span data-tauri-drag-region className="font-display italic text-sm tracking-wide text-phalanx-gold">
          Phalanx
        </span>
      </div>
      <div className="flex h-full">
        <button onClick={() => win.minimize()} className="px-4 hover:bg-white/5">—</button>
        <button onClick={() => win.toggleMaximize()} className="px-4 hover:bg-white/5">▢</button>
        <button onClick={() => win.close()} className="px-4 hover:bg-red-700/80">✕</button>
      </div>
    </div>
  );
}
```

**Critical**: `data-tauri-drag-region` only works on the element it's directly applied to, not children. Apply it to **every** non-interactive child you want draggable, or use a single full-width drag div with the buttons positioned absolutely above it. The example above shows the explicit-on-children pattern.

`tauri.conf.json` window config:
```json
{
  "app": {
    "windows": [{
      "label": "main",
      "title": "Phalanx",
      "decorations": false,
      "width": 1600, "height": 1000,
      "minWidth": 1280, "minHeight": 800,
      "center": true,
      "transparent": false,
      "resizable": true
    }]
  }
}
```

For window state persistence: install `tauri-plugin-window-state` (official plugin); restores size + position automatically on next launch.

**Confidence: HIGH** on the drag-region + decorations pattern; **MEDIUM** on absence of unforeseen Win11 edge cases (budget the 1 day per CONTEXT.md).

### 7.5 Tauri code signing — Phase 6 work, Phase 0 placeholder

Phase 0 leaves `signCommand` as a configurable placeholder so Phase 6 can drop in cloud-HSM signing without reshuffling config:

`tauri.conf.json` (excerpt):
```json
{
  "bundle": {
    "windows": {
      "signCommand": null,
      "_signCommand_phase6_example": "trusted-signing-cli sign --account ... %1"
    }
  }
}
```

Phase 6 fills in Azure Trusted Signing or DigiCert KeyLocker via the `signCommand` hook. Phase 0 documentation (`docs/release-signing.md`) captures the chosen path and key custody plan.

### 7.6 Auto-updater — defer to Phase 6, leave room

Per CONTEXT.md `<deferred>`: "Auto-update wiring in Phase 0. Currently planned as Phase 6 release work." Phase 0 does NOT install `tauri-plugin-updater`. Verification that Phase 0 leaves room: no other Tauri plugin's CSP rules conflict with the updater's HTTPS endpoint requirement; no other settings claim the Ed25519 keypair pattern.

**Action for Phase 0:** add a one-line note in `docs/release-signing.md` describing where the updater public key will live (`src-tauri/tauri.conf.json` → `plugins.updater.pubkey`) so Phase 6 doesn't have to relitigate the location.

---

## 8. Standard Stack — Phase 0 versions

| Library | Version | Purpose |
|---------|---------|---------|
| Tauri (Rust + JS) | 2.10.x (matched) | Desktop shell |
| tauri-plugin-sql | 2.4.0 | SQLite via sqlx |
| tauri-plugin-fs | 2.x | Filesystem with dynamic scope |
| tauri-plugin-dialog | 2.5.0+ | First-run path picker fallback |
| tauri-plugin-window-state | 2.x | Persist 1600×1000 window position |
| tauri-plugin-os | 2.x | OS detection for path resolution |
| tauri-specta | v2 | Typed IPC bindings (FOUND-07) |
| sqlx | 0.8.x (sqlite, tokio, macros, uuid, chrono) | DB driver |
| serde + serde_json | 1.x | Serialisation |
| serde_norway | 0.9.x | YAML (NOT serde_yaml; NOT serde_yml — RUSTSEC-2025-0068) |
| jsonschema | 0.18+ | Methodology schema validation |
| tera | 1.x | Runtime MQL4 templates (per CONTEXT.md decision) |
| tracing + tracing-subscriber + tracing-appender | 0.1 / 0.3 / 0.2 | Daily-rotating logs |
| figment | 0.10+ | Layered config |
| uuid | 1.11 (v7, serde) | Time-sortable PKs |
| chrono | 0.4 (serde) | Timestamps |
| thiserror | 1 | Library errors |
| anyhow | 1 | App-startup-only errors |
| known-folders | 1.x | Windows Known Folder API for storage safety |
| tokio | 1.40 | Async runtime |
| **Frontend** | | |
| React | 19.0.x | UI |
| Vite | 7.0.x | Bundler |
| TypeScript | 5.7.x strict + noUncheckedIndexedAccess | Types |
| Tailwind CSS | 4.0.x | Styling |
| @tailwindcss/vite | 4.x | Vite plugin (NOT PostCSS) |
| shadcn/ui | latest CLI | Owned primitives |
| Zustand | 5.0.x | UI state |
| TanStack Query | 5.x | Async cache |
| react-hook-form | 7.54.x | Onboarding forms |
| zod | 3.24.x | Runtime validation at IPC boundary |
| **Test infra** | | |
| cargo nextest | latest | Test runner |
| cargo deny | latest | License + RUSTSEC audit |
| insta | 1.40+ | Snapshot tests |
| proptest | 1.5+ | Property-based tests |
| Vitest | 3.x | Frontend tests |
| Playwright + tauri-driver | latest | E2E smoke test |
| Biome | 1.9+ | Lint + format |

---

## 9. Don't Hand-Roll

| Problem | Don't build | Use instead | Why |
|---------|-------------|-------------|-----|
| Layered config | Custom TOML+env merge | **figment** | Edge cases (nested env keys, profile overlays) eat days |
| Daily log rotation | Manual file rename + open | **tracing-appender RollingFileAppender** | Race conditions on midnight rollover; lock contention |
| OneDrive folder detection | String matching on path | **known-folders crate + OneDrive env var + Dropbox info.json** | Path canonicalisation + symlinks + Files-On-Demand quirks |
| JSON Schema validation | Hand-rolled traversal | **jsonschema crate (Draft 2020-12)** | $ref, oneOf, allOf, conditional required — all already solved |
| YAML parsing | serde_yaml or serde_yml | **serde_norway** | serde_yaml archived; serde_yml is RUSTSEC-2025-0068 |
| MT4 path discovery | Hard-coded list | **Assisted scan + manual fallback + user confirm** | Per-broker portable installs use hashed dirs |
| UUID PKs | Auto-increment | **uuid v7 (time-sortable)** | v2 sync-readiness + index locality |
| Frameless drag region | Manual mousemove handlers | **data-tauri-drag-region attribute** | Win11 multi-monitor + DPI quirks already handled |
| Migration runner | Hand-rolled SQL applier | **sqlx::migrate!() macro** | Ordering + transactional + offline-mode caching |

---

## 10. Common Pitfalls (Phase 0 specific)

### Pitfall A: tauri-plugin-sql + sqlx version drift
**What goes wrong:** Adding `sqlx` directly to a member crate at version 0.7 while `tauri-plugin-sql 2.4.0` transitively pulls 0.8 → two SQLite drivers in the binary; flaky behaviour, double-link warnings, sometimes a crash on first query.
**Avoid:** Pin sqlx in workspace `[workspace.dependencies]` to the exact version `tauri-plugin-sql` resolves; verify with `cargo tree -p sqlx`. Never enable `bundled` on `libsqlite3-sys` from two paths.

### Pitfall B: tauri-specta event/command type drift
**What goes wrong:** Add a Rust command, forget to re-export TS bindings, frontend uses stale types, breaks at runtime.
**Avoid:** Run `tauri-specta` export in `build.rs` so TS bindings regenerate every build. Commit the generated `bindings.ts` so PRs see the diff.

### Pitfall C: Capability JSON drift vs runtime FS scope
**What goes wrong:** Capability declares `$LOCALDATA/Phalanx/**`; user's MT4 install is in `D:\Trading\MT4`; runtime `allow_directory` succeeds but a *different* command (e.g., dialog) checks the *static* scope and refuses.
**Avoid:** Audit which `tauri-plugin-fs` permissions check static scope vs dynamic — `fs:allow-read-text-file` honours dynamic; `fs:allow-default` does not. When in doubt, use the Rust API (`tokio::fs::read_to_string`) directly from a service after `allow_directory` — this bypasses the plugin's scope check entirely. Document the chosen pattern per command.

### Pitfall D: tracing double-init
**What goes wrong:** Some library inside the dependency tree calls `tracing_subscriber::fmt::init()`; spans go to two subscribers (or one is silently dropped); log file is empty or duplicated.
**Avoid:** Initialise the subscriber in `main.rs` before any other subsystem; never call `init()` more than once. Add a smoke test that `assert!(tracing::dispatcher::has_been_set())` at startup.

### Pitfall E: SQLite `app_settings` race on first launch
**What goes wrong:** Two queries fire concurrently from the splash + onboarding component; one inserts the singleton row, the other fails with UNIQUE constraint.
**Avoid:** Single migration creates the row (`INSERT INTO app_settings (id) VALUES (1)`); all subsequent code uses `UPDATE`, never `INSERT`. The `CHECK (id = 1)` constraint enforces singleton-ness.

### Pitfall F: Onboarding state machine + window-state plugin conflict
**What goes wrong:** `tauri-plugin-window-state` restores a previously-maximised state; onboarding modal renders into a window that the user then resizes; modal layout breaks.
**Avoid:** Force the window to the default size during onboarding (`win.setSize(LogicalSize { width: 1600, height: 1000 })` after disclaimer mounts). Restore window-state behaviour only after `OnboardingStep::Complete`.

### Pitfall G: Sample fixture path on first launch
**What goes wrong:** `app.path().resource_dir()` resolves differently in dev (`src-tauri/target/debug/...`) vs production. Hardcoded relative paths break.
**Avoid:** Always resolve via `app.path().resolve("sample-fixtures/...", BaseDirectory::Resource)`; never construct paths by string.

### Pitfall H: Tera template loader picks up template fragments
**What goes wrong:** `Tera::new("templates/mql4/**/*.tera")` includes `_partial.tera` files Phase 0 doesn't ship but a future user might add → Tera assigns them template names and the registry has phantom entries.
**Avoid:** Use explicit `add_template_files` with the methodology-declared `template:` filenames; reject any `.tera` file in `templates/mql4/` not referenced by a methodology YAML in startup validation.

### Pitfall I: `noUncheckedIndexedAccess` breaks shadcn defaults
**What goes wrong:** shadcn's default components do `array[0].something`; with strict mode this is `T | undefined` access.
**Avoid:** Patch shadcn components after copy-in (you own the source — required by brand lock anyway). Or relax the rule for `src/components/ui/` only via a nested `tsconfig.json`. Recommend the patch route — fixing them once enforces discipline going forward.

---

## 11. Code Examples — Load-Bearing Patterns

### 11.1 Frameless titlebar drag region (full)
See §7.4.

### 11.2 Demo-only feature-flag pattern (full)
See §5.2.

### 11.3 sqlx migration template (initial)

`src-tauri/migrations/20260420000000_init.sql`:
```sql
-- Phalanx initial schema: app_settings + minimum onboarding-readiness
PRAGMA foreign_keys = ON;

CREATE TABLE schema_versions (
    version     INTEGER PRIMARY KEY,
    applied_at  TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now'))
);
INSERT INTO schema_versions (version) VALUES (1);

CREATE TABLE app_settings (
    id                            INTEGER PRIMARY KEY CHECK (id = 1),
    -- Compliance gates
    disclaimer_acknowledged_at    TEXT NULL,
    disclaimer_version            INTEGER NULL,
    -- Onboarding state
    onboarding_step               TEXT NOT NULL DEFAULT 'disclaimer',
    -- Demo broker designation (Phase 0 minimum)
    demo_broker_account_id        TEXT NULL,
    demo_broker_server            TEXT NULL,
    demo_broker_designated_at     TEXT NULL,
    -- MT4 paths (set after assisted scan + confirm)
    mt4_install_root              TEXT NULL,
    mt4_experts_dir               TEXT NULL,
    mt4_tester_files_dir          TEXT NULL,
    mt4_terminal_exe              TEXT NULL,
    mt4_build                     INTEGER NULL,
    -- Tickstory wizard (Phase 0 stub)
    tickdata_configured           INTEGER NOT NULL DEFAULT 0,
    -- Window state
    window_position_x             INTEGER NULL,
    window_position_y             INTEGER NULL,
    window_width                  INTEGER NULL,
    window_height                 INTEGER NULL,
    -- Lifecycle
    created_at                    TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    updated_at                    TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now'))
);
INSERT INTO app_settings (id) VALUES (1);

-- The shape that all Phase 1+ tables follow (committed as a dev-comment
-- example so reviewers reject any future migration that omits it).
-- CREATE TABLE backtest_runs (
--     id              TEXT PRIMARY KEY,                      -- UUID v7
--     ...
--     created_at      TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
--     updated_at      TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
--     deleted_at      TEXT NULL                              -- soft-delete
-- );

-- Compliance audit log (used by Phase 5 forward-test verification too)
CREATE TABLE compliance_log (
    id          TEXT PRIMARY KEY,
    event_type  TEXT NOT NULL,                         -- e.g., 'disclaimer_ack'
    payload     TEXT NOT NULL,                         -- JSON
    created_at  TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now'))
);
CREATE INDEX idx_compliance_log_event_type ON compliance_log(event_type, created_at);
```

### 11.4 Methodology JSON Schema example
See §3.1.

### 11.5 OneDrive folder detection
See §7.1.

### 11.6 tauri-specta v2 wiring (FOUND-07)

`Cargo.toml`:
```toml
[dependencies]
specta = { version = "2.0.0-rc", features = ["derive"] }
specta-typescript = "0.0.7"
tauri-specta = { version = "2.0.0-rc", features = ["derive", "typescript"] }
```

`src-tauri/src/main.rs`:
```rust
use tauri_specta::{collect_commands, collect_events, Builder};

#[tauri::command]
#[specta::specta]
async fn ping() -> Result<&'static str, String> { Ok("pong") }

#[tauri::command]
#[specta::specta]
async fn acknowledge_disclaimer(state: tauri::State<'_, AppState>) -> Result<(), AppError> {
    /* ... */
}

#[derive(Clone, serde::Serialize, specta::Type, tauri_specta::Event)]
struct OnboardingProgressed { step: OnboardingStep }

fn main() {
    let builder = Builder::<tauri::Wry>::new()
        .commands(collect_commands![ping, acknowledge_disclaimer, /* ... */])
        .events(collect_events![OnboardingProgressed]);

    #[cfg(debug_assertions)]
    builder
        .export(
            specta_typescript::Typescript::default()
                .header("// AUTO-GENERATED — do not edit"),
            "../src/ipc/bindings.ts",
        )
        .expect("export bindings");

    tauri::Builder::default()
        .invoke_handler(builder.invoke_handler())
        .setup(move |app| { builder.mount_events(app); Ok(()) })
        .plugin(tauri_plugin_sql::Builder::default().build())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_window_state::Builder::default().build())
        .run(tauri::generate_context!())
        .expect("error running tauri app");
}
```

The exported `src/ipc/bindings.ts` is committed and consumed by every frontend `useQuery` / `useMutation` hook. CI fails if `bindings.ts` is dirty after build (`git diff --exit-code src/ipc/bindings.ts`).

**Confidence: MEDIUM-HIGH** — verify exact `Builder::new()` API + `mount_events` signature against the latest `tauri-specta` v2 release at scaffold time; the v2 API is in RC and may have minor adjustments.

---

## 12. Key Decisions Surfaced for the Planner

| # | Decision | Recommendation | Confidence |
|---|----------|----------------|------------|
| 1 | sqlx vs rusqlite split | **sqlx only** in Phase 0 (via tauri-plugin-sql + workspace dep). Defer rusqlite until Phase 1 if and only if a sync Rust-only path becomes a measured bottleneck. Single libsqlite3-sys = no double-link risk. | HIGH |
| 2 | tauri-specta export trigger | **`build.rs` regenerates on every build**, commit `bindings.ts`, CI fails on dirty diff. | HIGH |
| 3 | jsonschema vs schemars | **jsonschema** (data-file is the source of truth). Schema file ships and is also Monaco editor's autocomplete source in Phase 2. | HIGH |
| 4 | Tracing logging surface | **tracing-appender direct**, NOT tauri-plugin-log, in Phase 0. Add tauri-plugin-log later only if an in-app diagnostics pane requires JS-side log mirroring. | HIGH |
| 5 | Tickstory wizard scope | **Phase 0 ships only the gate trigger + read-only "set this up later" modal.** Full wizard is Phase 5. | HIGH (matches CONTEXT.md) |
| 6 | Demo broker Phase 0 verification depth | **One source: `accounts.ini Server=` substring match against demo dictionary.** UI displays the three-source plan; Phase 5 implements the other two. | HIGH |
| 7 | Sample fixture bundling | **One bundled `.htm` + matching methodology YAML + Tera template** as Tauri resources, copied to user dir on first run. Placeholder parser in Phase 0; real parser in Phase 1 reads the same file. | HIGH |
| 8 | Window-state plugin during onboarding | **Force default 1600×1000 during onboarding; activate window-state restoration only at `OnboardingStep::Complete`.** | HIGH |
| 9 | COMPL-03 enforcement mechanism | **Feature-flag absence + missing AccountKind::Live variant + trybuild compile-fail test + grep audit in CI.** | HIGH |
| 10 | COMPL-05 deliverable | **`.planning/compliance/metaeditor-eula-review.md` using the §5.3 template, signed off by Compliance + Legal Specialist before Phase 0 closes.** | HIGH |
| 11 | E2E framework | **Playwright + tauri-driver primary**; document WebdriverIO fallback in `.planning/phases/00-.../FALLBACKS.md` if Playwright integration proves brittle on Windows runner. Match Edge driver to runner Edge in CI step. | MEDIUM-HIGH |
| 12 | Generator lint pass scope in Phase 0 | **Build the binary** (`crates/phalanx-mql4-gen/src/bin/lint.rs`) with the regex/AST checks for `Close[0]`, `Open[0]`, `iClose(.., 0)`, `Bid`, `Ask`, `Volume[0]`. Ship with **zero production templates** to lint. CI invokes it on `templates/mql4/` (empty in Phase 0) so the wiring is proven. | HIGH |
| 13 | Capability JSON vs runtime FS scope | **Capability declares only build-time-known paths; runtime `allow_directory` extends for user-confirmed MT4 paths.** Document which plugin commands honour dynamic vs static scope. | MEDIUM-HIGH |
| 14 | Onboarding state location | **SQLite `app_settings` (server-authoritative)**, not localStorage / Zustand. Frontend reads via command on mount. | HIGH |

---

## 13. Open Questions for the Planner

1. **Disclaimer copy final wording** — Compliance role has not yet drafted; the §5.1 example is a placeholder. Recommendation: planner adds a Phase 0 task "Compliance reviews + signs off disclaimer copy v1" before launch, with the bumpable `DISCLAIMER_VERSION` constant in place from day one.

2. **Logging telemetry to disk only** — Phase 0 ships JSON log files. Is there ever a case where Phalanx should phone home (anonymous error reports)? PROJECT.md Out-of-Scope explicitly forbids "telemetry / analytics phoning home" — confirm this stays true for crash reports too. Recommendation: hard-no for v1; document in `docs/privacy.md`.

3. **Window-state plugin choice** — `tauri-plugin-window-state` is the official plugin for size/position persistence. If the planner finds it conflicts with the frameless-titlebar resize quirks, fall back to a custom Rust handler that writes window state to `app_settings`. Recommendation: try the plugin first; allocate ~2 hours to swap if needed.

4. **Edge WebDriver matching in CI** — the `tauri-driver` E2E setup requires `msedgedriver` matching the runner's Edge build. GH Actions windows-latest moves over time. Recommendation: pin Edge stable in CI via the runner image's preinstalled Edge AND install matching driver via `microsoft/setup-msedge` action; bail loudly on mismatch rather than wait for a hung WebDriver session.

5. **Methodology bundle scope in Phase 0** — METHOD-07 in Phase 2 requires 8+ bundled methodologies. Phase 0 ships **one** baseline methodology (matching the sample fixture) + the schema + the loader. Recommendation: planner explicitly defers the other 7 to Phase 2 to avoid scope creep.

6. **Lab vs Tournament mode toggle visibility in Phase 0** — UI-07 requires the toggle to be prominent. Phase 0 has no Tournament logic. Recommendation: ship the toggle UI (lockable via a `mode` field in `app_settings`), but Tournament-mode actions all gate behind the Tickstory wizard stub from §4.6.

7. **Frontend route layer in Phase 0** — Phase 0 needs at minimum: Onboarding (4 steps), Lab (showing the bundled fixture row), Settings (reset onboarding, change MT4 paths, change storage dir). Recommendation: use TanStack Router (file-based) or React Router 6 — *one decision point for the planner*.

---

## Sources

### Primary (HIGH confidence — official + verified)
- [Tauri 2 Window Customization](https://v2.tauri.app/learn/window-customization/) — frameless + drag region + decorations
- [Tauri 2 Command Scopes](https://v2.tauri.app/security/scope/) — capability JSON + dynamic scope
- [Tauri 2 SQL plugin](https://v2.tauri.app/plugin/sql/) — sqlx-backed, version 2.4.0 verified MSRV 1.77.2
- [tauri-plugin-sql on docs.rs](https://docs.rs/crate/tauri-plugin-sql/latest)
- [tauri-specta v2 docs](https://specta.dev/docs/tauri-specta/v2) and [GitHub](https://github.com/specta-rs/tauri-specta) — typed IPC + events
- [tracing-appender RollingFileAppender](https://docs.rs/tracing-appender/latest/tracing_appender/rolling/struct.RollingFileAppender.html) — daily rotation + max_log_files
- [Figment hierarchical config](https://docs.rs/figment/latest/figment/) — TOML + env layered loader
- [jsonschema crate](https://docs.rs/jsonschema) — Draft 2020-12 validator
- [Tera template engine docs](https://keats.github.io/tera/docs/) — runtime templates with glob loader
- [known-folders crate](https://docs.rs/known-folders/latest/known_folders/) — Windows Known Folder API
- [cargo-nextest configuration](https://nexte.st/book/configuration.html) — CI profile setup
- [cargo-deny config](https://embarkstudios.github.io/cargo-deny/) — advisories + bans + licenses
- [Tauri WebDriver](https://v2.tauri.app/develop/tests/webdriver/) — tauri-driver + WebdriverIO
- [Tauri WebDriver CI](https://v2.tauri.app/develop/tests/webdriver/ci/)
- [shadcn/ui Vite + Tailwind v4](https://ui.shadcn.com/docs/installation/vite)
- [RUSTSEC-2025-0068 (serde_yml advisory)](https://rustsec.org/advisories/RUSTSEC-2025-0068.html) — confirms serde_norway is the only safe pick

### Secondary (MEDIUM-HIGH confidence — corroborating community sources)
- [tauri-apps/tauri#11345 — frameless window repositioning bug on Win11](https://github.com/tauri-apps/tauri/issues/11345)
- [tauri-apps/tauri#10401 — frameless window border-radius styling](https://github.com/tauri-apps/tauri/issues/10401)
- [Custom Titlebar drag region discussion #5886](https://github.com/tauri-apps/tauri/discussions/5886)
- [Haprog/tauri-wdio-win-test](https://github.com/Haprog/tauri-wdio-win-test/) — working tauri-driver + WebdriverIO + GH Actions windows-latest
- [Yonatan Kra: Vitest in a Tauri project](https://yonatankra.com/how-to-setup-vitest-in-a-tauri-project/)
- [Tauri SQLite WAL + OneDrive issue #12416](https://github.com/tauri-apps/tauri/issues/12416)
- [steezeburger: clap + figment hierarchical config](https://steezeburger.com/2023/03/rust-hierarchical-configuration/)

### Tertiary (LOW-MEDIUM confidence — verify at scaffold time)
- tauri-specta v2 is in RC — verify exact `Builder::new() / mount_events / collect_events!` API against the version installed at scaffold step; pattern in §11.6 is correct in shape but signature may shift slightly.
- `tauri-plugin-fs` `FsExt::fs_scope().allow_directory()` — verify import path and recurse argument against the version installed.

---

## Metadata

**Confidence breakdown:**
- Standard stack: **HIGH** — every library version cited is verified against official docs/registries; project-level research already pre-validated the bulk of the stack.
- Architecture: **HIGH** — patterns (workspace, command/service split, demo-only feature absence, onboarding state machine) all map directly to ARCHITECTURE.md and CONTEXT.md decisions.
- Pitfalls: **HIGH** — Phase-0-specific traps (double-link, double-init, OneDrive, capability vs runtime scope, drag region per-element) verified against issue trackers and docs.
- tauri-specta v2: **MEDIUM-HIGH** — verify exact API shape at scaffold time (RC).
- E2E setup on Windows: **MEDIUM-HIGH** — proven by community reference repo; budget for Edge/msedgedriver pinning friction.

**Research date:** 2026-04-19
**Valid until:** ~30 days for stable bits (Tauri 2.10, sqlx 0.8, Tera 1, Figment, tracing); ~7 days for tauri-specta v2 RC API shape.
