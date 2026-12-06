#!/usr/bin/env node
// A picture that fails to load must not take the window with it.
//
// index.html's first script is the window's last resort: it replaces the whole window with
// the reason when the app's code throws or fails to load. It once did the same for a
// picture a CDN refused (instagram-clapp 0.3.1, every start on Windows). This runs
// that script as written, in a stand-in for the webview, and fires the events a webview
// fires. Node only — it runs on the Windows builder in .github/smoke.sh too.
import fs from "node:fs";
import path from "node:path";
import vm from "node:vm";
import { fileURLToPath } from "node:url";

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const html = fs.readFileSync(path.join(ROOT, "index.html"), "utf8");
const inline = html.match(/<script>([\s\S]*?)<\/script>/);
if (!inline) throw new Error("index.html has no inline error handler");

const FINE = "<div>the window</div>";
let failed = 0;

function run(name, event, expectKept, expectText) {
  const root = { innerHTML: FINE };
  const listeners = [];
  const window = { addEventListener: (type, fn, capture) => type === "error" && listeners.push({ fn, capture }) };
  const document = { getElementById: (id) => (id === "root" ? root : null) };
  vm.runInNewContext(inline[1], { window, document, String });
  if (listeners.length !== 1 || listeners[0].capture !== true) {
    console.error(`✗ ${name}: expected one capture-phase error listener`);
    failed++;
    return;
  }
  const ev = typeof event === "function" ? event(window) : event;
  listeners[0].fn(ev);
  const kept = root.innerHTML === FINE;
  const ok = kept === expectKept && (!expectText || root.innerHTML.includes(expectText));
  console.log(`${ok ? "✓" : "✗"} ${name}${ok ? "" : ` — window now: ${root.innerHTML.slice(0, 120)}`}`);
  if (!ok) failed++;
}

const CDN =
  "https://cdn.example.com/avatar.png";

// A CDN that refuses a picture: CORP same-origin does this in WebView2 and WKWebView.
run("a picture that fails to load leaves the window standing", { target: { tagName: "IMG", src: CDN } }, true);
run("a video that fails to load leaves it standing", { target: { tagName: "VIDEO", src: "asset://x.mp4" } }, true);
run("a <source> that fails leaves it standing", { target: { tagName: "SOURCE", src: "asset://x.mov" } }, true);

// What the handler is for, still caught.
run("a script that throws still shows why", (w) => ({ target: w, message: "TypeError: x is undefined" }), false, "TypeError");
run("the app's code that fails to load still shows why",
  { target: { tagName: "SCRIPT", src: "tauri://localhost/assets/index.js" } }, false, "failed to load tauri://localhost/assets/index.js");
run("its stylesheet too", { target: { tagName: "LINK", href: "tauri://localhost/assets/index.css" } }, false, "index.css");

if (failed) {
  console.error(`test-window: ${failed} failed`);
  process.exit(1);
}
console.log("test-window: ok");
