mod control;
mod counter;
mod provider;
#[path = "provider-events.rs"]
mod provider_events;

use std::io::{self, BufRead, Write};
use std::path::Path;

use control::Control;
use counter::Counter;
use provider::Provider;

fn run() -> Result<(), String> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args.len() != 4 || args[0] != "--seed" || args[2] != "--counter" {
        return Err("usage: zenro-fake-provider --seed <u64> --counter <path>".into());
    }

    let seed = args[1]
        .to_str()
        .and_then(|value| value.parse::<u64>().ok())
        .ok_or("invalid seed")?;
    let counter = Counter::open(Path::new(&args[3])).map_err(|error| error.to_string())?;
    let mut provider = Provider::new(seed, counter);
    let mut output = io::stdout().lock();
    let mut diagnostics = io::stderr().lock();
    writeln!(diagnostics, "fixture.ready seed={seed}").map_err(|error| error.to_string())?;
    diagnostics.flush().map_err(|error| error.to_string())?;

    for line in io::stdin().lock().lines() {
        let line = line.map_err(|error| error.to_string())?;
        let control = Control::parse(&line)?;
        if provider.handle(control, &mut output, &mut diagnostics)? {
            return Ok(());
        }
    }

    if !provider.is_idle() {
        return Err("input closed with an active turn".into());
    }

    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("fixture.error: {error}");
        std::process::exit(2);
    }
}
