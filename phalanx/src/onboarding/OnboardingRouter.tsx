import { commands } from "@/ipc/bindings";
/**
 * Plan 05 — server-authoritative OnboardingRouter.
 *
 * Reads the Rust-side onboarding state via `useOnboardingStatus` and
 * routes to the matching wizard step. When `step === "complete"`, awaits
 * `commands.enterMainApp()` BEFORE rendering `<MainAppShell />` —
 * defense in depth so a frontend hack can't bypass the server's
 * disclaimer + demo-broker requirements.
 *
 * The router is the only chokepoint between the wizard and the main
 * app. The Vitest router test (`__tests__/router.test.tsx`) asserts
 * that `<MainAppShell />` does NOT render until `enter_main_app`
 * resolves Ok — that's the gate proof.
 */
import { useEffect, useState } from "react";
import { DemoBrokerEnrollment } from "./DemoBrokerEnrollment";
import { DisclaimerGate } from "./DisclaimerGate";
import { MainAppShell } from "./MainAppShell";
import { Mt4PathWizard } from "./Mt4PathWizard";
import { SampleFixtureImport } from "./SampleFixtureImport";
import { useOnboardingStatus, useRefetchOnboarding } from "./useOnboardingStatus";

export function OnboardingRouter() {
  const { data: state, isLoading, error } = useOnboardingStatus();

  if (isLoading || !state) {
    return (
      <div className="flex flex-1 items-center justify-center" data-testid="onboarding-loading">
        <p className="text-neutral-500 text-sm italic">Loading...</p>
      </div>
    );
  }
  if (error) {
    return (
      <div
        className="flex flex-1 items-center justify-center p-8 text-center"
        data-testid="onboarding-error"
      >
        <p className="text-red-400 text-sm">Failed to load onboarding state: {error.message}</p>
      </div>
    );
  }

  switch (state.step) {
    case "disclaimer":
      return <DisclaimerGate />;
    case "mt4_paths":
      return <Mt4PathWizard />;
    case "demo_broker":
      return <DemoBrokerEnrollment />;
    case "sample_fixture":
      return <SampleFixtureImport />;
    case "complete":
      return <CompleteGate />;
  }
}

/**
 * Server-authoritative chokepoint enforcement. Even if `state.step`
 * appears `complete`, we await `enter_main_app` before rendering the
 * shell. On `OnboardingIncomplete` the router invalidates the cached
 * state so the next render falls back to the matching wizard step
 * (the backend resets `onboarding_step` if a column unexpectedly went
 * NULL — though in normal operation that doesn't happen).
 *
 * The router test asserts:
 *   1. MainAppShell content does NOT render until enter_main_app resolves Ok.
 *   2. On enter_main_app failure, the router falls back to the disclaimer
 *      screen (via the refetch + the backend's authoritative state).
 */
function CompleteGate() {
  const [authorised, setAuthorised] = useState<boolean | null>(null);
  const [reason, setReason] = useState<string | null>(null);
  const refetch = useRefetchOnboarding();

  useEffect(() => {
    let cancelled = false;
    void (async () => {
      const res = await commands.enterMainApp();
      if (cancelled) return;
      if (res.status === "ok") {
        setAuthorised(true);
        return;
      }
      // OnboardingIncomplete arrives as a string from the manual
      // specta::Type impl — match the substring.
      const message = String(res.error);
      setReason(message);
      // Invalidate the cached state so the router refetches and the
      // backend's authoritative onboarding_step (re-derived from the
      // missing column) drives the next render.
      await refetch();
      if (!cancelled) setAuthorised(false);
    })();
    return () => {
      cancelled = true;
    };
  }, [refetch]);

  if (authorised === null) {
    return (
      <div
        className="flex flex-1 items-center justify-center"
        data-testid="enter-main-app-checking"
      >
        <p className="text-neutral-500 text-sm italic">Verifying...</p>
      </div>
    );
  }
  if (authorised === false) {
    // Defense in depth: even though the refetch should re-route via
    // the wizard's step, render the disclaimer screen here so that a
    // never-completing refetch still keeps the user out of the shell.
    return (
      <div className="flex flex-col" data-testid="enter-main-app-rejected">
        <DisclaimerGate />
        {reason && (
          <p className="hidden" data-testid="enter-main-app-error">
            {reason}
          </p>
        )}
      </div>
    );
  }
  return <MainAppShell />;
}
