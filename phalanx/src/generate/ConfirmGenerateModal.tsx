/**
 * Plan 03-04 — Confirm Generate Modal.
 *
 * Displays the pre-allocated magic number, absolute target path, and
 * write size before the user commits to writing the EA file.
 *
 * Accessibility (WCAG AA):
 *   - role="dialog" + aria-modal="true" + aria-labelledby
 *   - Focus trap on open: first focusable element is the Cancel button
 *   - Return focus to trigger button on close
 *   - ESC fires Cancel (magic revoke) — NOT a silent dismiss
 *
 * The magic is already pre-allocated when this modal opens. Closing via
 * Cancel or ESC MUST revoke the magic via generate_cancel.
 */
import { useEffect, useRef, useState } from "react";
import type { GeneratePreview } from "./types";
import { useCancel, useConfirm } from "./useGenerate";

// ── helpers ──────────────────────────────────────────────────────────────────

/** Format bytes as human-readable size string. */
function formatBytes(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  const kb = bytes / 1024;
  if (kb < 1024) return `${kb.toFixed(1)} KB`;
  return `${(kb / 1024).toFixed(2)} MB`;
}

// ── props ────────────────────────────────────────────────────────────────────

export type ConfirmGenerateModalProps = {
  preview: GeneratePreview;
  traderId: string;
  methodologyId: string;
  eaFilename: string;
  /** Called after Write success or Cancel. Parent hides the modal. */
  onClose: (outcome: "written" | "cancelled") => void;
  /** ID of the button that opened this modal — focus is returned on close. */
  triggerRef?: React.RefObject<HTMLElement | null>;
};

// ── component ────────────────────────────────────────────────────────────────

export function ConfirmGenerateModal({
  preview,
  traderId,
  methodologyId,
  eaFilename,
  onClose,
  triggerRef,
}: ConfirmGenerateModalProps) {
  const cancelBtn = useRef<HTMLButtonElement>(null);
  const writeBtn = useRef<HTMLButtonElement>(null);
  const dialogRef = useRef<HTMLDivElement>(null);
  const [writeError, setWriteError] = useState<string | null>(null);

  const confirm = useConfirm();
  const cancel = useCancel();

  // ── Focus trap ───────────────────────────────────────────────────────────
  useEffect(() => {
    // Capture focus on open — Cancel is the initial focus.
    cancelBtn.current?.focus();

    function handleKeyDown(e: KeyboardEvent) {
      if (e.key === "Escape") {
        e.preventDefault();
        handleCancel();
        return;
      }
      if (e.key !== "Tab") return;

      // Trap focus within the two dialog buttons.
      const focusable = [cancelBtn.current, writeBtn.current].filter(Boolean) as HTMLButtonElement[];
      if (focusable.length === 0) return;
      const first = focusable[0]!;
      const last = focusable[focusable.length - 1]!;

      if (e.shiftKey) {
        if (document.activeElement === first) {
          e.preventDefault();
          last.focus();
        }
      } else {
        if (document.activeElement === last) {
          e.preventDefault();
          first.focus();
        }
      }
    }

    document.addEventListener("keydown", handleKeyDown);
    return () => document.removeEventListener("keydown", handleKeyDown);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  // ── handlers ─────────────────────────────────────────────────────────────

  function returnFocus() {
    const el = triggerRef?.current;
    if (el && typeof el.focus === "function") {
      el.focus();
    }
  }

  function handleCancel() {
    cancel.mutate(preview.magic_number, {
      onSettled: () => {
        returnFocus();
        onClose("cancelled");
      },
    });
  }

  function handleWrite() {
    setWriteError(null);
    confirm.mutate(
      {
        preview,
        traderId,
        methodologyId,
        eaFilename,
      },
      {
        onSuccess: () => {
          returnFocus();
          onClose("written");
        },
        onError: (err) => {
          setWriteError(err.message);
        },
      },
    );
  }

  // ── render ────────────────────────────────────────────────────────────────

  const isWriting = confirm.isPending;
  const isCancelling = cancel.isPending;

  return (
    // Backdrop
    <div
      className="generate-modal-backdrop"
      data-testid="confirm-generate-modal-backdrop"
      onClick={(e) => {
        // Clicking the backdrop = cancel (magic is allocated — must revoke).
        if (e.target === e.currentTarget) handleCancel();
      }}
    >
      {/* Dialog box */}
      <div
        ref={dialogRef}
        role="dialog"
        aria-modal="true"
        aria-labelledby="confirm-modal-title"
        className="generate-modal-dialog"
        data-testid="confirm-generate-modal"
      >
        <h2
          id="confirm-modal-title"
          className="generate-modal-title"
          data-testid="confirm-modal-title"
        >
          Confirm EA Write
        </h2>

        {/* Metadata rows */}
        <dl className="generate-modal-meta">
          <dt className="generate-modal-meta__label">Target path</dt>
          <dd
            className="generate-modal-meta__value generate-modal-meta__path"
            data-testid="modal-write-path"
            title={preview.absolute_write_path}
          >
            {preview.absolute_write_path}
          </dd>

          <dt className="generate-modal-meta__label">Magic number</dt>
          <dd className="generate-modal-meta__value" data-testid="modal-magic-number">
            {preview.magic_number.toLocaleString()}
          </dd>

          <dt className="generate-modal-meta__label">Write size</dt>
          <dd className="generate-modal-meta__value" data-testid="modal-write-size">
            {formatBytes(preview.write_size_bytes)}
          </dd>
        </dl>

        {/* Inline write error */}
        {writeError && (
          <div
            className="generate-modal-error"
            role="alert"
            data-testid="modal-write-error"
          >
            {writeError}
          </div>
        )}

        {/* Action buttons */}
        <div className="generate-modal-actions">
          <button
            ref={cancelBtn}
            type="button"
            className="generate-btn generate-btn--secondary"
            onClick={handleCancel}
            disabled={isCancelling || isWriting}
            data-testid="modal-cancel-btn"
          >
            {isCancelling ? "Cancelling…" : "Cancel"}
          </button>
          <button
            ref={writeBtn}
            type="button"
            className="generate-btn generate-btn--primary"
            onClick={handleWrite}
            disabled={isWriting || isCancelling}
            data-testid="modal-write-btn"
          >
            {isWriting ? "Writing…" : "Write"}
          </button>
        </div>
      </div>
    </div>
  );
}
