use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};

use serde::Deserialize;

use crate::remote::error::RemoteError;

#[derive(Deserialize)]
struct StatusJson {
    listening: Option<String>,
}

/* an unspecified bind is reached through loopback */
fn reachable(addr: SocketAddr) -> SocketAddr {
    match addr.ip() {
        ip if ip.is_unspecified() => {
            let loopback = match ip {
                IpAddr::V4(_) => IpAddr::V4(Ipv4Addr::LOCALHOST),
                IpAddr::V6(_) => IpAddr::V6(Ipv6Addr::LOCALHOST),
            };

            SocketAddr::new(loopback, addr.port())
        }
        _ => addr,
    }
}

/* remote text is only ever parsed, never interpolated */
pub fn parse_listener(stdout: &[u8]) -> Result<SocketAddr, RemoteError> {
    let status: StatusJson = serde_json::from_slice(stdout)
        .map_err(|error| RemoteError::Other(format!("unreadable markhor status: {error}")))?;
    let text = status
        .listening
        .ok_or_else(|| RemoteError::Other("markhor status has no listening address".to_owned()))?;
    let addr: SocketAddr = text.parse().map_err(|_| {
        RemoteError::Other("markhor status listening address is invalid".to_owned())
    })?;

    Ok(reachable(addr))
}
