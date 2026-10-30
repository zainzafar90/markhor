use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};

/* loopback, RFC 1918, CGNAT/Tailscale, IPv6 ULA */
pub fn is_private_bind(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => is_private_v4(v4),
        IpAddr::V6(v6) => match v6.to_ipv4_mapped() {
            Some(v4) => is_private_v4(v4),
            None => is_private_v6(v6),
        },
    }
}

fn is_private_v4(ip: Ipv4Addr) -> bool {
    let [first, second, ..] = ip.octets();
    let shared_cgnat = first == 100 && (second & 0xc0) == 64;

    ip.is_loopback() || ip.is_private() || shared_cgnat
}

fn is_private_v6(ip: Ipv6Addr) -> bool {
    let unique_local = (ip.segments()[0] & 0xfe00) == 0xfc00;

    ip.is_loopback() || unique_local
}

pub fn check_bind(addr: SocketAddr, allow_public: bool) -> Result<(), String> {
    if allow_public || is_private_bind(addr.ip()) {
        return Ok(());
    }

    Err(format!(
        "refusing to bind {addr}: it is not a loopback, private or Tailscale address, \
         and Markhor speaks plain HTTP, so the access token would travel unencrypted. \
         Bind a private or Tailscale address, or put a TLS proxy in front and pass \
         --allow-public-bind"
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn private(text: &str) -> bool {
        is_private_bind(text.parse().unwrap())
    }

    #[test]
    fn loopback_private_and_tailscale_ranges_are_allowed() {
        let allowed = [
            "127.0.0.1",
            "127.255.0.9",
            "10.0.0.1",
            "172.16.0.1",
            "172.31.255.255",
            "192.168.1.20",
            "100.64.0.1",
            "100.127.255.254",
            "::1",
            "fc00::1",
            "fd7a:115c:a1e0::1",
            "::ffff:192.168.1.20",
        ];

        for ip in allowed {
            assert!(private(ip), "{ip} should be allowed");
        }
    }

    #[test]
    fn unspecified_public_and_edge_addresses_are_refused() {
        let refused = [
            "0.0.0.0",
            "::",
            "8.8.8.8",
            "172.15.255.255",
            "172.32.0.1",
            "100.63.255.255",
            "100.128.0.1",
            "169.254.1.1",
            "192.169.0.1",
            "fe80::1",
            "fe00::1",
            "2001:db8::1",
            "::ffff:8.8.8.8",
        ];

        for ip in refused {
            assert!(!private(ip), "{ip} should be refused");
        }
    }

    #[test]
    fn the_flag_overrides_and_the_message_names_the_risk() {
        let public: SocketAddr = "0.0.0.0:7420".parse().unwrap();
        let error = check_bind(public, false).unwrap_err();

        assert!(error.contains("unencrypted"), "{error}");
        assert!(error.contains("--allow-public-bind"), "{error}");
        assert!(check_bind(public, true).is_ok());
        assert!(check_bind("127.0.0.1:0".parse().unwrap(), false).is_ok());
    }
}
