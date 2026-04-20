// Plan 05 — strict server-authoritative onboarding wizard.
//
// Plan 01 shipped a placeholder shell with a Ping button; Plan 05
// replaces it with the OnboardingRouter, which routes every render
// off the Rust-side `app_settings.onboarding_step` column and refuses
// to mount `<MainAppShell />` until `commands.enterMainApp()` resolves
// Ok.
//
// QueryClient is wired here at the root so every onboarding screen
// shares the same cache. Refetches are triggered by per-step
// mutations via `useRefetchOnboarding`.
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { Titlebar } from "./components/Titlebar";
import { OnboardingRouter } from "./onboarding/OnboardingRouter";

// Singleton QueryClient — `staleTime: 0` on the onboarding query
// itself overrides this default so router decisions are always fresh.
const queryClient = new QueryClient({
  defaultOptions: {
    queries: {
      retry: 1,
      staleTime: 30_000,
    },
  },
});

export default function App() {
  return (
    <QueryClientProvider client={queryClient}>
      <div className="flex min-h-screen flex-col bg-neutral-950 text-neutral-200">
        <Titlebar />
        <OnboardingRouter />
      </div>
    </QueryClientProvider>
  );
}
