use super::*;

#[test]
fn only_this_users_processes_enter_the_tree_with_their_parent() {
    let tree = parse_tree(
        "  101     1   501\n  102   101   501\n  103     1   0\nbad\n",
        501,
    );

    assert_eq!(tree[&102].parent, 101);
    assert!(tree.contains_key(&101));
    assert!(!tree.contains_key(&103));
}

#[test]
fn listening_processes_gain_their_start_time_and_arguments() {
    let mut tree = parse_tree("101 1 501\n102 101 501\n", 501);

    add_detail(
        &mut tree,
        "  101 Thu Sep 11 16:14:42 2026 /usr/bin/node server.js --port 3000\n  102 Thu Sep  1 09:00:00 2026 vite\n",
    );

    assert_eq!(tree[&101].start, "Thu Sep 11 16:14:42 2026");
    assert_eq!(
        tree[&101].args,
        ["/usr/bin/node", "server.js", "--port", "3000"]
    );
    assert_eq!(tree[&102].start, "Thu Sep 1 09:00:00 2026");
    assert_eq!(tree[&102].args, ["vite"]);
}

#[test]
fn this_processs_own_environment_is_readable() {
    let environment = read_environment(std::process::id()).unwrap();

    assert!(environment.windows(5).any(|window| window == b"PATH="));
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
