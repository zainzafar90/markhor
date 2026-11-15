use std::net::SocketAddr;
use std::os::unix::fs::PermissionsExt;
use std::time::Duration;

use tempfile::TempDir;

use crate::tailnet::cli::{CliError, Deadlines, Tailscale};
use crate::tailnet::serve_config::{Fronting, fronting, local_target, needs_loopback};
use crate::tailnet::service::{read, turn_off, turn_on};
use crate::tailnet::state::{Node, Phase, read_node};

const SCRIPT: &str = r#"#!/bin/sh
d=$(dirname "$0")
case "$1 $2" in
  "status --json") cat "$d/status.json" ;;
  "serve status") cat "$d/serve.json" ;;
  "serve --bg") printf '{"Web":{"box.tail1.ts.net:443":{"Handlers":{"/":{"Proxy":"%s"}}}}}' "$4" > "$d/serve.json"; echo "$@" > "$d/log" ;;
  "serve --https=443") echo '{}' > "$d/serve.json"; echo "$@" > "$d/log" ;;
  *) exit 2 ;;
esac
"#;

const RUNNING: &str =
    r#"{"BackendState":"Running","Self":{"DNSName":"box.tail1.ts.net.","CapMap":{"https":null}}}"#;

fn listen() -> SocketAddr {
    "100.64.0.9:7420".parse().unwrap()
}

fn fake(status: &str, serve: &str) -> (TempDir, Tailscale) {
    let dir = tempfile::tempdir().unwrap();
    let program = dir.path().join("tailscale");

    std::fs::write(&program, SCRIPT).unwrap();
    std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755)).unwrap();
    std::fs::write(dir.path().join("status.json"), status).unwrap();
    std::fs::write(dir.path().join("serve.json"), serve).unwrap();

    let mut tailscale = Tailscale::at(program);

    /* load must not read as a timeout */
    tailscale.deadlines = Deadlines {
        read: Duration::from_secs(120),
        change: Duration::from_secs(120),
    };

    (dir, tailscale)
}

fn logged(dir: &TempDir) -> String {
    std::fs::read_to_string(dir.path().join("log")).unwrap_or_default()
}

#[test]
fn node_states_are_told_apart() {
    let node = |text: &str| read_node(text);

    assert_eq!(node(RUNNING), Ok(Node::Ready("box.tail1.ts.net".into())));
    assert_eq!(
        node(r#"{"BackendState":"NeedsLogin"}"#),
        Ok(Node::Blocked(Phase::NotLoggedIn))
    );
    assert_eq!(
        node(r#"{"BackendState":"Stopped"}"#),
        Ok(Node::Blocked(Phase::Stopped))
    );
    assert_eq!(
        node(r#"{"BackendState":"Running","Self":{"DNSName":"box.ts.net.","CapMap":{}}}"#),
        Ok(Node::Blocked(Phase::HttpsDisabled))
    );
    assert_eq!(
        node(r#"{"BackendState":"Running","Self":{"DNSName":""}}"#),
        Ok(Node::Blocked(Phase::HttpsDisabled))
    );
    assert!(node("nope").is_err());
    assert!(node(r#"{"BackendState":"Starting"}"#).is_err());
    assert_eq!(
        node(r#"{"BackendState":"Running","Self":{"DNSName":"a b/../x.","CapMap":{"https":1}}}"#),
        Ok(Node::Blocked(Phase::HttpsDisabled))
    );
}

#[test]
fn serve_fronting_reads_port_443_only() {
    let ours = r#"{"Web":{"a.ts.net:443":{"Handlers":{"/":{"Proxy":"http://127.0.0.1:7420"}}}}}"#;
    let other = r#"{"Web":{"a.ts.net:443":{"Handlers":{"/":{"Proxy":"http://127.0.0.1:3000"}}}}}"#;
    let plain = r#"{"Web":{"a.ts.net:7420":{"Handlers":{"/":{"Proxy":"http://127.0.0.1:3000"}}}}}"#;

    assert_eq!(fronting(ours, listen()), Ok(Fronting::Ours));
    assert_eq!(fronting(other, listen()), Ok(Fronting::Elsewhere));
    assert_eq!(fronting(plain, listen()), Ok(Fronting::Free));
    assert_eq!(fronting("{}", listen()), Ok(Fronting::Free));
    let alias = r#"{"Web":{"a.ts.net:443":{"Handlers":{"/":{"Proxy":"http://localhost:7420"}}}}}"#;

    assert_eq!(fronting(alias, listen()), Ok(Fronting::Elsewhere));
    assert!(fronting("x", listen()).is_err());
}

#[test]
fn every_interface_bind_targets_loopback() {
    assert_eq!(
        local_target("0.0.0.0:7420".parse().unwrap()),
        "http://127.0.0.1:7420"
    );
    assert_eq!(
        local_target("[::]:7420".parse().unwrap()),
        "http://127.0.0.1:7420"
    );
    assert_eq!(local_target(listen()), "http://127.0.0.1:7420");
    assert!(needs_loopback(listen()));
    assert!(needs_loopback("[::1]:7420".parse().unwrap()));
    assert!(!needs_loopback("127.0.0.1:7420".parse().unwrap()));
    assert!(!needs_loopback("0.0.0.0:7420".parse().unwrap()));
}

#[tokio::test]
async fn missing_cli_reads_as_not_installed() {
    let state = read(None, listen()).await;

    assert_eq!(state.phase, Phase::NotInstalled);
    assert!(turn_on(None, listen()).await.is_err());
}

#[tokio::test]
async fn turns_on_then_off_with_the_right_argv() {
    let (dir, tailscale) = fake(RUNNING, "{}");

    let off = read(Some(&tailscale), listen()).await;
    assert_eq!(off.phase, Phase::Off);
    assert_eq!(off.address.as_deref(), Some("https://box.tail1.ts.net"));

    let on = turn_on(Some(&tailscale), listen()).await.unwrap();
    assert_eq!(on.phase, Phase::On);
    assert_eq!(
        logged(&dir).trim(),
        "serve --bg --https=443 http://127.0.0.1:7420"
    );

    let again = turn_on(Some(&tailscale), listen()).await.unwrap();
    assert_eq!(again.phase, Phase::On);

    let off = turn_off(Some(&tailscale), listen()).await.unwrap();
    assert_eq!(off.phase, Phase::Off);
    assert_eq!(logged(&dir).trim(), "serve --https=443 --set-path=/ off");
}

#[tokio::test]
async fn blocked_states_refuse_with_plain_words() {
    let cases = [
        (r#"{"BackendState":"NeedsLogin"}"#, "{}", "not signed in"),
        (
            r#"{"BackendState":"Running","Self":{"DNSName":"b.ts.net.","CapMap":{}}}"#,
            "{}",
            "admin console",
        ),
        (
            RUNNING,
            r#"{"Web":{"b.ts.net:443":{"Handlers":{"/":{"Proxy":"http://127.0.0.1:1"}}}}}"#,
            "tailscale serve --https=443 off",
        ),
    ];

    for (status, serve, words) in cases {
        let (dir, tailscale) = fake(status, serve);
        let error = turn_on(Some(&tailscale), listen()).await.unwrap_err();

        assert!(error.contains(words), "{error}");
        assert_eq!(logged(&dir), "", "nothing may change");
    }
}

#[tokio::test]
async fn failing_cli_is_transient_not_missing() {
    let (_dir, tailscale) = fake("", "{}");
    let state = read(Some(&tailscale), listen()).await;

    assert_eq!(state.phase, Phase::Unavailable);
}

#[tokio::test]
async fn slow_cli_times_out() {
    let dir = tempfile::tempdir().unwrap();
    let program = dir.path().join("tailscale");

    std::fs::write(&program, "#!/bin/sh\nsleep 5\n").unwrap();
    std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755)).unwrap();

    let result = Tailscale::at(program)
        .run(&["status"], Duration::from_millis(100))
        .await;

    assert_eq!(result, Err(CliError::TimedOut));
}
