use crate::remote::argv::{probe_argv, remote_script, tunnel_argv};
use crate::remote::error::{RemoteError, classify};
use crate::remote::host::validate_host;
use crate::remote::status::parse_listener;

#[test]
fn host_accepts_aliases_and_users() {
    for ok in ["box", "me@box.example.com", "dev_1-a.b", " box "] {
        assert!(validate_host(ok).is_ok(), "{ok}");
    }
}

#[test]
fn host_rejects_options_and_metacharacters() {
    let bad = [
        "",
        "-oProxyCommand=x",
        "me@-x",
        "-@box",
        "a b",
        "a;b",
        "a$(x)",
        "a`x`",
        "a|b",
        "a&b",
        "a\nb",
        "a:22",
        "@box",
        "me@",
        "a'b",
        "a/b",
    ];
    for host in bad {
        assert!(validate_host(host).is_err(), "{host:?}");
    }
    assert!(validate_host(&"a".repeat(256)).is_err());
}

#[test]
fn argv_puts_host_after_double_dash() {
    for argv in [
        probe_argv("box"),
        tunnel_argv("box", 5000, addr("127.0.0.1:7420")),
    ] {
        let dash = argv.iter().position(|a| a == "--").unwrap();
        assert_eq!(argv[dash + 1], "box");
        assert!(argv.contains(&"BatchMode=yes".to_owned()));
    }
}

#[test]
fn tunnel_forwards_to_the_reported_listener() {
    let argv = tunnel_argv("box", 5000, addr("100.64.0.9:8000"));

    assert!(argv.contains(&"127.0.0.1:5000:100.64.0.9:8000".to_owned()));
    assert!(argv.contains(&"ExitOnForwardFailure=yes".to_owned()));
}

#[test]
fn script_uses_the_installed_service_and_prints_status() {
    let script = remote_script();

    assert!(script.contains("markhor service start"));
    assert!(script.contains("status --json"));
    assert!(script.contains("markhor.env"));
    assert!(!script.contains("markhor serve"));
    assert!(!script.contains("token"));
}

fn addr(text: &str) -> std::net::SocketAddr {
    text.parse().unwrap()
}

#[test]
fn listener_is_read_from_status_json() {
    let ok = |json: &str| parse_listener(json.as_bytes());

    assert_eq!(
        ok(r#"{"running":true,"listening":"100.64.0.9:8000"}"#),
        Ok(addr("100.64.0.9:8000"))
    );
    assert_eq!(
        ok(r#"{"listening":"0.0.0.0:7420"}"#),
        Ok(addr("127.0.0.1:7420"))
    );
    assert_eq!(ok(r#"{"listening":"[::1]:7420"}"#), Ok(addr("[::1]:7420")));
}

#[test]
fn listener_rejects_missing_or_hostile_values() {
    for bad in [
        r#"{"running":true}"#,
        r#"{"listening":null}"#,
        r#"{"listening":"box:7420"}"#,
        r#"{"listening":"127.0.0.1:1 -oProxyCommand=x"}"#,
        "not json",
        "",
    ] {
        assert!(parse_listener(bad.as_bytes()).is_err(), "{bad}");
    }
}

#[test]
fn not_installed_exit_is_classified() {
    assert_eq!(classify(Some(5), ""), RemoteError::NotInstalled);
}

#[test]
fn errors_are_classified() {
    let c = |code, text| classify(code, text);

    assert_eq!(c(Some(127), ""), RemoteError::MarkhorMissing);
    assert_eq!(c(Some(4), ""), RemoteError::NotReady);
    assert!(matches!(
        c(Some(255), "x: Permission denied (publickey)."),
        RemoteError::AuthRefused(_)
    ));
    assert!(matches!(
        c(Some(255), "ssh: Could not resolve hostname x"),
        RemoteError::Unreachable(_)
    ));
    assert!(matches!(
        c(Some(255), "Connection timed out"),
        RemoteError::Unreachable(_)
    ));
    assert_eq!(
        c(Some(255), "bind: Address already in use"),
        RemoteError::PortBusy
    );
    assert!(matches!(c(Some(1), "boom"), RemoteError::Other(_)));
}
