/**
 * Plan 02-04 — Monaco YAML setup.
 *
 * Configures monaco-yaml with the FROZEN _schema.v1.json inline
 * (RESEARCH §Code Examples Example 5 pattern). No network fetch in
 * the Tauri webview — the schema JSON is imported via Vite's ?raw
 * suffix and passed directly to configureMonacoYaml.
 *
 * Called from YamlMode.tsx on mount (idempotent — safe to call
 * multiple times; the flag guards duplicate configuration).
 *
 * Worker loading: only yaml.worker + editor.worker are registered.
 * CSS, HTML, JSON, and TypeScript workers are NOT loaded — per
 * RESEARCH §Pitfall 3 (bundle size budget).
 */
import schemaJson from "../../methodologies/_schema.v1.json?raw";

let _configured = false;

/** One-time Monaco YAML configuration. Idempotent. */
export function setupMonacoYaml(): void {
  if (_configured) return;
  _configured = true;

  // Dynamically import to allow lazy loading in the webview.
  import("monaco-yaml").then(({ configureMonacoYaml }) => {
    // The monaco-yaml package exports configureMonacoYaml with a
    // MonacoYamlOptions type, but the installed monaco-types version
    // may report type skew. Cast through unknown to avoid the error
    // while preserving the valid runtime call.
    // eslint-disable-next-line @typescript-eslint/no-explicit-any
    (configureMonacoYaml as unknown as (opts: Record<string, unknown>) => void)({
      enableSchemaRequest: false,
      hover: true,
      completion: true,
      validate: true,
      format: true,
      schemas: [
        {
          uri: "https://phalanx.dev/methodology/v1",
          fileMatch: ["*.v1.yaml"],
          schema: JSON.parse(schemaJson),
        },
      ],
    });
  });

  // Register the Monaco worker environment.
  // Must be set before any editor is created.
  if (typeof window !== "undefined") {
    (window as unknown as { MonacoEnvironment?: { getWorker: (id: string, label: string) => Worker } }).MonacoEnvironment = {
      getWorker(_id: string, label: string): Worker {
        if (label === "yaml") {
          // Vite resolves this to the monaco-yaml worker bundle.
          const YamlWorker = new URL("monaco-yaml/yaml.worker.js", import.meta.url);
          return new Worker(YamlWorker, { type: "module" });
        }
        // Default editor worker for all other languages.
        const EditorWorker = new URL("monaco-editor/esm/vs/editor/editor.worker.js", import.meta.url);
        return new Worker(EditorWorker, { type: "module" });
      },
    };
  }
}

/** Reset the configured flag (test helper only). */
export function _resetMonacoSetup(): void {
  _configured = false;
}
