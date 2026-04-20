import { type OnboardingState, commands } from "@/ipc/bindings";
/**
 * Plan 05 — server-authoritative onboarding state hook.
 *
 * Wraps `commands.getOnboardingState()` in a TanStack Query so every
 * onboarding component reads the same source of truth. Refetches:
 *   - on window focus (the user might have completed a step in another window)
 *   - on demand via `refetch()` after a mutation (advance step, ack, ...)
 *
 * The Rust `app_settings` row is the canonical state machine — never
 * cache anything onboarding-related in Zustand or localStorage. The
 * frontend's job is to render whatever the backend reports.
 */
import { useQuery, useQueryClient } from "@tanstack/react-query";

export const ONBOARDING_QUERY_KEY = ["onboarding-state"] as const;

/**
 * Hook returning the current onboarding state. `state` is `undefined`
 * during the initial fetch; `isLoading` covers that gap. Errors during
 * the fetch are exposed as `error` — the router renders a tiny error
 * surface rather than blanking the screen.
 */
export function useOnboardingStatus() {
  return useQuery<OnboardingState, Error>({
    queryKey: ONBOARDING_QUERY_KEY,
    queryFn: async () => {
      const res = await commands.getOnboardingState();
      if (res.status === "error") {
        throw new Error(String(res.error));
      }
      return res.data;
    },
    refetchOnWindowFocus: true,
    // Refetch on mount so the very first render shows the latest state
    // (no cached "complete" state surviving an onboarding reset).
    staleTime: 0,
  });
}

/** Imperative refetch helper — call after every step-advance mutation. */
export function useRefetchOnboarding() {
  const queryClient = useQueryClient();
  return () => queryClient.invalidateQueries({ queryKey: ONBOARDING_QUERY_KEY });
}
