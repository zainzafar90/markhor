use std::net::{IpAddr, SocketAddr};

pub const HTTPS_PORT: &str = "443";

/* what `tailscale serve` does with HTTPS port 443 */
#[derive(Debug, PartialEq, Eq)]
pub enum Fronting {
    Free,
    Ours,
    Elsewhere,
}

/* the loopback address when bound to every interface */
pub fn local_target(listen: SocketAddr) -> String {
    let ip = match listen.ip() {
        IpAddr::V4(ip) if ip.is_unspecified() => IpAddr::from([127, 0, 0, 1]),
        IpAddr::V6(ip) if ip.is_unspecified() => IpAddr::from([127, 0, 0, 1]),
        ip => ip,
    };

    format!("http://{}", SocketAddr::new(ip, listen.port()))
}

pub fn fronting(text: &str, listen: SocketAddr) -> Result<Fronting, String> {
    let json: serde_json::Value =
        serde_json::from_str(text).map_err(|error| format!("unreadable serve status: {error}"))?;
    let ours = local_target(listen);
    let alias = format!("http://localhost:{}", listen.port());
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
            Some(proxy) if proxy == ours || proxy == alias => return Ok(Fronting::Ours),
            _ => found = Fronting::Elsewhere,
        }
    }

    Ok(found)
}
