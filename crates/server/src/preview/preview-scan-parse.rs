use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

use crate::process::marker::ORIGIN_VAR;

/* a listening socket, reachable on these loopback addresses */
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SocketRow {
    pub pid: u32,
    pub port: u16,
    pub hosts: Vec<IpAddr>,
}

pub const LOOPBACKS: [IpAddr; 2] = [
    IpAddr::V4(Ipv4Addr::LOCALHOST),
    IpAddr::V6(Ipv6Addr::LOCALHOST),
];

/* /proc/net/tcp "0100007F:1435" style; unspecified means loopback works */
#[cfg(any(target_os = "linux", test))]
pub fn proc_net_row(field: &str, ipv6: bool) -> Option<(u16, Vec<IpAddr>)> {
    let (host, port) = field.split_once(':')?;
    let port = u16::from_str_radix(port, 16).ok()?;
    let ip = match ipv6 {
        true => IpAddr::V6(proc_v6(host)?),
        false => IpAddr::V4(Ipv4Addr::from(
            u32::from_str_radix(host, 16).ok()?.to_le_bytes(),
        )),
    };

    match ip {
        ip if ip.is_unspecified() => Some((port, LOOPBACKS.to_vec())),
        ip if ip == Ipv4Addr::LOCALHOST || ip == Ipv6Addr::LOCALHOST => Some((port, vec![ip])),
        _ => None,
    }
}

#[cfg(any(target_os = "linux", test))]
fn proc_v6(host: &str) -> Option<Ipv6Addr> {
    if host.len() != 32 {
        return None;
    }

    let mut bytes = [0; 16];

    for (index, chunk) in host.as_bytes().as_chunks::<8>().0.iter().enumerate() {
        let word = u32::from_str_radix(std::str::from_utf8(chunk).ok()?, 16).ok()?;

        bytes[index * 4..index * 4 + 4].copy_from_slice(&word.to_le_bytes());
    }

    Some(Ipv6Addr::from(bytes))
}

/* KERN_PROCARGS2: argc, exec path, padding, argv, then the environment */
#[cfg(any(target_os = "macos", test))]
pub fn procargs_environment(buffer: &[u8]) -> Option<Vec<u8>> {
    let argc = i32::from_ne_bytes(buffer.get(..4)?.try_into().ok()?);
    let rest = buffer.get(4..)?;
    let rest = &rest[rest.iter().position(|byte| *byte == 0)?..];
    let rest = &rest[rest
        .iter()
        .position(|byte| *byte != 0)
        .unwrap_or(rest.len())..];
    let mut entries = rest.split(|byte| *byte == 0);

    for _ in 0..argc.max(0) {
        entries.next()?;
    }

    let mut environment = Vec::new();

    for entry in entries.take_while(|entry| !entry.is_empty()) {
        environment.extend_from_slice(entry);
        environment.push(0);
    }

    Some(environment)
}

/* the chat id a process was started for, from a NUL-separated environment */
pub fn origin_in(environment: &[u8]) -> Option<String> {
    let prefix = format!("{ORIGIN_VAR}=");

    environment
        .split(|byte| *byte == 0)
        .find_map(|entry| entry.strip_prefix(prefix.as_bytes()))
        .map(|value| String::from_utf8_lossy(value).into_owned())
        .filter(|value| !value.is_empty())
}

#[cfg(test)]
#[path = "preview-scan-parse-tests.rs"]
mod tests;
