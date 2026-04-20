/**
 * Plan 02-04 — MethodologyView.
 *
 * Top-level Methodology route. 2-column layout:
 *   Left:  List of all 8 starter methodologies (from useMethodologies())
 *          Each card shows name, family badge, id.
 *   Right: MethodologyEditor mounted for the selected methodology id.
 *          Empty state when nothing is selected.
 *
 * Keyboard navigation: the list is keyboard-accessible (Enter/Space to
 * select). Role + aria-selected on each card.
 */
import { useState } from "react";
import { MethodologyEditor } from "./MethodologyEditor";
import type { Methodology } from "./types";
import { useMethodologies } from "./useMethodologies";

function MethodologyCard({
  m,
  selected,
  onSelect,
}: {
  m: Methodology;
  selected: boolean;
  onSelect: (id: string) => void;
}) {
  return (
    <div
      className={`phalanx-method-card ${selected ? "phalanx-method-card--selected" : ""}`}
      role="button"
      tabIndex={0}
      aria-selected={selected}
      aria-label={`Edit methodology ${m.name}`}
      data-testid="methodology-card"
      data-method-id={m.id}
      onClick={() => onSelect(m.id)}
      onKeyDown={(e) => {
        if (e.key === "Enter" || e.key === " ") {
          e.preventDefault();
          onSelect(m.id);
        }
      }}
    >
      <span className="phalanx-method-card__name">{m.name}</span>
      <span className="phalanx-method-card__family">{m.family}</span>
      <span className="phalanx-method-card__id">{m.id}</span>
    </div>
  );
}

export function MethodologyView() {
  const [selectedId, setSelectedId] = useState<string | null>(null);
  const query = useMethodologies();

  const methodologies = query.data ?? [];

  return (
    <div className="phalanx-methodology-view" data-testid="methodology-view">
      {/* Left panel — methodology list */}
      <aside className="phalanx-methodology-view__list" aria-label="Methodology list">
        <div className="phalanx-toolbar">
          <span className="phalanx-toolbar__title">Methodologies</span>
        </div>

        {query.isPending && (
          <div className="phalanx-methodology-view__loading" data-testid="methodology-list-loading">
            Loading methodologies…
          </div>
        )}

        {query.isError && (
          <div className="phalanx-methodology-view__error" role="alert">
            Failed to load: {query.error?.message}
          </div>
        )}

        {methodologies.length > 0 && (
          <div className="phalanx-methodology-view__list-items" role="list" aria-label="Available methodologies">
            {methodologies.map((m) => (
              <MethodologyCard
                key={m.id}
                m={m}
                selected={selectedId === m.id}
                onSelect={setSelectedId}
              />
            ))}
          </div>
        )}
      </aside>

      {/* Right panel — editor */}
      <main className="phalanx-methodology-view__editor" aria-label="Methodology editor">
        {selectedId ? (
          <MethodologyEditor methodologyId={selectedId} />
        ) : (
          <div className="phalanx-methodology-view__empty-state" data-testid="editor-empty-state">
            <p>Select a methodology from the list to edit it.</p>
          </div>
        )}
      </main>
    </div>
  );
}

export default MethodologyView;
