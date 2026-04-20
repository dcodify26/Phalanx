/**
 * Plan 03-04 — GenerateView.
 *
 * Two-pane layout at the `/generate` tab:
 *   Left:  Methodology selector + trader-name input + dynamic param form
 *   Right: Monaco read-only MQL4 preview with Monarch syntax highlighting
 *
 * Flow:
 *   1. User fills left-pane form → debounced generate_preview called
 *   2. Rendered MQL4 appears in right pane
 *   3. User clicks Generate → ConfirmGenerateModal opens
 *   4. User writes (confirm) or cancels (revoke magic)
 *   5. Post-write: success banner shown inline
 *
 * GEN-09 is SUPERSEDED — Phalanx writes the .mq4; the user compiles via
 * their existing Python-based MQL4 pipeline. Phalanx never invokes
 * metaeditor.exe. See .planning/compliance/metaeditor-eula-review.md.
 */
import { useCallback, useEffect, useRef, useState } from "react";
import type { Methodology } from "./types";
import { useMethodologies } from "@/methodology/useMethodologies";
import { usePreview } from "./useGenerate";
import { ConfirmGenerateModal } from "./ConfirmGenerateModal";
import { registerMql4Language } from "./monacoMql4";

// Lazy-load Monaco to avoid paying ~900 KB bundle cost on every app start.
import { lazy, Suspense } from "react";
const Editor = lazy(() =>
  import("@monaco-editor/react").then((m) => ({ default: m.default }))
);

// ── helpers ──────────────────────────────────────────────────────────────────

/**
 * Sanitize a string to a safe filename component.
 * MUST match Rust's `sanitize_filename` exactly: keeps [a-zA-Z0-9\-_],
 * replaces everything else with `_`.
 */
function sanitize(s: string): string {
  return s.replace(/[^a-zA-Z0-9\-_]/g, "_");
}

/** Derive the EA filename from trader name + methodology slug. */
function deriveFilename(traderName: string, methodologyId: string): string {
  return `EA_${sanitize(traderName)}_${sanitize(methodologyId)}.mq4`;
}

// ── ParamForm ────────────────────────────────────────────────────────────────

type ParamFormProps = {
  methodology: Methodology;
  values: Record<string, string>;
  onChange: (name: string, value: string) => void;
};

function ParamForm({ methodology, values, onChange }: ParamFormProps) {
  return (
    <div className="generate-param-form" data-testid="param-form">
      {methodology.parameters.map((param) => (
        <div key={param.name} className="generate-param-row">
          <label
            htmlFor={`param-${param.name}`}
            className="generate-param-label"
            title={param.description ?? undefined}
          >
            {param.name}
          </label>
          {param.kind === "bool" ? (
            <select
              id={`param-${param.name}`}
              className="generate-param-input"
              value={values[param.name] ?? param.default}
              onChange={(e) => onChange(param.name, e.target.value)}
              data-testid={`param-${param.name}`}
            >
              <option value="true">true</option>
              <option value="false">false</option>
            </select>
          ) : param.kind === "enum" && param.values ? (
            <select
              id={`param-${param.name}`}
              className="generate-param-input"
              value={values[param.name] ?? param.default}
              onChange={(e) => onChange(param.name, e.target.value)}
              data-testid={`param-${param.name}`}
            >
              {param.values.map((v) => (
                <option key={v} value={v}>{v}</option>
              ))}
            </select>
          ) : (
            <input
              id={`param-${param.name}`}
              type={param.kind === "int" || param.kind === "float" || param.kind === "shift_literal" ? "number" : "text"}
              className="generate-param-input"
              value={values[param.name] ?? param.default}
              min={param.min ?? undefined}
              max={param.max ?? undefined}
              step={param.kind === "float" ? "any" : "1"}
              onChange={(e) => onChange(param.name, e.target.value)}
              data-testid={`param-${param.name}`}
            />
          )}
        </div>
      ))}
    </div>
  );
}

// ── LintErrorBanner ──────────────────────────────────────────────────────────

function LintErrorBanner({ message }: { message: string }) {
  return (
    <div
      className="generate-lint-banner"
      role="alert"
      data-testid="lint-error-banner"
    >
      <strong>Lint error</strong>
      <span>{message}</span>
    </div>
  );
}

// ── GenerateView ─────────────────────────────────────────────────────────────

export function GenerateView() {
  const methodologiesQuery = useMethodologies();
  const methodologies = methodologiesQuery.data ?? [];

  const [selectedMethodologyId, setSelectedMethodologyId] = useState<string>("");
  const [traderName, setTraderName] = useState<string>("");
  // Stable trader ID — in Phase 3, a single-user app doesn't have multiple
  // traders; use a deterministic placeholder. Phase 5+ wires this to a real
  // trader selection.
  const traderId = "00000000-0000-7000-8000-000000000001";
  const [paramValues, setParamValues] = useState<Record<string, string>>({});

  const [showConfirm, setShowConfirm] = useState(false);
  const [successMessage, setSuccessMessage] = useState<string | null>(null);

  const generateBtnRef = useRef<HTMLButtonElement>(null);

  const previewMutation = usePreview();

  // Derive selected methodology object.
  const selectedMethodology = methodologies.find(
    (m) => m.id === selectedMethodologyId,
  ) ?? null;

  // Reset param values when methodology changes (pre-fill with defaults).
  useEffect(() => {
    if (!selectedMethodology) return;
    const defaults: Record<string, string> = {};
    for (const p of selectedMethodology.parameters) {
      defaults[p.name] = String(p.default);
    }
    setParamValues(defaults);
  }, [selectedMethodologyId]); // eslint-disable-line react-hooks/exhaustive-deps

  // Debounce trigger for preview.
  const debounceRef = useRef<ReturnType<typeof setTimeout> | null>(null);

  const triggerPreview = useCallback(() => {
    if (!selectedMethodologyId || !traderName.trim()) return;

    if (debounceRef.current) clearTimeout(debounceRef.current);
    debounceRef.current = setTimeout(() => {
      // Convert string param values to typed values for the backend.
      const typed: Record<string, unknown> = {};
      if (selectedMethodology) {
        for (const p of selectedMethodology.parameters) {
          const raw = paramValues[p.name] ?? String(p.default);
          if (p.kind === "int" || p.kind === "shift_literal") {
            typed[p.name] = parseInt(raw, 10);
          } else if (p.kind === "float") {
            typed[p.name] = parseFloat(raw);
          } else if (p.kind === "bool") {
            typed[p.name] = raw === "true";
          } else {
            typed[p.name] = raw;
          }
        }
      }

      previewMutation.mutate({
        traderId,
        traderName: traderName.trim(),
        methodologyId: selectedMethodologyId,
        paramValues: typed,
      });
    }, 500);
  }, [selectedMethodologyId, traderName, paramValues, selectedMethodology, traderId]); // eslint-disable-line react-hooks/exhaustive-deps

  // Re-run preview whenever form changes.
  useEffect(() => {
    triggerPreview();
    return () => {
      if (debounceRef.current) clearTimeout(debounceRef.current);
    };
  }, [triggerPreview]);

  function handleParamChange(name: string, value: string) {
    setParamValues((prev) => ({ ...prev, [name]: value }));
    setSuccessMessage(null);
  }

  function handleMethodologyChange(id: string) {
    setSelectedMethodologyId(id);
    setSuccessMessage(null);
    previewMutation.reset();
  }

  function handleTraderNameChange(name: string) {
    setTraderName(name);
    setSuccessMessage(null);
    previewMutation.reset();
  }

  function handleGenerate() {
    setShowConfirm(true);
  }

  function handleModalClose(outcome: "written" | "cancelled") {
    setShowConfirm(false);
    if (outcome === "written") {
      const eaFilename = deriveFilename(traderName, selectedMethodologyId);
      setSuccessMessage(
        `${eaFilename} written to MT4/Experts/ (magic: ${previewMutation.data?.magic_number ?? "?"}). Open MT4/Experts/ to compile with your Python pipeline.`,
      );
      // Reset preview mutation so next generate fetches fresh magic.
      previewMutation.reset();
    }
  }

  const hasPreview = !!previewMutation.data;
  const isLintError = previewMutation.isError &&
    previewMutation.error?.message?.includes("finding");
  const previewContent =
    previewMutation.data?.rendered_mql4 ??
    "// Select a methodology and enter a trader name to preview the rendered EA.";

  return (
    <div className="generate-root" data-testid="generate-view">
      {/* Breadcrumb */}
      <nav className="generate-breadcrumb" aria-label="Generate breadcrumb">
        <span className="generate-breadcrumb__item">Generate EA</span>
      </nav>

      {/* Success banner */}
      {successMessage && (
        <div
          className="generate-success-banner"
          role="status"
          data-testid="success-banner"
        >
          {successMessage}
        </div>
      )}

      {/* Two-pane layout */}
      <div className="generate-two-pane" data-testid="generate-two-pane">

        {/* Left pane — form */}
        <div className="generate-left-pane" data-testid="generate-left-pane">
          <div className="generate-section">
            <label htmlFor="methodology-select" className="generate-field-label">
              Methodology
            </label>
            {methodologiesQuery.isPending ? (
              <div className="generate-loading">Loading methodologies…</div>
            ) : (
              <select
                id="methodology-select"
                className="generate-select"
                value={selectedMethodologyId}
                onChange={(e) => handleMethodologyChange(e.target.value)}
                data-testid="methodology-select"
              >
                <option value="">— select —</option>
                {methodologies.map((m) => (
                  <option key={m.id} value={m.id}>
                    {m.name}
                  </option>
                ))}
              </select>
            )}
          </div>

          <div className="generate-section">
            <label htmlFor="trader-name-input" className="generate-field-label">
              Trader name
            </label>
            <input
              id="trader-name-input"
              type="text"
              className="generate-input"
              placeholder="e.g. Alice"
              value={traderName}
              onChange={(e) => handleTraderNameChange(e.target.value)}
              data-testid="trader-name-input"
            />
          </div>

          {selectedMethodology && selectedMethodology.parameters.length > 0 && (
            <div className="generate-section">
              <span className="generate-field-label">Parameters</span>
              <ParamForm
                methodology={selectedMethodology}
                values={paramValues}
                onChange={handleParamChange}
              />
            </div>
          )}

          {/* Lint error banner */}
          {isLintError && previewMutation.error && (
            <LintErrorBanner message={previewMutation.error.message} />
          )}

          {/* General preview error (non-lint) */}
          {previewMutation.isError && !isLintError && (
            <div
              className="generate-error-banner"
              role="alert"
              data-testid="preview-error-banner"
            >
              {previewMutation.error?.message}
            </div>
          )}

          {previewMutation.isPending && (
            <div className="generate-loading" data-testid="preview-loading">
              Rendering preview…
            </div>
          )}

          <button
            ref={generateBtnRef}
            type="button"
            className="generate-btn generate-btn--primary generate-btn--full"
            disabled={!hasPreview || showConfirm}
            onClick={handleGenerate}
            data-testid="generate-btn"
          >
            Generate
          </button>
        </div>

        {/* Right pane — Monaco MQL4 preview */}
        <div className="generate-right-pane" data-testid="generate-right-pane">
          <Suspense fallback={<div className="generate-loading">Loading editor…</div>}>
            <Editor
              language="mql4"
              value={previewContent}
              theme="vs-dark"
              options={{
                readOnly: true,
                minimap: { enabled: false },
                scrollBeyondLastLine: false,
                wordWrap: "on",
                lineNumbers: "on",
                renderLineHighlight: "none",
              }}
              onMount={() => registerMql4Language()}
              data-testid="mql4-editor"
            />
          </Suspense>
        </div>
      </div>

      {/* Confirm modal */}
      {showConfirm && previewMutation.data && (
        <ConfirmGenerateModal
          preview={previewMutation.data}
          traderId={traderId}
          methodologyId={selectedMethodologyId}
          eaFilename={deriveFilename(traderName, selectedMethodologyId)}
          onClose={handleModalClose}
          triggerRef={generateBtnRef}
        />
      )}
    </div>
  );
}

export default GenerateView;
