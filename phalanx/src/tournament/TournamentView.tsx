/**
 * Plan 02-04 — TournamentView.
 *
 * Top-level Tournament route. 2-column layout:
 *   Left:  List of seasons (cards from useSeasons()).
 *          Empty state with "Create demo season" button (throwaway UX
 *          for Phase 2 testing; Phase 4 replaces with the full wizard).
 *   Right: When a season is selected, render SeasonStateMachine +
 *          GateDecisionsLog + Top3SelectionPanel stacked.
 *
 * The "Create demo season" button calls commands.createSeason with
 * hardcoded defaults for XAUUSD + GBPJPY, 12mo IS / 3mo OOS.
 * This is intentionally throwaway — Phase 4 replaces it.
 */
import { commands } from "@/ipc/bindings";
import type { CreateSeasonRequest } from "@/ipc/bindings";
import { useQueryClient } from "@tanstack/react-query";
import { useCallback, useState } from "react";
import { GateDecisionsLog } from "./GateDecisionsLog";
import { SeasonStateMachine } from "./SeasonStateMachine";
import { Top3SelectionPanel } from "./Top3SelectionPanel";
import type { SeasonView } from "./types";
import { PHASE_LABELS } from "./types";
import { useSeasonState } from "./useSeasonState";
import { useSeasons } from "./useSeasons";

// ─── Season card ─────────────────────────────────────────────────────────────

function SeasonCard({
  season,
  selected,
  onSelect,
}: {
  season: SeasonView;
  selected: boolean;
  onSelect: (id: string) => void;
}) {
  return (
    <div
      className={`phalanx-season-card ${selected ? "phalanx-season-card--selected" : ""}`}
      role="button"
      tabIndex={0}
      aria-selected={selected}
      aria-label={`Select season ${season.name}`}
      data-testid="season-card"
      data-season-id={season.id}
      onClick={() => onSelect(season.id)}
      onKeyDown={(e) => {
        if (e.key === "Enter" || e.key === " ") {
          e.preventDefault();
          onSelect(season.id);
        }
      }}
    >
      <span className="phalanx-season-card__name">{season.name}</span>
      <span className="phalanx-season-card__phase">{PHASE_LABELS[season.current_phase]}</span>
    </div>
  );
}

// ─── Season detail panel ──────────────────────────────────────────────────────

function SeasonDetail({ seasonId }: { seasonId: string }) {
  const stateQuery = useSeasonState(seasonId);

  if (stateQuery.isPending) {
    return (
      <div data-testid="season-detail-loading" style={{ padding: "1rem", color: "#888" }}>
        Loading season…
      </div>
    );
  }

  if (stateQuery.isError || !stateQuery.data) {
    return (
      <div role="alert" style={{ padding: "1rem", color: "#ee7070" }}>
        Failed to load season: {stateQuery.error?.message ?? "unknown error"}
      </div>
    );
  }

  const { data: state } = stateQuery;

  return (
    <div className="phalanx-tournament-view__detail" data-testid="season-detail">
      <header>
        <h2
          style={{
            fontFamily: "var(--font-display, serif)",
            fontStyle: "italic",
            fontSize: "1.3rem",
            color: "var(--color-phalanx-gold, #c9a84a)",
            margin: 0,
          }}
        >
          {state.name}
        </h2>
      </header>

      <SeasonStateMachine seasonId={state.id} currentPhase={state.current_phase} />
      <GateDecisionsLog audit={state.recent_audit} />
      <Top3SelectionPanel currentPhase={state.current_phase} />
    </div>
  );
}

// ─── Main TournamentView ──────────────────────────────────────────────────────

export function TournamentView() {
  const [selectedId, setSelectedId] = useState<string | null>(null);
  const seasons = useSeasons();
  const queryClient = useQueryClient();
  const [creating, setCreating] = useState(false);
  const [createError, setCreateError] = useState<string | null>(null);

  const handleCreateDemoSeason = useCallback(async () => {
    setCreating(true);
    setCreateError(null);
    try {
      const now = new Date();
      const isEnd = new Date(now);
      isEnd.setMonth(isEnd.getMonth() + 12);
      const oosEnd = new Date(isEnd);
      oosEnd.setMonth(oosEnd.getMonth() + 3);

      const req: CreateSeasonRequest = {
        name: `Demo Season ${now.getFullYear()}-${String(now.getMonth() + 1).padStart(2, "0")}`,
        locked_symbols_json: JSON.stringify(["XAUUSD", "GBPJPY"]),
        is_window_start: now.toISOString(),
        is_window_end: isEnd.toISOString(),
        oos_window_start: isEnd.toISOString(),
        oos_window_end: oosEnd.toISOString(),
        wfo_train_months: 12,
        wfo_test_months: 3,
        wfo_step_months: 3,
        free_parameter_cap: 5,
        modelling_quality_floor_pct: 90.0,
      };

      const res = await commands.createSeason(req);
      if (res.status === "error") throw new Error(String(res.error));

      await queryClient.invalidateQueries({ queryKey: ["seasons"] });
      setSelectedId(res.data);
    } catch (e) {
      setCreateError(String(e));
    } finally {
      setCreating(false);
    }
  }, [queryClient]);

  const seasonList = seasons.data ?? [];
  const hasSeasons = seasonList.length > 0;

  return (
    <div className="phalanx-tournament-view" data-testid="tournament-view">
      {/* Left panel — season list */}
      <aside className="phalanx-tournament-view__list" aria-label="Season list">
        <div className="phalanx-toolbar">
          <span className="phalanx-toolbar__title">Tournament</span>
        </div>

        {seasons.isPending && (
          <div style={{ padding: "1rem", color: "#888", fontSize: "0.85rem" }}>
            Loading seasons…
          </div>
        )}

        {seasons.isError && (
          <div role="alert" style={{ padding: "1rem", color: "#ee7070", fontSize: "0.85rem" }}>
            {seasons.error?.message}
          </div>
        )}

        {hasSeasons && (
          <div className="phalanx-tournament-view__list-items" role="list" aria-label="Seasons">
            {seasonList.map((s) => (
              <SeasonCard
                key={s.id}
                season={s}
                selected={selectedId === s.id}
                onSelect={setSelectedId}
              />
            ))}
          </div>
        )}
      </aside>

      {/* Right panel — season detail or empty state */}
      <main className="phalanx-tournament-view__detail" aria-label="Season detail">
        {selectedId ? (
          <SeasonDetail seasonId={selectedId} />
        ) : (
          <div className="phalanx-tournament-view__empty-state" data-testid="tournament-empty-state">
            <p>
              {hasSeasons
                ? "Select a season from the list."
                : "No tournament seasons yet. Phase 4 wires the 'Start Season' wizard."}
            </p>
            {/* Demo season creation button — throwaway UX for Phase 2 testing. */}
            <button
              type="button"
              className="phalanx-btn-secondary"
              onClick={handleCreateDemoSeason}
              disabled={creating}
              aria-disabled={creating}
              data-testid="create-demo-season-btn"
            >
              {creating ? "Creating…" : "Create demo season"}
            </button>
            {createError && (
              <p role="alert" style={{ color: "#ee7070", fontSize: "0.8rem", margin: "0.5rem 0" }}>
                {createError}
              </p>
            )}
          </div>
        )}
      </main>
    </div>
  );
}

export default TournamentView;
