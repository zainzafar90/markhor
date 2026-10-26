use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};

use crate::process::marker::ORIGIN_VAR;

/* a listening socket, reachable on these loopback addresses */
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SocketRow {
    pub pid: u32,
    pub port: u16,
    pub hosts: Vec<IpAddr>,
}

const LOOPBACKS: [IpAddr; 2] = [
    IpAddr::V4(Ipv4Addr::LOCALHOST),
    IpAddr::V6(Ipv6Addr::LOCALHOST),
];

/* lsof -F0pn, after Zeron comet/crates/preview/src/discovery.rs */
#[cfg(any(target_os = "macos", test))]
pub fn parse_lsof_sockets(output: &[u8]) -> Vec<SocketRow> {
    let mut pid = 0;
    let mut rows = Vec::new();

    for field in output.split(|byte| *byte == 0) {
        let field = String::from_utf8_lossy(field);
        let field = field.trim_start_matches('\n');

        if let Some(value) = field.strip_prefix('p') {
            pid = value.parse().unwrap_or(0);
        }

        if let (Some(name), true) = (field.strip_prefix('n'), pid != 0)
            && let Some((port, hosts)) = listen_name(name)
        {
            rows.push(SocketRow { pid, port, hosts });
        }
    }

    rows
}

#[cfg(any(target_os = "macos", test))]
fn listen_name(name: &str) -> Option<(u16, Vec<IpAddr>)> {
    if let Some(port) = name.strip_prefix("*:") {
        return Some((port.parse().ok()?, LOOPBACKS.to_vec()));
    }

    let address: SocketAddr = name.parse().ok()?;

    match address.ip() {
        ip if ip.is_unspecified() => Some((address.port(), LOOPBACKS.to_vec())),
        ip if ip == Ipv4Addr::LOCALHOST || ip == Ipv6Addr::LOCALHOST => {
            Some((address.port(), vec![ip]))
        }
        _ => None,
    }
}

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

    for (index, chunk) in host.as_bytes().chunks_exact(8).enumerate() {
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
