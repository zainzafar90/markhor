use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};

/* /proc/net/tcp state 01 */
const ESTABLISHED: &str = "01";

/* "0100007F:1435": v4 is one little-endian word, v6 four */
fn proc_socket_addr(field: &str, ipv6: bool) -> Option<SocketAddr> {
    let (host, port) = field.split_once(':')?;
    let port = u16::from_str_radix(port, 16).ok()?;
    let ip = match ipv6 {
        false => IpAddr::V4(Ipv4Addr::from(
            u32::from_str_radix(host, 16).ok()?.to_le_bytes(),
        )),
        true => {
            let mut bytes = [0_u8; 16];

            if host.len() != 32 {
                return None;
            }

            for (index, chunk) in host.as_bytes().chunks(8).enumerate() {
                let word = u32::from_str_radix(std::str::from_utf8(chunk).ok()?, 16).ok()?;

                bytes[index * 4..index * 4 + 4].copy_from_slice(&word.to_le_bytes());
            }

            IpAddr::V6(Ipv6Addr::from(bytes))
        }
    };

    Some(SocketAddr::new(ip.to_canonical(), port))
}

fn same(left: SocketAddr, right: SocketAddr) -> bool {
    left.ip().to_canonical() == right.ip().to_canonical() && left.port() == right.port()
}

/* accepted side: local is upstream, remote ours */
pub fn accepted_inodes(
    text: &str,
    ipv6: bool,
    ours: SocketAddr,
    upstream: SocketAddr,
) -> Vec<String> {
    text.lines()
        .skip(1)
        .filter_map(|line| {
            let columns: Vec<&str> = line.split_whitespace().collect();

            if columns.len() <= 9 || columns[3] != ESTABLISHED {
                return None;
            }

            let local = proc_socket_addr(columns[1], ipv6)?;
            let remote = proc_socket_addr(columns[2], ipv6)?;

            (same(local, upstream) && same(remote, ours)).then(|| columns[9].to_owned())
        })
        .collect()
}

/* ppid; zombies hold no sockets and refuse reads */
pub fn live_parent_of_stat(stat: &str) -> Option<u32> {
    let (_, tail) = stat.rsplit_once(") ")?;
    let mut fields = tail.split_whitespace();

    if matches!(fields.next()?, "Z" | "X") {
        return None;
    }

    fields.next()?.parse().ok()
}

#[cfg(test)]
#[path = "preview-peer-parse-tests.rs"]
mod tests;
