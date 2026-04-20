/**
 * Plan 02-04 — YamlMode.
 *
 * Monaco YAML editor wrapper. Configures monaco-yaml's schema-driven
 * autocomplete on mount (idempotent via setupMonacoYaml()) and debounces
 * live validation through validateMethodologyText (Plan 02-01).
 *
 * IMPORTANT: The `path` prop MUST end in `.v1.yaml` so that monaco-yaml's
 * fileMatch rule fires and the schema autocomplete + diagnostics activate.
 *
 * Error display: when the debounced validate call returns status:'invalid',
 * a red error box is shown below the editor with the server-formatted error
 * string. The parent's Save button reads the same validation state.
 */
import Editor from "@monaco-editor/react";
import { useEffect } from "react";
import { setupMonacoYaml } from "./monacoSetup";
import type { Methodology } from "./types";
import { useValidateMethodologyText } from "./useSaveMethodology";

export interface YamlModeProps {
  methodology: Methodology;
  yamlText: string;
  onYamlChange: (text: string) => void;
  /** The parent reads this to decide if the Save button is enabled. */
  onValidationChange: (isValid: boolean) => void;
}

export function YamlMode({ methodology, yamlText, onYamlChange, onValidationChange }: YamlModeProps) {
  const { state, validate } = useValidateMethodologyText();

  // Run setupMonacoYaml once on first render.
  useEffect(() => {
    setupMonacoYaml();
  }, []);

  // Notify parent whenever validation state transitions.
  useEffect(() => {
    onValidationChange(state.status === "valid" || state.status === "idle");
  }, [state, onValidationChange]);

  function handleChange(value: string | undefined) {
    const text = value ?? "";
    onYamlChange(text);
    validate(text);
  }

  return (
    <div className="phalanx-yaml-mode" data-testid="yaml-mode">
      <Editor
        height="480px"
        language="yaml"
        // path must match the fileMatch pattern configured in monacoSetup.ts
        path={`${methodology.id}.v1.yaml`}
        value={yamlText}
        onChange={handleChange}
        theme="vs-dark"
        options={{
          minimap: { enabled: false },
          fontSize: 13,
          lineNumbers: "on",
          wordWrap: "on",
          scrollBeyondLastLine: false,
          automaticLayout: true,
          fontFamily: "ui-monospace, 'Cascadia Code', 'Fira Code', monospace",
        }}
      />

      {state.status === "validating" && (
        <p className="phalanx-yaml-mode__status phalanx-yaml-mode__status--validating" aria-live="polite">
          Validating…
        </p>
      )}

      {state.status === "valid" && (
        <p className="phalanx-yaml-mode__status phalanx-yaml-mode__status--valid" aria-live="polite">
          Schema valid
        </p>
      )}

      {state.status === "invalid" && (
        <div className="phalanx-yaml-mode__error" role="alert" aria-live="assertive" data-testid="yaml-validation-error">
          <span className="phalanx-yaml-mode__error-title">Validation error</span>
          <pre className="phalanx-yaml-mode__error-body">{state.error}</pre>
        </div>
      )}
    </div>
  );
}

export default YamlMode;
