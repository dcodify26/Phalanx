import { type DemoBroker, commands } from "@/ipc/bindings";
/**
 * Plan 05 — DemoBrokerEnrollment (ONBOARD-03 + COMPL-03 belt-and-braces).
 *
 * Displays the THREE cross-check sources Phalanx will use:
 *   1. accounts.ini Server=          (Phase 0 enforces this)
 *   2. ACCOUNT_TRADE_MODE via file bridge   (Phase 5)
 *   3. Broker-name pattern dictionary       (Phase 5)
 *
 * Phase 0 enforces only #1 — substring match against the demo
 * dictionary in `commands::onboarding::DEMO_DICT`. The other two are
 * labelled honestly: "Will be verified at first forward-test attempt".
 *
 * On submit, calls `confirm_demo_broker`. Backend rejects live-pattern
 * Server names with `AppError::Mt4PathInvalid(reason)`; we surface the
 * reason inline.
 */
import { useState } from "react";
import { useRefetchOnboarding } from "./useOnboardingStatus";

export function DemoBrokerEnrollment() {
  const [accountId, setAccountId] = useState("");
  const [server, setServer] = useState("");
  const [submitting, setSubmitting] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const refetch = useRefetchOnboarding();

  async function handleSubmit(e: React.FormEvent) {
    e.preventDefault();
    if (!accountId.trim() || !server.trim()) {
      setError("Both account ID and server are required.");
      return;
    }
    setSubmitting(true);
    setError(null);
    const broker: DemoBroker = {
      account_id: accountId.trim(),
      server: server.trim(),
    };
    const res = await commands.confirmDemoBroker(broker);
    if (res.status === "error") {
      // Backend's `looks_like_demo` rejection arrives as
      // `Mt4PathInvalid: Server '...' does not appear to be a demo broker.`
      setError(String(res.error));
      setSubmitting(false);
      return;
    }
    await refetch();
  }

  return (
    <div className="flex h-full flex-col p-8" data-testid="demo-broker-enrollment">
      <header className="mb-6">
        <h2 className="font-display text-2xl text-[color:var(--color-phalanx-gold)] italic">
          Demo broker enrolment
        </h2>
        <p className="mt-2 max-w-2xl text-neutral-400 text-sm leading-relaxed">
          Phalanx supports demo accounts only. We verify your account isn't a live broker through
          THREE cross-checks; only the first is enforced today (Phase 0). The other two run when you
          first attempt a forward-test.
        </p>
      </header>

      <ul className="mb-6 grid max-w-2xl gap-3">
        <li className="rounded border border-[color:var(--color-phalanx-gold)]/30 bg-[color:var(--color-phalanx-gold)]/5 p-3">
          <p className="font-medium text-[color:var(--color-phalanx-gold)] text-sm">
            1. accounts.ini Server=
          </p>
          <p className="mt-1 text-neutral-400 text-xs">
            Active now. Phalanx checks the server name you enter below against its demo-broker
            dictionary.
          </p>
        </li>
        <li className="rounded border border-neutral-800 bg-neutral-900/40 p-3">
          <p className="font-medium text-neutral-300 text-sm">
            2. ACCOUNT_TRADE_MODE via file bridge
          </p>
          <p className="mt-1 text-neutral-500 text-xs italic">
            Will be verified at first forward-test attempt (Phase 5).
          </p>
        </li>
        <li className="rounded border border-neutral-800 bg-neutral-900/40 p-3">
          <p className="font-medium text-neutral-300 text-sm">3. Broker-name pattern dictionary</p>
          <p className="mt-1 text-neutral-500 text-xs italic">
            Will be verified at first forward-test attempt (Phase 5).
          </p>
        </li>
      </ul>

      <form onSubmit={(e) => void handleSubmit(e)} className="flex max-w-md flex-col gap-3">
        <label className="flex flex-col gap-1">
          <span className="text-neutral-300 text-xs uppercase tracking-wide">
            MT4 account number
          </span>
          <input
            type="text"
            value={accountId}
            onChange={(e) => setAccountId(e.target.value)}
            placeholder="52731234"
            className="rounded border border-neutral-700 bg-neutral-900 px-3 py-2 text-neutral-100 text-sm focus:border-[color:var(--color-phalanx-gold)]/60 focus:outline-none"
            data-testid="demo-broker-account-id"
            disabled={submitting}
          />
        </label>
        <label className="flex flex-col gap-1">
          <span className="text-neutral-300 text-xs uppercase tracking-wide">MT4 server name</span>
          <input
            type="text"
            value={server}
            onChange={(e) => setServer(e.target.value)}
            placeholder="ICMarkets-Demo"
            className="rounded border border-neutral-700 bg-neutral-900 px-3 py-2 text-neutral-100 text-sm focus:border-[color:var(--color-phalanx-gold)]/60 focus:outline-none"
            data-testid="demo-broker-server"
            disabled={submitting}
          />
        </label>
        {error && (
          <p className="text-red-400 text-sm" data-testid="demo-broker-error">
            {error}
          </p>
        )}
        <button
          type="submit"
          disabled={submitting}
          className="self-start rounded border border-[color:var(--color-phalanx-gold)]/50 bg-[color:var(--color-phalanx-gold)]/10 px-5 py-2 text-[color:var(--color-phalanx-gold)] text-sm transition-colors hover:bg-[color:var(--color-phalanx-gold)]/20 disabled:cursor-not-allowed disabled:opacity-40"
          data-testid="demo-broker-submit"
        >
          {submitting ? "Verifying..." : "Confirm demo broker"}
        </button>
      </form>
    </div>
  );
}
