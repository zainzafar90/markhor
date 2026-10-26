use super::*;

const V4: IpAddr = IpAddr::V4(Ipv4Addr::LOCALHOST);
const V6: IpAddr = IpAddr::V6(Ipv6Addr::LOCALHOST);

#[test]
fn lsof_listeners_on_loopback_and_wildcard_are_kept_and_the_rest_dropped() {
    let output =
        b"p100\0n127.0.0.1:5173\0\np200\0n*:3000\0n[::1]:3001\0n192.168.1.5:4000\0\np300\0nbad\0";
    let rows = parse_lsof_sockets(output);

    assert_eq!(
        rows,
        [
            SocketRow {
                pid: 100,
                port: 5173,
                hosts: vec![V4]
            },
            SocketRow {
                pid: 200,
                port: 3000,
                hosts: vec![V4, V6]
            },
            SocketRow {
                pid: 200,
                port: 3001,
                hosts: vec![V6]
            },
        ]
    );
}

#[test]
fn an_lsof_name_before_any_pid_is_ignored() {
    assert!(parse_lsof_sockets(b"n127.0.0.1:5173\0").is_empty());
}

#[test]
fn proc_net_rows_decode_little_endian_loopback_and_wildcard() {
    assert_eq!(proc_net_row("0100007F:1435", false), Some((5173, vec![V4])));
    assert_eq!(
        proc_net_row("00000000:0BB8", false),
        Some((3000, vec![V4, V6]))
    );
    assert_eq!(proc_net_row("0A00A8C0:0050", false), None);
}

#[test]
fn proc_net_ipv6_loopback_is_recognised() {
    let loopback = "00000000000000000000000001000000:1435";
    let wildcard = "00000000000000000000000000000000:1435";

    assert_eq!(proc_net_row(loopback, true), Some((5173, vec![V6])));
    assert_eq!(proc_net_row(wildcard, true), Some((5173, vec![V4, V6])));
    assert_eq!(proc_net_row("short:1435", true), None);
}

fn procargs(argc: i32, exec: &str, argv: &[&str], env: &[&str]) -> Vec<u8> {
    let mut buffer = argc.to_ne_bytes().to_vec();

    buffer.extend_from_slice(exec.as_bytes());
    buffer.extend_from_slice(&[0, 0, 0]);

    for part in argv.iter().chain(env) {
        buffer.extend_from_slice(part.as_bytes());
        buffer.push(0);
    }

    buffer.push(0);
    buffer.extend_from_slice(b"trailing-apple-strings\0");
    buffer
}

#[test]
fn the_environment_is_read_after_the_arguments_and_stops_at_the_gap() {
    let buffer = procargs(
        2,
        "/usr/bin/node",
        &["node", "server.js"],
        &["PATH=/bin", "ZENRO_ORIGIN=chat-1"],
    );
    let environment = procargs_environment(&buffer).unwrap();

    assert_eq!(environment, b"PATH=/bin\0ZENRO_ORIGIN=chat-1\0");
    assert_eq!(origin_in(&environment).as_deref(), Some("chat-1"));
}

#[test]
fn a_truncated_procargs_buffer_gives_no_environment() {
    assert_eq!(procargs_environment(&[1, 0]), None);
    assert_eq!(procargs_environment(&5i32.to_ne_bytes()), None);
}

#[test]
fn the_origin_marker_must_match_the_name_exactly() {
    assert_eq!(origin_in(b"A=1\0ZENRO_ORIGIN=\0"), None);
    assert_eq!(origin_in(b"XZENRO_ORIGIN=a\0"), None);
    assert_eq!(origin_in(b"ZENRO_ORIGIN_X=a\0"), None);
    assert_eq!(origin_in(b"A=1\0"), None);
}
