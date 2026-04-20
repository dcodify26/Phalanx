/**
 * Plan 01-04 — DropZone.
 *
 * Two ingest entry points:
 *   1. OS-level drag-drop via `getCurrentWebview().onDragDropEvent`.
 *      HTML5 drag-drop is sandboxed and gives no real path; only the
 *      Tauri webview API delivers real OS file paths.
 *   2. File-picker fallback via `@tauri-apps/plugin-dialog`'s `open()`.
 *
 * Both paths filter to .htm / .html. The dropped/picked path is handed
 * to `onIngestStart(path)`; the parent owns the actual mutation.
 */
import { getCurrentWebview } from "@tauri-apps/api/webview";
import { open as openDialog } from "@tauri-apps/plugin-dialog";
import { useEffect, useState } from "react";

export interface DropZoneProps {
  onIngestStart: (filePath: string) => void;
  /** When true, render as a thin secondary affordance (used when reports already exist). */
  compact?: boolean;
}

const HTM_EXTENSIONS = [".htm", ".html"];

function isHtmPath(path: string): boolean {
  const lower = path.toLowerCase();
  return HTM_EXTENSIONS.some((ext) => lower.endsWith(ext));
}

export function DropZone({ onIngestStart, compact = false }: DropZoneProps) {
  const [hovering, setHovering] = useState(false);
  const [pickerError, setPickerError] = useState<string | null>(null);

  useEffect(() => {
    let unlisten: (() => void) | undefined;
    let cancelled = false;
    void (async () => {
      try {
        const webview = getCurrentWebview();
        unlisten = await webview.onDragDropEvent((event) => {
          if (cancelled) return;
          const payload = event.payload as
            | { type: "over" }
            | { type: "leave" }
            | { type: "drop"; paths: string[] }
            | { type: "enter"; paths: string[] };
          if (payload.type === "over" || payload.type === "enter") {
            setHovering(true);
            return;
          }
          if (payload.type === "leave") {
            setHovering(false);
            return;
          }
          if (payload.type === "drop") {
            setHovering(false);
            const htm = (payload.paths ?? []).find(isHtmPath);
            if (htm) {
              onIngestStart(htm);
            }
          }
        });
      } catch {
        // No-op outside Tauri context (vitest env). The file picker
        // fallback still works because plugin-dialog is mocked.
      }
    })();
    return () => {
      cancelled = true;
      unlisten?.();
    };
  }, [onIngestStart]);

  async function handlePick() {
    setPickerError(null);
    try {
      const picked = await openDialog({
        multiple: false,
        directory: false,
        filters: [{ name: "MT4 Strategy Tester Report", extensions: ["htm", "html"] }],
      });
      if (typeof picked === "string" && isHtmPath(picked)) {
        onIngestStart(picked);
      } else if (typeof picked === "string") {
        setPickerError("Phalanx only ingests .htm / .html reports.");
      }
    } catch (err) {
      setPickerError(err instanceof Error ? err.message : String(err));
    }
  }

  if (compact) {
    return (
      <div
        className={`phalanx-drop-zone phalanx-drop-zone--compact ${
          hovering ? "phalanx-drop-zone--hover" : ""
        }`}
        data-testid="drop-zone"
        data-hovering={hovering ? "true" : "false"}
      >
        <span className="text-neutral-500 text-xs italic">
          Drop another .htm to ingest, or
        </span>
        <button
          type="button"
          onClick={() => void handlePick()}
          className="phalanx-btn-secondary"
          data-testid="drop-zone-pick"
        >
          Open Report
        </button>
        {pickerError && (
          <span className="text-red-400 text-xs" data-testid="drop-zone-picker-error">
            {pickerError}
          </span>
        )}
      </div>
    );
  }

  return (
    <div
      className={`phalanx-drop-zone ${hovering ? "phalanx-drop-zone--hover" : ""}`}
      data-testid="drop-zone"
      data-hovering={hovering ? "true" : "false"}
    >
      <h2 className="font-display text-2xl text-[color:var(--color-phalanx-gold)] italic tracking-wide">
        Drop a Strategy Tester report
      </h2>
      <p className="max-w-xl text-center text-neutral-400 text-sm leading-relaxed">
        Drag any MT4 <code className="text-neutral-300">.htm</code> backtest report onto this
        window, or pick one from disk. Phalanx parses it on the spot.
      </p>
      <button
        type="button"
        onClick={() => void handlePick()}
        className="phalanx-btn-primary"
        data-testid="drop-zone-pick"
      >
        Open Report
      </button>
      {pickerError && (
        <p className="text-red-400 text-xs" data-testid="drop-zone-picker-error">
          {pickerError}
        </p>
      )}
    </div>
  );
}

export default DropZone;
