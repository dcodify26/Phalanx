# Stack Research — Phalanx

**Domain:** Local-first desktop trading-strategy tournament platform (Tauri + React/Vite + Rust + SQLite, with bespoke MT4 ingestion and MQL4 codegen)
**Researched:** 2026-04-19
**Target platform:** Windows 11 Pro (primary), macOS/Linux nice-to-have post-v1
**Overall confidence:** HIGH for Tauri/React/Rust stack core; MEDIUM-HIGH for charting/state choices; HIGH for "no MT4 parser exists, build in-house"

---

## Executive Decisions (TL;DR)

| Concern | Pick | Confidence | One-line why |
|---|---|---|---|
| Desktop shell | **Tauri 2.10.x** | HIGH | 8 MB bundle vs Electron's 120+ MB; native FS access for `MT4/Experts/`; Rust core matches the orchestration workload |
| Frontend framework | **React 19.x + Vite 7.x + TypeScript 5.7+** | HIGH | Prototype is already React; Vite 7 + Rolldown is the current default; React 19 is stable since Dec 2024 |
| UI styling | **Tailwind CSS v4 + shadcn/ui (Tailwind v4 build)** | HIGH | Prototype already uses Tailwind; shadcn/ui ships unstyled primitives you own — perfect for the locked Phalanx serif-italic + gold visual identity |
| State (UI/local) | **Zustand 5.x** | HIGH | 3 KB, no provider tree, fits a single-user power tool; Redux Toolkit is overkill |
| Server-state cache | **TanStack Query 5.x** for Tauri `invoke()` calls | HIGH | Treats Rust commands as async data sources with caching, retry, and optimistic updates |
| Charts (equity curves) | **Lightweight Charts 5.x** (TradingView) | HIGH | Purpose-built for financial time series, 45 KB, canvas-based, handles 10+ years of trade-by-trade equity without DOM thrash |
| Charts (dashboards/leaderboards) | **Recharts 2.x** | MEDIUM | SVG, low-density, fine for ranking bars and small sparklines; never feed it the full equity series |
| SQLite plugin (FFI bridge) | **tauri-plugin-sql 2.4.0** with `sqlite` feature | HIGH | Official Tauri plugin, sqlx-backed, the canonical choice |
| SQLite (Rust side, heavy work) | **rusqlite 0.32.x** (bundled feature) | HIGH | Synchronous is fine for desktop; exposes FTS5/JSON1; bundles libsqlite3 — no system dep |
| HTML parsing (MT4 reports) | **scraper 0.20.x** | HIGH | html5ever-backed browser-grade parser, CSS selectors, the de-facto choice |
| Numeric/decimal handling | **rust_decimal 1.36+** | HIGH | Broker locale uses commas vs dots; floats lose pip-level precision over 10y of trades |
| YAML (methodology registry) | **serde_norway 0.9.x** (or **serde_yaml_ng**) | HIGH | `serde_yaml` is officially deprecated/archived as of 2024; `serde_norway` is the actively maintained drop-in |
| MQL4 templating | **askama 0.12.x** | HIGH | Compile-time checked templates → generated `.mq4` syntax errors caught by `cargo build`, not by MetaEditor |
| Rust testing | **cargo test + proptest 1.5+ + insta 1.40+** | HIGH | Property tests for parser invariants; insta snapshots for MQL4 codegen output |
| Frontend testing | **Vitest 3.x + Testing Library** | HIGH | Vite-native; share config with the dev server |
| E2E testing | **`tauri-driver` + WebdriverIO** for Windows; supplement with **`tauri-playwright`** | MEDIUM | Standard Playwright doesn't speak WebView2's CDP variant cleanly cross-platform; tauri-driver is Tauri's blessed path |
| Packaging (Windows) | **NSIS** primary, **MSI** secondary, via `tauri-bundler 2.8.x` | HIGH | NSIS is per-user friendly and the Tauri default; MSI for any future MDM/group-policy distribution |
| Code signing | **Azure Trusted Signing** (cloud HSM) or **DigiCert KeyLocker** | MEDIUM | EV cert on a USB dongle is painful in CI; cloud-HSM signing is the 2026 norm. Tauri's `signCommand` hook supports both via `relic` / `signtool` |
| Auto-updater | **tauri-plugin-updater 2.x** with **Ed25519** payload signature | HIGH | Built-in; static JSON manifest hosted on GitHub Releases or CrabNebula Cloud |

---

## Recommended Stack — Detailed

### Core Technologies

| Technology | Version | Purpose | Why Recommended |
|---|---|---|---|
| **Tauri** (core) | 2.10.3 | Desktop app shell (Rust backend ↔ system WebView frontend) | Replaces Electron at ~8 MB vs ~120 MB; uses OS WebView (WebView2 on Windows) so memory sits at 30–40 MB idle vs 200–300 MB for Electron. Native Rust core means zero IPC cost for the orchestration loop that runs MT4 imports, scoring, and forward-test polling. |
| **tauri-cli** | 2.10.1 | Build/dev/bundle CLI | Pin Rust crate and `@tauri-apps/cli` npm package to the same minor version — Tauri requires this. |
| **React** | 19.0.x | UI runtime | Prototype is already React; React 19 is stable; Actions API and `useOptimistic` are useful for the long-running tournament jobs that write back to the UI. Stay on React 19 — do not chase RC of React 20. |
| **Vite** | 7.0.x | Dev server + production bundler | Default for Tauri 2 templates. Vite 7 ships Rolldown (Rust bundler) as opt-in for faster cold builds. Drops Node 18 (require Node 20+). |
| **TypeScript** | 5.7.x | Frontend type system | Strict mode mandatory; the prototype's loose JS is a known liability. Use `noUncheckedIndexedAccess: true` for trade-array indexing safety. |
| **Rust** | 1.81.0 (MSRV ≥ 1.77.2 for tauri-plugin-sql 2.4) | Backend language | Tauri 2.10 + tauri-plugin-sql 2.4 require ≥ 1.77.2; pin a recent stable. Use `rust-toolchain.toml` to pin per-repo. |
| **SQLite** (engine) | 3.46+ (bundled with rusqlite/sqlx) | Local-first data store | UUID PKs and `created_at`/`updated_at`/`deleted_at` from day one for v2 sync-readiness. Enable WAL journal mode. |

### Frontend — Supporting Libraries

| Library | Version | Purpose | When/Why |
|---|---|---|---|
| **Tailwind CSS** | 4.0.x | Utility-first CSS | Prototype already uses Tailwind; v4 is the new engine (Lightning CSS, no PostCSS plugin chain), faster, simpler. Use the `@tailwindcss/vite` plugin. |
| **shadcn/ui** (Tailwind v4 variant) | latest CLI (copy-in components) | Headless component primitives | Owns its source — perfect for the locked Phalanx serif-italic display + gold accent identity. Replace generic `Button` look with brand tokens; you can't do that with Material UI without fighting it. |
| **Radix UI Primitives** | 1.1.x (transitively via shadcn) | Accessibility-first headless components | Already pulled in by shadcn/ui. Don't reach for additional `@radix-ui/*` packages until shadcn doesn't cover the use case. |
| **Zustand** | 5.0.x | Client state (selected season, panel open/closed, etc.) | 3 KB, no provider tree. Use a few small stores (`useTournamentStore`, `useUiStore`) rather than one mega-store. |
| **TanStack Query** | 5.99.x (`@tanstack/react-query`) | Async cache for Tauri `invoke()` calls | Wrap every Rust command in a `useQuery`/`useMutation` hook. Gives you caching, retries, background refetch, and optimistic updates for free — exactly what the tournament engine needs when seasons take minutes. |
| **Lightweight Charts** | 5.0.x (`lightweight-charts`) | Equity curves, drawdown, trade-by-trade plots | TradingView's library. Canvas-based, ~45 KB, tuned for 100k+ candle/equity points. Don't try to render a 10-year tick equity series in Recharts — it will hang the WebView. |
| **Recharts** | 2.13.x | Leaderboard bars, score breakdowns, tiny sparklines | SVG, declarative, fine for < ~500 points. Use for the persona ranking grid and seasonal summary cards only. |
| **react-hook-form** | 7.54.x | Forms (methodology editor, trader pool config) | Uncontrolled = no per-keystroke re-renders. Pair with `zod` for schema validation that mirrors the YAML schema. |
| **zod** | 3.24.x | Runtime validation (config files, IPC payloads) | Especially important at the FFI boundary — never trust what comes back from `invoke()`. |
| **date-fns** | 4.x | Date math (season windows, IS/OOS splits) | Tree-shakeable, no Moment-style mutability bugs. Avoid `dayjs` plugin sprawl. |

### Rust Backend — Supporting Crates

| Crate | Version | Purpose | When/Why |
|---|---|---|---|
| **tauri-plugin-sql** | 2.4.0 | SQLite bridge to JS frontend | Official Tauri 2 plugin, sqlx-backed. Use for any read/write the React layer needs to do directly. Enable only the `sqlite` feature. |
| **rusqlite** | 0.32.x (`features = ["bundled", "modern_sqlite"]`) | Heavy server-side queries, FTS5, JSON1 | Use this in Rust-only code paths (parser writes, scoring, batch imports) — synchronous is fine here and avoids sqlx's async/runtime overhead. The `bundled` feature compiles SQLite from source so users don't need it installed. |
| **sqlx** | 0.8.x (`features = ["runtime-tokio", "sqlite", "macros"]`) | Used transitively by tauri-plugin-sql; explicit dep optional | Only add directly if you need compile-time-checked queries from Rust as well. Otherwise let the plugin own it. |
| **scraper** | 0.20.x | HTML parsing for MT4 Strategy Tester `.htm` reports | html5ever-backed (Servo-grade), CSS selectors, the de-facto Rust HTML parser. Handles malformed broker HTML where MT4's report writer produces tag soup. |
| **html5ever** | 0.27.x | Lower-level fallback if scraper isn't enough | Don't reach for it day one — scraper sits on top of it. Useful only if you need streaming SAX-style parsing. |
| **encoding_rs** | 0.8.x | Decode broker-locale HTML (Windows-1252, UTF-16, UTF-8) | MT4 reports are saved in the system's default Windows codepage on the broker's PC — many EU brokers ship CP1251/CP1252. Sniff and convert before scraping. |
| **rust_decimal** | 1.36.x | Money math (account balance, profit, drawdown) | f64 loses precision at the cent/pip level over 10 years of compounding. Use `Decimal` everywhere prices, profits, or equity touch storage. |
| **serde** + **serde_json** | 1.0.x | Serialization | Standard. Used by tauri commands, sqlx, and templating. |
| **serde_norway** | 0.9.x | YAML deserialization for `methodologies/*.yml` | `serde_yaml` was archived/deprecated by its author in 2024. `serde_norway` is the actively maintained fork with `unsafe-libyaml-norway`. Alternative: `serde_yaml_ng`. **Do not use the bare `serde_yml` crate** — RUSTSEC-2025-0068 flags it as unsound and unmaintained. |
| **askama** | 0.12.x | MQL4 code generation templates | Compile-time-checked templates. `.mq4` template files live next to Rust source; `cargo build` fails if you reference an undefined variable. Fast (compiles to native Rust), tiny, and you'll never get a runtime template error in front of the user. |
| **uuid** | 1.11.x (`features = ["v7", "serde"]`) | Primary keys | UUIDv7 is time-sortable — better than v4 for "newest first" SQLite indexes and trivially mergeable for the v2 sync layer. |
| **chrono** | 0.4.x (`features = ["serde"]`) | Timestamp handling | Lingua franca for time. Use `DateTime<Utc>` everywhere on disk; convert to local only at the UI boundary. |
| **tokio** | 1.40.x | Async runtime | Needed by tauri-plugin-sql/sqlx. Use `tokio::task::spawn_blocking` for the parser and scoring loops to keep the event loop responsive. |
| **rayon** | 1.10.x | CPU parallelism (scoring across 100s of strategies) | Drop-in `.par_iter()` for the per-trader scoring pass. Pairs cleanly with `spawn_blocking`. |
| **anyhow** + **thiserror** | 1.0.x / 1.0.x | Error handling | `anyhow::Error` for application code, `thiserror`-derived enums for library boundaries (parser errors that the UI must distinguish). |
| **tracing** + **tracing-subscriber** | 0.1.x / 0.3.x | Structured logging | Wire to `tauri-plugin-log` so the React layer can show a "diagnostics" pane. |
| **notify** | 6.x | (v2 deferral) File-system watcher for MT4 export folder | Not v1, but pin the choice now: `notify` is the standard. Tauri-plugin-fs's watch is also fine. |

### Tauri Plugins (official `plugins-workspace`)

Pin npm and crate versions to the **same** version — Tauri requires the JS side and Rust side to match exactly.

| Plugin | Version (Apr 2026) | Purpose | Notes |
|---|---|---|---|
| `tauri-plugin-sql` | 2.4.0 | SQLite via sqlx | `sqlite` feature only. |
| `tauri-plugin-fs` | 2.x | Filesystem access (read MT4 reports, write `.mq4` files) | Set `scope` allowlist to `MT4/Experts/`, `MT4/tester/files/`, and the user-chosen MT4 install dir. **Don't grant `**`**. |
| `tauri-plugin-dialog` | 2.5.0+ | Open/save file dialogs | Used to let the user pick their MT4 install root on first run. |
| `tauri-plugin-notification` | 2.x | OS notifications | "Season complete: top 3 promoted" toasts. |
| `tauri-plugin-updater` | 2.x | Auto-update | Static JSON manifest + Ed25519 signature. |
| `tauri-plugin-store` | 2.x | Tiny key-value persistence (UI prefs, recent paths) | Don't use it for tournament data — that's SQLite's job. |
| `tauri-plugin-log` | 2.x | App-wide logging to file + console | Wire `tracing` into it. |
| `tauri-plugin-opener` | 2.x | Open external URLs (Hall of Fame citation links) | Replaces deprecated `shell.open` from v1. |
| `tauri-plugin-process` | 2.x | App restart (after auto-update) | Standard. |
| `tauri-plugin-os` | 2.x | OS detection for path resolution | Cross-platform paths to MT4 install. |

### Development Tools

| Tool | Purpose | Notes |
|---|---|---|
| **pnpm 9.x** | Package manager | Faster, disk-efficient, content-addressable. Avoid npm's flat-tree quirks. |
| **rustup + rust-toolchain.toml** | Rust toolchain pinning | Pin `1.81.0` (or current stable at scaffold time). |
| **cargo-watch** | Rust hot-reload during dev | `cargo watch -x check -x test`. |
| **cargo-nextest** | Faster test runner | 2–3x faster than `cargo test` on parallel suites. |
| **cargo-deny** | License + advisory audit | Run in CI; will catch RUSTSEC alerts on your YAML/HTML deps. |
| **cargo-audit** | RustSec advisory check | Lighter alternative to cargo-deny if you only want CVE scanning. |
| **biome 1.9+** | JS/TS lint + format | Replaces ESLint + Prettier; one config, much faster. Acceptable alternative: ESLint 9 (flat config) + Prettier. |
| **Vitest 3.x** | Frontend unit/component tests | Native Vite integration; share `vite.config.ts`. |
| **@testing-library/react** + **@testing-library/jest-dom** | Component testing helpers | Standard. |
| **insta** | Rust snapshot testing | Lock the generated `.mq4` text per methodology+inputs. Diff-friendly. |
| **proptest 1.5+** | Property-based tests | Crucial for the broker-locale HTML parser (decimal commas, column reorderings, missing fields). |
| **tauri-driver** + **WebdriverIO** | E2E for Windows | Tauri's official E2E story; uses Microsoft Edge Driver against WebView2. |
| **GitHub Actions** | CI/CD | Tauri ships official `tauri-action` for cross-platform build + release. |

---

## Installation (target shape, not literal commands)

```bash
# Scaffold
pnpm create tauri-app@latest phalanx --template react-ts
cd phalanx

# Tauri plugins (Rust + JS — same version for both)
cargo add tauri-plugin-sql --features sqlite
cargo add tauri-plugin-fs tauri-plugin-dialog tauri-plugin-notification \
          tauri-plugin-updater tauri-plugin-store tauri-plugin-log \
          tauri-plugin-opener tauri-plugin-process tauri-plugin-os
pnpm add @tauri-apps/plugin-sql @tauri-apps/plugin-fs @tauri-apps/plugin-dialog \
         @tauri-apps/plugin-notification @tauri-apps/plugin-updater \
         @tauri-apps/plugin-store @tauri-apps/plugin-log \
         @tauri-apps/plugin-opener @tauri-apps/plugin-process @tauri-apps/plugin-os

# Rust core
cargo add rusqlite --features bundled,modern_sqlite,uuid,chrono
cargo add scraper html5ever encoding_rs
cargo add rust_decimal --features serde-with-str
cargo add serde --features derive
cargo add serde_json serde_norway
cargo add askama
cargo add uuid --features v7,serde
cargo add chrono --features serde
cargo add tokio --features full
cargo add rayon
cargo add anyhow thiserror
cargo add tracing tracing-subscriber

# Rust dev
cargo add --dev proptest insta
cargo install cargo-nextest cargo-watch cargo-deny

# Frontend
pnpm add react@19 react-dom@19
pnpm add zustand @tanstack/react-query
pnpm add lightweight-charts recharts
pnpm add react-hook-form zod
pnpm add date-fns
pnpm add -D vite@7 @vitejs/plugin-react typescript@5.7
pnpm add -D tailwindcss@4 @tailwindcss/vite
pnpm add -D vitest @testing-library/react @testing-library/jest-dom jsdom
pnpm add -D @biomejs/biome
# shadcn/ui — copy in via CLI, do not npm install:
pnpm dlx shadcn@latest init
```

---

## Alternatives Considered

| Recommended | Alternative | When the alternative wins |
|---|---|---|
| **Tauri 2** | Wails 2 (Go) | If your team is Go-native and never wants to touch Rust. Phalanx is Rust-aligned (parser, scoring, codegen are CPU-bound) so Tauri wins. |
| **Tauri 2** | Electron 33 | If you need a Chromium feature WebView2 lacks (rare in 2026), or your team has zero Rust capacity. Bundle/RAM cost is real. |
| **Vite 7** | Next.js 15 | If you wanted SSR/server components. Phalanx is local-first SPA — Next adds zero value and complicates Tauri integration. |
| **Zustand** | Redux Toolkit | If team scales past ~5 devs and you need enforced action contracts + Redux DevTools time-travel. Phalanx is single-author. |
| **Zustand** | Jotai | If your state is highly atomic / many small subscribers. Zustand handles Phalanx's coarse domain stores fine. |
| **TanStack Query** | SWR | SWR is simpler but has weaker mutation/invalidation story. TanStack wins for the long-running mutations Phalanx will run. |
| **Lightweight Charts** | ECharts 6 | If you need radar/sankey/treemap visualizations. For pure equity/drawdown, Lightweight Charts is faster and smaller. |
| **Lightweight Charts** | TradingView Charting Library (paid) | Only if you need full TA toolset with drawing. Overkill for a single-user backtester. |
| **Lightweight Charts** | uPlot | Best-in-class for raw line-chart performance, but ugly defaults and DIY interactions. Lightweight Charts wins on developer time. |
| **rusqlite** + **tauri-plugin-sql** | sqlx everywhere | If you wanted one library top-to-bottom. Splitting is fine: rusqlite for sync Rust-only paths, sqlx (via plugin) for the JS bridge. |
| **rusqlite** | diesel | If you needed cross-database support or strong query-builder ergonomics. Phalanx is SQLite-only forever (until v2 cloud sync, which won't be diesel either). |
| **scraper** | tl, select, htmlparser2-equivalent | `tl` is faster but its CSS selector support is thinner — broker HTML needs forgiving parsing. `select` is older API. Stick with scraper. |
| **askama** | Tera | If templates must be authored/edited at runtime by users. MQL4 templates are author-controlled — compile-time checking is the killer feature. |
| **askama** | Handlebars | If you have JS/TS sharing the same templates. We don't — Rust-only. |
| **serde_norway** | serde_yaml_ng | Functionally equivalent. Pick one and stick. `serde_norway` is slightly better maintained as of Apr 2026. |
| **NSIS installer** | MSI | NSIS for end users (per-user install, no admin); ship MSI in parallel only if/when an enterprise distribution channel asks. Tauri builds both with one command. |
| **Azure Trusted Signing** | DigiCert KeyLocker / SSL.com eSigner | All cloud-HSM. Pick on cost + provisioning friction. Avoid USB-dongle EV certs in 2026 — they break CI. |

---

## What NOT to Use

| Avoid | Why | Use Instead |
|---|---|---|
| **Electron** | 80–200 MB bundle, 200–300 MB idle RAM, slower IPC. Phalanx user wants a native-feeling power tool. | **Tauri 2** |
| **Create React App** | Officially deprecated by React team (Feb 2025). Slow, no HMR-quality. | **Vite 7** |
| **Webpack 5 (direct)** | Slow cold start vs Vite/Rolldown. No advantage for an SPA. | **Vite 7** |
| **Material UI (MUI)** | Opinionated visual language fights the locked Phalanx serif-italic + gold identity; heavy. | **shadcn/ui + Tailwind v4** (you own the source) |
| **Chakra UI** | Same brand-fight problem; still maintained but smaller mindshare in 2026. | **shadcn/ui** |
| **Ant Design** | Enterprise visual baggage, large bundle, hard to rebrand austere. | **shadcn/ui** |
| **Redux (vanilla, pre-RTK)** | Too much ceremony; Redux Toolkit is the only acceptable Redux. | **Zustand** for Phalanx scale |
| **MobX** | Magic reactivity is hard to debug; mindshare is dropping. | **Zustand + TanStack Query** |
| **Recharts for equity curves** | SVG creates one DOM node per point; chokes above ~5k points; 10y of trade-by-trade equity is 50k+ points. | **Lightweight Charts** (canvas) |
| **Chart.js** | Mediocre TypeScript, weaker financial-series ergonomics than Lightweight Charts. | **Lightweight Charts** |
| **Highcharts** | License fee + branding watermark for commercial use; legal risk for a paid product later. | **Lightweight Charts (Apache-2.0) + Recharts (MIT)** |
| **`serde_yaml`** | **Officially deprecated** and archived by its maintainer in 2024. | **`serde_norway`** or `serde_yaml_ng` |
| **`serde_yml`** | RUSTSEC-2025-0068: unsound and unmaintained. Active security advisory. | **`serde_norway`** |
| **diesel** for Phalanx | Macro-heavy, slower compiles, schema migration ergonomics designed for multi-db; overkill for SQLite-only single-user. | **rusqlite + plain SQL migrations** (or **refinery** for migrations) |
| **Tera** for MQL4 codegen | Runtime errors mean a malformed `.mq4` only fails when the user clicks Compile in MetaEditor. | **askama** (compile-time) |
| **Plain `f64` for money** | Floating point loses precision at the cent/pip level; equity curves drift; scoring becomes non-reproducible. | **`rust_decimal::Decimal`** |
| **An MT4-parser-from-NPM** | The handful of "MT4 report parser" NPM/Python packages (`mt4-backtest-analyzer`, etc.) are unmaintained, single-broker, and synthesize charts you don't want. | **Build in-house** in Rust with `scraper` + locale-aware fixtures (5+ brokers minimum, per the project constraint) |
| **MQL4 DLL or socket bridge** | Listed as out-of-scope in PROJECT.md; complicates demo-only enforcement; v1 is manual export/import. | **File-based ingestion** (drop `.htm` into a watched folder later in v2) |
| **EV cert on USB dongle** | Dongles break in CI, MFA-pinned to one machine, and Microsoft is pushing cloud-HSM. | **Azure Trusted Signing** or **DigiCert KeyLocker** |
| **`@tauri-apps/api/sql`** etc. (v1 paths) | Tauri v1 modules were removed from `@tauri-apps/api`; using them in v2 silently fails. | Per-feature `@tauri-apps/plugin-*` packages |
| **PowerShell-only build scripts** | Locks out macOS/Linux contributors and CI runners. | **Cargo workspace scripts + cross-platform npm scripts** |

---

## MT4-Adjacent Tooling — Confirmed Bespoke Territory

There is **no mainstream Rust crate** for parsing MT4 Strategy Tester HTML reports, `.fxt` files, or `.hst` historical data. What exists in adjacent ecosystems:

| Format | Existing tooling | Verdict for Phalanx |
|---|---|---|
| MT4 Strategy Tester `.htm` | `Eric-Lingren/mt4-backtest-analyzer` (Python, GUI, single-broker, unmaintained); `mql5.com` blog post HTML5 tools (in-browser, not a library) | **Build in-house in Rust.** `scraper` + `encoding_rs` + `rust_decimal` + locale-detection logic. Ship with fixtures from at least **5 broker locales** (PROJECT.md constraint). The parser must be the most-tested module in the codebase — wrap it in `proptest` for invariants (every parsed report round-trips back to a canonical JSON form). |
| MT4 `.hst` historical bars | `Tim55667757/MT4ForexParser` (Python, v400 + v401), `fx-kirin/mt4_hst` (Python), `EA31337/MT-Formats` (header files only — useful as spec) | **Out of scope for v1** (the user runs MT4 Strategy Tester for backtests; we ingest the report, not the raw bars). If needed in v2: port the `EA31337/MT-Formats` headers into a Rust binary-format reader using `nom` or `binrw`. |
| MT4 `.fxt` tick test data | `EA31337/MT-Formats` headers (versions 405+) | **Out of scope for v1.** Same as `.hst`. |
| MT4 statement files (forward-test polling) | None | **Build in-house.** Same approach as Strategy Tester reports — they're the same `.htm` family with different sections. |
| MQL4 compiler / linter from outside MetaEditor | None | **Don't try.** Generated `.mq4` is validated by the user opening MetaEditor; Phalanx's job is to make compilation errors impossible by using `askama` compile-time templates and a frozen methodology schema. |

**Strategic implication:** the MT4 ingestion module is irreducibly bespoke. It deserves a Phase-1 deep-dive focused on parser robustness across broker locales — not a "we'll glue a library" approach. This belongs in PITFALLS.md as well.

---

## Stack Patterns by Variant

**If the user later requests cross-platform (macOS/Linux):**
- Tauri already covers this. The bespoke risks are: (a) MT4 doesn't run natively on macOS — users typically run it under Wine/CrossOver, which changes file paths; (b) WebView differs (WKWebView on macOS, WebKitGTK on Linux) — keep CSS to Tailwind v4's baseline-widely-available targets to avoid surprises.

**If the user grows past single-user (v2 multi-user/cloud sync):**
- The stack is already sync-ready: UUIDv7 PKs + `created_at`/`updated_at`/`deleted_at` columns. Add a sync engine (PowerSync, Replicache, or custom CRDT) on top — no schema migration needed.
- SQLite stays as the local cache; Postgres becomes the server-side truth.

**If real Claude API calls per persona ship (v2 AI traders):**
- Move the per-persona reasoning loop into a Rust async worker, pass the streaming response over a Tauri event. Don't run inference on the JS side — keep API keys in Rust.

**If the prototype's brand needs richer animation:**
- Add **Framer Motion** (`motion` package, 11.x) only if needed — it's 50+ KB. For most Phalanx flourishes, Tailwind v4's `transition-*` utilities + CSS keyframes are sufficient and keep bundle lean.

---

## Version Compatibility Matrix

| Package A | Compatible With | Notes |
|---|---|---|
| `tauri@2.10.x` | `@tauri-apps/cli@2.10.x`, `@tauri-apps/api@2.10.x` | All three must share the same minor version, ideally same patch. |
| `tauri-plugin-sql@2.4.0` (Rust) | `@tauri-apps/plugin-sql@2.4.0` (npm) | Versions must match exactly — Tauri enforces this at runtime. |
| `tauri-plugin-sql@2.4.0` | Rust ≥ 1.77.2 | MSRV from the plugin docs; pin Rust ≥ 1.81 for headroom. |
| `vite@7` | Node ≥ 20.19 / 22.12 | Vite 7 dropped Node 18. |
| `react@19` | `react-dom@19`, `@types/react@19`, `@types/react-dom@19` | Bump all four together. |
| `tailwindcss@4` | `@tailwindcss/vite@4`, **not** PostCSS plugin chain | v4 uses a Vite plugin, not the v3 PostCSS pattern. |
| `shadcn/ui` (Tailwind v4 build) | `tailwindcss@4`, `react@19` | Use the Tailwind v4 init, not the legacy v3 init. |
| `rusqlite` + `sqlx-sqlite` (via plugin) | Same SQLite version (rusqlite `bundled` overrides) | Make sure they don't both try to link a system libsqlite3 — `bundled` on rusqlite avoids this. |
| `vitest@3` | `vite@5`, `vite@6`, `vite@7` | Vitest 3 added Vite 7 support. |

---

## Phalanx-Specific Notes

1. **Brand is locked.** Use Tailwind v4 + shadcn/ui (own the source). Configure brand tokens in `tailwind.config.css` `@theme`: serif display family (e.g., Cormorant Garamond Italic or Spectral Italic), gold accent (e.g., `#C9A84A`), austere dark palette, and surface tokens that match the prototype.

2. **Demo-only enforcement** is a Rust-side concern. The forward-test module must check the broker account flag in Rust before any network/file operation; never trust the JS layer to enforce it. Use a `compile_error!` or feature flag to ensure no live-broker code path is compiled into the v1 binary.

3. **Methodology schema is the API contract.** `serde_norway` deserializes into Rust structs that are the source of truth. Generate a JSON Schema from the Rust structs (`schemars` 0.8) and use it both for the in-app YAML editor (Monaco-based, with schema autocomplete) and for `cargo test` validation that all `methodologies/*.yml` files round-trip.

4. **Tauri capabilities are tight by default in v2.** Write capability files (`src-tauri/capabilities/*.json`) per window. Don't grant `fs:default` — list the exact MT4 paths the app may touch.

5. **Single-binary distribution.** Build artifacts: `phalanx_2.x.x_x64-setup.exe` (NSIS) and `phalanx_2.x.x_x64_en-US.msi` (MSI), both signed, both with the embedded auto-updater pointing at a static `latest.json` manifest on a CDN.

---

## Sources

### Tauri & plugins (HIGH confidence — official sources)

- [Tauri Core Ecosystem Releases](https://v2.tauri.app/release/) — verified Tauri 2.10.3, tauri-cli 2.10.1, tauri-bundler 2.8.1, wry 0.55.0, tao 0.35.0
- [Tauri 2.0 Stable Release blog](https://v2.tauri.app/blog/tauri-20/) — stable since Oct 2 2024
- [tauri-plugin-sql on docs.rs](https://docs.rs/crate/tauri-plugin-sql/latest) — verified 2.4.0 released 2026-04-04, MSRV 1.77.2, sqlite/mysql/postgres features
- [Tauri SQL plugin docs](https://v2.tauri.app/plugin/sql/) — sqlx-backed
- [Tauri Updater plugin](https://v2.tauri.app/plugin/updater/) — Ed25519 payload signing
- [Tauri Windows Code Signing](https://v2.tauri.app/distribute/sign/windows/) — signCommand pattern, EV/cloud-HSM guidance
- [Tauri Windows Installer docs](https://v2.tauri.app/distribute/windows-installer/) — NSIS + MSI emit paths
- [tauri-apps/plugins-workspace](https://github.com/tauri-apps/plugins-workspace) — monorepo for all official plugins

### Frontend (HIGH/MEDIUM confidence)

- [Vite 7.0 announcement](https://vite.dev/blog/announcing-vite7) — Vite 7 stable, Rolldown opt-in, Node 18 dropped (June 2025)
- [Vite Releases](https://vite.dev/releases) — version index
- [React 19 release](https://react.dev/blog/2024/12/05/react-19) — stable Dec 2024
- [React 19 Upgrade Guide](https://react.dev/blog/2024/04/25/react-19-upgrade-guide)
- [shadcn/ui Vite + Tailwind v4](https://ui.shadcn.com/docs/installation/vite) — current install path
- [shadcn/ui Tailwind v4 docs](https://ui.shadcn.com/docs/tailwind-v4) — v4 readiness
- [TanStack Query](https://tanstack.com/query/latest) — v5.99 current
- [Zustand comparison](https://zustand.docs.pmnd.rs/learn/getting-started/comparison) — official self-comparison vs Redux/Jotai

### Charts (MEDIUM-HIGH confidence)

- [Lightweight Charts on GitHub](https://github.com/tradingview/lightweight-charts) — Apache-2.0, canvas, ~45KB
- [Lightweight Charts homepage](https://tradingview.github.io/lightweight-charts/) — financial-time-series focus
- [Best chart libraries 2026 (Weavelinx)](https://weavelinx.com/best-chart-libraries-for-react-projects-in-2026/) — corroborating perf claims
- [Embeddable: 6 best JS charting libraries 2026](https://embeddable.com/blog/javascript-charting-libraries) — corroborating

### Rust ecosystem (HIGH confidence — official + crates.io)

- [scraper on docs.rs](https://docs.rs/scraper/latest/scraper/) — html5ever-backed, CSS selectors
- [Rust HTML parsers comparison (2026)](https://medium.com/@datajournal/5-best-rust-html-parsers-for-web-scraping-c11cb68a503f) — scraper as default
- [Rust ORMs in 2026 comparison](https://aarambhdevhub.medium.com/rust-orms-in-2026-diesel-vs-sqlx-vs-seaorm-vs-rusqlite-which-one-should-you-actually-use-706d0fe912f3)
- [Askama benchmark](https://github.com/askama-rs/template-benchmark) — askama is fastest, compile-time
- [serde_yaml deprecation thread](https://users.rust-lang.org/t/serde-yaml-deprecation-alternatives/108868) — confirms deprecation, recommends serde_norway / serde_yaml_ng
- [RUSTSEC-2025-0068 (serde_yml advisory)](https://rustsec.org/advisories/RUSTSEC-2025-0068.html) — `serde_yml` is unsound and unmaintained
- [proptest on GitHub](https://github.com/proptest-rs/proptest) — Hypothesis-style property testing

### MT4 ecosystem (HIGH confidence — bespoke territory confirmed)

- [Eric-Lingren/mt4-backtest-analyzer](https://github.com/Eric-Lingren/mt4-backtest-analyzer) — Python GUI, the only widely-known MT4 HTML report parser; unmaintained
- [Tim55667757/MT4ForexParser](https://github.com/Tim55667757/MT4ForexParser) — Python `.hst` reader (v400/v401)
- [fx-kirin/mt4_hst](https://github.com/fx-kirin/mt4_hst) — Python `.hst` reader
- [EA31337/MT-Formats](https://github.com/EA31337/MT-Formats) — community-maintained MT4/MT5 binary format headers (best spec for any future Rust port)

### Comparative / context (MEDIUM confidence — corroborating multiple secondary sources)

- [Tauri vs Electron 2026 (tech-insider)](https://tech-insider.org/tauri-vs-electron-2026/) — bundle and memory benchmarks
- [Tauri vs Electron real-world (Hopp)](https://www.gethopp.app/blog/tauri-vs-electron) — production trade-off discussion
- [Vitest vs Playwright 2026 (BrowserStack)](https://www.browserstack.com/guide/vitest-vs-playwright)
- [tauri-playwright](https://github.com/srsholmes/tauri-playwright) — community Playwright bridge for Tauri webviews

---

*Stack research for: Phalanx (local-first desktop trading-strategy tournament platform)*
*Researched: 2026-04-19*
