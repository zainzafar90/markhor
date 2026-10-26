use super::*;

#[test]
fn this_processs_own_environment_is_readable() {
    let environment = read_environment(std::process::id()).unwrap();

    assert!(environment.windows(5).any(|window| window == b"PATH="));
}

#[test]
fn this_processs_own_arguments_and_owner_are_read_without_a_child_process() {
    let uid = unsafe { libc::geteuid() };
    let mut processes = HashMap::new();

    learn(&mut processes, std::process::id(), uid);

    let own = &processes[&std::process::id()];

    assert!(!own.args.is_empty());
    assert!(own.start.contains('.'));
    assert_eq!(own.parent, unsafe { libc::getppid() }.unsigned_abs());
}

#[test]
fn the_walk_adds_ancestors_with_a_parent_link_and_no_arguments() {
    let uid = unsafe { libc::geteuid() };
    let mut processes = HashMap::new();

    learn(&mut processes, std::process::id(), uid);

    let parent = unsafe { libc::getppid() }.unsigned_abs();

    if parent > 1 {
        assert!(processes[&parent].args.is_empty());
        assert!(!processes[&parent].start.is_empty());
    }
}

#[test]
fn another_users_process_is_never_learned() {
    let mut processes = HashMap::new();

    learn(&mut processes, 1, unsafe { libc::geteuid() });
    learn(&mut processes, std::process::id(), u32::MAX);

    assert!(processes.is_empty());
}

#[tokio::test]
async fn a_real_scan_finds_a_listener_this_process_owns() {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let table = read_table().await.unwrap();
    let row = table.sockets.iter().find(|row| row.port == port).unwrap();
    let process = &table.processes[&row.pid];

    assert_eq!(row.pid, std::process::id());
    assert!(!process.start.is_empty());
    assert!(!process.args.is_empty());
}
