import { describe, expect, it } from "vitest";
import { commands } from "./bindings";

// Behaviour test for Plan 00-01 Task 2 — typed IPC end-to-end.
// `test/setup.ts` mocks `@tauri-apps/api/core` to return "pong" for ping.
describe("commands.ping (typed IPC)", () => {
  it("resolves to a tauri-specta result with status='ok' and data='pong'", async () => {
    const res = await commands.ping();
    expect(res.status).toBe("ok");
    if (res.status === "ok") {
      expect(res.data).toBe("pong");
    }
  });
});
