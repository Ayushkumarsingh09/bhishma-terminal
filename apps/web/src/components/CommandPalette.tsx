"use client";

import Link from "next/link";
import { useRouter } from "next/navigation";
import { useCallback, useEffect, useRef, useState } from "react";

export type CommandItem =
  | { id: string; label: string; href: string; kind: "nav" }
  | { id: string; label: string; kind: "action"; onSelect: () => void };

type CommandPaletteProps = {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  items: CommandItem[];
};

export function CommandPalette({ open, onOpenChange, items }: CommandPaletteProps) {
  const router = useRouter();
  const [activeIndex, setActiveIndex] = useState(0);
  const listRef = useRef<HTMLUListElement>(null);

  const close = useCallback(() => onOpenChange(false), [onOpenChange]);

  useEffect(() => {
    if (open) setActiveIndex(0);
  }, [open]);

  useEffect(() => {
    if (!open) return;
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        e.preventDefault();
        close();
        return;
      }
      if (e.key === "ArrowDown") {
        e.preventDefault();
        setActiveIndex((i) => (i + 1) % items.length);
      }
      if (e.key === "ArrowUp") {
        e.preventDefault();
        setActiveIndex((i) => (i - 1 + items.length) % items.length);
      }
      if (e.key === "Enter") {
        e.preventDefault();
        const item = items[activeIndex];
        if (!item) return;
        if (item.kind === "action") {
          item.onSelect();
          close();
        } else {
          router.push(item.href);
          close();
        }
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [open, items, activeIndex, close, router]);

  useEffect(() => {
    if (!open || !listRef.current) return;
    const el = listRef.current.querySelector<HTMLElement>(`[data-index="${activeIndex}"]`);
    el?.scrollIntoView({ block: "nearest" });
  }, [activeIndex, open]);

  if (!open) return null;

  return (
    <div
      className="fixed inset-0 z-50 flex items-start justify-center bg-black/60 px-4 pt-[min(20vh,8rem)] backdrop-blur-sm"
      role="presentation"
      onMouseDown={(e) => {
        if (e.target === e.currentTarget) close();
      }}
    >
      <div
        role="dialog"
        aria-modal="true"
        aria-labelledby="command-palette-title"
        className="w-full max-w-lg border border-terminal-border bg-terminal-panel shadow-panel"
      >
        <p id="command-palette-title" className="sr-only">
          Command palette
        </p>
        <div className="border-b border-terminal-border px-4 py-3">
          <p className="font-mono text-xs uppercase tracking-[0.2em] text-terminal-muted">Navigate</p>
        </div>
        <ul ref={listRef} role="listbox" aria-label="Commands" className="max-h-72 overflow-y-auto py-1">
          {items.map((item, index) => {
            const rowClass =
              "flex w-full items-center justify-between px-4 py-2.5 text-left text-sm transition " +
              (index === activeIndex ? "bg-terminal-bg text-terminal-text" : "text-terminal-muted hover:bg-terminal-bg/60");

            if (item.kind === "nav") {
              return (
                <li key={item.id} role="option" aria-selected={index === activeIndex}>
                  <Link
                    href={item.href}
                    data-index={index}
                    className={rowClass}
                    onClick={() => close()}
                    onMouseEnter={() => setActiveIndex(index)}
                  >
                    <span>{item.label}</span>
                    <span className="font-mono text-[10px] text-terminal-muted/80">{item.href}</span>
                  </Link>
                </li>
              );
            }

            return (
              <li key={item.id} role="option" aria-selected={index === activeIndex}>
                <button
                  type="button"
                  data-index={index}
                  className={rowClass}
                  onClick={() => {
                    item.onSelect();
                    close();
                  }}
                  onMouseEnter={() => setActiveIndex(index)}
                >
                  <span>{item.label}</span>
                  <span className="font-mono text-[10px] text-terminal-muted/80">action</span>
                </button>
              </li>
            );
          })}
        </ul>
        <div className="border-t border-terminal-border px-4 py-2 font-mono text-[10px] text-terminal-muted">
          ↑↓ move · Enter select · Esc close
        </div>
      </div>
    </div>
  );
}

export function useCommandPaletteShortcut(onToggle: () => void) {
  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === "k") {
        e.preventDefault();
        onToggle();
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [onToggle]);
}
