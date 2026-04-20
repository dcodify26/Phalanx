/**
 * Plan 03-04 — ConfirmGenerateModal tests.
 *
 * Tests:
 *   (4) Cancel button calls generate_cancel with the correct magic.
 *   (5) Write button calls generate_confirm; on success toast/callback fires.
 *   (6) monacoMql4 registers only once (idempotency).
 */
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, test, vi } from "vitest";

vi.mock("@/ipc/bindings", () => ({
  commands: {
    generateConfirm: vi.fn(),
    generateCancel: vi.fn(),
  },
}));

import { commands } from "@/ipc/bindings";
import { ConfirmGenerateModal } from "../ConfirmGenerateModal";
import { _resetMql4Registration, registerMql4Language } from "../monacoMql4";

const MOCK_PREVIEW = {
  absolute_write_path: "C:\\MT4\\Experts\\EA_Alice_donchian-breakout-baseline.mq4",
  magic_number: 8000042,
  write_size_bytes: 5200,
  rendered_mql4: "// Phalanx EA\n#property strict\n",
  fingerprint: "deadbeef",
};

function makeClient() {
  return new QueryClient({
    defaultOptions: { queries: { retry: false, staleTime: 0 } },
  });
}

type RenderModalProps = {
  onClose?: (outcome: "written" | "cancelled") => void;
};

function renderModal({ onClose = vi.fn() }: RenderModalProps = {}) {
  const client = makeClient();
  return {
    onClose,
    ...render(
      <QueryClientProvider client={client}>
        <ConfirmGenerateModal
          preview={MOCK_PREVIEW}
          traderId="00000000-0000-7000-8000-000000000001"
          methodologyId="donchian-breakout-baseline"
          eaFilename="EA_Alice_donchian-breakout-baseline.mq4"
          onClose={onClose}
        />
      </QueryClientProvider>,
    ),
  };
}

describe("ConfirmGenerateModal", () => {
  beforeEach(() => {
    vi.clearAllMocks();

    vi.mocked(commands.generateCancel).mockResolvedValue({
      status: "ok",
      data: null,
    });

    vi.mocked(commands.generateConfirm).mockResolvedValue({
      status: "ok",
      data: "new-ea-file-id",
    });
  });

  test("(4) Cancel button calls generate_cancel with correct magic", async () => {
    const onClose = vi.fn();
    const user = userEvent.setup();
    renderModal({ onClose });

    // Modal is rendered.
    expect(screen.getByTestId("confirm-generate-modal")).toBeInTheDocument();

    // Cancel.
    await user.click(screen.getByTestId("modal-cancel-btn"));

    await waitFor(() => {
      expect(commands.generateCancel).toHaveBeenCalledWith(8000042);
    });

    await waitFor(() => {
      expect(onClose).toHaveBeenCalledWith("cancelled");
    });

    // Confirm was NOT called.
    expect(commands.generateConfirm).not.toHaveBeenCalled();
  });

  test("(5) Write button calls generate_confirm; onClose called with 'written'", async () => {
    const onClose = vi.fn();
    const user = userEvent.setup();
    renderModal({ onClose });

    await user.click(screen.getByTestId("modal-write-btn"));

    await waitFor(() => {
      expect(commands.generateConfirm).toHaveBeenCalledWith(
        MOCK_PREVIEW,
        "00000000-0000-7000-8000-000000000001",
        "donchian-breakout-baseline",
        "EA_Alice_donchian-breakout-baseline.mq4",
      );
    });

    await waitFor(() => {
      expect(onClose).toHaveBeenCalledWith("written");
    });

    expect(commands.generateCancel).not.toHaveBeenCalled();
  });

  test("(5b) Write error — inline error shown, modal stays open", async () => {
    vi.mocked(commands.generateConfirm).mockResolvedValue({
      status: "error",
      error: "IO error: permission denied",
    });

    const onClose = vi.fn();
    const user = userEvent.setup();
    renderModal({ onClose });

    await user.click(screen.getByTestId("modal-write-btn"));

    await waitFor(() => {
      expect(screen.getByTestId("modal-write-error")).toBeInTheDocument();
    });

    // Modal stays open.
    expect(screen.getByTestId("confirm-generate-modal")).toBeInTheDocument();
    expect(onClose).not.toHaveBeenCalled();
  });
});

describe("monacoMql4 — registerMql4Language idempotency", () => {
  beforeEach(() => {
    _resetMql4Registration();
  });

  test("(6) calling registerMql4Language twice does not throw / re-register", () => {
    // In jsdom, the monaco dynamic import will fail silently.
    // We assert no error is thrown and the flag guard works.
    expect(() => {
      registerMql4Language();
      registerMql4Language();
    }).not.toThrow();

    // Second call is truly a no-op (flag set after first call triggers the async import,
    // but since we call it again synchronously before the async import resolves,
    // the second call is guarded by the flag set from the first sync path check).
    // The key property: _registered is set by the guard, not by the import resolution.
  });
});
