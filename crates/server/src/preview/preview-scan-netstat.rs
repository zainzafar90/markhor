use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

use crate::preview::scan_parse::{LOOPBACKS, SocketRow};

fn columns_after_pid(header: &str) -> Option<usize> {
    let tokens: Vec<&str> = header.split_whitespace().collect();
    let at = tokens.iter().position(|token| *token == "process:pid")?;

    Some(tokens.len() - at - 1)
}

/* tcp4 and tcp6 are one family each; tcp46 serves both */
fn wildcard_hosts(proto: &str) -> Vec<IpAddr> {
    match proto {
        "tcp4" => vec![IpAddr::V4(Ipv4Addr::LOCALHOST)],
        "tcp6" => vec![IpAddr::V6(Ipv6Addr::LOCALHOST)],
        _ => LOOPBACKS.to_vec(),
    }
}

fn listen_address(proto: &str, text: &str) -> Option<(u16, Vec<IpAddr>)> {
    let (host, port) = text.rsplit_once('.')?;
    let port: u16 = port.parse().ok()?;

    match host {
        "*" => Some((port, wildcard_hosts(proto))),
        _ => match host.parse::<IpAddr>().ok()? {
            ip if ip.is_unspecified() => Some((port, wildcard_hosts(proto))),
            ip if ip == Ipv4Addr::LOCALHOST || ip == Ipv6Addr::LOCALHOST => Some((port, vec![ip])),
            _ => None,
        },
    }
}

/* names may hold spaces; count from the right */
fn pid_of(tokens: &[&str], trailing: usize) -> Option<u32> {
    let token = tokens.get(tokens.len().checked_sub(trailing + 1)?)?;

    token.rsplit_once(':')?.1.parse().ok()
}

pub fn parse_netstat(output: &str) -> Result<Vec<SocketRow>, String> {
    let mut trailing = None;
    let mut rows = Vec::new();

    for line in output.lines() {
        if line.starts_with("Proto") {
            trailing = columns_after_pid(line);
            continue;
        }

        let tokens: Vec<&str> = line.split_whitespace().collect();
        let listening = tokens.first().is_some_and(|proto| proto.starts_with("tcp"))
            && tokens.get(5) == Some(&"LISTEN");

        if !listening {
            continue;
        }

        let found = trailing.and_then(|count| pid_of(&tokens, count)).zip(
            tokens
                .get(3)
                .and_then(|local| listen_address(tokens[0], local)),
        );

        if let Some((pid, (port, hosts))) = found {
            rows.push(SocketRow { pid, port, hosts });
        }
    }

    match trailing {
        Some(_) => Ok(rows),
        None => Err("netstat printed no process:pid column".to_owned()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HEADER: &str = "Proto Recv-Q Send-Q  Local Address          Foreign Address        (state)          rxbytes      txbytes  rhiwat  shiwat          process:pid    state  options           gencnt    flags   flags1 usecnt rtncnt fltrs";
    const NODE: &str = "tcp4       0      0  127.0.0.1.4173         *.*                    LISTEN                 0            0  131072  131072             node:77903  00100 00000106 00000000019f49cd 00000001 00000800      1      0 000000";
    const SPACED: &str = "tcp4       0      0  127.0.0.1.53849        *.*                    LISTEN                 0            0  131072  131072 T3 Code (Nightly:86165  00100 00000106 0000000001f5663b 00000001 00000800      1      0 000000";
    const WILD6: &str = "tcp6       0      0  *.3000                 *.*                    LISTEN                 0            0  131072  131072             node:42  00100 00000106 0000000001f5663b 00000001 00000800      1      0 000000";
    const LAN: &str = "tcp4       0      0  192.168.1.5.8080       *.*                    LISTEN                 0            0  131072  131072             node:43  00100 00000106 0000000001f5663b 00000001 00000800      1      0 000000";
    const OPEN: &str = "tcp4       0      0  127.0.0.1.5173         127.0.0.1.60000        ESTABLISHED            0            0  131072  131072             node:44  00100 00000106 0000000001f5663b 00000001 00000800      1      0 000000";

    fn rows(lines: &[&str]) -> Vec<SocketRow> {
        let text = format!(
            "Active Internet connections\n{HEADER}\n{}\n",
            lines.join("\n")
        );

        parse_netstat(&text).unwrap()
    }

    #[test]
    fn a_loopback_listener_gives_its_port_and_pid() {
        let found = rows(&[NODE]);

        assert_eq!(
            found,
            [SocketRow {
                pid: 77903,
                port: 4173,
                hosts: vec![IpAddr::V4(Ipv4Addr::LOCALHOST)]
            }]
        );
    }

    #[test]
    fn a_process_name_with_spaces_and_a_bracket_still_gives_the_pid() {
        assert_eq!(rows(&[SPACED])[0].pid, 86165);
        assert_eq!(rows(&[SPACED])[0].port, 53849);
    }

    #[test]
    fn a_wildcard_listener_is_reachable_only_on_its_own_families() {
        let v6_only = rows(&[WILD6]);
        let v4_only = rows(&[&WILD6.replace("tcp6", "tcp4")]);
        let both = rows(&[&WILD6.replace("tcp6", "tcp46")]);

        assert_eq!(v6_only[0].port, 3000);
        assert_eq!(v6_only[0].hosts, [IpAddr::V6(Ipv6Addr::LOCALHOST)]);
        assert_eq!(v4_only[0].hosts, [IpAddr::V4(Ipv4Addr::LOCALHOST)]);
        assert_eq!(both[0].hosts.len(), 2);
    }

    #[test]
    fn a_lan_address_and_a_connected_socket_are_not_listeners_we_can_reach() {
        assert!(rows(&[LAN, OPEN]).is_empty());
    }

    #[test]
    fn output_without_the_header_is_an_error_rather_than_a_guess() {
        assert!(parse_netstat(&format!("{NODE}\n")).is_err());
    }
}
