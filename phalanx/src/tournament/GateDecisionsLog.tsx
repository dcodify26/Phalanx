/**
 * Plan 02-04 — GateDecisionsLog.
 *
 * Renders the `audit` array from SeasonStateView as a table.
 * For v1, plain table (audit rows per season are bounded; no virtualiser
 * needed for the expected counts of < 200 rows per season).
 *
 * Columns: At, Actor, Kind (badge), Detail (truncated JSON), Formula version.
 */
import type { AuditView } from "./types";

export interface GateDecisionsLogProps {
  audit: AuditView[];
}

function fmtDate(iso: string): string {
  try {
    return new Date(iso).toLocaleString(undefined, {
      month: "short",
      day: "2-digit",
      hour: "2-digit",
      minute: "2-digit",
      second: "2-digit",
    });
  } catch {
    return iso;
  }
}

function truncate(s: string, max = 80): string {
  if (s.length <= max) return s;
  return `${s.slice(0, max)}…`;
}

export function GateDecisionsLog({ audit }: GateDecisionsLogProps) {
  if (audit.length === 0) {
    return (
      <div className="phalanx-audit-log">
        <h3 className="phalanx-audit-log__title">Audit Trail</h3>
        <p className="phalanx-audit-log__empty" data-testid="audit-log-empty">
          No audit entries yet.
        </p>
      </div>
    );
  }

  return (
    <div className="phalanx-audit-log" data-testid="audit-log">
      <h3 className="phalanx-audit-log__title">Audit Trail</h3>
      <div style={{ overflowX: "auto" }}>
        <table className="phalanx-audit-log__table" aria-label="Audit trail">
          <thead>
            <tr>
              <th scope="col">At</th>
              <th scope="col">Actor</th>
              <th scope="col">Kind</th>
              <th scope="col">Detail</th>
            </tr>
          </thead>
          <tbody>
            {audit.map((row) => (
              <tr key={row.id} data-testid="audit-row">
                <td>{fmtDate(row.at)}</td>
                <td>{row.actor}</td>
                <td>
                  <span className="phalanx-audit-log__badge">{row.kind}</span>
                </td>
                <td title={row.detail_json}>{truncate(row.detail_json)}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    </div>
  );
}

export default GateDecisionsLog;
