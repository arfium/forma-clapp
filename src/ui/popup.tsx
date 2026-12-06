// A pull-down button and its menu, drawn — because a <select>'s menu belongs to the
// browser and cannot be designed. The pill is the toolbar's; the menu is macOS's: a
// rounded, blurred panel, 22px items, a check on the chosen one, the accent under the
// pointer. Keyboard: arrows move, Enter picks, Escape closes; a click anywhere else
// closes too.

import { useCallback, useEffect, useRef, useState } from "react";

export type Item = { value: string; label: string; disabled?: boolean } | { separator: true };

export function Popup({
  caption,
  value,
  items,
  onPick,
}: {
  caption: string;
  value: string;
  items: Item[];
  onPick: (v: string) => void;
}) {
  const [open, setOpen] = useState(false);
  const [active, setActive] = useState(-1);
  const root = useRef<HTMLDivElement>(null);
  const options = items.map((it, i) => ({ it, i })).filter((x) => !("separator" in x.it)) as { it: Exclude<Item, { separator: true }>; i: number }[];
  const current = options.find((o) => o.it.value === value)?.it;

  const close = useCallback(() => {
    setOpen(false);
    setActive(-1);
  }, []);

  useEffect(() => {
    if (!open) return;
    const away = (e: MouseEvent) => {
      if (root.current && !root.current.contains(e.target as Node)) close();
    };
    document.addEventListener("mousedown", away);
    return () => document.removeEventListener("mousedown", away);
  }, [open, close]);

  const pick = (v: string) => {
    close();
    onPick(v);
  };

  const move = (dir: 1 | -1) => {
    const enabled = options.filter((o) => !o.it.disabled);
    if (enabled.length === 0) return;
    const at = enabled.findIndex((o) => o.i === active);
    const next = enabled[(at + dir + enabled.length) % enabled.length];
    setActive(next.i);
  };

  const onKey = (e: React.KeyboardEvent) => {
    if (!open) {
      if (e.key === "ArrowDown" || e.key === "Enter" || e.key === " ") {
        e.preventDefault();
        setOpen(true);
        setActive(options.find((o) => o.it.value === value)?.i ?? options[0]?.i ?? -1);
      }
      return;
    }
    if (e.key === "Escape") close();
    else if (e.key === "ArrowDown") move(1);
    else if (e.key === "ArrowUp") move(-1);
    else if (e.key === "Enter" || e.key === " ") {
      e.preventDefault();
      const it = items[active];
      if (it && !("separator" in it) && !it.disabled) pick(it.value);
    }
  };

  return (
    <div className="pop" ref={root} onKeyDown={onKey}>
      <button
        className="pop__btn"
        aria-haspopup="menu"
        aria-expanded={open}
        onMouseDown={(e) => {
          e.preventDefault();
          if (open) close();
          else {
            setOpen(true);
            setActive(options.find((o) => o.it.value === value)?.i ?? -1);
          }
        }}
      >
        <span className="pop__cap">{caption}</span>
        <span className="pop__val">{current?.label ?? value}</span>
      </button>
      {open && (
        <div className="menu" role="menu">
          {items.map((it, i) =>
            "separator" in it ? (
              <div key={`sep-${i}`} className="menu__sep" />
            ) : (
              <div
                key={it.value}
                role="menuitemradio"
                aria-checked={it.value === value}
                aria-disabled={it.disabled}
                className="menu__item"
                data-active={i === active && !it.disabled}
                onMouseEnter={() => !it.disabled && setActive(i)}
                onMouseUp={() => !it.disabled && pick(it.value)}
              >
                <span className="menu__check">{it.value === value ? "✓" : ""}</span>
                <span>{it.label}</span>
              </div>
            ),
          )}
        </div>
      )}
    </div>
  );
}
