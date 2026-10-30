use std::io::Read;
use std::path::PathBuf;

use clap::{Args, Subcommand};

use crate::access::device_token::device_id_of;
use crate::peer::store::{add_peer, load_peers, remove_peer};
use crate::serve_cli::resolve_data_dir;

#[derive(Debug, Subcommand)]
pub enum PeerCommand {
    #[command(about = "Add or replace a peer; its token comes from stdin or --token-file")]
    Add(PeerAddArgs),
    #[command(about = "List peers (tokens are never printed)")]
    List(PeerListArgs),
    #[command(about = "Forget a peer")]
    Remove(PeerRemoveArgs),
}

#[derive(Debug, Args)]
pub struct PeerAddArgs {
    #[arg(help = "Short id used in URLs, like mac")]
    pub name: String,
    #[arg(help = "The peer's address, like http://mac.tailnet.ts.net:7420")]
    pub url: String,
    #[arg(
        long,
        help = "File holding the token the peer minted (markhor device add)"
    )]
    pub token_file: Option<PathBuf>,
    #[arg(long)]
    pub data_dir: Option<PathBuf>,
}

#[derive(Debug, Args)]
pub struct PeerListArgs {
    #[arg(long)]
    pub data_dir: Option<PathBuf>,
}

#[derive(Debug, Args)]
pub struct PeerRemoveArgs {
    pub name: String,
    #[arg(long)]
    pub data_dir: Option<PathBuf>,
}

pub fn run_peer(command: PeerCommand) -> Result<String, String> {
    match command {
        PeerCommand::Add(args) => {
            let data_dir = resolve_data_dir(args.data_dir)?;
            let token = read_token(args.token_file)?;
            let peer = add_peer(&data_dir, &args.name, &args.url, &token)
                .map_err(|error| naming_unused_device(error, &token))?;

            Ok(format!("peer {} at {} saved", peer.name, peer.url))
        }
        PeerCommand::List(args) => {
            let peers = load_peers(&resolve_data_dir(args.data_dir)?)?;
            let lines: Vec<String> = peers
                .iter()
                .map(|peer| format!("{}\t{}", peer.name, peer.url))
                .collect();

            Ok(if lines.is_empty() {
                "no peers".to_owned()
            } else {
                lines.join("\n")
            })
        }
        PeerCommand::Remove(args) => {
            if remove_peer(&resolve_data_dir(args.data_dir)?, &args.name)? {
                Ok(format!("peer {} removed", args.name))
            } else {
                Err(format!("no peer named {}", args.name))
            }
        }
    }
}

/* the token is the only line; extra output is not a mint */
fn read_token(file: Option<PathBuf>) -> Result<String, String> {
    let text = match file {
        Some(path) => std::fs::read_to_string(&path)
            .map_err(|error| format!("cannot read {}: {error}", path.display()))?,
        None => {
            let mut text = String::new();

            std::io::stdin()
                .lock()
                .read_to_string(&mut text)
                .map_err(|error| format!("cannot read the token from stdin: {error}"))?;

            text
        }
    };
    let mut lines = text.lines().map(str::trim).filter(|line| !line.is_empty());

    match (lines.next(), lines.next()) {
        (Some(token), None) => Ok(token.to_owned()),
        (Some(_), Some(_)) => {
            Err("expected only the token, found more output; nothing saved".to_owned())
        }
        (None, _) => Err("the token is empty".to_owned()),
    }
}

/* a refused add leaves the minted device live on the other machine */
fn naming_unused_device(error: String, token: &str) -> String {
    match device_id_of(token) {
        Some(id) => format!(
            "{error}; the token (device {id}) is unused, revoke it on the machine that minted it: markhor device revoke {id}"
        ),
        None => error,
    }
}

#[cfg(test)]
#[path = "peer-cli-tests.rs"]
mod tests;
