/**
 * Plan 01-04 — ProgressIndicator.
 *
 * Subscribes to `phalanx://ingest-progress` events. Surfaces the
 * current stage + filename for files >5 MB (per CONTEXT decision).
 * Hides itself when the last event was `done` or `already_imported`,
 * or after 5s of silence.
 */
import { listen } from "@tauri-apps/api/event";
import { useEffect, useState } from "react";
import { INGEST_PROGRESS_EVENT, type IngestProgress } from "./types";

const STAGE_LABELS: Record<IngestProgress["stage"], string> = {
  reading: "Reading",
  hashing: "Hashing",
  parsing: "Parsing",
  persisting: "Persisting",
  done: "Done",
  already_imported: "Already imported",
};

function basename(p: string): string {
  const i = Math.max(p.lastIndexOf("/"), p.lastIndexOf("\\"));
  return i >= 0 ? p.slice(i + 1) : p;
}

function formatBytes(b: number): string {
  if (b < 1024) return `${b} B`;
  if (b < 1024 * 1024) return `${(b / 1024).toFixed(1)} kB`;
  return `${(b / (1024 * 1024)).toFixed(1)} MB`;
}

export function ProgressIndicator() {
  const [progress, setProgress] = useState<IngestProgress | null>(null);
  const [bytes, setBytes] = useState<number | null>(null);

  useEffect(() => {
    let unlisten: (() => void) | undefined;
    let hideTimer: ReturnType<typeof setTimeout> | null = null;
    let cancelled = false;
    void (async () => {
      try {
        unlisten = await listen<IngestProgress>(INGEST_PROGRESS_EVENT, (event) => {
          if (cancelled) return;
          const p = event.payload;
          setProgress(p);
          if (p.stage === "hashing") {
            setBytes(p.bytes);
          }
          if (p.stage === "done" || p.stage === "already_imported") {
            if (hideTimer) clearTimeout(hideTimer);
            hideTimer = setTimeout(() => {
              if (!cancelled) {
                setProgress(null);
                setBytes(null);
              }
            }, 1500);
          }
        });
      } catch {
        // outside Tauri (vitest) — no-op
      }
    })();
    return () => {
      cancelled = true;
      if (hideTimer) clearTimeout(hideTimer);
      unlisten?.();
    };
  }, []);

  if (!progress) return null;
  if (progress.stage === "done" || progress.stage === "already_imported") {
    return (
      <div className="phalanx-progress-indicator" data-testid="progress-indicator">
        <span className="text-neutral-400 text-xs">
          {progress.stage === "done" ? "Imported" : "Already imported"}: {basename(progress.file)}
        </span>
      </div>
    );
  }

  const sizeSuffix = bytes !== null && bytes > 5 * 1024 * 1024 ? ` (${formatBytes(bytes)})` : "";

  return (
    <div className="phalanx-progress-indicator" data-testid="progress-indicator">
      <span className="text-neutral-300 text-xs">
        {STAGE_LABELS[progress.stage]} {basename(progress.file)}
        {sizeSuffix}
      </span>
    </div>
  );
}

export default ProgressIndicator;
