import { open as openDialog } from "@tauri-apps/plugin-dialog";
import { act, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, test, vi } from "vitest";

// Per-test mock of @tauri-apps/api/webview that captures the registered
// drop handler so tests can drive it.
type DragHandler = (event: { payload: unknown }) => void;
let lastHandler: DragHandler | null = null;
const onDragDropEvent = vi.fn(async (handler: DragHandler) => {
  lastHandler = handler;
  return () => {};
});
vi.mock("@tauri-apps/api/webview", () => ({
  getCurrentWebview: () => ({ onDragDropEvent }),
}));

import { DropZone } from "../DropZone";

beforeEach(() => {
  lastHandler = null;
  onDragDropEvent.mockClear();
  vi.mocked(openDialog).mockReset();
});

afterEach(() => {
  vi.clearAllMocks();
});

describe("DropZone — drag-drop + file-picker entry points", () => {
  test("calls onIngestStart with the dropped .htm path on a drop event", async () => {
    const onIngestStart = vi.fn();
    render(<DropZone onIngestStart={onIngestStart} />);

    await vi.waitFor(() => {
      expect(lastHandler).not.toBeNull();
    });
    lastHandler!({
      payload: {
        type: "drop",
        paths: ["C:/Users/foo/icmarkets-xauusd-2024-12.htm"],
      },
    });
    expect(onIngestStart).toHaveBeenCalledWith("C:/Users/foo/icmarkets-xauusd-2024-12.htm");
  });

  test("ignores non-.htm/.html paths in drop events", async () => {
    const onIngestStart = vi.fn();
    render(<DropZone onIngestStart={onIngestStart} />);
    await vi.waitFor(() => {
      expect(lastHandler).not.toBeNull();
    });
    lastHandler!({
      payload: {
        type: "drop",
        paths: ["C:/notes.txt", "C:/photo.png"],
      },
    });
    expect(onIngestStart).not.toHaveBeenCalled();
  });

  test("picks the first .htm in a multi-file drop", async () => {
    const onIngestStart = vi.fn();
    render(<DropZone onIngestStart={onIngestStart} />);
    await vi.waitFor(() => {
      expect(lastHandler).not.toBeNull();
    });
    lastHandler!({
      payload: {
        type: "drop",
        paths: ["C:/notes.txt", "C:/icmarkets.htm", "C:/another.html"],
      },
    });
    expect(onIngestStart).toHaveBeenCalledWith("C:/icmarkets.htm");
  });

  test("toggles hovering on over/leave events", async () => {
    const onIngestStart = vi.fn();
    render(<DropZone onIngestStart={onIngestStart} />);
    await vi.waitFor(() => {
      expect(lastHandler).not.toBeNull();
    });
    act(() => {
      lastHandler!({ payload: { type: "over" } });
    });
    expect(screen.getByTestId("drop-zone")).toHaveAttribute("data-hovering", "true");
    act(() => {
      lastHandler!({ payload: { type: "leave" } });
    });
    expect(screen.getByTestId("drop-zone")).toHaveAttribute("data-hovering", "false");
  });

  test("Open Report button opens the file picker filtered to htm/html and forwards the path", async () => {
    const onIngestStart = vi.fn();
    vi.mocked(openDialog).mockResolvedValue("C:/picked/sample.htm");
    render(<DropZone onIngestStart={onIngestStart} />);

    await userEvent.click(screen.getByTestId("drop-zone-pick"));

    expect(openDialog).toHaveBeenCalledWith(
      expect.objectContaining({
        multiple: false,
        directory: false,
        filters: expect.arrayContaining([
          expect.objectContaining({ extensions: expect.arrayContaining(["htm", "html"]) }),
        ]),
      }),
    );
    expect(onIngestStart).toHaveBeenCalledWith("C:/picked/sample.htm");
  });

  test("file picker that returns a non-htm path surfaces an error and skips ingest", async () => {
    const onIngestStart = vi.fn();
    vi.mocked(openDialog).mockResolvedValue("C:/picked/notes.txt");
    render(<DropZone onIngestStart={onIngestStart} />);

    await userEvent.click(screen.getByTestId("drop-zone-pick"));
    expect(onIngestStart).not.toHaveBeenCalled();
    expect(await screen.findByTestId("drop-zone-picker-error")).toHaveTextContent(/.htm/);
  });

  test("file picker cancel (returns null) is a silent no-op", async () => {
    const onIngestStart = vi.fn();
    vi.mocked(openDialog).mockResolvedValue(null);
    render(<DropZone onIngestStart={onIngestStart} />);

    await userEvent.click(screen.getByTestId("drop-zone-pick"));
    expect(onIngestStart).not.toHaveBeenCalled();
  });
});
