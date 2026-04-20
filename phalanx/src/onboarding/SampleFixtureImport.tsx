import { commands } from "@/ipc/bindings";
/**
 * Plan 05 — SampleFixtureImport (ONBOARD-05).
 *
 * Single button: imports the bundled `.htm` sample fixture so the user
 * lands in a populated Lab placeholder immediately. The Phase 0 backend
 * is a placeholder (writes one hardcoded row keyed by SHA-256 hash);
 * Phase 1 INGEST replaces it with the real MT4 .htm parser.
 *
 * On success, the router auto-advances to `complete` and renders
 * `<MainAppShell />`.
 */
import { useState } from "react";
import { useRefetchOnboarding } from "./useOnboardingStatus";

export function SampleFixtureImport() {
  const [importing, setImporting] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const refetch = useRefetchOnboarding();

  async function handleImport() {
    setImporting(true);
    setError(null);
    const res = await commands.importSampleFixture();
    if (res.status === "error") {
      setError(String(res.error));
      setImporting(false);
      return;
    }
    await refetch();
  }

  return (
    <div className="flex h-full flex-col p-8" data-testid="sample-fixture-import">
      <header className="mb-6">
        <h2 className="font-display text-2xl text-[color:var(--color-phalanx-gold)] italic">
          Sample backtest
        </h2>
        <p className="mt-2 max-w-2xl text-neutral-400 text-sm leading-relaxed">
          To finish setup, Phalanx imports a bundled MT4 Strategy Tester report so you can see the
          full pipeline before running your own. One click and you land in the Lab.
        </p>
        <p className="mt-2 max-w-2xl text-neutral-500 text-xs italic">
          Phase 0 placeholder: this writes a single audit row keyed by the fixture hash. Phase 1
          will run the real MT4 parser on the same file.
        </p>
      </header>
      {error && (
        <p className="mb-3 text-red-400 text-sm" data-testid="sample-fixture-error">
          {error}
        </p>
      )}
      <button
        type="button"
        onClick={() => void handleImport()}
        disabled={importing}
        className="self-start rounded border border-[color:var(--color-phalanx-gold)]/50 bg-[color:var(--color-phalanx-gold)]/10 px-5 py-2 text-[color:var(--color-phalanx-gold)] text-sm transition-colors hover:bg-[color:var(--color-phalanx-gold)]/20 disabled:cursor-not-allowed disabled:opacity-40"
        data-testid="sample-fixture-import-button"
      >
        {importing ? "Importing..." : "Import bundled sample backtest"}
      </button>
    </div>
  );
}
