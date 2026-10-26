use super::*;

const V4: IpAddr = IpAddr::V4(Ipv4Addr::LOCALHOST);
const V6: IpAddr = IpAddr::V6(Ipv6Addr::LOCALHOST);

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
fn the_arguments_come_before_the_environment_in_order() {
    let buffer = procargs(
        3,
        "/usr/bin/node",
        &["node", "server.js", "--port=3000"],
        &["PATH=/bin"],
    );

    assert_eq!(
        procargs_arguments(&buffer).unwrap(),
        ["node", "server.js", "--port=3000"]
    );
}

#[test]
fn a_truncated_procargs_buffer_gives_no_environment() {
    assert_eq!(procargs_arguments(&[1, 0]), None);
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
