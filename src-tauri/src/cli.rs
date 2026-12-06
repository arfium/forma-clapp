//! The agent's CLI. `forma --help` is its only manual — Clatch ships no other doc, so a
//! verb missing from here does not exist as far as an agent is concerned.

use crate::CLI;
use serde_json::{json, Value};

const HELP: &str = "\
forma — the Clatch app template. Replace this text with what YOUR app does and how an
agent should use it; it is the whole manual an agent gets.

usage:
  forma state                   the current message, count and note
  forma set \"<text>\"            set the message
  forma bump [n]                add n to the count (default 1)
  forma say \"<text>\"            leave a note for the human, shown in the window
  forma focus                   focus the app window
  forma close                   quit the app
  forma help                    this help

Every verb above is declared in clatch.json's `connector.commands`, and nothing else is:
what you can be granted (`Bash(forma <verb>:*)`) is exactly what this help lists.

These verbs reach the app over a local socket, which a sandbox blocks. If one fails that
way, run it again with escalated permissions.

You do not poll — Clatch wakes you with the signals clatch.json declares: `changed`
(context) when the human edits something, `poke` (run) when they ask for you.";

pub async fn run(args: Vec<String>) -> ! {
    let verb = args.first().map(String::as_str).unwrap_or("help");
    let rest: Vec<String> = args.iter().skip(1).cloned().collect();

    let mut req: Value = match verb {
        "help" | "-h" | "--help" => {
            println!("{HELP}");
            std::process::exit(0);
        }
        "state" => json!({ "cmd": "state" }),
        "set" => {
            if rest.is_empty() {
                fail("usage: forma set \"<text>\"");
            }
            json!({ "cmd": "set", "text": rest.join(" ") })
        }
        "bump" => {
            let by = match rest.first() {
                None => 1,
                Some(n) => n.parse().unwrap_or_else(|_| fail("usage: forma bump [n]")),
            };
            json!({ "cmd": "bump", "by": by })
        }
        "say" => {
            if rest.is_empty() {
                fail("usage: forma say \"<text>\"");
            }
            json!({ "cmd": "say", "text": rest.join(" ") })
        }
        "focus" => json!({ "cmd": "focus" }),
        "close" => json!({ "cmd": "quit" }),
        other => fail(&format!("forma: unknown command: {other} (try: forma help)")),
    };

    // Who is calling. Clatch injects `CLATCH_AGENT_ID` into every agent's CLI shell, which
    // is how the app can wake the caller specifically rather than everyone.
    if let Some(agent) = std::env::var("CLATCH_AGENT_ID").ok().filter(|s| !s.is_empty()) {
        if let Some(obj) = req.as_object_mut() {
            obj.insert("agent".into(), Value::String(agent));
        }
    }

    match clappkit::ipc::request(CLI, &req).await {
        Ok(v) => {
            print_result(&v);
            std::process::exit(0);
        }
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1);
        }
    }
}

fn print_result(v: &Value) {
    if v.get("ok").and_then(Value::as_bool) == Some(false) {
        eprintln!("forma: {}", v.get("error").and_then(Value::as_str).unwrap_or("rejected"));
        std::process::exit(1);
    }
    let s = |k: &str| v.get(k).and_then(Value::as_str).unwrap_or("");
    println!("message: {}", s("message"));
    println!("count:   {}", v.get("count").and_then(Value::as_i64).unwrap_or(0));
    match v.get("note").and_then(Value::as_str) {
        Some(n) => println!("note:    {n}"),
        None => println!("note:    (none)"),
    }
}

fn fail(msg: &str) -> ! {
    eprintln!("{msg}");
    std::process::exit(1)
}
