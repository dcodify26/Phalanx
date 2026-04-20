import { type Mt4InstallCandidate, commands } from "@/ipc/bindings";
import { open as openDialog } from "@tauri-apps/plugin-dialog";
/**
 * Plan 05 — Mt4PathWizard (ONBOARD-01).
 *
 * On mount, calls `scan_mt4_installs` and renders detected installs as
 * cards. Each card shows the install root, broker label (if parsed
 * from `accounts.ini Server=` or `origin.txt`), the three discovered
 * paths (terminal.exe / Experts / tester/files), and a "Confirm this
 * install" button.
 *
 * The manual file-picker fallback is ALWAYS present — RESEARCH §4.3
 * + CONTEXT.md require this for non-standard installs (e.g.
 * `D:/Trading/MT4/`). It opens a directory picker via
 * `@tauri-apps/plugin-dialog`, then asks the backend to inspect the
 * picked path through `inspect_mt4_path`.
 *
 * On confirm, calls `confirm_mt4_paths` which validates strictly,
 * extends the runtime FS scope, persists, and advances the step.
 */
import { useEffect, useState } from "react";
import { useRefetchOnboarding } from "./useOnboardingStatus";

export function Mt4PathWizard() {
  const [candidates, setCandidates] = useState<Mt4InstallCandidate[] | null>(null);
  const [scanError, setScanError] = useState<string | null>(null);
  const [confirmingRoot, setConfirmingRoot] = useState<string | null>(null);
  const [confirmError, setConfirmError] = useState<{ root: string; message: string } | null>(null);
  const refetch = useRefetchOnboarding();

  useEffect(() => {
    let cancelled = false;
    void (async () => {
      const res = await commands.scanMt4Installs();
      if (cancelled) return;
      if (res.status === "ok") {
        setCandidates(res.data);
      } else {
        setScanError(String(res.error));
        setCandidates([]);
      }
    })();
    return () => {
      cancelled = true;
    };
  }, []);

  async function handleConfirm(candidate: Mt4InstallCandidate) {
    setConfirmingRoot(candidate.root);
    setConfirmError(null);
    const res = await commands.confirmMt4Paths(candidate);
    if (res.status === "error") {
      setConfirmError({ root: candidate.root, message: String(res.error) });
      setConfirmingRoot(null);
      return;
    }
    await refetch();
  }

  async function handleManualPick() {
    setConfirmError(null);
    const picked = await openDialog({
      directory: true,
      multiple: false,
      title: "Select your MT4 install directory",
    });
    if (!picked || typeof picked !== "string") return;
    const inspectRes = await commands.inspectMt4Path(picked);
    if (inspectRes.status === "error") {
      setConfirmError({ root: picked, message: String(inspectRes.error) });
      return;
    }
    const next = [inspectRes.data, ...(candidates ?? [])];
    setCandidates(next);
  }

  return (
    <div className="flex h-full flex-col p-8" data-testid="mt4-path-wizard">
      <header className="mb-6">
        <h2 className="font-display text-2xl text-[color:var(--color-phalanx-gold)] italic">
          MetaTrader 4 install
        </h2>
        <p className="mt-2 max-w-2xl text-neutral-400 text-sm leading-relaxed">
          Phalanx never auto-detects your MT4 install — you confirm so we never write to the wrong
          folder. Pick one of the candidates below or browse to a custom location.
        </p>
      </header>
      {candidates === null && (
        <p className="text-neutral-500 text-sm">Scanning known locations...</p>
      )}
      {candidates !== null && candidates.length === 0 && (
        <p className="mb-4 text-neutral-400 text-sm" data-testid="mt4-no-candidates">
          No MT4 install detected at the standard locations. Use the manual picker below.
        </p>
      )}
      {scanError && (
        <p className="mb-4 text-red-400 text-sm" data-testid="mt4-scan-error">
          Scan failed: {scanError}
        </p>
      )}
      <ul className="mb-6 flex flex-col gap-3">
        {(candidates ?? []).map((c) => (
          <li
            key={c.root}
            className="rounded border border-neutral-800 bg-neutral-900/60 p-4"
            data-testid="mt4-candidate-card"
          >
            <div className="mb-2 flex items-baseline justify-between gap-3">
              <p className="font-medium text-neutral-200 text-sm">
                {c.brokerLabel ?? "Unknown broker"}
              </p>
              <code className="text-neutral-500 text-xs">{c.root}</code>
            </div>
            <dl className="mb-3 grid grid-cols-[max-content_1fr] gap-x-3 gap-y-1 text-xs">
              <dt className="text-neutral-500">terminal.exe</dt>
              <dd className={c.terminalExe ? "text-neutral-300" : "text-red-400"}>
                {c.terminalExe ?? "missing"}
              </dd>
              <dt className="text-neutral-500">Experts/</dt>
              <dd className={c.expertsDir ? "text-neutral-300" : "text-red-400"}>
                {c.expertsDir ?? "missing"}
              </dd>
              <dt className="text-neutral-500">tester/files/</dt>
              <dd className={c.testerFilesDir ? "text-neutral-300" : "text-red-400"}>
                {c.testerFilesDir ?? "missing"}
              </dd>
            </dl>
            {confirmError?.root === c.root && (
              <p className="mb-2 text-red-400 text-xs" data-testid="mt4-confirm-error">
                {confirmError.message}
              </p>
            )}
            <button
              type="button"
              onClick={() => void handleConfirm(c)}
              disabled={confirmingRoot === c.root}
              className="rounded border border-[color:var(--color-phalanx-gold)]/40 px-4 py-1.5 text-[color:var(--color-phalanx-gold)] text-xs transition-colors hover:bg-[color:var(--color-phalanx-gold)]/10 disabled:opacity-50"
            >
              {confirmingRoot === c.root ? "Confirming..." : "Confirm this install"}
            </button>
          </li>
        ))}
      </ul>
      <button
        type="button"
        onClick={() => void handleManualPick()}
        className="self-start rounded border border-neutral-700 px-4 py-2 text-neutral-300 text-sm transition-colors hover:bg-neutral-800"
        data-testid="mt4-manual-picker"
      >
        Browse to a custom location...
      </button>
    </div>
  );
}
