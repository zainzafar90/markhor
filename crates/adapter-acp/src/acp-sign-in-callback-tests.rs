/* ported from T3 Code (MIT): apps/server/src/provider/antigravityCallback.test.ts */
use super::*;

fn pending() -> SignInLink {
    SignInLink {
        authorization_url: String::new(),
        redirect_uri: "http://127.0.0.1:51234/".to_owned(),
        state: "owned-state".to_owned(),
    }
}

const GOOGLE: &str = "iss=https%3A%2F%2Faccounts.google.com";

#[test]
fn the_owned_callback_and_an_explicit_denial_are_accepted() {
    for response in ["code=example-code", "error=access_denied"] {
        let pasted = format!("http://127.0.0.1:51234/?state=owned-state&{response}&{GOOGLE}");
        let callback = check_callback(&pending(), &format!("  {pasted}\n")).unwrap();

        assert_eq!(callback.port, 51234);
        assert_eq!(callback.target, pasted["http://127.0.0.1:51234".len()..]);
    }
}

#[test]
fn other_targets_credentials_fragments_and_repeated_fields_are_refused() {
    let refused = [
        "https://127.0.0.1:51234/?state=owned-state&code=x",
        "http://localhost:51234/?state=owned-state&code=x",
        "http://127.0.0.2:51234/?state=owned-state&code=x",
        "http://127.0.0.1:51235/?state=owned-state&code=x",
        "http://127.0.0.1:51234/other?state=owned-state&code=x",
        "http://user:password@127.0.0.1:51234/?state=owned-state&code=x",
        "http://127.0.0.1:51234/?state=owned-state&code=x#fragment",
        "http://127.0.0.1:51234/?state=wrong-state&code=x",
        "http://127.0.0.1:51234/?state=owned-state&state=owned-state&code=x",
        "http://127.0.0.1:51234/?state=owned-state&code=x&code=y",
        "http://127.0.0.1:51234/?state=owned-state&code=x&error=access_denied",
        "http://127.0.0.1:51234/?state=owned-state&error=access_denied&error=other",
        "http://127.0.0.1:51234/?state=owned-state&code=",
        "http://127.0.0.1:51234/?state=owned-state&iss=https%3A%2F%2Faccounts.google.com",
        "http://127.0.0.1:51234/?state=owned-state&code=x&iss=https%3A%2F%2Fexample.com",
        "http://127.0.0.1:51234/?state=owned-state&code=x&iss=a&iss=a",
        "http://127.0.0.1:51234/",
        "",
    ];

    for pasted in refused {
        assert!(check_callback(&pending(), pasted).is_err(), "{pasted}");
    }
}

#[test]
fn spaces_controls_and_oversize_text_never_reach_the_listener() {
    let base = "http://127.0.0.1:51234/?state=owned-state&code=x";

    for pasted in [
        format!("{base} HTTP/1.1"),
        format!("{base}\r\nHost: evil"),
        format!("{base}&pad={}", "a".repeat(17_000)),
    ] {
        assert_eq!(
            check_callback(&pending(), &pasted),
            Err(CallbackRefusal::Malformed)
        );
    }
}
