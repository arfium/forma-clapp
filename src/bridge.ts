// The only seam between the window and the Rust core.
//
// Two channels, both clappkit's: `invoke("run_cmd", { req })` answers a request, and
// `listen("state", …)` pushes the snapshot whenever the model changes — whoever changed
// it. What stays here is only this app's: the shape of its snapshot and its requests.

import { invoke } from "@tauri-apps/api/core";
export { cmd, onState, useSnapshot } from "@clappkit";

/** One part of the live model, with sculta-core's invariants. */
export type Part = {
  name: string;
  verts: number;
  faces: number;
  watertight: boolean;
  nonManifold: number;
  genus: number;
  volume: number;
  size: [number, number, number];
};

export type View = "quad" | "iso" | "front" | "back" | "right" | "left" | "top";

export type Snapshot = {
  ok: boolean;
  rev?: number;
  model: { revision: number; unit: string; parts: Part[]; sync: string | null };
  file: string | null;
  view: View;
  part: string | null;
  /** Sculta's studio render of what the person is looking at, base64 PNG; null when empty. */
  frame: string | null;
  last: { by: "agent" | "person"; what: string; ok: boolean; line: string } | null;
};

export type Req =
  | { cmd: "look"; view?: View; size?: number; part?: string | null }
  | { cmd: "tool"; name: "tx"; args: { action: "undo" } };

export const EMPTY: Snapshot = {
  ok: true,
  model: { revision: 0, unit: "m", parts: [], sync: null },
  file: null,
  view: "iso",
  part: null,
  frame: null,
  last: null,
};

/** File ▸ Open and File ▸ Export: native dialogs, run by the core. */
export const openFile = () => invoke<{ ok: boolean; isError?: boolean; text?: string; error?: string }>("open_file");
export const exportFile = () => invoke<{ ok: boolean; text?: string; error?: string }>("export_file");
