use crate::remote::argv::{probe_argv, remote_script, tunnel_argv};
use crate::remote::error::{RemoteError, classify};
use crate::remote::host::validate_host;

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
    for argv in [probe_argv("box", 7420), tunnel_argv("box", 5000, 7420)] {
        let dash = argv.iter().position(|a| a == "--").unwrap();
        assert_eq!(argv[dash + 1], "box");
        assert!(argv.contains(&"BatchMode=yes".to_owned()));
    }
}

#[test]
fn tunnel_forwards_loopback_only() {
    let argv = tunnel_argv("box", 5000, 7420);

    assert!(argv.contains(&"127.0.0.1:5000:127.0.0.1:7420".to_owned()));
    assert!(argv.contains(&"ExitOnForwardFailure=yes".to_owned()));
}

#[test]
fn script_carries_only_the_port() {
    assert!(remote_script(9000).contains("--bind 127.0.0.1:9000 "));
    assert!(!remote_script(9000).contains("token"));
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
