/**
 * Plan 02-04 — FormMode.
 *
 * In-house renderer per RESEARCH §Pattern 6. Reads the FROZEN
 * _schema.v1.json and renders one typed input per property.
 *
 * Field rendering logic (per schema property type):
 *   - type:string + enum  → <select>
 *   - type:string         → <input type="text">
 *   - type:number/integer → <input type="number"> with min/max if present
 *   - type:boolean        → <input type="checkbox">
 *   - type:array of str   → comma-separated text input
 *   - type:array of obj   → nested repeating form (add/remove rows)
 *                           bounded at depth 2 per schema max depth
 *
 * Props:
 *   - methodology: current Methodology draft
 *   - onChange: called with the updated Methodology on any field change
 *
 * DELIBERATE LIMITATION: FormMode renders the top-level Methodology
 * fields directly. Nested array items (parameters[], citations[]) get
 * an add/remove UI with a small inner renderer. This is intentionally
 * simple for v1; a richer form renderer is Phase 4 work.
 *
 * Anti-pattern avoided: @rjsf/core is NOT used (per RESEARCH anti-
 * patterns). This renderer is ~130 lines and handles the known fixed
 * schema rather than a generic JSON Schema engine.
 */
import schemaRaw from "../../methodologies/_schema.v1.json?raw";
import type { Citation, Family, Methodology, Parameter, Timeframe } from "./types";

// Parse the schema once.
const schema = JSON.parse(schemaRaw) as {
  properties: Record<string, {
    type?: string | string[];
    enum?: string[];
    items?: { type?: string; enum?: string[]; required?: string[]; properties?: Record<string, unknown> };
    minLength?: number;
    maxLength?: number;
    minimum?: number;
    maximum?: number;
  }>;
  required?: string[];
};

const FAMILIES: Family[] = [
  "smc", "ict", "snr-mtf-tl", "wyckoff", "donchian",
  "bollinger-mr", "ema-ribbon", "harmonic", "stat-arb", "engulfing", "gap-go",
];

const TIMEFRAMES: Timeframe[] = ["M1", "M5", "M15", "M30", "H1", "H4", "D1", "W1", "MN1"];

// ─── Field components ────────────────────────────────────────────────────────

function FieldLabel({ name, required }: { name: string; required: boolean }) {
  return (
    <label className="phalanx-form__label">
      {name}
      {required && <span className="phalanx-form__required" aria-hidden>*</span>}
    </label>
  );
}

// Simple text input
function TextField({
  name, value, onChange, required, minLength, maxLength,
}: {
  name: string; value: string; onChange: (v: string) => void; required: boolean;
  minLength?: number; maxLength?: number;
}) {
  return (
    <div className="phalanx-form__field">
      <FieldLabel name={name} required={required} />
      <input
        type="text"
        className="phalanx-form__input"
        value={value}
        onChange={(e) => onChange(e.target.value)}
        required={required}
        minLength={minLength}
        maxLength={maxLength}
        aria-label={name}
      />
    </div>
  );
}

// Select for enum fields
function SelectField({
  name, value, options, onChange, required,
}: {
  name: string; value: string; options: string[]; onChange: (v: string) => void; required: boolean;
}) {
  return (
    <div className="phalanx-form__field">
      <FieldLabel name={name} required={required} />
      <select
        className="phalanx-form__select"
        value={value}
        onChange={(e) => onChange(e.target.value)}
        required={required}
        aria-label={name}
      >
        {options.map((opt) => (
          <option key={opt} value={opt}>{opt}</option>
        ))}
      </select>
    </div>
  );
}

// Comma-separated array input (for simple string arrays)
function ArrayTextField({
  name, value, onChange, required,
}: {
  name: string; value: string[]; onChange: (v: string[]) => void; required: boolean;
}) {
  return (
    <div className="phalanx-form__field">
      <FieldLabel name={name} required={required} />
      <input
        type="text"
        className="phalanx-form__input"
        value={value.join(", ")}
        onChange={(e) => {
          const parts = e.target.value.split(",").map((s) => s.trim()).filter(Boolean);
          onChange(parts);
        }}
        placeholder="Comma-separated values"
        aria-label={`${name} (comma-separated)`}
      />
    </div>
  );
}

// Parameter rows editor
function ParametersEditor({
  parameters, onChange,
}: {
  parameters: Parameter[]; onChange: (p: Parameter[]) => void;
}) {
  function updateParam(idx: number, field: keyof Parameter, val: unknown) {
    const updated = parameters.map((p, i) => i === idx ? { ...p, [field]: val } : p);
    onChange(updated);
  }

  function addParam() {
    onChange([...parameters, { name: "new_param", kind: "int", default: "0" }]);
  }

  function removeParam(idx: number) {
    onChange(parameters.filter((_, i) => i !== idx));
  }

  return (
    <div className="phalanx-form__field">
      <FieldLabel name="parameters" required={false} />
      {parameters.map((p, idx) => (
        <div key={`param-${idx}`} className="phalanx-form__nested-row" data-testid="param-row">
          <input
            type="text"
            className="phalanx-form__input phalanx-form__input--sm"
            value={p.name}
            onChange={(e) => updateParam(idx, "name", e.target.value)}
            placeholder="name"
            aria-label={`parameter ${idx} name`}
          />
          <select
            className="phalanx-form__select phalanx-form__select--sm"
            value={p.kind}
            onChange={(e) => updateParam(idx, "kind", e.target.value)}
            aria-label={`parameter ${idx} kind`}
          >
            {["int", "float", "bool", "enum"].map((k) => (
              <option key={k} value={k}>{k}</option>
            ))}
          </select>
          <input
            type="text"
            className="phalanx-form__input phalanx-form__input--sm"
            value={String(p.default ?? "")}
            onChange={(e) => updateParam(idx, "default", e.target.value)}
            placeholder="default"
            aria-label={`parameter ${idx} default`}
          />
          {(p.kind === "int" || p.kind === "float") && (
            <>
              <input
                type="number"
                className="phalanx-form__input phalanx-form__input--xs"
                value={p.min ?? ""}
                onChange={(e) => updateParam(idx, "min", e.target.value === "" ? null : Number(e.target.value))}
                placeholder="min"
                aria-label={`parameter ${idx} min`}
              />
              <input
                type="number"
                className="phalanx-form__input phalanx-form__input--xs"
                value={p.max ?? ""}
                onChange={(e) => updateParam(idx, "max", e.target.value === "" ? null : Number(e.target.value))}
                placeholder="max"
                aria-label={`parameter ${idx} max`}
              />
            </>
          )}
          <button
            type="button"
            className="phalanx-form__remove-btn"
            onClick={() => removeParam(idx)}
            aria-label={`remove parameter ${idx}`}
          >
            &times;
          </button>
        </div>
      ))}
      <button type="button" className="phalanx-btn-secondary" onClick={addParam} aria-label="add parameter">
        + Add parameter
      </button>
    </div>
  );
}

// Citations rows editor
function CitationsEditor({
  citations, onChange,
}: {
  citations: Citation[]; onChange: (c: Citation[]) => void;
}) {
  function updateCitation(idx: number, field: keyof Citation, val: string) {
    const updated = citations.map((c, i) => i === idx ? { ...c, [field]: val } : c);
    onChange(updated);
  }

  function addCitation() {
    onChange([...citations, { title: "", url: "https://" }]);
  }

  function removeCitation(idx: number) {
    onChange(citations.filter((_, i) => i !== idx));
  }

  return (
    <div className="phalanx-form__field">
      <FieldLabel name="citations" required={true} />
      {citations.map((c, idx) => (
        <div key={`cite-${idx}`} className="phalanx-form__nested-row" data-testid="citation-row">
          <input
            type="text"
            className="phalanx-form__input"
            value={c.title}
            onChange={(e) => updateCitation(idx, "title", e.target.value)}
            placeholder="title"
            aria-label={`citation ${idx} title`}
          />
          <input
            type="url"
            className="phalanx-form__input"
            value={c.url}
            onChange={(e) => updateCitation(idx, "url", e.target.value)}
            placeholder="https://..."
            aria-label={`citation ${idx} url`}
          />
          <button
            type="button"
            className="phalanx-form__remove-btn"
            onClick={() => removeCitation(idx)}
            aria-label={`remove citation ${idx}`}
          >
            &times;
          </button>
        </div>
      ))}
      <button type="button" className="phalanx-btn-secondary" onClick={addCitation} aria-label="add citation">
        + Add citation
      </button>
    </div>
  );
}

// ─── Main FormMode component ──────────────────────────────────────────────────

export interface FormModeProps {
  methodology: Methodology;
  onChange: (updated: Methodology) => void;
}

export function FormMode({ methodology, onChange }: FormModeProps) {
  const required = new Set(schema.required ?? []);

  function update<K extends keyof Methodology>(field: K, value: Methodology[K]) {
    onChange({ ...methodology, [field]: value });
  }

  return (
    <form className="phalanx-form" aria-label="Methodology form editor" onSubmit={(e) => e.preventDefault()}>
      <TextField
        name="id"
        value={methodology.id}
        onChange={(v) => update("id", v)}
        required={required.has("id")}
      />
      <TextField
        name="name"
        value={methodology.name}
        onChange={(v) => update("name", v)}
        required={required.has("name")}
        minLength={1}
        maxLength={80}
      />
      <SelectField
        name="family"
        value={methodology.family}
        options={FAMILIES}
        onChange={(v) => update("family", v as Family)}
        required={required.has("family")}
      />
      <TextField
        name="description"
        value={methodology.description}
        onChange={(v) => update("description", v)}
        required={required.has("description")}
        minLength={1}
        maxLength={2000}
      />
      <ArrayTextField
        name="symbols"
        value={methodology.symbols}
        onChange={(v) => update("symbols", v)}
        required={required.has("symbols")}
      />
      {/* Timeframes — multi-select via checkbox list for clarity */}
      <div className="phalanx-form__field">
        <FieldLabel name="timeframes" required={required.has("timeframes")} />
        <div className="phalanx-form__checkbox-group" role="group" aria-label="timeframes">
          {TIMEFRAMES.map((tf) => (
            <label key={tf} className="phalanx-form__checkbox-label">
              <input
                type="checkbox"
                checked={methodology.timeframes.includes(tf)}
                onChange={(e) => {
                  const next = e.target.checked
                    ? [...methodology.timeframes, tf]
                    : methodology.timeframes.filter((t) => t !== tf);
                  update("timeframes", next);
                }}
                aria-label={`timeframe ${tf}`}
              />
              {tf}
            </label>
          ))}
        </div>
      </div>
      <ParametersEditor
        parameters={methodology.parameters}
        onChange={(p) => update("parameters", p)}
      />
      <TextField
        name="template"
        value={methodology.template}
        onChange={(v) => update("template", v)}
        required={required.has("template")}
      />
      <CitationsEditor
        citations={methodology.citations}
        onChange={(c) => update("citations", c)}
      />
    </form>
  );
}

export default FormMode;
