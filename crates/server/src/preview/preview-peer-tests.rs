use std::io::{BufRead, BufReader};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::process::{Child, ChildStdout, Command, Stdio};

use super::{Seen, peer_held, settle};
use crate::preview::listener_check::{ListenerCheck, Verdict, system_reader};
use crate::preview::sweep_ports::holds;
use crate::process::marker::read_start_marker;

/* detached so the test process is not its parent */
const SQUATTER: &str = "use IO::Socket::INET; fork and exit; \
    my $l = IO::Socket::INET->new(Listen => 1, LocalAddr => '127.0.0.1', LocalPort => 0, ReuseAddr => 1) or die; \
    $| = 1; print qq{$$\\n}, $l->sockport, qq{\\n}; my $c = $l->accept; close $l; print qq{accepted\\n}; <STDIN>;";

fn squatter() -> (Child, BufReader<ChildStdout>, u32, u16) {
    let mut child = Command::new("perl")
        .args(["-e", SQUATTER])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut lines = BufReader::new(child.stdout.take().unwrap());
    let mut pid = String::new();
    let mut port = String::new();

    lines.read_line(&mut pid).unwrap();
    lines.read_line(&mut port).unwrap();

    (
        child,
        lines,
        pid.trim().parse().unwrap(),
        port.trim().parse().unwrap(),
    )
}

#[tokio::test]
async fn a_connection_to_a_process_that_gave_up_the_port_is_not_the_approved_one() {
    let (mut launcher, mut lines, squatter_pid, port) = squatter();
    let upstream: SocketAddr = ([127, 0, 0, 1], port).into();
    let client = TcpStream::connect(upstream).unwrap();
    let ours = client.local_addr().unwrap();
    let mut accepted = String::new();

    lines.read_line(&mut accepted).unwrap();

    /* the approved process rebinds before any listener scan */
    let _rebound = TcpListener::bind(upstream).unwrap();
    let me = std::process::id();

    assert_eq!(peer_held(me, ours, upstream).await, Some(false));
    assert_eq!(peer_held(squatter_pid, ours, upstream).await, Some(true));

    /* table alone is fooled; full check is not */
    let started = read_start_marker(me).unwrap().unwrap();
    let rows = system_reader(vec![me]).await.unwrap();
    let check = ListenerCheck::new(me, started, system_reader);

    assert!(holds(&rows, me, upstream));
    assert_eq!(check.verify(upstream, ours).await, Verdict::Lost);

    /* closing stdin ends the squatter */
    drop(launcher.stdin.take());
    launcher.wait().unwrap();
}

#[tokio::test]
async fn a_connection_accepted_by_the_approved_process_holds() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let upstream = listener.local_addr().unwrap();
    let client = TcpStream::connect(upstream).unwrap();
    let (_server_side, _) = listener.accept().unwrap();
    let ours = client.local_addr().unwrap();

    assert_eq!(
        peer_held(std::process::id(), ours, upstream).await,
        Some(true)
    );
}

#[tokio::test]
async fn a_connection_that_does_not_exist_is_held_by_nobody() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let upstream = listener.local_addr().unwrap();
    let nowhere: SocketAddr = ([127, 0, 0, 1], 9).into();

    assert_eq!(
        peer_held(std::process::id(), nowhere, upstream).await,
        Some(false)
    );
}

#[tokio::test]
async fn a_connection_still_waiting_to_be_accepted_holds_once_accepted() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let upstream = listener.local_addr().unwrap();
    let client = TcpStream::connect(upstream).unwrap();
    let ours = client.local_addr().unwrap();
    let accept = std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(200));
        listener.accept().unwrap()
    });

    assert_eq!(
        peer_held(std::process::id(), ours, upstream).await,
        Some(true)
    );

    drop(accept.join().unwrap());
}

fn scripted(script: Vec<Seen>) -> impl FnMut() -> std::future::Ready<Option<Seen>> {
    let mut steps = script.into_iter();

    move || std::future::ready(Some(steps.next().unwrap_or(Seen::Absent)))
}

#[tokio::test(start_paused = true)]
async fn a_connection_missed_by_one_scan_still_holds_once_seen() {
    let read = scripted(vec![Seen::Absent, Seen::Absent, Seen::Held]);

    assert_eq!(settle(read).await, Some(true));
}

#[tokio::test(start_paused = true)]
async fn a_connection_never_seen_is_lost_only_at_the_deadline() {
    let started = tokio::time::Instant::now();

    assert_eq!(settle(scripted(vec![])).await, Some(false));
    assert!(started.elapsed() >= super::ACCEPT_LIMIT);
}

#[tokio::test]
async fn a_connection_the_approved_process_never_accepts_is_unknown_not_lost() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let upstream = listener.local_addr().unwrap();
    let client = TcpStream::connect(upstream).unwrap();
    let ours = client.local_addr().unwrap();

    assert_eq!(peer_held(std::process::id(), ours, upstream).await, None);

    drop(listener);
}
