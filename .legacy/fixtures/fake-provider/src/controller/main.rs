mod event;
mod state;
mod store;

use std::io::{self, BufRead, Write};
use std::path::Path;

use state::State;
use store::Store;

fn marker(diagnostics: &mut impl Write, name: &str) -> Result<(), String> {
    writeln!(diagnostics, "controller.{name}").map_err(|e| e.to_string())?;
    diagnostics.flush().map_err(|e| e.to_string())
}

fn run() -> Result<(), String> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args.len() != 2 || args[0] != "--state" {
        return Err("usage: zenro-fixture-controller --state <path>".into());
    }
    let mut store = Store::open(Path::new(&args[1]))?;
    let mut output = io::stdout().lock();
    let mut diagnostics = io::stderr().lock();
    let mut pending: Option<State> = None;
    let mut can_send = false;
    marker(&mut diagnostics, "ready")?;
    for line in io::stdin().lock().lines() {
        let line = line.map_err(|e| e.to_string())?;
        if let Some(raw) = line.strip_prefix("event ") {
            if pending.is_some() || can_send {
                return Err("persist or send before receiving another event".into());
            }
            let event: serde_json::Value = serde_json::from_str(raw).map_err(|e| e.to_string())?;
            let next = store.state.observe(event.clone())?;
            pending = Some(next);
            marker(
                &mut diagnostics,
                &format!("received {}", event["type"].as_str().unwrap()),
            )?;
            continue;
        }
        let words: Vec<_> = line.split_whitespace().collect();
        match words.as_slice() {
            ["dispatch", id, mode] if pending.is_none() => {
                store.save(store.state.begin(id, mode)?)?;
                can_send = true;
                marker(&mut diagnostics, "before_send")?;
            }
            ["send"] if can_send && pending.is_none() => {
                can_send = false;
                writeln!(
                    output,
                    "submit {} {}",
                    store.state.command_id.as_ref().unwrap(),
                    store.state.mode.as_ref().unwrap()
                )
                .map_err(|e| e.to_string())?;
                output.flush().map_err(|e| e.to_string())?;
                marker(&mut diagnostics, "sent")?;
            }
            ["persist"] => {
                let next = pending.take().ok_or("no received event to persist")?;
                let kind = next.raw_events.last().unwrap()["type"]
                    .as_str()
                    .unwrap()
                    .to_string();
                store.save(next)?;
                marker(&mut diagnostics, &format!("persisted {kind}"))?;
            }
            ["quit"] => return Ok(()),
            ["crash"] => std::process::exit(87),
            _ => return Err("invalid or unsafe controller control".into()),
        }
    }
    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("controller.error: {error}");
        std::process::exit(2);
    }
}
