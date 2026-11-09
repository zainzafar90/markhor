use std::net::Ipv6Addr;
use std::path::Path;

use crate::access::device_pairing::{Grant, start_pairing_granting};
use crate::access::device_store::now_unix;
use crate::access::token::load_existing_token;

pub const DEFAULT_PAIR_HOST: &str = "127.0.0.1:7420";

/* link holds one-use code, never a token */
pub fn pair_url(data_dir: &Path, host: &str, name: &str, grant: Grant) -> Result<String, String> {
    let host = parse_pair_host(host)?;

    load_existing_token(data_dir)?;

    let code = start_pairing_granting(data_dir, name, now_unix()?, true, grant)?;

    Ok(format!("{}/#pair={code}", link_origin(host)))
}

/* :443 means tailscale serve's HTTPS */
pub fn link_origin(host: &str) -> String {
    match host.strip_suffix(":443") {
        Some(name) => format!("https://{name}"),
        None => format!("http://{host}"),
    }
}

/* lands in a URL; allow only host characters */
pub fn parse_pair_host(text: &str) -> Result<&str, String> {
    let invalid = || format!("--host {text} must be HOST:PORT, like box.tailnet.ts.net:7420");
    let (host, port) = text.rsplit_once(':').ok_or_else(invalid)?;
    let port_ok = port.parse::<u16>().is_ok_and(|port| port != 0);
    let host_ok = match host
        .strip_prefix('[')
        .and_then(|rest| rest.strip_suffix(']'))
    {
        Some(v6) => v6.parse::<Ipv6Addr>().is_ok(),
        None => is_host_name(host),
    };

    if !port_ok || !host_ok {
        return Err(invalid());
    }

    Ok(text)
}

fn is_host_name(host: &str) -> bool {
    let allowed = |byte: u8| byte.is_ascii_alphanumeric() || byte == b'.' || byte == b'-';

    !host.is_empty() && host.len() <= 253 && host.bytes().all(allowed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn port_443_links_use_https_for_tailscale_serve() {
        assert_eq!(
            link_origin("vps.tail1.ts.net:443"),
            "https://vps.tail1.ts.net"
        );
        assert_eq!(link_origin("100.64.0.1:7420"), "http://100.64.0.1:7420");
    }

    #[test]
    fn host_and_port_forms_are_checked() {
        for good in ["127.0.0.1:7420", "box.tail1234.ts.net:80", "[fd7a::1]:7420"] {
            assert_eq!(parse_pair_host(good), Ok(good));
        }

        let bad = [
            "box",
            "box:",
            "box:0",
            "box:70000",
            ":7420",
            "fd7a::1:7420",
            "[nope]:7420",
            "evil.com/#x:7420",
            "a b:7420",
        ];

        for text in bad {
            assert!(parse_pair_host(text).is_err(), "{text} should be refused");
        }
    }
}
