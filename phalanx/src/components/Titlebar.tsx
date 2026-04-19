// Frameless custom titlebar for the Phalanx window.
// `decorations: false` in tauri.conf.json removes the OS chrome; this
// component restores drag-to-move + minimize/maximize/close buttons,
// styled with the locked Phalanx visual identity (gold accent + austere
// dark) per CONTEXT.md "Window Chrome".
//
// CRITICAL (RESEARCH §7.4): `data-tauri-drag-region` is honoured ONLY on
// the element it's directly applied to — Win11 ignores it on children.
// We apply it explicitly to the wrapper, the brand row, AND the brand
// text so the entire non-button strip is draggable.
import { getCurrentWindow } from "@tauri-apps/api/window";

export function Titlebar() {
  const win = getCurrentWindow();
  return (
    <div
      data-tauri-drag-region
      className="flex h-9 select-none items-center justify-between border-[color:var(--color-phalanx-gold)]/20 border-b bg-neutral-950"
    >
      <div data-tauri-drag-region className="flex items-center gap-2 px-3">
        <PhalanxMark />
        <span
          data-tauri-drag-region
          className="font-display text-[color:var(--color-phalanx-gold)] text-sm italic tracking-wide"
        >
          Phalanx
        </span>
      </div>
      <div className="flex h-full">
        <TitlebarButton
          label="Minimize"
          onClick={() => {
            void win.minimize();
          }}
        >
          {/* en-dash glyph */}
          <span aria-hidden="true">–</span>
        </TitlebarButton>
        <TitlebarButton
          label="Maximize"
          onClick={() => {
            void win.toggleMaximize();
          }}
        >
          <span aria-hidden="true">▢</span>
        </TitlebarButton>
        <TitlebarButton
          label="Close"
          onClick={() => {
            void win.close();
          }}
          variant="danger"
        >
          <span aria-hidden="true">✕</span>
        </TitlebarButton>
      </div>
    </div>
  );
}

function TitlebarButton({
  label,
  onClick,
  variant,
  children,
}: {
  label: string;
  onClick: () => void;
  variant?: "danger";
  children: React.ReactNode;
}) {
  const hover = variant === "danger" ? "hover:bg-red-700/80" : "hover:bg-white/5";
  return (
    <button
      type="button"
      aria-label={label}
      onClick={onClick}
      className={`px-4 text-neutral-300 text-sm transition-colors ${hover}`}
    >
      {children}
    </button>
  );
}

function PhalanxMark() {
  // Tiny inline placeholder mark; Plan 04 (UI port) replaces with the
  // locked logo SVG from the prototype.
  return (
    <svg
      aria-hidden="true"
      viewBox="0 0 16 16"
      className="h-4 w-4 text-[color:var(--color-phalanx-gold)]"
      fill="currentColor"
    >
      <circle cx="8" cy="8" r="6" />
      <rect x="7" y="3" width="2" height="10" fill="#0a0a0a" />
    </svg>
  );
}
