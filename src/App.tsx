// The window: the live model, drawn by Sculta's own studio renderer, and the few things a
// person does to it — open a file, undo a step, export, look at one part or another view.
// Every value comes from the pushed snapshot; nothing about the model is kept here, so
// the window can never disagree with what the agent is told.

import { useCallback, useEffect, useRef } from "react";
import { cmd, EMPTY, exportFile, openFile, useSnapshot, type Part, type Req, type Snapshot, type View } from "./bridge";
import { Popup } from "./ui/popup";

const VIEWS: { value: View; label: string }[] = [
  { value: "iso", label: "Iso" },
  { value: "quad", label: "Four Views" },
  { value: "front", label: "Front" },
  { value: "back", label: "Back" },
  { value: "left", label: "Left" },
  { value: "right", label: "Right" },
  { value: "top", label: "Top" },
];

const send = (req: Req) => void cmd(req).catch(() => {});

export default function App() {
  const { state } = useSnapshot<Snapshot, Req>(EMPTY, { initial: { cmd: "state" } as unknown as Req });
  const parts = state.model.parts;
  const stage = useStageSize();

  const undo = useCallback(() => send({ cmd: "tool", name: "tx", args: { action: "undo" } }), []);
  useKeys(undo);

  return (
    <div className="win">
      <header className="toolbar">
        <div className="toolbar__side" data-tauri-drag-region />
        <div className="toolbar__main" data-tauri-drag-region>
          <button className="tb" onClick={() => void openFile()} title="Open a model (⌘O)">Open…</button>
          <button className="tb" onClick={() => void exportFile()} disabled={parts.length === 0} title="Export the model (⇧⌘E)">
            Export…
          </button>
          <button className="tb" onClick={undo} disabled={parts.length === 0} title="Undo the last change (⌘Z)">Undo</button>
          <div className="grow" data-tauri-drag-region />
          <Popup caption="View" value={state.view} items={VIEWS} onPick={(v) => send({ cmd: "look", view: v as View })} />
        </div>
      </header>

      <aside className="sidebar">
        <div className="sidebar__head">Model</div>
        <div className="sidebar__list">
          {parts.length === 0 ? (
            <p className="sidebar__empty">No parts yet.</p>
          ) : (
            <>
              <button className="row" aria-current={state.part === null} onClick={() => send({ cmd: "look", part: null })}>
                <div className="row__title">Whole model</div>
                <div className="row__meta">{count(parts.length, "part")}</div>
              </button>
              {parts.map((p) => (
                <PartRow key={p.name} part={p} unit={state.model.unit} current={state.part === p.name} />
              ))}
            </>
          )}
        </div>
      </aside>

      <main className="stage" ref={stage}>
        {state.frames.length === 0 ? (
          <p className="empty">Nothing modelled yet. Ask your agent to build something, or open a file.</p>
        ) : state.frames.length === 1 ? (
          <Picture png={state.frames[0].png} alt={state.part ?? "the model"} />
        ) : (
          <div className="views">
            {state.frames.map((f) => (
              <figure className="view" key={f.caption}>
                <figcaption className="view__caption">{f.caption}</figcaption>
                <Picture png={f.png} alt={`${state.part ?? "the model"}, ${f.caption}`} />
              </figure>
            ))}
          </div>
        )}
      </main>

      <footer className="status">
        <span className="tabular">
          {[state.file && basename(state.file), parts.length > 0 ? count(parts.length, "part") : "No model", parts.length > 0 && state.model.unit]
            .filter(Boolean)
            .join(" · ")}
        </span>
        <span className="grow" />
        {state.last && (
          <span className={state.last.ok ? "said" : "said said--err"} title={state.last.line}>
            {state.last.sentence}
          </span>
        )}
      </footer>
    </div>
  );
}

function Picture({ png, alt }: { png: string; alt: string }) {
  return <img className="frame" src={`data:image/png;base64,${png}`} alt={alt} draggable={false} />;
}

function PartRow({ part, unit, current }: { part: Part; unit: string; current: boolean }) {
  const [x, y, z] = part.size.map((n) => trim(n));
  return (
    <button className="row" aria-current={current} onClick={() => send({ cmd: "look", part: part.name })}>
      <div className="row__title">{part.name}</div>
      <div className="row__meta">
        <span>{x} × {y} × {z} {unit}</span>
        {!part.watertight && <span className="warn">open</span>}
      </div>
    </button>
  );
}

/** The render size the stage needs, in device pixels, sent to the core. The window shows
 *  the model cut out of the render and fitted to the pane, and the model fills at most 86%
 *  of a render's side — so the render is a little larger than the pane's longer side, and
 *  the model is never drawn larger than it was rendered. */
function useStageSize() {
  const ref = useRef<HTMLElement | null>(null);
  useEffect(() => {
    const el = ref.current;
    if (!el) return;
    let timer = 0;
    let last = 0;
    const measure = () => {
      const r = el.getBoundingClientRect();
      const px = Math.max(r.width, r.height) * (window.devicePixelRatio || 1) * 1.16;
      const size = Math.max(128, Math.min(2048, Math.round(px / 64) * 64));
      if (size !== last) {
        last = size;
        send({ cmd: "look", size });
      }
    };
    const ro = new ResizeObserver(() => {
      window.clearTimeout(timer);
      timer = window.setTimeout(measure, 120);
    });
    ro.observe(el);
    measure();
    return () => {
      ro.disconnect();
      window.clearTimeout(timer);
    };
  }, []);
  return ref;
}

function useKeys(undo: () => void) {
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (!e.metaKey && !e.ctrlKey) return;
      const k = e.key.toLowerCase();
      if (k === "o" && !e.shiftKey) {
        e.preventDefault();
        void openFile();
      } else if (k === "e" && e.shiftKey) {
        e.preventDefault();
        void exportFile();
      } else if (k === "z" && !e.shiftKey) {
        e.preventDefault();
        undo();
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [undo]);
}

const count = (n: number, noun: string) => `${n} ${noun}${n === 1 ? "" : "s"}`;
const basename = (p: string) => p.split(/[\\/]/).pop() ?? p;
const trim = (n: number) => (Math.abs(n) >= 100 ? n.toFixed(0) : Math.abs(n) >= 10 ? n.toFixed(1) : n.toFixed(2));
