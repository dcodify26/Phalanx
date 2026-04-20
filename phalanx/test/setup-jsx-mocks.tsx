/**
 * Plan 02-04 — JSX-containing mock factories.
 *
 * These mocks require JSX and must live in a .tsx file. They are
 * called from test/setup.ts via vi.mock() factory functions that
 * reference React.createElement directly so the .ts setup file can
 * keep its .ts extension.
 *
 * This file is NOT imported directly — its exports are consumed by
 * the vi.mock() factory functions in setup.ts.
 */
import React from "react";

export function monacoEditorStub({
  value,
  onChange,
}: {
  value?: string;
  onChange?: (v: string | undefined) => void;
}) {
  return (
    <textarea
      value={value ?? ""}
      onChange={(e) => onChange?.(e.target.value)}
      data-testid="monaco-stub"
    />
  );
}

export function rechartsBarChartStub({ children }: { children?: React.ReactNode }) {
  return <div data-testid="recharts-bar-chart">{children}</div>;
}

export function rechartsBarStub({ dataKey, name }: { dataKey?: string; name?: string }) {
  return <div data-testid={`recharts-bar-${dataKey ?? name ?? "bar"}`} />;
}

export function rechartsResponsiveContainerStub({ children }: { children?: React.ReactNode }) {
  return <div data-testid="recharts-responsive-container">{children}</div>;
}
