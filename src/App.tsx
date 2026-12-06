// The window: setup and status, never a second chat surface. Replace all of it — this
// exists to show the one shape that matters, which is that every control below goes
// through `run` and every value comes from the pushed snapshot. Nothing is kept in React
// state, so the window can never disagree with the core.

import { useEffect, useState } from "react";
import { EMPTY, prefetchAssets, useAsset, useSnapshot, type Agent, type Req, type Snapshot } from "./bridge";

export default function App() {
  const { state, run } = useSnapshot<Snapshot, Req>(EMPTY);
  const [draft, setDraft] = useState("");

  useEffect(() => {
    prefetchAssets(state.agents.map((a) => a.avatar));
  }, [state.agents]);

  return (
    <div className="win">
      <header className="head">
        <h1>forma</h1>
        <span className="sub">the Clatch app template</span>
      </header>

      <section className="card">
        <label className="label" htmlFor="msg">Message</label>
        <p className="value">{state.message || "—"}</p>
        <form
          className="row"
          onSubmit={(e) => {
            e.preventDefault();
            if (!draft.trim()) return;
            run({ cmd: "set", text: draft.trim() });
            setDraft("");
          }}
        >
          <input id="msg" value={draft} placeholder="say something…" onChange={(e) => setDraft(e.target.value)} />
          <button type="submit">Set</button>
        </form>
      </section>

      <section className="card">
        <div className="row">
          <div>
            <span className="label">Count</span>
            <p className="value big">{state.count}</p>
          </div>
          <span className="spacer" />
          <button onClick={() => run({ cmd: "bump", by: 1 })}>+1</button>
        </div>
      </section>

      {state.note && (
        <section className="card note">
          <span className="label">Note from your agent</span>
          <p className="value">{state.note}</p>
        </section>
      )}

      <section className="card">
        <span className="label">Agents</span>
        {state.agents.length === 0 ? (
          <p className="muted">None bound yet. Bind one in Clatch.</p>
        ) : (
          <div className="agents">{state.agents.map((a) => <AgentRow key={a.id} agent={a} />)}</div>
        )}
        <button className="wide" onClick={() => run({ cmd: "poke" })}>Wake agent</button>
      </section>

      <p className="foot">
        Editing here emits <code>changed</code>; the button emits <code>poke</code>. The agent
        drives the same state with <code>forma set</code>, <code>bump</code> and <code>say</code>.
      </p>
    </div>
  );
}

function AgentRow({ agent }: { agent: Agent }) {
  const photo = useAsset(agent.avatar);
  return (
    <div className="agent">
      <span className="avatar">
        {photo ? <img src={photo} alt="" draggable={false} /> : agent.name.charAt(0).toUpperCase()}
      </span>
      <span className="agent__name">{agent.name}</span>
    </div>
  );
}
