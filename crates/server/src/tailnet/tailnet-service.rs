use std::net::SocketAddr;
use std::time::Duration;

use crate::tailnet::cli::{CliError, Tailscale};
use crate::tailnet::serve_config::{Fronting, HTTPS_PORT, fronting, local_target};
use crate::tailnet::state::{Node, Phase, TailnetHttps, read_node};

const READ_DEADLINE: Duration = Duration::from_secs(5);
const CHANGE_DEADLINE: Duration = Duration::from_secs(15);

fn failed(error: CliError) -> TailnetHttps {
    match error {
        CliError::NotInstalled => TailnetHttps::blocked(Phase::NotInstalled),
        CliError::TimedOut => {
            TailnetHttps::unavailable("Tailscale took too long to answer. Try again.")
        }
        CliError::Failed(code) => {
            tracing::warn!(?code, "tailscale command failed");

            TailnetHttps::blocked(Phase::Unavailable)
        }
    }
}

fn unreadable(detail: &str) -> TailnetHttps {
    tracing::warn!(detail, "tailscale output unreadable");

    TailnetHttps::blocked(Phase::Unavailable)
}

pub async fn read(tailscale: Option<&Tailscale>, listen: SocketAddr) -> TailnetHttps {
    let Some(tailscale) = tailscale else {
        return TailnetHttps::blocked(Phase::NotInstalled);
    };
    let status = match tailscale.run(&["status", "--json"], READ_DEADLINE).await {
        Ok(text) => text,
        Err(error) => return failed(error),
    };
    let host = match read_node(&status) {
        Ok(Node::Ready(host)) => host,
        Ok(Node::Blocked(phase)) => return TailnetHttps::blocked(phase),
        Err(detail) => return unreadable(&detail),
    };
    let serve = match tailscale
        .run(&["serve", "status", "--json"], READ_DEADLINE)
        .await
    {
        Ok(text) => text,
        Err(error) => return failed(error),
    };
    let address = format!("https://{host}");

    match fronting(&serve, listen) {
        Ok(Fronting::Ours) => TailnetHttps::at(Phase::On, address),
        Ok(Fronting::Free) => TailnetHttps::at(Phase::Off, address),
        Ok(Fronting::Elsewhere) => TailnetHttps::blocked(Phase::PortTaken),
        Err(detail) => unreadable(&detail),
    }
}

/* Err holds the words to show */
pub async fn turn_on(
    tailscale: Option<&Tailscale>,
    listen: SocketAddr,
) -> Result<TailnetHttps, String> {
    let now = read(tailscale, listen).await;

    match now.phase {
        Phase::On => return Ok(now),
        Phase::Off => {}
        _ => return Err(refusal(now)),
    }

    let tailscale = tailscale.ok_or_else(|| refusal(TailnetHttps::blocked(Phase::NotInstalled)))?;
    let https = format!("--https={HTTPS_PORT}");
    let target = local_target(listen);

    tailscale
        .run(&["serve", "--bg", &https, &target], CHANGE_DEADLINE)
        .await
        .map_err(|error| refusal(failed(error)))?;

    confirm(tailscale, listen, Phase::On).await
}

pub async fn turn_off(
    tailscale: Option<&Tailscale>,
    listen: SocketAddr,
) -> Result<TailnetHttps, String> {
    let now = read(tailscale, listen).await;

    match now.phase {
        Phase::Off => return Ok(now),
        Phase::On => {}
        _ => return Err(refusal(now)),
    }

    let tailscale = tailscale.ok_or_else(|| refusal(TailnetHttps::blocked(Phase::NotInstalled)))?;
    let https = format!("--https={HTTPS_PORT}");

    tailscale
        .run(&["serve", &https, "--set-path=/", "off"], CHANGE_DEADLINE)
        .await
        .map_err(|error| refusal(failed(error)))?;

    confirm(tailscale, listen, Phase::Off).await
}

async fn confirm(
    tailscale: &Tailscale,
    listen: SocketAddr,
    wanted: Phase,
) -> Result<TailnetHttps, String> {
    let after = read(Some(tailscale), listen).await;

    match after.phase == wanted {
        true => Ok(after),
        false => Err("Tailscale accepted the change but it did not take effect. Check Tailscale, then try again.".to_owned()),
    }
}

fn refusal(state: TailnetHttps) -> String {
    state
        .message
        .unwrap_or_else(|| "Tailscale HTTPS cannot change right now.".to_owned())
}
