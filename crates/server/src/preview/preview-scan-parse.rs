use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

use markhor_contract::agent_mcp::ORIGIN_VAR;

/* a process started by an old build carries this */
const LEGACY_ORIGIN_VAR: &str = "ZENRO_ORIGIN";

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

#[cfg(any(target_os = "linux", test))]
pub fn proc_net_row(field: &str, ipv6: bool) -> Option<(u16, Vec<IpAddr>)> {
    let (host, port) = field.split_once(':')?;
    let port = u16::from_str_radix(port, 16).ok()?;
    let ip = match ipv6 {
        /* a v4-mapped listener serves that v4 address, and must be seen doing so */
        true => {
            let v6 = proc_v6(host)?;

            v6.to_ipv4_mapped().map_or(IpAddr::V6(v6), IpAddr::V4)
        }
        false => IpAddr::V4(Ipv4Addr::from(
            u32::from_str_radix(host, 16).ok()?.to_le_bytes(),
        )),
    };

    match ip {
        /* tcp6 cannot say whether a wildcard is v6-only; sweeps check who else listens */
        IpAddr::V4(ip) if ip.is_unspecified() => {
            Some((port, vec![IpAddr::V4(Ipv4Addr::LOCALHOST)]))
        }
        ip if ip.is_unspecified() => Some((port, LOOPBACKS.to_vec())),
        ip if ip == Ipv4Addr::LOCALHOST || ip == Ipv6Addr::LOCALHOST => Some((port, vec![ip])),
        _ => None,
    }
}

/* only a missing table (no IPv6) may be skipped; a half-read table hides listeners */
#[cfg(any(target_os = "linux", test))]
pub fn table_text(file: &str, read: std::io::Result<String>) -> Result<Option<String>, String> {
    match read {
        Ok(text) => Ok(Some(text)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(format!("cannot read {file}: {error}")),
    }
}

/* IPv4 always exists, so a missing table means the listeners are not all seen */
#[cfg(any(target_os = "linux", test))]
pub fn required_table_text(file: &str, read: std::io::Result<String>) -> Result<String, String> {
    table_text(file, read)?.ok_or_else(|| format!("cannot read {file}: missing"))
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

/* after zeron discovery.rs procargs reader */
#[cfg(any(target_os = "macos", test))]
fn procargs_entries(buffer: &[u8]) -> Option<(usize, impl Iterator<Item = &[u8]>)> {
    let argc = i32::from_ne_bytes(buffer.get(..4)?.try_into().ok()?);
    let rest = buffer.get(4..)?;
    let rest = &rest[rest.iter().position(|byte| *byte == 0)?..];
    let rest = &rest[rest
        .iter()
        .position(|byte| *byte != 0)
        .unwrap_or(rest.len())..];

    Some((
        usize::try_from(argc.max(0)).ok()?,
        rest.split(|byte| *byte == 0),
    ))
}

#[cfg(any(target_os = "macos", test))]
pub fn procargs_environment(buffer: &[u8]) -> Option<Vec<u8>> {
    let (argc, mut entries) = procargs_entries(buffer)?;

    for _ in 0..argc {
        entries.next()?;
    }

    let mut environment = Vec::new();

    for entry in entries.take_while(|entry| !entry.is_empty()) {
        environment.extend_from_slice(entry);
        environment.push(0);
    }

    Some(environment)
}

#[cfg(any(target_os = "macos", test))]
pub fn procargs_arguments(buffer: &[u8]) -> Option<Vec<String>> {
    let (argc, mut entries) = procargs_entries(buffer)?;

    (0..argc)
        .map(|_| {
            entries
                .next()
                .map(|entry| String::from_utf8_lossy(entry).into_owned())
        })
        .collect()
}

pub fn origin_in(environment: &[u8]) -> Option<String> {
    let current = format!("{ORIGIN_VAR}=");
    let legacy = format!("{LEGACY_ORIGIN_VAR}=");

    environment
        .split(|byte| *byte == 0)
        .find_map(|entry| {
            entry
                .strip_prefix(current.as_bytes())
                .or_else(|| entry.strip_prefix(legacy.as_bytes()))
        })
        .map(|value| String::from_utf8_lossy(value).into_owned())
        .filter(|value| !value.is_empty())
}

#[cfg(test)]
#[path = "preview-scan-parse-tests.rs"]
mod tests;
