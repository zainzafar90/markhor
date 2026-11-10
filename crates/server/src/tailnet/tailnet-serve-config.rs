use std::net::{IpAddr, Ipv4Addr, SocketAddr};

pub const HTTPS_PORT: &str = "443";

/* what `tailscale serve` does with HTTPS port 443 */
#[derive(Debug, PartialEq, Eq)]
pub enum Fronting {
    Free,
    Ours,
    Elsewhere,
}

/* App Store Tailscale proxies to loopback only */
pub fn loopback_addr(listen: SocketAddr) -> SocketAddr {
    SocketAddr::new(Ipv4Addr::LOCALHOST.into(), listen.port())
}

pub fn needs_loopback(listen: SocketAddr) -> bool {
    let ip = listen.ip();

    !(ip == IpAddr::from(Ipv4Addr::LOCALHOST) || ip.is_unspecified())
}

pub fn local_target(listen: SocketAddr) -> String {
    format!("http://{}", loopback_addr(listen))
}

pub fn fronting(text: &str, listen: SocketAddr) -> Result<Fronting, String> {
    let json: serde_json::Value =
        serde_json::from_str(text).map_err(|error| format!("unreadable serve status: {error}"))?;
    let ours = local_target(listen);
    let Some(web) = json.get("Web").and_then(|web| web.as_object()) else {
        return Ok(Fronting::Free);
    };
    let mut found = Fronting::Free;

    for (host, site) in web {
        if !host.ends_with(&format!(":{HTTPS_PORT}")) {
            continue;
        }

        let proxy = site
            .pointer("/Handlers/~1/Proxy")
            .and_then(|proxy| proxy.as_str())
            .map(|proxy| proxy.trim_end_matches('/'));

        match proxy {
            Some(proxy) if proxy == ours => return Ok(Fronting::Ours),
            _ => found = Fronting::Elsewhere,
        }
    }

    Ok(found)
}
