#!/usr/bin/env node
// The check nothing else performs: does clatch.json still describe THIS code?
//
// `clatch validate` reads the manifest and the compiler reads the code, and neither can
// tell you they disagree — which is how a manifest ends up declaring a verb the launcher
// dropped, or the launcher answering one the manifest never declared (and which therefore
// can never be granted: `connector.commands` is the permission grain). For Sculta there is
// a third party: upstream, whose programs add verbs this repo has never seen. Their own
// dispatch is read from sculta/, so a new one fails here until it is declared.
//
// Pure text + JSON + git, no toolchain.
//
// usage: node scripts/check-manifest.mjs

import fs from "node:fs";
import path from "node:path";
import { execFileSync } from "node:child_process";
import { fileURLToPath } from "node:url";

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const read = (rel) => fs.readFileSync(path.join(ROOT, rel), "utf8");
const json = (rel) => JSON.parse(read(rel));

const problems = [];
const check = (cond, msg) => { if (!cond) problems.push(msg); };

const manifest = json("clatch.json");
const pkg = json("package.json");
const cargo = read("Cargo.toml");
const mainRs = read("src/main.rs");
const c = manifest.connector ?? {};

// ── 1. the manifest's required shape ─────────────────────────────────────────────────
check(manifest.manifestVersion === 1, "manifestVersion must be 1");
for (const f of ["id", "name", "description", "version"]) {
  check(typeof manifest[f] === "string" && manifest[f].length > 0, `clatch.json: ${f} is required`);
}
// The store text is read by a person deciding whether to install, not by an agent or a
// developer: what it does for them, in plain words, short. How it is built is README's job.
const STORE_WORDS = /\b(CLI|MCP|API|SDK|JSON|IPC|npm|Node|Rust|Tauri|runtime|binary|sidecar|socket|stdout|webview|window|pinned|command[ -]line|script|engine|mesh|B-rep|GLB|STEP|STL|OBJ|3MF|SVG|PNG|DFM|CSG|WASM|GPL)\b|\bv?\d+\.\d+(\.\d+)?\b/;
for (const [f, max] of [["description", 90], ["about", 500]]) {
  const text = manifest[f] ?? "";
  check(text.length <= max, `clatch.json: ${f} is ${text.length} characters; keep it under ${max}`);
  const word = text.match(STORE_WORDS);
  check(!word, `clatch.json: ${f} says "${word?.[0]}" — say what it does for the person, not how it is built`);
  const agents = (text.match(/\bagents?\b/gi) ?? []).length;
  check(agents <= 1, `clatch.json: ${f} names the agent ${agents} times; the person is the subject, the agent the helper, named once at most`);
}

// ── 2. the type matrix (clappkit/docs/elements.md) — forbidden means REJECTED at install ─
check(manifest.type === "cli", `clatch.json: type is ${JSON.stringify(manifest.type)}; Sculta is a clapp:cli`);
check(manifest.protocol === undefined, "a clapp:cli speaks no control pipe — `protocol` is forbidden");
check(manifest.launch === undefined, "a clapp:cli starts no process — `launch` is forbidden");
check(c.signals === undefined, "a clapp:cli has no path back to an agent — `signals` is forbidden");

// ── 3. one name, one version ─────────────────────────────────────────────────────────
check(c.cli === "sculta", "connector.cli is sculta — the name upstream documents and every script types");
check((c.cliBin ?? `bin/${c.cli}`) === `bin/${c.cli}`,
  "connector.cliBin must be the POSIX form bin/<cli> — the depot copy gains .exe on Windows");
check(/^\[\[bin\]\]\s*\nname = "sculta"/m.test(cargo), "Cargo.toml: the launcher binary must be named sculta");
check(fs.existsSync(path.join(ROOT, "bin/sculta")), "bin/sculta (the dev entrypoint cliBin names) is missing");
const cargoVersion = cargo.match(/^version = "([^"]+)"/m)?.[1];
for (const [where, v] of [["package.json", pkg.version], ["Cargo.toml", cargoVersion]]) {
  check(v === manifest.version, `version: ${where} is ${v}, clatch.json is ${manifest.version}`);
}
check(read("CHANGELOG.md").includes(`## [${manifest.version}]`), `CHANGELOG.md has no section for ${manifest.version}`);

// ── 4. every declared verb is documented and routed, and nothing else is ─────────────
const declared = (c.commands ?? []).map((x) => x.name);
check(new Set(declared).size === declared.length, "connector.commands: a name is listed twice");
for (const x of c.commands ?? []) check(x.name && x.about, "connector.commands: every entry needs a name and an about");

const help = mainRs.slice(mainRs.indexOf('const HELP: &str = r#"'), mainRs.indexOf('"#;'));
const routeFn = mainRs.slice(mainRs.indexOf("fn route("), mainRs.indexOf("fn depot("));
const routed = new Set();
for (const m of routeFn.matchAll(/^ {8}((?:"[^"]+"\s*\|\s*)*"[^"]+")\s*=>/gm)) {
  for (const w of m[1].match(/"([^"]+)"/g)) if (!w.startsWith('"-')) routed.add(w.slice(1, -1));
}
routed.delete("help");
for (const v of declared) {
  check(new RegExp(`^  sculta ${v}\\b`, "m").test(help), `\`sculta ${v}\` is declared but \`sculta help\` does not document it`);
  check(routed.has(v), `\`sculta ${v}\` is declared but the launcher does not route it (src/main.rs, route)`);
}
for (const v of routed) {
  check(declared.includes(v), `the launcher answers \`sculta ${v}\`, which is not declared — ungrantable and invisible`);
}

// ── 5. the pictures (format.md § Picture limits), read from the bytes as Clatch does ──
const pngSize = (b) => b.length > 24 && b.readUInt32BE(0) === 0x89504e47 ? [b.readUInt32BE(16), b.readUInt32BE(20)] : null;
const jpegSize = (b) => {
  if (!(b[0] === 0xff && b[1] === 0xd8)) return null;
  for (let i = 2; i + 9 < b.length;) {
    if (b[i] !== 0xff) { i++; continue; }
    const m = b[i + 1];
    if (m === 0xd8 || m === 0x01 || (m >= 0xd0 && m <= 0xd7)) { i += 2; continue; }
    // SOFn (not DHT/JPG/DAC): length, precision, then height and width.
    if (m >= 0xc0 && m <= 0xcf && m !== 0xc4 && m !== 0xc8 && m !== 0xcc) return [b.readUInt16BE(i + 7), b.readUInt16BE(i + 5)];
    i += 2 + b.readUInt16BE(i + 2);
  }
  return null;
};
for (const [field, rule] of [["icon", { square: true, min: 512, max: 1024, kib: 1024, jpeg: false }],
                             ["banner", { minW: 3440, minH: 512, aspect: 215 / 32, kib: 2048, jpeg: true }]]) {
  const rel = manifest[field];
  if (!rel) continue;
  const file = path.join(ROOT, rel);
  if (!fs.existsSync(file)) { check(false, `clatch.json declares ${field} ${rel}, which is not in this repo`); continue; }
  const buf = fs.readFileSync(file);
  const kib = Math.round(buf.length / 1024);
  check(kib <= rule.kib, `${rel} is ${kib} KiB; the limit is ${rule.kib / 1024} MiB`);
  const size = pngSize(buf) ?? (rule.jpeg ? jpegSize(buf) : null);
  check(size, `${rel} must be a PNG${rule.jpeg ? " or a JPEG" : ""}`);
  if (!size) continue;
  const [w, h] = size;
  if (rule.square) {
    check(w === h, `${rel} is ${w}x${h}; an icon is square`);
    check(w >= rule.min && w <= rule.max, `${rel} is ${w}px; an icon is ${rule.min}-${rule.max}`);
  } else {
    check(w >= rule.minW && h >= rule.minH, `${rel} is ${w}x${h}; a banner is at least ${rule.minW}x${rule.minH}`);
    check(Math.abs(w / h - rule.aspect) < 0.05, `${rel} is ${(w / h).toFixed(2)}:1; a banner is 215:32`);
  }
}

// ── 6. the vendored engine: pinned, untouched, and wholly reachable ─────────────────
// sculta/ is upstream's tree at one commit, merged in as a subtree. package.json names that
// commit; the tree under sculta/ must be exactly that commit's tree, so no edit to
// upstream's files can slip in unnoticed.
const pin = pkg.sculta?.commit;
check(/^[0-9a-f]{40}$/.test(pin ?? ""), "package.json: sculta.commit must be the full sha of the vendored upstream commit");
const git = (...args) => {
  try { return execFileSync("git", ["-C", ROOT, ...args], { encoding: "utf8", stdio: ["ignore", "pipe", "ignore"] }).trim(); }
  catch { return null; }
};
if (pin && git("rev-parse", "--is-inside-work-tree") === "true") {
  const want = git("rev-parse", `${pin}^{tree}`);
  const shallow = git("rev-parse", "--is-shallow-repository") === "true";
  check(want !== null, shallow
    ? `sculta.commit ${pin.slice(0, 9)} is not in this shallow clone — fetch the whole history (actions/checkout: fetch-depth: 0)`
    : `sculta.commit ${pin.slice(0, 9)} is not in this repository — git fetch upstream`);
  if (want) check(git("rev-parse", "HEAD:sculta") === want,
    `sculta/ in HEAD is not upstream's tree at ${pin.slice(0, 9)} — merge upstream, never edit sculta/`);
  check(git("status", "--porcelain", "--", "sculta") === "", "sculta/ has local changes — upstream's files stay as upstream wrote them");
}

// Every verb Sculta's programs answer, reachable from ours. Read from upstream's own
// dispatch, so a verb upstream adds fails here until it is declared or documented.
const upstreamArms = (rel) => {
  const words = new Set();
  for (const m of read(rel).matchAll(/^ {8}((?:"[^"]+"\s*\|\s*)*"[^"]+")\s*=>/gm)) {
    for (const w of m[1].match(/"([^"]+)"/g)) if (!w.startsWith('"-')) words.add(w.slice(1, -1));
  }
  return [...words];
};
for (const verb of upstreamArms("sculta/crates/sculta-cli/src/main.rs")) {
  check(declared.includes(verb), `upstream \`sculta ${verb}\` is not a declared verb of this app`);
}
const helpLine = (verb) => help.split("\n").slice(help.split("\n").findIndex((l) => l.startsWith(`  sculta ${verb}`))).slice(0, 4).join("\n");
for (const [prog, ours] of [["sculta-print", "print"], ["sculta-cad", "cad"]]) {
  const line = help.split("\n").find((l) => l.startsWith(`  sculta ${ours} `)) ?? "";
  for (const sub of [...upstreamArms(`sculta/crates/${prog}/src/main.rs`), "--mcp"]) {
    check(line.includes(sub), `upstream \`${prog} ${sub}\` is missing from the \`sculta ${ours}\` line of --help`);
  }
}
// sculta-mcp's tools, each named where `sculta mcp` is documented.
const mcpSrc = read("sculta/crates/sculta-mcp/src/main.rs");
const schema = mcpSrc.slice(mcpSrc.indexOf("fn tools_schema()"), mcpSrc.indexOf("fn collect_eval_out_paths"));
const mcpHelp = helpLine("mcp");
const mcpAbout = (c.commands ?? []).find((x) => x.name === "mcp")?.about ?? "";
for (const [, tool] of schema.matchAll(/^ {12}"name": "([a-z_]+)"/gm)) {
  check(new RegExp(`\\b${tool}\\b`).test(mcpHelp) && mcpAbout.includes(tool),
    `upstream sculta-mcp has a tool \`${tool}\` that \`sculta mcp\`'s help or about does not name`);
}

// ── 7. the platforms: macOS here, Windows where its workflow exists ──────────────────
check(fs.existsSync(path.join(ROOT, ".github/workflows/windows.yml")), "the Windows depot's workflow is missing");

// ── verdict ─────────────────────────────────────────────────────────────────────────
if (problems.length) {
  console.error("✗ FAIL — the manifest and the code disagree:");
  for (const p of problems) console.error(`    · ${p}`);
  process.exit(1);
}
console.log(`✓ ${manifest.id} ${manifest.version} — a clapp:cli with ${declared.length} commands, declared, documented and routed`);
