//! `zenro-intake serve` runs the loopback intake server until Ctrl-C;
//! `zenro-intake create-conversation` seeds a conversation's defaults.
//! Device tokens come from a caller-provided owner-only file; none are
//! generated or stored by this program.

use std::collections::HashMap;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};

use zenro_intake::http::{AppState, Auth, bind_loopback, serve};
use zenro_intake::{Defaults, Store};

const USAGE: &str = "usage:
  zenro-intake serve --db PATH --environment ID --tokens PATH --listen 127.0.0.1:PORT [--allow-origin ORIGIN]...
  zenro-intake create-conversation --db PATH --environment ID --conversation ID
      --harness H --model M --permission-policy REF --workspace PATH
tokens file: one `device_id token` pair per line, mode 0600";

fn main() {
    if let Err(e) = run() {
        eprintln!("zenro-intake: {e}\n{USAGE}");
        std::process::exit(2);
    }
}

fn run() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let command = args.next().ok_or("missing subcommand")?;
    let (flags, origins) = parse_flags(args)?;
    let need = |k: &str| flags.get(k).cloned().ok_or(format!("missing --{k}"));
    let store =
        Store::open(Path::new(&need("db")?), &need("environment")?).map_err(|e| e.to_string())?;
    match command.as_str() {
        "create-conversation" => {
            let defaults = Defaults {
                harness: need("harness")?,
                model: need("model")?,
                permission_policy_ref: need("permission-policy")?,
                workspace: need("workspace")?,
            };
            store
                .create_conversation(&need("conversation")?, &defaults)
                .map_err(|e| e.to_string())
        }
        "serve" => {
            let addr: SocketAddr = need("listen")?
                .parse()
                .map_err(|e| format!("--listen: {e}"))?;
            let auth = Auth::new(read_tokens(&PathBuf::from(need("tokens")?))?)?;
            let runtime = tokio::runtime::Runtime::new().map_err(|e| e.to_string())?;
            runtime.block_on(async move {
                let listener = bind_loopback(addr).await.map_err(|e| e.to_string())?;
                let local = listener.local_addr().map_err(|e| e.to_string())?;
                eprintln!("zenro-intake: listening on http://{local} (loopback only)");
                let shutdown = async {
                    let _ = tokio::signal::ctrl_c().await;
                };
                serve(listener, AppState::new(store, auth, origins), shutdown)
                    .await
                    .map_err(|e| e.to_string())
            })
        }
        other => Err(format!("unknown subcommand {other}")),
    }
}

fn parse_flags(
    args: impl Iterator<Item = String>,
) -> Result<(HashMap<String, String>, Vec<String>), String> {
    let mut flags = HashMap::new();
    let mut origins = Vec::new();
    let mut args = args;
    while let Some(flag) = args.next() {
        let name = flag
            .strip_prefix("--")
            .ok_or(format!("unexpected argument {flag}"))?;
        let value = args.next().ok_or(format!("--{name} needs a value"))?;
        if name == "allow-origin" {
            origins.push(value);
        } else if flags.insert(name.to_owned(), value).is_some() {
            return Err(format!("--{name} given twice"));
        }
    }
    Ok((flags, origins))
}

fn read_tokens(path: &Path) -> Result<Vec<(String, String)>, String> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(path)
            .map_err(|e| e.to_string())?
            .permissions()
            .mode();
        if mode & 0o077 != 0 {
            return Err(format!(
                "{} must not be group/other accessible",
                path.display()
            ));
        }
    }
    let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    text.lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
        .map(
            |l| match l.split_whitespace().collect::<Vec<_>>().as_slice() {
                [device, token] => Ok(((*device).to_owned(), (*token).to_owned())),
                _ => Err("tokens file lines must be `device_id token`".to_owned()),
            },
        )
        .collect()
}
