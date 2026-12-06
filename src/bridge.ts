//! The only seam between the window and the Rust core.
//!
//! Two channels, both clappkit's: `invoke("run_cmd", { req })` returns the snapshot, and
//! `listen("state", …)` pushes the same snapshot when the core changes. What stays here
//! is only what is this app's: the shape of its snapshot and its requests.

export { cmd, onState, prefetchAssets, useAsset, useSnapshot } from "@clappkit";

/** One agent Clatch has bound to this app. `avatar` is an absolute file path, or null —
 *  not an image; resolve it through `useAsset`. */
export type Agent = { id: string; name: string; avatar: string | null };

export type Snapshot = {
  ok: boolean;
  rev?: number;
  message: string;
  count: number;
  note: string | null;
  agents: Agent[];
};

export type Req =
  | { cmd: "state" }
  | { cmd: "set"; text: string }
  | { cmd: "bump"; by: number }
  | { cmd: "poke" };

/** What the window shows before the first snapshot lands. */
export const EMPTY: Snapshot = { ok: true, message: "", count: 0, note: null, agents: [] };
