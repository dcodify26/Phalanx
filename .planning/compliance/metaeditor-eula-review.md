# MetaEditor Auto-Compile EULA Review

**Status:** [x] DRAFT-PENDING-REVIEW  [ ] APPROVED  [ ] APPROVED-WITH-CONDITIONS  [ ] BLOCKED

**Reviewed by:** [name + role]
**Reviewed on:** [date]
**EULA source:** [URL or file path of the EULA text reviewed]
**EULA last-modified date:** [as stated by MetaQuotes]
**EULA version reviewed:** [number/hash]

---

## Question

Does Phalanx invoking `metaeditor.exe /compile <file.mq4>` from a Rust subprocess
(see Phase 3 GEN-09) to compile a Phalanx-generated Expert Advisor source file
constitute a permitted use under the MetaEditor EULA?

The use case:

- Phalanx renders MQL4 source code from the methodology registry + a Tera template.
- A Rust subprocess invokes `metaeditor.exe /compile <generated.mq4>`.
- The generated `.ex4` is written into the user's MT4 `Experts/` folder.
- The user then runs the EA in MT4 Strategy Tester.
- Phalanx parses MetaEditor's `.log` output to surface compile errors.

---

## Findings

### 1. Distribution clause

- Quote: ...
- Analysis: Does Phalanx redistribute MetaEditor or any MetaQuotes-owned binary?
  (Expected: no; Phalanx invokes the user's local MetaEditor install.)

### 2. Automation / scripting clause

- Quote: ...
- Analysis: Does the EULA permit programmatic invocation of `metaeditor.exe` for
  compilation? Are there constraints (e.g. human user must initiate)?

### 3. Output ownership clause

- Quote: ...
- Analysis: Does the generated `.ex4` carry any restriction back to MetaQuotes
  (royalty, attribution, redistribution constraints)?

### 4. Reverse-engineering clause

- Quote: ...
- Analysis: Does parsing the `.log` output count as reverse engineering?
  (Expected: no; reading documented stderr/stdout is standard.)

### 5. Commercial use clause

- Quote: ...
- Analysis: Does the user's commercial use of EAs generated via this pipeline
  trigger any MetaQuotes licensing obligation?

---

## Risk Assessment

| Risk | Likelihood | Severity | Mitigation |
|------|------------|----------|------------|
| EULA prohibits programmatic invocation | ... | ... | Document a manual user-driven compile flow as the only supported path |
| Generated EA falls under MetaQuotes IP claim | ... | ... | Add a generator metadata header explicitly attributing methodology + Phalanx generator version |
| MetaEditor EULA changes between reviews | ... | ... | Re-review on every Phase 3+ release; pin the EULA version + hash in this doc |
| MetaEditor binary not signed / install path varies | ... | ... | Validate path + signature (where possible) before invoking |
| `.log` output format changes silently across MT4 builds | ... | ... | Snapshot-test the parser against current MT4 build; surface unparsed log lines verbatim to the user |

---

## Conclusion

[ ] **APPROVED** — Phalanx may invoke `metaeditor.exe /compile` under the documented constraints below.
[ ] **APPROVED-WITH-CONDITIONS** — see Conditions section.
[ ] **BLOCKED** — alternative approach required.

---

## Conditions (if any)

- ...

---

## Alternative if blocked

Document the manual user-driven compile flow as the only supported path:

- User opens MetaEditor, presses F7 to compile.
- Phalanx surfaces the `.log` file via a "Show compile log" button.
- No subprocess invocation of `metaeditor.exe` from Phalanx code.

This shifts the COMPL-05 deliverable from "auto-compile pipeline" to "manual
compile + log surfacing", which is fully within standard EULA terms (no
programmatic invocation of MetaQuotes binaries).

---

## Sign-off

- **Compliance & Legal Specialist:** [name, date, signature]
- **Trading Systems Engineer:** [name, date, signature]

---

## Audit trail

- **Created:** 2026-04-19 — Phase 0 Plan 04 — template only, awaiting review
- **Reviewed:** [date] — [outcome]
- **Re-reviewed:** [date] — [outcome]

---

## Notes for the reviewer

- The MetaEditor EULA text typically ships with the MetaTrader 4 installer at
  `C:/Program Files (x86)/MetaTrader 4/MetaEditor.exe` (or similar). Verify
  you are reviewing the EULA version that ships with the MT4 build Phalanx
  targets (currently MT4 build 1380 per FOUND-04 fixture acquisition plan).
- Scope this review to the **automation** angle, not the broader MQL4 IP angle
  (which is a separate concern handled at template-design time, not at
  compile-invocation time).
- If the EULA explicitly permits programmatic invocation, the conclusion is
  straightforward APPROVED with no conditions.
- If the EULA is silent on programmatic invocation (most likely case), apply a
  conservative interpretation: APPROVED-WITH-CONDITIONS where the condition is
  that Phalanx must surface a clear "Phalanx is invoking MetaEditor on your
  behalf — review the EULA at <link>" prompt before the first auto-compile, and
  log every invocation to `compliance_log` for audit.
- If the EULA explicitly prohibits programmatic invocation, BLOCK the
  auto-compile pipeline and pivot to the Alternative-if-blocked manual flow.
- Before sign-off, confirm with MetaQuotes support if the EULA wording is
  ambiguous — a written response from MetaQuotes attached to this document is
  the strongest possible evidence for future re-reviews.
