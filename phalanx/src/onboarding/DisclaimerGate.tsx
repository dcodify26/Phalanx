import { commands } from "@/ipc/bindings";
/**
 * Plan 05 — DisclaimerGate (COMPL-01 + ONBOARD-02).
 *
 * Non-skippable, full-screen modal. NO close button. NO skip button.
 * The "I acknowledge" button is disabled until the user scrolls to
 * the bottom of the disclaimer body — anti-rubber-stamp pattern. Cheap
 * insurance, not strictly required by COMPL-01.
 *
 * On click, calls `acknowledge_disclaimer` Tauri command which:
 *   1. UPDATEs app_settings.disclaimer_acknowledged_at + disclaimer_version
 *   2. Advances onboarding_step to Mt4Paths
 *   3. Writes one row to compliance_log (event_type='disclaimer_ack')
 *
 * Plan 05 router refetches state after the mutation; the next render
 * routes to Mt4PathWizard.
 */
import { useEffect, useState } from "react";
import { useRefetchOnboarding } from "./useOnboardingStatus";

export function DisclaimerGate() {
  const [text, setText] = useState<string>("");
  const [version, setVersion] = useState<number | null>(null);
  const [scrolledToBottom, setScrolledToBottom] = useState(false);
  const [submitting, setSubmitting] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const refetch = useRefetchOnboarding();

  // Fetch disclaimer text + version from backend (Plan 04's
  // include_str! source of truth — never hardcode on the frontend).
  useEffect(() => {
    let cancelled = false;
    void (async () => {
      const [textRes, verRes] = await Promise.all([
        commands.getDisclaimerText(),
        commands.getDisclaimerVersion(),
      ]);
      if (cancelled) return;
      if (textRes.status === "ok") setText(textRes.data);
      if (verRes.status === "ok") setVersion(verRes.data);
    })();
    return () => {
      cancelled = true;
    };
  }, []);

  function handleScroll(e: React.UIEvent<HTMLDivElement>) {
    const el = e.currentTarget;
    // Tolerance of 4px — flexbox + scrollbar sub-pixel rounding can
    // leave you 1-2px short of the bottom even when visually flush.
    if (el.scrollHeight - el.scrollTop - el.clientHeight < 4) {
      setScrolledToBottom(true);
    }
  }

  // If the disclaimer body is shorter than the container (no scroll
  // possible), the user has already "seen" everything — enable the button.
  function handleBodyRef(el: HTMLDivElement | null) {
    if (!el) return;
    if (el.scrollHeight <= el.clientHeight + 4) setScrolledToBottom(true);
  }

  async function handleAcknowledge() {
    setSubmitting(true);
    setError(null);
    try {
      const res = await commands.acknowledgeDisclaimer();
      if (res.status === "error") {
        setError(String(res.error));
        setSubmitting(false);
        return;
      }
      await refetch();
      // Router re-renders into the Mt4Paths step on next loop.
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e));
      setSubmitting(false);
    }
  }

  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center bg-black/85 backdrop-blur-sm"
      data-testid="disclaimer-gate"
    >
      <div className="flex w-full max-w-2xl flex-col rounded-lg border border-[color:var(--color-phalanx-gold)]/30 bg-neutral-950 p-8 shadow-2xl">
        <div className="mb-4 flex items-baseline justify-between">
          <h1 className="font-display text-3xl text-[color:var(--color-phalanx-gold)] italic tracking-wide">
            Phalanx
          </h1>
          {version !== null && <span className="text-neutral-500 text-xs">v{version}</span>}
        </div>
        <p className="mb-3 text-neutral-200 text-sm uppercase tracking-wide">Important Notice</p>
        <div
          ref={handleBodyRef}
          onScroll={handleScroll}
          className="mb-6 max-h-[50vh] overflow-y-auto whitespace-pre-wrap rounded border border-neutral-800 bg-neutral-900 p-5 text-neutral-300 text-sm leading-relaxed"
          data-testid="disclaimer-body"
        >
          {text || "Loading disclaimer text..."}
        </div>
        {error && (
          <p className="mb-3 text-red-400 text-sm" data-testid="disclaimer-error">
            {error}
          </p>
        )}
        <button
          type="button"
          onClick={() => void handleAcknowledge()}
          disabled={!scrolledToBottom || submitting || !text}
          className="self-end rounded border border-[color:var(--color-phalanx-gold)]/50 bg-[color:var(--color-phalanx-gold)]/10 px-6 py-2 font-medium text-[color:var(--color-phalanx-gold)] text-sm transition-colors hover:bg-[color:var(--color-phalanx-gold)]/20 disabled:cursor-not-allowed disabled:opacity-40"
          data-testid="disclaimer-acknowledge"
        >
          {submitting ? "Acknowledging..." : "I acknowledge"}
        </button>
        {!scrolledToBottom && text && (
          <p
            className="mt-2 self-end text-neutral-500 text-xs italic"
            data-testid="disclaimer-scroll-hint"
          >
            Scroll to the end to enable the acknowledgement.
          </p>
        )}
      </div>
    </div>
  );
}
