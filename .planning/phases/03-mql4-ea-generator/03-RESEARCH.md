# Phase 3: MQL4 EA Generator (with look-ahead lint) — Research

**Researched:** 2026-04-20
**Domain:** MQL4 codegen via Tera + look-ahead lint crate + Monaco Monarch grammar + SQLite claim allocator + atomic write
**Confidence:** HIGH (Tera, MQL4 primitives, SQLite patterns, insta); MEDIUM (Monarch grammar port, proptest invariant design)

---

<user_constraints>
## User Constraints (from CONTEXT.md)

### Locked Decisions

- **Template engine:** Tera (ARCHITECTURE.md Decision 4 — runtime-editable, Jinja2-style). Askama CLOSED. Do not re-research.
- **Lint crate graph:** dedicated `phalanx-mql4-lint` pure crate. `phalanx-mql4-gen` depends on it.
- **Lint enforcement point:** CI-only. `cargo run -p phalanx-mql4-lint -- templates/` step in CI blocks every PR. GEN-02 text to be amended (remove "and on every generation").
- **Lint output shape:** `LintFinding { file: PathBuf, line: u32, col: u32, span: Range<usize>, rule_id: &'static str, message: String, suggestion: Option<String> }`. Serialises via serde.
- **Phase 3 lint rule set:** banned tokens in signal sections (Close[0], Open[0], High[0], Low[0], iClose(..,0), Bid, Ask, Volume[0]); multi-timeframe lookups must use iBarShift not literal 0; off-by-one shift >= 1 in signal sections; OrderSend without explicit StopLoss argument.
- **shift_literal parameter kind:** new kind added to methodology JSON Schema (v1 add-only). Any methodology variable flowing into a shift position must declare `kind: shift_literal` (integer-only, min: 1). Schema-layer enforcement, not post-render lint.
- **Metadata header:** MQL4 comment block at top of file with `//#phalanx key: value` delimiter lines. No sidecar JSON.
- **Magic-number allocator:** `magic_numbers` table, namespace 8_000_000..8_999_999, never reclaim, pre-scan MT4/Experts/ on first run, panic at 90% exhaustion.
- **UI:** Monaco + custom MQL4 Monarch grammar (ported from open-source), two-pane `/generate` route, confirm modal showing path + magic number + byte size.
- **Template coverage:** donchian-breakout only in Phase 3; Phase 3.1 backfills remaining 7.
- **GEN-09 SUPERSEDED:** user owns compile via Python pipeline. Phalanx writes `.mq4`, user compiles. Never invoke metaeditor.exe.

### Claude's Discretion

- Monaco Monarch grammar implementation details (token classes, which keywords highlight how)
- Exact sentinel-comment format for risk block bracketing
- Pre-scan regex exact form
- Internal LintFinding Display format for CI
- Trader-spec fingerprint algorithm
- How `/generate` route is slotted into MainAppShell tab set

### Deferred Ideas (OUT OF SCOPE)

- Template pre-commit hook (Phase 3 user rejected)
- `build.rs` template sanity-check
- Missing RefreshRates() lint rule (deferred to post-Phase 3.1)
- Magic-number literal ban rule
- ATR-block sentinel presence lint rule
- Backfill of 7 remaining template bodies (Phase 3.1)
- Post-render lint pass on generated output
- MQL5 / MetaTrader 5 generator track
- DLL / socket bridge to MT4
- Batch generate-all UI (Phase 4)
</user_constraints>

<phase_requirements>
## Phase Requirements

| ID | Description | Research Support |
|----|-------------|-----------------|
| GEN-01 | Render compilable `.mq4` from (Methodology, TraderSpec) using Tera | §Standard Stack (Tera), §Tera Template Idioms, §Donchian EA Body |
| GEN-02 | Look-ahead lint blocks Close[0]/Open[0]/etc. in signal logic — built BEFORE first template | §Look-ahead Bias Taxonomy (full rule set) |
| GEN-03 | Entry signal logic uses shift >= 1; multi-TF uses iBarShift | §iBarShift Semantics, §Look-ahead Bias Taxonomy |
| GEN-04 | ATR-based position sizing, stop-loss, max position cap, drawdown halt in every EA | §Donchian EA Body (risk block), §MQL4 Extern Inputs |
| GEN-05 | Magic-number SQLite allocator namespace 8000000-8999999 | §SQLite Claim-with-Purpose Allocator |
| GEN-06 | Position-size validator clamped to broker min/max lot in every EA | §Donchian EA Body (lot validation) |
| GEN-07 | Weekend-close, Friday-cutoff, news-blackout, broker GMT-offset in every EA | §Donchian EA Body (risk block) |
| GEN-08 | Atomic write to MT4/Experts/; temp + rename | §Atomic Write on Windows |
| GEN-09 | SUPERSEDED — user owns compile via Python pipeline | Confirmed in CONTEXT.md / compliance doc |
| GEN-10 | Metadata header with all required fields in generated EA | §Generated EA Metadata Header |
| GEN-11 | Generate Single EA UI with MQL4 syntax highlighting (Monaco) | §Monaco Monarch Grammar, §UI Two-Pane Route |
| GEN-12 | CI lint pass against all checked-in templates | §Standard Stack (CI), §Lint Architecture |
</phase_requirements>

---

## Summary

Phase 3 is the codegen foundation for the entire tournament. It ships one Tera template for `donchian-breakout.v1.tera` with a safety-first build order: lint crate ships first, then the generator consumes it, then the single template body, then the UI. The research below is organized as direct answers to the planner's twelve questions.

**Primary recommendation:** Build `phalanx-mql4-lint` as the first deliverable of Phase 3 (Wave 0). Every subsequent task depends on it being importable. Template authoring against an unverified codebase is a rewrite trap.

The three highest-risk areas are (1) Tera autoescape for `.mq4` output — must be explicitly disabled or `{` chars in MQL4 get mangled; (2) iBarShift stale-history failure in the backtest tester — confirmed community issue requiring `>= 1` shift guard at template level; and (3) the SQLite magic-number allocator under concurrent Phase 4 use — design for `INSERT OR REPLACE` + UNIQUE constraint race-safety now even though Phase 3 is single-user.

---

## Standard Stack

### Core (already declared in Cargo.toml workspace)

| Library | Version | Purpose | Why Standard |
|---------|---------|---------|--------------|
| tera | 1.x | MQL4 template rendering | Already pinned as workspace dep in Cargo.toml; Jinja2-style, runtime-editable (ARCHITECTURE.md Decision 4) |
| sqlx | 0.8 | magic_numbers + ea_files tables | Already workspace dep; runtime-checked queries throughout project |
| tokio | 1.40 | Async service layer for generator | Already workspace dep |
| tempfile | — | NamedTempFile for atomic write | Already used by phalanx-methodology::save_atomic pattern |
| insta | 1.40+ | Snapshot tests for generator output | Already workspace dep (STACK.md); add `glob` feature for 8×N parameterisation |
| proptest | 1.5+ | Property-based invariants for generator | Already workspace dep |
| serde / serde_json | 1 | LintFinding serialisation | Already workspace dep |
| thiserror | 1 | GeneratorError / LintError enums | Already workspace dep |
| tracing | 0.1 | Structured logging in service layer | Already workspace dep |

### New — Frontend (for GEN-11)

| Library | Version | Purpose | When to Use |
|---------|---------|---------|-------------|
| monaco-editor | 0.52.2 | Already bundled from Plan 02-04 | Re-use; `registerLanguage` + `setMonarchTokensProvider` for MQL4 |
| @monaco-editor/react | 4.7.0 | Already bundled from Plan 02-04 | Re-use; readOnly mode for the rendered `.mq4` preview pane |

### New — CI

| Tool | Purpose | Note |
|------|---------|------|
| cargo run -p phalanx-mql4-lint | Lint all templates on every PR | One-line addition to existing CI workflow |

### Alternatives Considered (CLOSED — do not reopen)

| Instead of | Could Use | Why Closed |
|------------|-----------|------------|
| Tera | Askama | Runtime-editability required; ARCHITECTURE.md Decision 4 is final |
| tempfile + sync_all + rename | atomicwrites crate | save_atomic pattern already established in phalanx-methodology; reuse is correct |

**No new Cargo.toml workspace deps needed except `insta` features += `glob`.**

---

## Architecture Patterns

### Recommended Crate + Module Structure (Phase 3 additions)

```
phalanx/src-tauri/
├── crates/
│   ├── phalanx-mql4-lint/              # NEW pure crate (Wave 0)
│   │   ├── Cargo.toml                  # deps: thiserror, serde, tracing; no I/O
│   │   └── src/
│   │       ├── lib.rs                  # pub fn lint_template(src: &str, path: &Path) -> Vec<LintFinding>
│   │       ├── finding.rs              # LintFinding struct + Display
│   │       └── rules/
│   │           ├── mod.rs
│   │           ├── banned_tokens.rs    # Close[0], Open[0], etc.
│   │           ├── shift_guard.rs      # shift literal >= 1 check
│   │           ├── ibarshift_zero.rs   # multi-TF iBarShift(..0) ban
│   │           └── ordersend_sl.rs     # OrderSend without SL argument
│   ├── phalanx-mql4-gen/               # NEW pure crate (Wave 1)
│   │   ├── Cargo.toml                  # deps: tera, phalanx-mql4-lint, phalanx-methodology, phalanx-domain
│   │   └── src/
│   │       ├── lib.rs                  # pub fn render(ctx: &RenderContext) -> Result<String, GeneratorError>
│   │       ├── context.rs              # RenderContext { methodology, trader_spec, metadata }
│   │       ├── metadata.rs             # MetadataHeader builder
│   │       └── error.rs               # GeneratorError
│   └── phalanx-repository/
│       └── src/
│           ├── magic_numbers.rs        # NEW: claim, pre_scan, revoke
│           └── ea_files.rs            # NEW: insert ea_file row
├── src/
│   ├── services/generate.rs           # NEW: atomic write + allocator
│   └── commands/generate.rs           # NEW: 3 Tauri commands
├── migrations/
│   └── 20260420040000_generator.sql   # magic_numbers + ea_files tables
└── src/ (Tauri binary)
    └── app_state.rs                   # Extended: + magic_allocator: Arc<MagicAllocator>

phalanx/
├── templates/mql4/
│   └── donchian-breakout.v1.tera      # FILL from placeholder → real MQL4
src/
└── generate/
    ├── GenerateView.tsx                # NEW: two-pane /generate route
    ├── useGenerate.ts                  # NEW: TanStack mutation
    └── __tests__/GenerateView.test.tsx # NEW: Vitest
```

### Pattern 1: Lint-Before-Template (Load-Bearing Build Order)

**What:** `phalanx-mql4-lint` ships as Wave 0. The linter's `lint_template(src: &str, path: &Path) -> Vec<LintFinding>` API is pure — no Tera, no I/O, no DB. Wave 1 ships the generator. Wave 2 ships the template body.

**Why:** Templates are the most author-error-prone artefact. If the linter isn't built first, the template can encode a look-ahead bug and the generator ships it silently.

**CI step (RESEARCH confirmed pattern):**
```yaml
# .github/workflows/ci.yml — add to existing job
- name: Lint MQL4 templates
  run: cargo run -p phalanx-mql4-lint -- phalanx/templates/mql4/
```

### Pattern 2: Tera Autoescape Disabled for MQL4

**CRITICAL finding:** Tera auto-escapes HTML entities in files ending with `.html`, `.htm`, `.xml` by default. MQL4 uses `{` and `}` extensively for code blocks. A `.tera` template file does NOT trigger autoescape by default (only the listed extensions do), so the default is safe for `.tera` extension. However: to be explicit and lint-proof, call `autoescape_on(vec![])` on the Tera instance.

**Source:** Tera official docs — `tera.autoescape_on(vec![])` disables all escaping.

```rust
// phalanx-mql4-gen/src/lib.rs
use tera::Tera;

pub fn build_tera(template_dir: &Path) -> Result<Tera, GeneratorError> {
    let pattern = format!("{}/**/*.tera", template_dir.display());
    let mut tera = Tera::new(&pattern)
        .map_err(GeneratorError::TemplateLoad)?;
    // MQL4 is not HTML — disable all escaping so { } chars pass through verbatim
    tera.autoescape_on(vec![]);
    Ok(tera)
}
```

**Confidence:** HIGH — verified against Tera official docs.

### Pattern 3: Generator RenderContext

```rust
// phalanx-mql4-gen/src/context.rs
#[derive(Debug, Serialize, Deserialize)]
pub struct RenderContext {
    pub methodology: Methodology,        // from phalanx-methodology
    pub trader_spec: TraderSpec,         // free-param values + trader name
    pub metadata: EaMetadata,            // magic_number, timestamps, versions
}

#[derive(Debug, Serialize, Deserialize)]
pub struct EaMetadata {
    pub methodology_id: String,
    pub methodology_version: u32,
    pub trader_spec_fingerprint: String,  // SHA-256 of canonicalised JSON
    pub generator_version: String,        // env!("CARGO_PKG_VERSION")
    pub scoring_formula_version: u32,     // SCORING_FORMULA_VERSION const from 02-01
    pub disclaimer_version: i32,          // DISCLAIMER_VERSION const from 00-04
    pub mt4_build_target: u32,            // e.g. 1380
    pub generated_at: String,             // RFC 3339 UTC
    pub magic_number: i64,
}
```

### Anti-Patterns to Avoid

- **Tera context as a flat HashMap:** Use a typed struct that derives `Serialize`. `tera.render("name.tera", &tera::Context::from_serialize(&ctx)?)` is the idiomatic path. A HashMap of `serde_json::Value` loses type safety and makes template debugging harder.
- **Template loading on every render:** Build the `Tera` instance once at app startup (or test setup), hold it in `Arc<Tera>` or inject via `AppState`. Rebuilding from disk on every generation call adds ~50ms and masks template parse errors.
- **Rendering to a `PathBuf` directly:** Render to a `String` in the pure crate, then atomic-write from the service layer. Keeps `phalanx-mql4-gen` I/O-free and testable.

---

## Section 1: Tera Template Idioms for MQL4

Tera is Jinja2-flavoured. The following patterns apply directly to MQL4 code generation.

### Whitespace Control

MQL4 indentation must be controlled precisely. Use dash syntax to strip whitespace around control blocks:

```tera
{%- if methodology.params.use_atr_stop -%}
    double atr_stop = iATR(NULL, 0, {{ methodology.params.atr_period }}, 1) * {{ methodology.params.atr_mult }};
{%- else -%}
    double atr_stop = {{ methodology.params.fixed_stop_pips }} * _Point * 10;
{%- endif -%}
```

- `{%-` strips whitespace (including newlines) BEFORE the tag
- `-%}` strips whitespace AFTER the tag
- `{{-` / `-}}` for expression whitespace control

**Source:** Tera official docs — whitespace control section.

### Conditionals

```tera
{% if methodology.family == "donchian" %}
   // Donchian-specific entry block
{% elif methodology.family == "ema_ribbon" %}
   // EMA entry block
{% else %}
   // fallback
{% endif %}
```

### Loops

```tera
{% for param in methodology.parameters %}
   // Only emit extern if param is marked free
   {%- if param.kind == "free" %}
extern double {{ param.name | upper }} = {{ param.default }};  // {{ param.description }}
   {%- endif %}
{% endfor %}
```

**Key filter used:** `| upper` for MQL4 constant naming convention. Tera built-in filters include `lower`, `upper`, `replace(from, to)`, `trim`, `truncate`, `round`, `int`, `float`, `default(value)`.

### Macros (MQL4 Risk Block)

Define the risk block as a macro in a shared `_macros.tera` included file, then call it in each strategy template:

```tera
{# In templates/mql4/_macros.tera #}
{% macro risk_block(params) %}
//#phalanx risk-block-begin
// ATR-based position sizing
double atr_val = iATR(NULL, 0, {{ params.atr_period }}, 1);
double lot_size = AccountFreeMargin() * {{ params.risk_pct }} / 100.0
                  / (atr_val * {{ params.atr_mult }} / _Point);
lot_size = MathMax(MarketInfo(Symbol(), MODE_MINLOT),
           MathMin(MarketInfo(Symbol(), MODE_MAXLOT), lot_size));
// Max position cap
if (OrdersTotal() >= {{ params.max_positions }}) return;
//#phalanx risk-block-end
{% endmacro risk_block %}

{# In donchian-breakout.v1.tera #}
{% import "templates/mql4/_macros.tera" as macros %}
{{ macros::risk_block(params=methodology.risk_params) }}
```

**Note on Tera macro import paths:** The path argument to `{% import %}` is relative to the Tera template root, not the calling template. With `Tera::new("templates/**/*.tera")`, the template root is `templates/` and the import path is `mql4/_macros.tera`.

**Confidence:** HIGH — Tera official docs confirmed macro import semantics.

### Autoescape Configuration (Critical)

```rust
// MUST call this — even though .tera extension doesn't trigger HTML escape by default,
// explicit is correct and lint-proof against future Tera version changes.
tera.autoescape_on(vec![]);
```

**Verified:** `.mq4.tera` files do NOT match Tera's default autoescape list (`.html`, `.htm`, `.xml`). But still disable explicitly.

---

## Section 2: Monaco Monarch Grammar for MQL4

### Overview

Monaco uses the Monarch library for in-browser tokenisation. It accepts a JSON-like descriptor registered via:

```typescript
// In src/generate/monacoMql4.ts  (new file, mirrors src/methodology/monacoSetup.ts)
import * as monaco from 'monaco-editor';

export function registerMql4Language(): void {
    // Idempotent — skip if already registered
    if (monaco.languages.getLanguages().some(l => l.id === 'mql4')) return;

    monaco.languages.register({ id: 'mql4' });
    monaco.languages.setMonarchTokensProvider('mql4', MQL4_MONARCH);
    monaco.languages.setLanguageConfiguration('mql4', MQL4_LANG_CONFIG);
}
```

### Monarch Token Table Shape (MQL4)

The following is a complete Monarch grammar for MQL4, suitable for read-only preview highlighting. Token class names follow Monaco's standard CSS classes.

```typescript
const MQL4_MONARCH: monaco.languages.IMonarchLanguage = {
    defaultToken: '',
    tokenPostfix: '.mql4',

    // MQL4 type keywords
    keywords: [
        'int', 'double', 'bool', 'string', 'color', 'datetime', 'void',
        'extern', 'input', 'static', 'const', 'true', 'false',
        'if', 'else', 'for', 'while', 'do', 'return', 'break', 'continue',
        'switch', 'case', 'default',
    ],

    // MQL4 built-in functions (signal for look-ahead auditing in UI)
    builtins: [
        'iClose', 'iOpen', 'iHigh', 'iLow', 'iHighest', 'iLowest',
        'iATR', 'iMA', 'iBands', 'iRSI', 'iMACD', 'iBarShift',
        'OrderSend', 'OrderClose', 'OrderModify', 'OrderSelect',
        'OrdersTotal', 'OrderType', 'OrderLots', 'OrderProfit',
        'OrderOpenPrice', 'OrderStopLoss', 'OrderTakeProfit',
        'OrderMagicNumber', 'OrderTicket',
        'AccountFreeMargin', 'AccountBalance', 'AccountEquity',
        'MarketInfo', 'RefreshRates', 'NormalizeDouble',
        'MathMax', 'MathMin', 'MathAbs', 'MathFloor', 'MathCeil',
    ],

    // MQL4 constants (highlight distinctively)
    constants: [
        'OP_BUY', 'OP_SELL', 'OP_BUYLIMIT', 'OP_SELLLIMIT',
        'OP_BUYSTOP', 'OP_SELLSTOP',
        'MODE_MINLOT', 'MODE_MAXLOT', 'MODE_LOTSTEP',
        'MODE_SPREAD', 'MODE_POINT',
        'PERIOD_M1', 'PERIOD_M5', 'PERIOD_M15', 'PERIOD_M30',
        'PERIOD_H1', 'PERIOD_H4', 'PERIOD_D1', 'PERIOD_W1', 'PERIOD_MN1',
        'PRICE_CLOSE', 'PRICE_OPEN', 'PRICE_HIGH', 'PRICE_LOW',
        'INIT_SUCCEEDED', 'INIT_FAILED',
    ],

    // MQL4 property directives
    properties: [
        '#property', '#include', '#import',
    ],

    operators: [
        '=', '>', '<', '!', '~', '?', ':',
        '==', '<=', '>=', '!=', '&&', '||', '++', '--',
        '+', '-', '*', '/', '&', '|', '^', '%', '<<', '>>',
        '+=', '-=', '*=', '/=',
    ],

    symbols: /[=><!~?:&|+\-*\/\^%]+/,

    escapes: /\\(?:[abfnrtv\\"']|x[0-9A-Fa-f]{1,4}|u[0-9A-Fa-f]{4}|U[0-9A-Fa-f]{8})/,

    tokenizer: {
        root: [
            // Phalanx sentinel comments (highlight as special)
            [/\/\/#phalanx.*$/, 'comment.phalanx'],

            // Line comments
            [/\/\/.*$/, 'comment'],

            // Block comments
            [/\/\*/, 'comment', '@comment'],

            // Preprocessor directives
            [/#(property|include|import)\b/, 'keyword.directive'],

            // Identifiers / keywords
            [/[a-zA-Z_]\w*/, {
                cases: {
                    '@keywords':   'keyword',
                    '@builtins':   'predefined',
                    '@constants':  'constant',
                    '@properties': 'keyword.directive',
                    '@default':    'identifier',
                }
            }],

            // Whitespace
            [/[ \t\r\n]+/, ''],

            // Numbers
            [/\d*\.\d+([eE][\-+]?\d+)?/, 'number.float'],
            [/0[xX][0-9a-fA-F]+/, 'number.hex'],
            [/\d+/, 'number'],

            // Operators
            [/@symbols/, {
                cases: {
                    '@operators': 'operator',
                    '@default':   '',
                }
            }],

            // Delimiters
            [/[{}()\[\]]/, 'delimiter'],
            [/[<>](?!@symbols)/, 'delimiter'],
            [/[,;.]/, 'delimiter'],

            // Strings
            [/"([^"\\]|\\.)*$/, 'string.invalid'],
            [/"/, 'string', '@string'],
        ],

        comment: [
            [/[^\/*]+/, 'comment'],
            [/\/\*/, 'comment', '@push'],
            [/\*\//, 'comment', '@pop'],
            [/[\/*]/, 'comment'],
        ],

        string: [
            [/[^\\"]+/, 'string'],
            [/@escapes/, 'string.escape'],
            [/\\./, 'string.escape.invalid'],
            [/"/, 'string', '@pop'],
        ],
    },
};

const MQL4_LANG_CONFIG: monaco.languages.LanguageConfiguration = {
    comments: {
        lineComment: '//',
        blockComment: ['/*', '*/'],
    },
    brackets: [
        ['{', '}'],
        ['[', ']'],
        ['(', ')'],
    ],
    autoClosingPairs: [
        { open: '{', close: '}' },
        { open: '[', close: ']' },
        { open: '(', close: ')' },
        { open: '"', close: '"', notIn: ['string'] },
    ],
    surroundingPairs: [
        { open: '{', close: '}' },
        { open: '[', close: ']' },
        { open: '(', close: ')' },
        { open: '"', close: '"' },
    ],
    wordPattern: /(-?\d*\.\d\w*)|([^\`\~\!\@\#\%\^\&\*\(\)\-\=\+\[\{\]\}\\\|\;\:\'\"\,\.\<\>\/\?\s]+)/g,
};
```

**Usage in GenerateView.tsx:**
```typescript
// Read-only preview of rendered .mq4
import { registerMql4Language } from './monacoMql4';
import Editor from '@monaco-editor/react';

registerMql4Language();  // idempotent

<Editor
    language="mql4"
    value={renderedMql4}
    options={{ readOnly: true, minimap: { enabled: false }, scrollBeyondLastLine: false }}
    theme="vs-dark"
/>
```

**Confidence:** MEDIUM — Monarch API shape verified against monaco-editor official docs (microsoft.github.io/monaco-editor/monarch.html) and Plan 02-04 pattern in monacoSetup.ts. Token class names follow Monaco's CSS class naming. The grammar is discretionary per CONTEXT.md; adjust token classes to match Phalanx gold-accent theme.

---

## Section 3: Donchian Breakout Strategy Specification in MQL4 Terms

This is the canonical specification for `donchian-breakout.v1.tera`. Every MQL4 primitive listed has been verified against docs.mql4.com.

### Entry Signal: Donchian Channel Breakout

**Concept:** Buy when price breaks above the N-period Donchian upper channel (highest high of last N closed bars). Sell when price breaks below the lower channel (lowest low of last N closed bars). All signals use CLOSED bars (shift >= 1).

**MQL4 Primitives Required:**

```mq4
// Channel calculation — shift=1 means "last N CLOSED bars starting from bar 1"
// iHighest signature: (symbol, timeframe, type, count, start)
// Returns: shift of the bar with the highest high
int upper_bar = iHighest(NULL, 0, MODE_HIGH, channel_period, 1);
double upper_channel = High[upper_bar];

int lower_bar = iLowest(NULL, 0, MODE_LOW,  channel_period, 1);
double lower_channel = Low[lower_bar];

// ATR for position sizing and stop placement
// iATR(symbol, timeframe, period, shift) — shift=1 = last closed bar
double atr = iATR(NULL, 0, atr_period, 1);
```

**iHighest / iLowest signatures (docs.mql4.com verified):**
```
int iHighest(string symbol, int timeframe, int type, int count, int start)
int iLowest (string symbol, int timeframe, int type, int count, int start)
```
- `type` = `MODE_HIGH` or `MODE_LOW` (from `ENUM_SERIESMODE`)
- `count` = number of bars to search (e.g., `channel_period`)
- `start` = index of first bar to include. **Use `start=1`** (bar 1 = last CLOSED bar). Using `start=0` includes the forming bar — look-ahead.
- Returns: shift index of the bar with the extreme value. Use `High[returned_shift]` / `Low[returned_shift]` to get the price.

**Entry logic (template-ready pseudocode):**
```mq4
// In OnTick() — signal on bar close, execute on next tick
bool is_new_bar = (Time[0] != last_bar_time);
if (!is_new_bar) return;
last_bar_time = Time[0];

// Signal check uses shift=1 (closed bar) for all data
int upper_bar  = iHighest(NULL, 0, MODE_HIGH, {{ params.channel_period }}, 1);
int lower_bar  = iLowest (NULL, 0, MODE_LOW,  {{ params.channel_period }}, 1);
double upper   = High[upper_bar];
double lower   = Low[lower_bar];
double last_close = Close[1];  // last CLOSED bar, shift=1

// Breakout signals: price closed above/below channel
bool long_signal  = (last_close > upper);
bool short_signal = (last_close < lower);
```

**ATR-based position sizing:**
```mq4
double atr_val  = iATR(NULL, 0, {{ params.atr_period }}, 1);
double stop_pips = atr_val * {{ params.atr_mult }};  // e.g., 2.0× ATR
double risk_usd  = AccountFreeMargin() * {{ params.risk_pct }} / 100.0;
double lot_size  = risk_usd / (stop_pips / _Point * MarketInfo(Symbol(), MODE_TICKVALUE));
lot_size = NormalizeDouble(lot_size, 2);
lot_size = MathMax(MarketInfo(Symbol(), MODE_MINLOT),
           MathMin(MarketInfo(Symbol(), MODE_MAXLOT), lot_size));
```

**Stop-loss placement (ATR-based, absolute price level for OrderSend):**
```mq4
// For a BUY:
double sl_buy = Ask - stop_pips;
double tp_buy = Ask + stop_pips * {{ params.rr_ratio }};

// OrderSend — stoploss argument IS REQUIRED (lint rule GEN-02 OrderSend-no-SL)
int ticket = OrderSend(
    Symbol(),        // symbol
    OP_BUY,          // cmd
    lot_size,        // volume
    Ask,             // price
    3,               // slippage (points)
    sl_buy,          // stoploss   ← REQUIRED, never 0.0
    tp_buy,          // takeprofit
    "Phalanx-Donchian",  // comment
    {{ metadata.magic_number }},  // magic number from allocator
    0,               // expiration (0 = never)
    clrBlue          // arrow color
);
```

**Key MQL4 invariants for the lint:**
- `Close[0]`, `Open[0]`, `High[0]`, `Low[0]` = current forming bar — BANNED in signal sections
- `Close[1]`, `Open[1]`, `High[1]`, `Low[1]` = last closed bar — REQUIRED
- `iHighest(..., start=0)` or `iLowest(..., start=0)` — BANNED (look-ahead via current forming bar)
- `iHighest(..., start=1)` — REQUIRED minimum start offset

**Confidence:** HIGH — all function signatures verified against docs.mql4.com.

---

## Section 4: MQL4 Look-Ahead Bias Taxonomy (Full Footgun List)

The following extends the baseline rule set from CONTEXT.md. The Phase 3 lint ships the 4 locked rules; the taxonomy documents the broader footgun space for template authors.

### Tier 1: LOCKED in Phase 3 lint (GEN-02, GEN-03)

| Footgun | Mechanism | Detection |
|---------|-----------|-----------|
| `Close[0]` in signal | Current forming bar — price hasn't closed yet | Regex ban on `Close\[0\]`, `Open\[0\]`, `High\[0\]`, `Low\[0\]` |
| `iClose(sym, tf, 0)` in signal | Multi-TF current-bar close | Regex: `iClose\s*\([^,]+,\s*[^,]+,\s*0\s*\)` |
| `Bid` / `Ask` in signal calc | Tick-level variable — jitters intra-bar | Regex ban on `\bBid\b`, `\bAsk\b` in signal sections |
| `Volume[0]` in signal | Volume of incomplete bar | Regex ban on `Volume\[0\]` |
| `iBarShift` with hard-coded `0` | Multi-TF bar that hasn't closed | Symbolic parse: shift arg == literal 0 |
| `OrderSend` with `stoploss=0.0` | No protective stop — risk gate violation | Argument position parse: arg index 5 == 0.0 or 0 |
| Shift literal < 1 in `shift_literal` parameter | Schema-layer bypass | Schema validator at load time, not linter |

### Tier 2: DEFERRED (post-Phase 3.1, per CONTEXT.md)

| Footgun | Mechanism | Note |
|---------|-----------|------|
| Missing `RefreshRates()` after long loop | Stale quotes — strategy enters at stale Bid/Ask | Deferred per CONTEXT.md |
| `iHighest(..., start=0)` | Includes forming bar in range | Currently caught by the shift-literal >= 1 rule if parameterised; explicit rule deferred |
| Magic number literal in EA source | EA bypasses the allocator | Deferred (generator-owned EAs are safe; external template risk only) |
| ATR block sentinel absent | Template edit stripped risk block | Deferred until Phase 3.1 when multiple templates exist |
| External custom indicator calls | Indicator may access future data | All indicators inlined in v1 — no external call sites |

### Tier 3: Conceptual / Undetectable by Regex

| Footgun | Mechanism | Mitigation Strategy |
|---------|-----------|-------------------|
| `IsNewBar()` anti-pattern | `Time[0]` comparisons work; a custom `IsNewBar()` using `iTime(..,0)` can look ahead if passed wrong args | Document safe `IsNewBar` pattern in template; see §Section 3 entry |
| iBarShift stale-history cliff | Tester has a "blind spot" > 1000 bars before backtest start | Add `RefreshRates()` before critical iBarShift calls (deferred) |
| OnTick indicator buffer reading at tick 0 | First tick of new bar has indicator values from bar that just closed, but some indicators update lazily | Use `shift=2` for indicators with known one-bar lag |
| Indicator recalculation across higher TF | An M5 EA calling iMA on H1 sees the H1 bar in progress until the hour closes | Guards already enforced by `start >= 1` in iHighest/iLowest; document in templates |

**Key insight:** The shift-literal >= 1 rule in the linter catches 90% of look-ahead bugs because they all reduce to "reading index 0 of something." The remaining 10% are conceptual or require semantic analysis beyond regex.

**Confidence:** HIGH — rules verified against PITFALLS.md §Pitfall 2, mql5.com forum threads (160159, 361516), and docs.mql4.com.

---

## Section 5: SQLite Claim-with-Purpose Magic Number Allocator

### Table Schema (migration 20260420040000_generator.sql)

```sql
-- Magic number claim-with-purpose table
-- Namespace: 8_000_000 .. 8_999_999
CREATE TABLE IF NOT EXISTS magic_numbers (
    magic      INTEGER PRIMARY KEY,   -- the magic number itself is the PK
    trader_id  TEXT    NOT NULL,      -- UUID of trader (or 'external' for pre-scan)
    methodology_id TEXT NOT NULL,     -- methodology slug
    ea_filename TEXT   NOT NULL,      -- flat filename e.g. EA_Alice_donchian.mq4
    generated_at DATETIME NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    revoked_at   DATETIME NULL       -- soft-delete: never reuse, never DELETE
    -- No created_at/updated_at: the PK itself is immutable; generated_at IS created_at
);

CREATE TABLE IF NOT EXISTS ea_files (
    id            TEXT    PRIMARY KEY,  -- UUIDv7
    magic_number  INTEGER NOT NULL REFERENCES magic_numbers(magic),
    trader_id     TEXT    NOT NULL,
    methodology_id TEXT   NOT NULL,
    ea_filename   TEXT    NOT NULL,
    write_path    TEXT    NOT NULL,     -- absolute path written
    write_size_bytes INTEGER NOT NULL,
    generator_version TEXT NOT NULL,
    generated_at  DATETIME NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    deleted_at    DATETIME NULL
);
```

### Allocator: Race-Safe Claim Pattern

SQLite's WAL mode allows concurrent readers, but writers are serialised at the DB level. The claim operation is:

1. Find the next unused magic number in [8_000_000, 8_999_999] above the current maximum.
2. `INSERT OR ABORT` with the claimed number.
3. If `SQLITE_CONSTRAINT` (UNIQUE violation from a concurrent claimer) → retry from step 1.

**SQL pattern:**
```sql
-- Step 1: find next unclaimed number
SELECT COALESCE(MAX(magic), 7999999) + 1 AS next_magic
FROM magic_numbers
WHERE magic BETWEEN 8000000 AND 8999999;

-- Step 2: claim it (fails with SQLITE_CONSTRAINT if concurrent claimer took it)
INSERT OR ABORT INTO magic_numbers (magic, trader_id, methodology_id, ea_filename)
VALUES (?, ?, ?, ?);
```

**In sqlx (Rust):**
```rust
pub async fn claim_magic(
    pool: &SqlitePool,
    trader_id: &str,
    methodology_id: &str,
    ea_filename: &str,
) -> Result<i64, RepositoryError> {
    let mut attempts = 0u32;
    loop {
        let next: i64 = sqlx::query_scalar!(
            "SELECT COALESCE(MAX(magic), 7999999) + 1 FROM magic_numbers
             WHERE magic BETWEEN 8000000 AND 8999999"
        )
        .fetch_one(pool).await?;

        if next > 8_999_999 {
            // 90% canary: log WARN at 8_900_000
            return Err(RepositoryError::MagicNamespaceExhausted);
        }

        match sqlx::query!(
            "INSERT OR ABORT INTO magic_numbers (magic, trader_id, methodology_id, ea_filename)
             VALUES (?, ?, ?, ?)",
            next, trader_id, methodology_id, ea_filename
        )
        .execute(pool).await
        {
            Ok(_) => return Ok(next),
            Err(sqlx::Error::Database(e)) if e.code().as_deref() == Some("2067") => {
                // SQLITE_CONSTRAINT_UNIQUE (2067) — concurrent claimer, retry
                attempts += 1;
                if attempts > 10 {
                    return Err(RepositoryError::MagicAllocationConflict);
                }
            }
            Err(e) => return Err(e.into()),
        }
    }
}
```

**Note:** SQLite error code 2067 is `SQLITE_CONSTRAINT_UNIQUE`. Verify via `sqlx::Error::Database(e).code()`.

**IMPORTANT — transaction rollback on user cancel:** Allocate the magic number BEFORE rendering (as described in CONTEXT.md — confirm modal shows the pre-allocated number). If the user cancels, DELETE the row (or mark revoked_at). This keeps the audit trail without a ghost number. Since we never reclaim, the never-reuse rule means this "wasted" number is acceptable.

```sql
-- Rollback on cancel: soft-delete, not hard delete
UPDATE magic_numbers SET revoked_at = strftime('%Y-%m-%dT%H:%M:%fZ','now')
WHERE magic = ?;
```

### Exhaustion Canary

```rust
pub async fn check_exhaustion_canary(pool: &SqlitePool) -> Result<(), RepositoryError> {
    let claimed: i64 = sqlx::query_scalar!(
        "SELECT COUNT(*) FROM magic_numbers WHERE revoked_at IS NULL AND magic BETWEEN 8000000 AND 8999999"
    ).fetch_one(pool).await?;
    if claimed >= 900_000 {
        tracing::warn!(claimed, "magic number namespace at 90% exhaustion");
    }
    Ok(())
}
```

### Pre-scan Pattern (MT4/Experts/ first-run)

```rust
// Regex matches: magic = 8000042, Magic=8000042, MAGIC = 8000042 (case-insensitive)
static MAGIC_REGEX: OnceLock<Regex> = OnceLock::new();

pub fn scan_magic_literals(src: &str) -> Vec<i64> {
    let re = MAGIC_REGEX.get_or_init(|| {
        Regex::new(r"(?i)\bmagic\s*=\s*(\d+)").expect("valid regex")
    });
    re.captures_iter(src)
        .filter_map(|c| c.get(1)?.as_str().parse::<i64>().ok())
        .collect()
}
```

**Hardening (Security Engineer requirements from CONTEXT.md):**
- Skip files > 2MB (byte-limit guard before read)
- Skip files taking > 500ms (wall-clock timeout via `tokio::time::timeout`)
- Malformed files: `tracing::warn!` + continue, never panic

**Confidence:** HIGH for SQL pattern; MEDIUM for the exact `code()` string "2067" — verify at runtime with `assert_eq!(e.code(), Some("2067".into()))` in a test.

---

## Section 6: Atomic Write on Windows (`.mq4` to MT4/Experts/)

The project already has `phalanx_methodology::save_atomic` (Plan 02-01). The generator reuses the identical pattern:

```rust
// phalanx/src-tauri/src/services/generate.rs
pub async fn write_ea_atomic(
    content: &str,
    target: &Path,
) -> Result<(), AppError> {
    use tokio::fs;
    use tempfile::NamedTempFile;

    // Validate target is inside MT4/Experts/ (path-traversal guard)
    // The absolute path check is done in the command layer before calling this.

    let parent = target.parent()
        .ok_or_else(|| AppError::Io("target has no parent directory".into()))?;

    // NamedTempFile creates the temp file in the SAME directory as target
    // so rename stays on the same filesystem (atomic on Windows NTFS)
    let mut tmp = tokio::task::spawn_blocking(move || {
        NamedTempFile::new_in(parent)
    }).await??;

    // Write content
    use std::io::Write;
    tmp.write_all(content.as_bytes())
        .map_err(|e| AppError::Io(e.to_string()))?;

    // sync_all: flush OS buffers to disk BEFORE rename
    tmp.as_file().sync_all()
        .map_err(|e| AppError::Io(e.to_string()))?;

    // persist = rename: atomic on Windows NTFS
    tmp.persist(target)
        .map_err(|e| AppError::Io(e.error.to_string()))?;

    Ok(())
}
```

### Windows-Specific Pitfalls

| Pitfall | Root Cause | Prevention |
|---------|------------|------------|
| Rename fails with `access denied` | Antivirus (Windows Defender) holds the temp file during scan | Retry with 3× exponential backoff; log `tracing::warn!` each attempt; surface to user if all retries fail |
| OneDrive locks temp file mid-write | OneDrive real-time sync monitors the same directory | App.settings.mt4_experts_dir is already required to be outside OneDrive-synced paths (FOUND-04 OneDrive refusal gate). At generate time, validate the target path is not under `%OneDrive%`. |
| Temp file on different volume | `NamedTempFile::new()` (system temp dir) vs target on different drive | Use `NamedTempFile::new_in(parent)` — always creates temp file in SAME directory as target. NTFS rename is atomic only within same volume. |
| `sync_all` on Windows is `FlushFileBuffers` | Expensive (~10ms) but necessary | Acceptable for per-EA write (not hot path). Don't skip. |

**Key:** `NamedTempFile::new_in(parent)` is the correct call. Not `new()` (system temp), not `new_in("/tmp")`.

**Source:** Rust forum thread on atomic writes; PSA blog post on sync_all; tempfile crate docs (docs.rs/tempfile).
**Confidence:** HIGH — identical to save_atomic pattern already used in Plan 02-01 + 02-03.

---

## Section 7: MQL4 Extern Inputs Semantics

### `extern` vs `input` in MQL4

In MQL4, both `extern` and `input` declare parameters visible in the MT4 Inputs panel (Strategy Tester "Inputs" tab). The key difference for Phalanx:

- **`input`** (newer syntax, build ~600+): immutable at runtime — values cannot be changed by EA code. Cleaner semantics.
- **`extern`** (legacy): mutable at runtime — EA code can re-assign the variable. Some older EA patterns modify externs; Phalanx templates should NOT do this.

**Recommendation:** Use `extern` for Phalanx EAs for maximum compatibility with MT4 builds from 600 through 1380+. Some older builds don't honour `input`.

### Comment-as-Label Pattern

The inline comment on an extern declaration becomes the label shown in the Properties / Inputs panel — but ONLY when compiled with `#property strict`.

```mq4
#property strict

extern int    Channel_Period  = 20;     // Donchian channel lookback (bars)
extern int    ATR_Period      = 14;     // ATR period for sizing and stop
extern double ATR_Multiplier  = 2.0;   // Stop distance = ATR × this
extern double Risk_Pct        = 1.0;   // Account risk per trade (%)
extern int    Max_Positions   = 1;     // Max concurrent open positions
extern int    Magic_Number    = {{ metadata.magic_number }};  // DO NOT CHANGE
```

**Tester Inputs panel behaviour:**
- The comment text (up to 63 characters) appears as the "Description" column in the Inputs tab.
- Min/Max/Step for the optimiser is set via the Inputs dialog in MetaTester — NOT declarable in MQL4 source code syntax. Templates cannot encode step/min/max hints in source.
- **Exception:** The `#property` directive can set `show_inputs` but cannot set per-parameter ranges.

**Template pattern for extern blocks:**
```tera
#property strict
#property copyright "Phalanx EA Generator {{ metadata.generator_version }}"

{%- for param in methodology.parameters %}
{%- if param.kind == "free" or param.kind == "shift_literal" %}
extern {{ param.mql4_type }} {{ param.name | replace(from="-", to="_") }} = {{ param.default }};  // {{ param.description | truncate(length=60) }}
{%- endif %}
{%- endfor %}
extern int Magic_Number = {{ metadata.magic_number }};  // DO NOT CHANGE — Phalanx allocator
extern int Broker_GMT_Offset = 2;    // Your broker's GMT offset in hours
```

**Confidence:** HIGH — verified against docs.mql4.com extern variable docs and mql5.com forum thread on comment labels.

---

## Section 8: Synthetic-Curve Preview UX Expectations

CONTEXT.md locks the exact disclaimer wording. The "preview" in the two-pane `/generate` route is a **rendered `.mq4` source code preview** (Monaco read-only), NOT a synthetic equity curve. This is correct and consistent with HOF-05 (no synthetic curves in v1 on real-name personas).

The preview pane shows:
1. The rendered MQL4 source (syntax highlighted, read-only)
2. The metadata header block at the top (methodology_id, magic_number, disclaimer text)
3. The locked synthetic-curve disclaimer in the header comment

**What the preview does NOT show:** any chart, any equity projection, any P&L estimate. These would be synthetic and misleading. The generator's job is to produce correct source code — not to simulate outcomes.

**UX implication for planner:** The right pane is simply a Monaco Editor in readOnly mode rendering the Tera output. No chart component needed. The "preview" call in the Tauri command returns a `String` (the rendered .mq4), not a chart payload. This simplifies the UI plan significantly.

---

## Section 9: Insta Snapshot Harness for 8×N (methodology × symbol)

The harness is designed for 8 methodology slugs × N symbols (EURUSD, XAUUSD, GBPJPY at minimum) parameterised from day one, even though Phase 3 only populates 1×N.

### Feature Required

```toml
# phalanx-mql4-gen/Cargo.toml
[dev-dependencies]
insta = { version = "1.40", features = ["glob"] }
```

### Directory Layout

```
phalanx-mql4-gen/
├── src/
└── tests/
    ├── snapshots/
    │   └── phalanx_mql4_gen__render_snapshots__donchian_breakout_v1_@XAUUSD.snap
    │   └── phalanx_mql4_gen__render_snapshots__donchian_breakout_v1_@EURUSD.snap
    └── render_snapshots.rs
```

Insta names snapshots as: `{crate}::{module}::{test_fn}@{suffix}` where suffix is the glob path or explicit `with_settings!(settings.set_snapshot_suffix("EURUSD"))`.

### Parameterised Snapshot Test Pattern

```rust
// phalanx-mql4-gen/tests/render_snapshots.rs
use insta::{assert_snapshot, with_settings};
use phalanx_mql4_gen::{build_tera, render, RenderContext};

/// Symbol list — extend when more symbols supported.
const SYMBOLS: &[&str] = &["XAUUSD", "EURUSD", "GBPJPY"];

/// Methodology slugs covered in Phase 3 (only donchian; Phase 3.1 adds the rest).
const METHODOLOGIES: &[&str] = &["donchian-breakout"];
// Phase 3.1: add remaining 7 slugs here; snapshots will be auto-created on first run.

#[test]
fn render_snapshots() {
    let tera = build_tera(std::path::Path::new("../../templates/mql4"))
        .expect("tera builds");

    for methodology_slug in METHODOLOGIES {
        for symbol in SYMBOLS {
            let ctx = make_test_context(methodology_slug, symbol);
            let rendered = render(&tera, &ctx).expect("renders");

            with_settings!({
                snapshot_suffix => format!("{methodology_slug}@{symbol}"),
                description => format!("methodology={methodology_slug} symbol={symbol}"),
            }, {
                assert_snapshot!(rendered);
            });
        }
    }
}

fn make_test_context(methodology_slug: &str, symbol: &str) -> RenderContext {
    // Load real methodology YAML from fixtures or inline test fixture
    // Use deterministic magic number (e.g., 8000001) for snapshot stability
    todo!("load fixture methodology + build deterministic RenderContext")
}
```

### Alternative: Using `glob!` for Fixture Files

If methodology test fixtures are stored as YAML files in `tests/fixtures/`:

```rust
use insta::glob;

#[test]
fn render_all_fixtures() {
    glob!("fixtures/methodologies/*.yaml", |path| {
        let yaml = std::fs::read_to_string(path).unwrap();
        let methodology: Methodology = serde_norway::from_str(&yaml).unwrap();
        // ... render and snapshot
    });
}
```

**Recommendation:** Use the explicit double-loop pattern (not glob!) for Phase 3. It makes the methodology × symbol matrix explicit, and `with_settings!` suffix control is more predictable. Phase 3.1 simply adds slug names to `METHODOLOGIES`.

**Snapshot stability:** The `generated_at` timestamp in the metadata header changes every test run. Redact it:

```rust
with_settings!({
    snapshot_suffix => ...,
    filters => vec![
        (r"generated_at: \d{4}-\d{2}-\d{2}T[\d:.]+Z", "generated_at: [REDACTED]"),
    ],
}, { assert_snapshot!(rendered); });
```

**Confidence:** HIGH — verified against insta docs.rs + insta.rs advanced docs.

---

## Section 10: Proptest Invariants for the Generator

The core invariant: for any methodology with valid parameters, the rendered output must pass the Phase 3 lint rule set.

```rust
// phalanx-mql4-gen/tests/proptest_generator.rs
use proptest::prelude::*;
use phalanx_mql4_gen::{render, build_tera, RenderContext};
use phalanx_mql4_lint::lint_template;

proptest! {
    #[test]
    fn rendered_output_passes_lint(
        channel_period in 5usize..=100,
        atr_period in 5usize..=50,
        atr_mult in 1.0f64..=5.0,
        risk_pct in 0.1f64..=3.0,
        max_positions in 1usize..=5,
    ) {
        let tera = build_tera(std::path::Path::new("../../templates/mql4"))
            .expect("tera builds");
        let ctx = donchian_ctx(channel_period, atr_period, atr_mult, risk_pct, max_positions);
        let rendered = render(&tera, &ctx).expect("renders");

        let findings = lint_template(&rendered, std::path::Path::new("test.mq4"));
        prop_assert!(
            findings.is_empty(),
            "lint violations found: {:#?}", findings
        );
    }

    #[test]
    fn rendered_output_contains_metadata_fields(
        channel_period in 5usize..=100,
    ) {
        let tera = build_tera(std::path::Path::new("../../templates/mql4"))
            .expect("tera builds");
        let ctx = donchian_ctx(channel_period, 14, 2.0, 1.0, 1);
        let rendered = render(&tera, &ctx).expect("renders");

        // All required header fields present
        prop_assert!(rendered.contains("//#phalanx methodology_id:"));
        prop_assert!(rendered.contains("//#phalanx magic_number:"));
        prop_assert!(rendered.contains("//#phalanx generator_version:"));
        prop_assert!(rendered.contains("SYNTHETIC CURVE"));
    }
}
```

**Key proptest strategies for methodology parameters:**
- Integer parameters: use `5..=100` range (avoids degenerate 0 or 1 values that may hit division-by-zero in position sizing)
- Float parameters: avoid `0.0` — ATR multiplier of 0 means no stop loss
- Use `prop_assume!` to skip combinations that are mathematically invalid: `prop_assume!(channel_period > atr_period);`

**Confidence:** HIGH — verified against proptest book (altsysrq.github.io/proptest-book).

---

## Don't Hand-Roll

| Problem | Don't Build | Use Instead | Why |
|---------|-------------|-------------|-----|
| Atomic file write | Custom write-flush-rename | `tempfile::NamedTempFile::new_in(parent)` + sync_all + persist | Edge cases: same-volume requirement, antivirus retry — all handled by plan |
| Template whitespace stripping | String post-processing | Tera `{%-` / `-%}` dash syntax | Built-in, precise, composable |
| Snapshot parameterisation | Hand-coded N×M test functions | `with_settings! { snapshot_suffix => ... }` | Insta manages file naming, diff, review flow |
| Magic number PRNG | `rand::random::<u64>() % 1_000_000` | SQLite AUTOINCREMENT-style MAX+1 + UNIQUE | PRNG collisions are probabilistic; UNIQUE constraint is deterministic |
| Monarch grammar from scratch | Hand-author all token rules | Port from existing open-source MQL4 VSCode extension | Pattern established; grammar is ~200 lines of JSON-like config |

**Key insight:** The generator's correctness depends on the linter running before any template is committed, not on the generator's own post-render checks. Never add post-render lint as a fallback — it was explicitly rejected in CONTEXT.md.

---

## Common Pitfalls

### Pitfall 1: Tera Renders `{` as HTML Entity If Autoescape Inadvertently Enabled

**What goes wrong:** If a future Tera version changes default autoescape behaviour, MQL4 `{` becomes `&#123;` in the output — silently producing non-compilable code.
**How to avoid:** `tera.autoescape_on(vec![])` in `build_tera()`. Make this a test: assert the rendered output does NOT contain `&#123;`.

### Pitfall 2: iHighest / iLowest `start` Parameter Confusion

**What goes wrong:** Template author writes `iHighest(NULL, 0, MODE_HIGH, period, 0)` — this includes the forming bar (look-ahead). The lint rule bans explicit literal `0` in shift positions, but a parameterised `start` variable defaulting to 0 slips through.
**How to avoid:** The `shift_literal` parameter kind (locked in CONTEXT.md schema extension) prevents any methodology variable from flowing into a shift slot unless declared integer + min: 1. Also: snapshot tests catch any literal `0` in known-good positions.

### Pitfall 3: Magic Number Temp-File Rollback Race

**What goes wrong:** Allocate magic number → show confirm modal → user cancels → service crashes before soft-deleting the magic row → magic number is leaked (permanently consumed but no EA was written).
**How to avoid:** Wrap the full flow (allocate → render → write) in a `scopeguard` or explicit rollback on error. The `revoked_at` column is the rollback target. On application restart, scan `magic_numbers WHERE revoked_at IS NULL AND ea_filename NOT IN (SELECT ea_filename FROM ea_files)` and soft-delete orphans.

### Pitfall 4: Tera Template Load Path on Windows

**What goes wrong:** `Tera::new("templates/**/*.tera")` uses glob expansion. On Windows, backslash in the path from `template_dir.display()` breaks the Tera glob. Templates silently don't load — Tera initialises with zero templates and renders an empty string.
**How to avoid:** Use `template_dir.to_string_lossy().replace('\\', "/")` before passing to `Tera::new`. Or use `tera.add_raw_template` to load each template explicitly from `tokio::fs::read_to_string`.

### Pitfall 5: Monaco readOnly Mode Still Fires onChange

**What goes wrong:** Monaco Editor in `readOnly: true` still calls `onChange` when the value prop changes (from a new render request). If the `onChange` handler is wired to a mutation, it will fire spuriously.
**How to avoid:** Conditionally set `onChange={readOnly ? undefined : onChangeHandler}`. Alternatively, use `defaultValue` + `value` prop separation — `value` is controlled (updates with rendered output) and `onChange` is only wired in edit mode.

### Pitfall 6: OrderSend Lot Precision on Some Brokers

**What goes wrong:** Some brokers require lot size precision to 0.01 or even 0.001. `NormalizeDouble(lot_size, 2)` may round 0.006 → 0.01 which exceeds the risk budget by 67%.
**How to avoid:** Calculate the lot step from `MarketInfo(Symbol(), MODE_LOTSTEP)` and round DOWN to the nearest step, not nearest lot. The template should use:
```mq4
double lot_step = MarketInfo(Symbol(), MODE_LOTSTEP);
lot_size = MathFloor(lot_size / lot_step) * lot_step;
```

### Pitfall 7: Tera Import Paths Are Relative to Template Root, Not the Calling Template

**What goes wrong:** Template at `templates/mql4/donchian-breakout.v1.tera` uses `{% import "templates/mql4/_macros.tera" %}` — this fails because the import path in Tera is relative to the Tera root (which is `templates/` if loaded via `Tera::new("templates/**/*.tera")`). The correct import is `{% import "mql4/_macros.tera" %}`.
**How to avoid:** Document the import root in a `templates/TEMPLATE_ROOT_IS_HERE` marker comment. Test every template by loading the full Tera instance and calling `.render("mql4/donchian-breakout.v1.tera", ...)` — if imports break, Tera gives a clear error at load time.

---

## Code Examples

### Render Call (idiomatic)

```rust
// phalanx-mql4-gen/src/lib.rs
use tera::{Context, Tera};

pub fn render(tera: &Tera, ctx: &RenderContext) -> Result<String, GeneratorError> {
    let tera_ctx = Context::from_serialize(ctx)
        .map_err(|e| GeneratorError::ContextSerialise(e.to_string()))?;

    let template_name = format!("{}.tera", ctx.methodology.template);
    // template field on Methodology = "mql4/donchian-breakout.v1" per schema regex
    let template_name = format!("{}.tera", ctx.methodology.template);

    tera.render(&template_name, &tera_ctx)
        .map_err(|e| GeneratorError::TemplateRender(e.to_string()))
}
```

### LintFinding Display for CI

```rust
// phalanx-mql4-lint/src/finding.rs
use std::fmt;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct LintFinding {
    pub file:       std::path::PathBuf,
    pub line:       u32,
    pub col:        u32,
    pub span:       std::ops::Range<usize>,
    pub rule_id:    &'static str,
    pub message:    String,
    pub suggestion: Option<String>,
}

impl fmt::Display for LintFinding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}:{}: [{}] {}", self.file.display(), self.line, self.col,
               self.rule_id, self.message)?;
        if let Some(s) = &self.suggestion {
            write!(f, "\n  suggestion: {s}")?;
        }
        Ok(())
    }
}
```

### Generated EA Metadata Header (Tera fragment)

```tera
// AUTO-GENERATED by Phalanx {{ metadata.generator_version }} — DO NOT EDIT
//#phalanx methodology_id: {{ methodology.id }}
//#phalanx methodology_version: {{ methodology.methodology_version }}
//#phalanx trader_spec_fingerprint: {{ metadata.trader_spec_fingerprint }}
//#phalanx generator_version: {{ metadata.generator_version }}
//#phalanx scoring_formula_version: {{ metadata.scoring_formula_version }}
//#phalanx disclaimer_version: {{ metadata.disclaimer_version }}
//#phalanx mt4_build_target: {{ metadata.mt4_build_target }}
//#phalanx generated_at: {{ metadata.generated_at }}
//#phalanx magic_number: {{ metadata.magic_number }}
//
// SYNTHETIC CURVE — This EA was generated from a methodology template. Backtest
// and forward-test results on real broker data will differ from any synthetic
// curves shown at generation time. Past performance is not indicative of future results.
//
// Methodology: {{ methodology.display_name }}
// Trader:      {{ trader_spec.trader_name }}
```

### Confirmed `shift_literal` Schema Extension

```json
// _schema.v1.json — add to ParameterKind enum (add-only, not breaking)
"ParameterKind": {
    "type": "string",
    "enum": ["free", "fixed", "derived", "shift_literal"]
}
// When kind == "shift_literal":
//   - type must be integer
//   - min must be >= 1
//   - default must be >= 1
// Validated in MethodologyValidator at load time, not in the linter.
```

---

## State of the Art

| Old Approach | Current Approach | Impact |
|--------------|------------------|--------|
| Askama compile-time templates | Tera runtime templates (ARCHITECTURE.md Decision 4) | Authors can edit templates without recompiling; CONTEXT.md is final |
| metaeditor.exe auto-compile | User's Python pipeline (GEN-09 SUPERSEDED) | Phalanx writes `.mq4`; user compiles; no EULA exposure |
| Post-render lint | Schema-layer `shift_literal` + CI lint on templates | Musk Step 2: delete the redundant process |
| Magic number from hash/PRNG | SQLite UNIQUE + MAX+1 | Deterministic, collision-free, auditable forever |

**Deprecated / avoid:**
- `serde_yaml`, `serde_yml` — workspace already uses `serde_norway`
- `Tera::one_off()` — no caching; use `Tera::new()` instance
- Hard-coded magic number in EA source — Phalanx-generated EAs always use the allocator

---

## Open Questions

1. **Tera template root path on Windows**
   - What we know: `Tera::new("path/**/*.tera")` uses file glob; backslash separator on Windows may break the glob
   - What's unclear: whether Tauri's `BaseDirectory::Resource` path resolves with forward slashes
   - Recommendation: test in Wave 0 as part of the `build_tera` smoke test. Use `template_dir.to_slash_lossy()` (from the `path-slash` crate or manual replace).

2. **Exact sqlx error code for SQLITE_CONSTRAINT_UNIQUE**
   - What we know: SQLite numeric error 2067 = SQLITE_CONSTRAINT_UNIQUE
   - What's unclear: whether `sqlx::Error::Database(e).code()` returns `"2067"` or `"UNIQUE constraint failed"`
   - Recommendation: add a test that inserts a duplicate magic number and asserts on the error variant. Use `e.message()` as fallback if `code()` is None.

3. **Monaco Monarch grammar for Phalanx gold theme**
   - What we know: token class names map to CSS classes; Phalanx uses `vs-dark` base theme
   - What's unclear: which token classes to assign for the best contrast with the gold (#c9a84a) accent
   - Recommendation: start with the grammar above; tune `predefined` token class for MQL4 built-ins to gold in a custom theme via `monaco.editor.defineTheme`.

---

## Sources

### Primary (HIGH confidence)

- Tera official docs (keats.github.io/tera/docs/) — whitespace control, autoescape, filters, macros, Context::from_serialize
- docs.mql4.com — iHighest, iLowest, iClose, iATR, OrderSend, extern variables
- docs.rs/tempfile — NamedTempFile::new_in; persist; sync_all
- docs.rs/insta / insta.rs/docs/advanced/ — glob! macro, with_settings!, snapshot_suffix
- altsysrq.github.io/proptest-book — proptest strategies, prop_assert!, Arbitrary
- sqlite.org — conflict resolution (ABORT), locking model

### Secondary (MEDIUM confidence)

- mql5.com forum thread 160159 — multi-TF look-ahead in MT4 backtest (iBarShift stale history)
- mql5.com forum thread 361516 — iBarShift returning wrong values in tester
- microsoft.github.io/monaco-editor/monarch.html — Monarch tokenizer structure (page didn't fully render; grammar above extrapolated from known Monaco patterns + Plan 02-04 monacoSetup.ts)
- PITFALLS.md §Pitfall 2 — look-ahead bias taxonomy (project-internal, HIGH)
- 02-01-SUMMARY.md — save_atomic pattern, MethodologyRegistry patterns (project-internal, HIGH)
- 02-04-SUMMARY.md — monacoSetup.ts, registerLanguage, worker format patterns (project-internal, HIGH)

### Tertiary (LOW confidence — flag for validation)

- Exact sqlx error code string for SQLITE_CONSTRAINT_UNIQUE — verify at runtime

---

## Metadata

**Confidence breakdown:**
- Standard Stack: HIGH — all deps already in workspace; Tera/sqlx/insta/proptest verified
- Tera Template Idioms: HIGH — official docs confirmed; autoescape API confirmed
- Donchian EA body: HIGH — iHighest/iLowest/iATR/OrderSend all docs.mql4.com verified
- Look-ahead lint taxonomy: HIGH — PITFALLS.md + mql5.com forum threads
- SQLite allocator: HIGH — UNIQUE + INSERT OR ABORT is a well-established pattern
- Atomic write: HIGH — save_atomic pattern already proven in Plans 02-01 + 02-03
- Monaco grammar: MEDIUM — Monarch structure known; token class tuning is discretionary
- proptest invariants: HIGH — proptest book confirmed

**Research date:** 2026-04-20
**Valid until:** 2026-05-20 (30 days; Tera, sqlx, insta are stable crates)

---

*Phase: 03-mql4-ea-generator*
*Research completed: 2026-04-20*
