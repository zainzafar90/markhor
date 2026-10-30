use std::collections::HashMap;

use super::*;
use crate::preview::scan_table::Process;

const OWN: u32 = 50;

fn table(rows: &[(u32, u32, &str)]) -> Table {
    let processes: HashMap<u32, Process> = rows
        .iter()
        .map(|(pid, parent, start)| {
            let process = Process {
                parent: *parent,
                start: (*start).to_owned(),
                args: Vec::new(),
            };

            (*pid, process)
        })
        .collect();

    Table {
        processes,
        sockets: Vec::new(),
    }
}

fn env_of(pid: u32, marked: &[(u32, &str)]) -> Option<Vec<u8>> {
    let mut environment = b"PATH=/bin\0".to_vec();

    if let Some((_, chat)) = marked.iter().find(|(each, _)| *each == pid) {
        environment.extend_from_slice(format!("MARKHOR_ORIGIN={chat}\0").as_bytes());
    }

    Some(environment)
}

#[test]
fn a_server_carries_the_chat_that_started_it() {
    let table = table(&[(100, 1, "a")]);
    let mut origins = Origins::default();
    let mut read = |pid| env_of(pid, &[(100, "chat-1")]);

    assert_eq!(
        origins.resolve(100, &table, OWN, &mut read).as_deref(),
        Some("chat-1")
    );
}

#[test]
fn a_server_without_the_marker_is_unowned() {
    let table = table(&[(100, 1, "a")]);
    let mut origins = Origins::default();
    let mut read = |pid| env_of(pid, &[]);

    assert_eq!(origins.resolve(100, &table, OWN, &mut read), None);
}

#[test]
fn a_launcher_that_scrubbed_the_environment_lends_its_marker() {
    let table = table(&[(100, 90, "a"), (90, 80, "b"), (80, 1, "c")]);
    let mut origins = Origins::default();
    let mut read = |pid| env_of(pid, &[(80, "chat-2")]);

    assert_eq!(
        origins.resolve(100, &table, OWN, &mut read).as_deref(),
        Some("chat-2")
    );
}

#[test]
fn the_walk_stops_at_markhor_so_an_outer_chat_is_not_lent_to_everything() {
    let table = table(&[(100, OWN, "a"), (OWN, 80, "z"), (80, 1, "c")]);
    let mut origins = Origins::default();
    let mut read = |pid| env_of(pid, &[(80, "outer")]);

    assert_eq!(origins.resolve(100, &table, OWN, &mut read), None);
}

#[test]
fn a_marker_is_read_once_per_process_lifetime() {
    let table = table(&[(100, 1, "a")]);
    let mut origins = Origins::default();
    let mut reads = 0;
    let mut read = |pid| {
        reads += 1;
        env_of(pid, &[(100, "chat-1")])
    };

    origins.resolve(100, &table, OWN, &mut read);
    origins.resolve(100, &table, OWN, &mut read);

    assert_eq!(reads, 1);
}

#[test]
fn an_unreadable_environment_is_asked_again_not_remembered_as_none() {
    let table = table(&[(100, 1, "a")]);
    let mut origins = Origins::default();
    let mut attempts = 0;
    let mut read = |pid| {
        attempts += 1;

        match attempts {
            1 => None,
            _ => env_of(pid, &[(100, "chat-1")]),
        }
    };

    assert_eq!(origins.resolve(100, &table, OWN, &mut read), None);
    assert_eq!(
        origins.resolve(100, &table, OWN, &mut read).as_deref(),
        Some("chat-1")
    );
}

#[test]
fn a_recycled_pid_is_a_different_process_and_is_read_again() {
    let mut origins = Origins::default();
    let mut read = |pid| env_of(pid, &[(100, "chat-1")]);

    origins.resolve(100, &table(&[(100, 1, "old")]), OWN, &mut read);

    let newer = table(&[(100, 1, "new")]);
    origins.retain_running(&newer);

    assert!(origins.seen.is_empty());
}

#[test]
fn an_ancestor_known_only_by_its_parent_link_is_read_again_each_scan() {
    let mut rows = table(&[(100, 90, ""), (90, 1, "")]);
    let mut origins = Origins::default();
    let mut reads = 0;
    let mut read = |pid| {
        reads += 1;
        env_of(pid, &[(90, "chat-3")])
    };

    assert_eq!(
        origins.resolve(100, &rows, OWN, &mut read).as_deref(),
        Some("chat-3")
    );
    assert_eq!(
        origins.resolve(100, &rows, OWN, &mut read).as_deref(),
        Some("chat-3")
    );
    assert_eq!(reads, 4);

    rows.processes.clear();
    assert!(origins.seen.is_empty());
}
