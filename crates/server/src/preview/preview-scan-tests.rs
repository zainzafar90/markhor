use std::collections::HashMap;
use std::net::{IpAddr, Ipv4Addr};

use super::*;
use crate::preview::scan_parse::SocketRow;
use crate::preview::scan_table::Process;

const OWN: u32 = 50;
const V4: IpAddr = IpAddr::V4(Ipv4Addr::LOCALHOST);

fn process(parent: u32, command: &str) -> Process {
    Process {
        parent,
        start: "t".to_owned(),
        args: command.split(' ').map(str::to_owned).collect(),
    }
}

fn row(pid: u32, port: u16) -> SocketRow {
    SocketRow {
        pid,
        port,
        hosts: vec![V4],
    }
}

fn scan(rows: Vec<SocketRow>, processes: &[(u32, Process)]) -> Vec<Listener> {
    let table = Table {
        processes: processes.iter().cloned().collect::<HashMap<_, _>>(),
        sockets: rows,
    };
    let mut read = |pid: u32| match pid {
        100 => Some(b"MARKHOR_ORIGIN=chat-1\0".to_vec()),
        _ => Some(b"PATH=/bin\0".to_vec()),
    };

    listeners_from(&table, &mut Origins::default(), OWN, &mut read)
}

#[test]
fn a_marked_server_is_listed_with_its_chat_and_label() {
    let list = scan(vec![row(100, 5173)], &[(100, process(1, "node vite"))]);

    assert_eq!(list.len(), 1);
    assert_eq!(list[0].origin.as_deref(), Some("chat-1"));
    assert_eq!(list[0].label, "vite");
    assert_eq!(list[0].port, 5173);
}

#[test]
fn an_unmarked_server_is_listed_without_an_owner() {
    let list = scan(vec![row(200, 3000)], &[(200, process(1, "node app.js"))]);

    assert_eq!(list[0].origin, None);
}

#[test]
fn markhors_own_listeners_low_ports_logins_and_agent_servers_are_left_out() {
    let list = scan(
        vec![
            row(OWN, 7420),
            row(101, 80),
            row(102, 4000),
            row(103, 4001),
            row(104, 4002),
        ],
        &[
            (OWN, process(1, "markhor serve")),
            (101, process(1, "nginx")),
            (102, process(1, "gh auth login")),
            (103, process(1, "opencode serve --port 0")),
            (104, process(1, "node ok.js")),
        ],
    );

    let ports: Vec<u16> = list.iter().map(|listener| listener.port).collect();

    assert_eq!(ports, [4002]);
}

#[test]
fn a_socket_listed_twice_for_one_process_is_one_listener() {
    let list = scan(
        vec![row(100, 5173), row(100, 5173)],
        &[(100, process(1, "node"))],
    );

    assert_eq!(list.len(), 1);
}

#[test]
fn a_listener_whose_process_is_gone_from_the_table_is_dropped() {
    assert!(scan(vec![row(300, 5000)], &[]).is_empty());
}
