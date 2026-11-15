use serde::{Deserialize, Serialize};

/* where Tailscale HTTPS for this server stands */
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Phase {
    NotInstalled,
    NotLoggedIn,
    Stopped,
    HttpsDisabled,
    /* another service holds HTTPS port 443 */
    PortTaken,
    /* tried and failed; trying again may work */
    Unavailable,
    Off,
    On,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TailnetHttps {
    pub phase: Phase,
    /* https://<machine>.<tailnet>.ts.net, when known */
    pub address: Option<String>,
    pub message: Option<String>,
}

impl TailnetHttps {
    pub fn blocked(phase: Phase) -> Self {
        Self {
            phase,
            address: None,
            message: Some(blocked_message(phase).to_owned()),
        }
    }

    pub fn unavailable(message: impl Into<String>) -> Self {
        Self {
            phase: Phase::Unavailable,
            address: None,
            message: Some(message.into()),
        }
    }

    pub fn at(phase: Phase, address: String) -> Self {
        Self {
            phase,
            address: Some(address),
            message: None,
        }
    }
}

fn blocked_message(phase: Phase) -> &'static str {
    match phase {
        Phase::NotInstalled => {
            "Tailscale is not installed on this machine. Install it from tailscale.com, then try again."
        }
        Phase::NotLoggedIn => {
            "Tailscale is not signed in. Open Tailscale on this machine and sign in."
        }
        Phase::Stopped => "Tailscale is turned off. Turn it on, then try again.",
        Phase::HttpsDisabled => {
            "Turn on HTTPS certificates in the Tailscale admin console (DNS page), then try again."
        }
        Phase::PortTaken => {
            "HTTPS port 443 on this machine's Tailscale is already shared, maybe by an older Markhor. If so, run \"tailscale serve --https=443 off\" in Terminal, then try again."
        }
        Phase::Unavailable => "Tailscale did not answer. Try again in a moment.",
        Phase::Off | Phase::On => "",
    }
}

/* what `tailscale status --json` says about this machine */
#[derive(Debug, PartialEq, Eq)]
pub enum Node {
    Blocked(Phase),
    /* MagicDNS name, no trailing dot */
    Ready(String),
}

pub fn read_node(text: &str) -> Result<Node, String> {
    let json: serde_json::Value =
        serde_json::from_str(text).map_err(|error| format!("unreadable status: {error}"))?;
    let backend = json.get("BackendState").and_then(|v| v.as_str());

    match backend {
        Some("NeedsLogin" | "NeedsMachineAuth") => return Ok(Node::Blocked(Phase::NotLoggedIn)),
        Some("Stopped") => return Ok(Node::Blocked(Phase::Stopped)),
        Some("Running") => {}
        other => return Err(format!("unexpected Tailscale state {other:?}")),
    }

    let own = json.get("Self");
    let name = own
        .and_then(|node| node.get("DNSName"))
        .and_then(|v| v.as_str())
        .map(|name| name.trim().trim_end_matches('.'))
        .filter(|name| is_dns_name(name));
    let caps = own
        .and_then(|node| node.get("CapMap"))
        .and_then(|v| v.as_object());
    let https_missing = caps.is_some_and(|caps| !caps.contains_key("https"));

    match name {
        Some(name) if !https_missing => Ok(Node::Ready(name.to_owned())),
        _ => Ok(Node::Blocked(Phase::HttpsDisabled)),
    }
}

/* lands in a link */
fn is_dns_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 253
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'.' || byte == b'-')
}
