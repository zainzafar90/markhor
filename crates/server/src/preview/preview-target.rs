use std::net::{Ipv4Addr, Ipv6Addr, SocketAddr};

pub const FIRST_PORT: u16 = 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    NotLoopback,
    Privileged,
    Reserved,
}

impl Refusal {
    pub fn message(self) -> &'static str {
        match self {
            Self::NotLoopback => "previews reach 127.0.0.1 and ::1 only",
            Self::Privileged => "previews reach ports 1024 and above only",
            Self::Reserved => "that port belongs to Zenro or an agent",
        }
    }
}

/* the one gate every upstream passes; nothing else is ever dialled */
pub fn check_upstream(addr: SocketAddr, reserved: &[u16]) -> Result<SocketAddr, Refusal> {
    let ip = addr.ip();

    if ip != Ipv4Addr::LOCALHOST && ip != Ipv6Addr::LOCALHOST {
        return Err(Refusal::NotLoopback);
    }

    if addr.port() < FIRST_PORT {
        return Err(Refusal::Privileged);
    }

    if reserved.contains(&addr.port()) {
        return Err(Refusal::Reserved);
    }

    Ok(addr)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(text: &str) -> Result<SocketAddr, Refusal> {
        check_upstream(text.parse().unwrap(), &[7420])
    }

    #[test]
    fn only_the_two_loopback_addresses_are_ever_dialled() {
        assert!(check("127.0.0.1:5173").is_ok());
        assert!(check("[::1]:5173").is_ok());

        for text in [
            "169.254.169.254:8080",
            "10.0.0.5:8080",
            "100.64.0.1:8080",
            "0.0.0.0:8080",
            "127.0.0.2:8080",
            "[::ffff:127.0.0.1]:8080",
            "[fe80::1]:8080",
        ] {
            assert_eq!(check(text), Err(Refusal::NotLoopback), "{text}");
        }
    }

    #[test]
    fn ports_below_1024_are_refused() {
        assert_eq!(check("127.0.0.1:80"), Err(Refusal::Privileged));
        assert_eq!(check("127.0.0.1:1023"), Err(Refusal::Privileged));
        assert!(check("127.0.0.1:1024").is_ok());
    }

    #[test]
    fn zenros_own_and_agent_ports_are_refused() {
        assert_eq!(check("127.0.0.1:7420"), Err(Refusal::Reserved));
        assert_eq!(check("[::1]:7420"), Err(Refusal::Reserved));
    }
}
