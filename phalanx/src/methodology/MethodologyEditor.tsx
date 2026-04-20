/**
 * Plan 02-04 — MethodologyEditor.
 *
 * Toggles between FormMode and YamlMode for a single methodology id.
 *
 * DESIGN DECISION (v1 simplicity): Mode-switching is guarded. If there
 * are unsaved changes, the editor shows "Save or discard before switching
 * modes." This avoids the complexity of a lossless Form↔YAML bidirectional
 * serialiser in v1. Phase 2.x can refine this limitation.
 *
 * Save flow:
 *   - YAML mode: Save button enabled only when validation state is valid.
 *     The YAML text is the source of truth; sends it directly to
 *     commands.saveMethodology.
 *   - Form mode: any field change marks the draft dirty; Save serialises
 *     the Methodology struct back to YAML via a small inline serialiser
 *     (deterministic field order matching the schema). NOTE: round-trip
 *     through the form will strip inline YAML comments — this is documented
 *     as a known v1 limitation.
 */
import { useQueryClient } from "@tanstack/react-query";
import { useCallback, useEffect, useRef, useState } from "react";
import type { Methodology } from "./types";
import { FormMode } from "./FormMode";
import { YamlMode } from "./YamlMode";
import { useMethodology } from "./useMethodologies";
import { useSaveMethodology } from "./useSaveMethodology";

export interface MethodologyEditorProps {
  methodologyId: string;
}

/** Minimal YAML serialiser for a Methodology struct (Form mode save path). */
function methodologyToYaml(m: Methodology): string {
  // Produce a canonical YAML document. This intentionally uses a simple
  // template approach rather than a full YAML library to keep deps lean.
  // Comments are NOT preserved (known v1 limitation — documented above).
  const lines: string[] = [
    `schema_version: ${m.schema_version}`,
    `id: ${m.id}`,
    `name: "${m.name.replace(/"/g, '\\"')}"`,
    `family: ${m.family}`,
    `description: |-`,
    ...m.description.split("\n").map((l) => `  ${l}`),
    `symbols:`,
    ...m.symbols.map((s) => `  - ${s}`),
    `timeframes:`,
    ...m.timeframes.map((t) => `  - ${t}`),
    `parameters:`,
    ...(m.parameters.length === 0
      ? ["  []"]
      : m.parameters.flatMap((p) => [
          `  - name: ${p.name}`,
          `    kind: ${p.kind}`,
          `    default: ${p.default}`,
          ...(p.min !== null && p.min !== undefined ? [`    min: ${p.min}`] : []),
          ...(p.max !== null && p.max !== undefined ? [`    max: ${p.max}`] : []),
          ...(p.values && p.values.length > 0 ? [`    values: [${p.values.join(", ")}]`] : []),
          ...(p.description ? [`    description: "${p.description.replace(/"/g, '\\"')}"`] : []),
        ])),
    `template: ${m.template}`,
    `citations:`,
    ...m.citations.flatMap((c) => [
      `  - title: "${c.title.replace(/"/g, '\\"')}"`,
      `    url: ${c.url}`,
      ...(c.author ? [`    author: "${c.author.replace(/"/g, '\\"')}"`] : []),
      ...(c.kind ? [`    kind: ${c.kind}`] : []),
    ]),
  ];

  if (m.risk_hints) {
    lines.push("risk_hints:");
    if (m.risk_hints.expected_trades_per_month) {
      lines.push("  expected_trades_per_month:");
      const t = m.risk_hints.expected_trades_per_month;
      if (t.min !== null && t.min !== undefined) lines.push(`    min: ${t.min}`);
      if (t.max !== null && t.max !== undefined) lines.push(`    max: ${t.max}`);
    }
    if (m.risk_hints.expected_drawdown_pct) {
      lines.push("  expected_drawdown_pct:");
      const d = m.risk_hints.expected_drawdown_pct;
      if (d.max !== null && d.max !== undefined) lines.push(`    max: ${d.max}`);
    }
  }

  return lines.join("\n") + "\n";
}

export function MethodologyEditor({ methodologyId }: MethodologyEditorProps) {
  const query = useMethodology(methodologyId);
  const saveMutation = useSaveMethodology(methodologyId);
  const queryClient = useQueryClient();

  const [mode, setMode] = useState<"form" | "yaml">("yaml");
  const [draft, setDraft] = useState<Methodology | null>(null);
  const [yamlText, setYamlText] = useState<string>("");
  const [isDirty, setIsDirty] = useState(false);
  const [isYamlValid, setIsYamlValid] = useState(true);

  // Initialise draft from the server result.
  const loadedRef = useRef(false);
  useEffect(() => {
    if (query.data && !loadedRef.current) {
      loadedRef.current = true;
      setDraft(query.data);
      setYamlText(methodologyToYaml(query.data));
      setIsDirty(false);
    }
  }, [query.data]);

  // Reset when switching to a different methodology.
  useEffect(() => {
    loadedRef.current = false;
    setDraft(null);
    setYamlText("");
    setIsDirty(false);
    setIsYamlValid(true);
    setMode("yaml");
  }, [methodologyId]);

  const handleFormChange = useCallback((updated: Methodology) => {
    setDraft(updated);
    setIsDirty(true);
  }, []);

  const handleYamlChange = useCallback((text: string) => {
    setYamlText(text);
    setIsDirty(true);
  }, []);

  const handleValidationChange = useCallback((valid: boolean) => {
    setIsYamlValid(valid);
  }, []);

  const handleModeSwitch = useCallback((next: "form" | "yaml") => {
    if (isDirty) return; // guarded — "Save or discard before switching"
    setMode(next);
  }, [isDirty]);

  const handleSave = useCallback(async () => {
    if (mode === "yaml") {
      await saveMutation.mutateAsync(yamlText);
    } else if (draft) {
      await saveMutation.mutateAsync(methodologyToYaml(draft));
    }
    setIsDirty(false);
    // Refresh the draft from server after save.
    loadedRef.current = false;
    await queryClient.invalidateQueries({ queryKey: ["methodologies", methodologyId] });
  }, [mode, yamlText, draft, saveMutation, methodologyId, queryClient]);

  // ─── Loading / error states ─────────────────────────────────────────────────

  if (query.isPending) {
    return (
      <div className="phalanx-editor__loading" data-testid="editor-loading">
        Loading methodology…
      </div>
    );
  }

  if (query.isError || !draft) {
    return (
      <div className="phalanx-editor__error" role="alert" data-testid="editor-error">
        Failed to load methodology: {query.error?.message ?? "unknown error"}
      </div>
    );
  }

  const canSave = mode === "yaml" ? isYamlValid && isDirty : isDirty;
  const modeGuardMessage = isDirty
    ? "Save or discard changes before switching modes."
    : null;

  // ─── Render ─────────────────────────────────────────────────────────────────

  return (
    <div className="phalanx-editor" data-testid="methodology-editor" aria-label={`Editing ${draft.name}`}>
      <header className="phalanx-editor__header">
        <h2 className="phalanx-editor__title" data-testid="editor-methodology-name">
          {draft.name}
        </h2>
        <span className="phalanx-editor__family-badge" data-testid="editor-family-badge">
          {draft.family}
        </span>
      </header>

      {/* Mode toggle */}
      <div className="phalanx-editor__mode-tabs" role="tablist" aria-label="Editor mode">
        <button
          type="button"
          role="tab"
          aria-selected={mode === "form"}
          className={`phalanx-editor__tab ${mode === "form" ? "phalanx-editor__tab--active" : ""}`}
          onClick={() => handleModeSwitch("form")}
          disabled={isDirty && mode !== "form"}
          aria-disabled={isDirty && mode !== "form"}
          title={modeGuardMessage ?? undefined}
          data-testid="tab-form"
        >
          Form
        </button>
        <button
          type="button"
          role="tab"
          aria-selected={mode === "yaml"}
          className={`phalanx-editor__tab ${mode === "yaml" ? "phalanx-editor__tab--active" : ""}`}
          onClick={() => handleModeSwitch("yaml")}
          disabled={isDirty && mode !== "yaml"}
          aria-disabled={isDirty && mode !== "yaml"}
          title={modeGuardMessage ?? undefined}
          data-testid="tab-yaml"
        >
          YAML
        </button>
      </div>

      {modeGuardMessage && (
        <p className="phalanx-editor__mode-guard" role="status" aria-live="polite" data-testid="mode-guard-message">
          {modeGuardMessage}
        </p>
      )}

      {/* Editor surface */}
      <div className="phalanx-editor__body">
        {mode === "form" ? (
          <FormMode methodology={draft} onChange={handleFormChange} />
        ) : (
          <YamlMode
            methodology={draft}
            yamlText={yamlText}
            onYamlChange={handleYamlChange}
            onValidationChange={handleValidationChange}
          />
        )}
      </div>

      {/* Action bar */}
      <div className="phalanx-editor__actions">
        {saveMutation.isError && (
          <span className="phalanx-editor__save-error" role="alert" data-testid="save-error">
            Save failed: {saveMutation.error?.message}
          </span>
        )}
        {saveMutation.isSuccess && !isDirty && (
          <span className="phalanx-editor__save-ok" aria-live="polite" data-testid="save-ok">
            Saved.
          </span>
        )}
        <button
          type="button"
          className="phalanx-btn-primary"
          onClick={handleSave}
          disabled={!canSave || saveMutation.isPending}
          aria-disabled={!canSave || saveMutation.isPending}
          data-testid="save-button"
        >
          {saveMutation.isPending ? "Saving…" : "Save"}
        </button>
      </div>
    </div>
  );
}

export default MethodologyEditor;
