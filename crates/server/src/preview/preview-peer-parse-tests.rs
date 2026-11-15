use super::{accepted_inodes, live_parent_of_stat};

const HEAD: &str = "  sl  local_address rem_address   st tx_queue rx_queue tr tm->when retrnsmt   uid  timeout inode\n";

fn upstream() -> std::net::SocketAddr {
    "127.0.0.1:5173".parse().unwrap()
}

fn ours() -> std::net::SocketAddr {
    "127.0.0.1:50000".parse().unwrap()
}

#[test]
fn only_the_established_row_between_the_two_addresses_names_its_inode() {
    /* 0x1435 is 5173; 0xC350 is 50000 */
    let text = format!(
        "{HEAD}   0: 0100007F:1435 00000000:0000 0A 00000000:00000000 00:00000000 00000000 1000 0 111 1\n\
            1: 0100007F:1435 0100007F:C350 01 00000000:00000000 00:00000000 00000000 1000 0 222 1\n\
            2: 0100007F:C350 0100007F:1435 01 00000000:00000000 00:00000000 00000000 1000 0 333 1\n\
            3: 0100007F:1435 0100007F:C351 01 00000000:00000000 00:00000000 00000000 1000 0 444 1\n"
    );

    assert_eq!(accepted_inodes(&text, false, ours(), upstream()), ["222"]);
}

#[test]
fn a_v4_client_on_a_dual_stack_listener_reads_as_the_same_addresses() {
    let mapped = "0000000000000000FFFF00000100007F";
    let text = format!(
        "{HEAD}   0: {mapped}:1435 {mapped}:C350 01 00000000:00000000 00:00000000 00000000 1000 0 555 1\n"
    );

    assert_eq!(accepted_inodes(&text, true, ours(), upstream()), ["555"]);
}

#[test]
fn a_short_or_garbled_row_is_skipped() {
    let text = format!("{HEAD}   0: 0100007F:1435\n   1: zz:zz zz:zz 01 a b c d e f\n");

    assert!(accepted_inodes(&text, false, ours(), upstream()).is_empty());
}

#[test]
fn the_parent_is_read_past_a_name_with_spaces_and_parens() {
    assert_eq!(live_parent_of_stat("42 (node (x) y) S 7 42 42 0"), Some(7));
    assert_eq!(live_parent_of_stat("garbage"), None);
    assert_eq!(live_parent_of_stat("43 (perl) Z 7 43 43 0"), None);
    assert_eq!(live_parent_of_stat("44 (perl) X 7 44 44 0"), None);
}
