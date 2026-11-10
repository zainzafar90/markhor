use super::*;

#[test]
fn without_an_override_everything_comes_from_the_releases_repo() {
    let source = from_override(None).unwrap();

    assert_eq!(source, from_override(Some("")).unwrap());
    assert_eq!(
        source.latest_url(),
        "https://api.github.com/repos/zainzafar90/markhor-releases/releases/latest"
    );
    assert_eq!(
        source.download_url("markhor-linux-x86_64.tar.gz"),
        "https://github.com/zainzafar90/markhor-releases/releases/latest/download/markhor-linux-x86_64.tar.gz"
    );
    assert_eq!(
        source.notes_url("v0.2.0"),
        "https://github.com/zainzafar90/markhor-releases/releases/tag/v0.2.0"
    );
}

#[test]
fn a_loopback_fake_serves_the_same_layout() {
    let source = from_override(Some("http://127.0.0.1:8765/")).unwrap();

    assert_eq!(source.latest_url(), "http://127.0.0.1:8765/releases/latest");
    assert_eq!(
        source.download_url("a.tar.gz"),
        "http://127.0.0.1:8765/releases/latest/download/a.tar.gz"
    );
    assert!(from_override(Some("http://localhost:9000")).is_ok());
    assert!(from_override(Some("http://[::1]:9000")).is_ok());
}

#[test]
fn any_other_override_is_refused() {
    for value in [
        "https://127.0.0.1:8765",
        "http://example.com",
        "http://10.0.0.5:8765",
        "http://user:pw@127.0.0.1:8765",
        "http://127.0.0.1:8765/?x=1",
        "not a url",
    ] {
        assert!(from_override(Some(value)).is_err(), "{value}");
    }
}

#[test]
fn a_baked_address_must_be_plain_https() {
    let source = from_address(Some("https://updates.example.com/markhor/")).unwrap();

    assert_eq!(
        source.latest_url(),
        "https://updates.example.com/markhor/releases/latest"
    );

    for value in [
        "http://updates.example.com",
        "https://user@updates.example.com",
        "https://updates.example.com/?x=1",
        "not a url",
    ] {
        assert!(from_address(Some(value)).is_err(), "{value}");
    }
}
