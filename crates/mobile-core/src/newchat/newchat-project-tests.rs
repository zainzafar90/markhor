use markhor_contract::ids::ProjectId;

use crate::newchat::newchat_project_rules::{
    clone_body, clone_url, create_body, folder_name, name_from_url, parent_path,
};

#[test]
fn folder_names_follow_the_server_rule() {
    for good in ["markhor-site", "a.b_c-1", " padded "] {
        assert!(folder_name(good).is_ok(), "{good}");
    }

    for bad in [
        "",
        "  ",
        ".hidden",
        "-x",
        "a/b",
        "..",
        &"a".repeat(65),
        "naïve",
    ] {
        assert!(folder_name(bad).is_err(), "{bad}");
    }

    assert_eq!(folder_name(" padded ").unwrap(), "padded");
}

#[test]
fn clone_urls_are_limited_to_safe_forms() {
    for good in [
        "https://github.com/zain/site.git",
        "ssh://git@github.com/zain/site",
        "git@github.com:zain/site.git",
    ] {
        assert!(clone_url(good).is_ok(), "{good}");
    }

    for bad in [
        "",
        "file:///etc",
        "-uhttps://x/y",
        "/tmp/repo",
        "ext::sh -c touch",
        "https://host",
        "https://a/b c",
        "git@host:-oProxyCommand=x",
        "http://github.com/a/b",
    ] {
        assert!(clone_url(bad).is_err(), "{bad}");
    }
}

#[test]
fn the_name_comes_from_the_last_segment() {
    assert_eq!(
        name_from_url("https://github.com/zain/site.git").unwrap(),
        "site"
    );
    assert_eq!(name_from_url("git@github.com:zain/site/").unwrap(), "site");
    assert!(name_from_url("https://github.com/zain/.git").is_err());
}

#[test]
fn bodies_carry_the_checked_values() {
    let id = ProjectId::new_v7();
    let made = create_body(id, "my-site").unwrap();

    assert_eq!(made.name, "my-site");
    assert!(create_body(id, "bad name").is_err());

    let named = clone_body(id, "https://h/o/r.git", "mine", "").unwrap();
    let derived = clone_body(id, "https://h/o/r.git", "  ", "").unwrap();

    assert_eq!(named.name.as_deref(), Some("mine"));
    assert_eq!(derived.name.as_deref(), Some("r"));
    assert!(named.parent_path.is_none());
    assert!(clone_body(id, "file:///x", "", "").is_err());
    assert!(clone_body(id, "https://h/o/r.git", "no/slash", "").is_err());
}

#[test]
fn only_the_clone_route_waits_long() {
    use crate::wire::wire_http::{CLONE_TIMEOUT, REQUEST_TIMEOUT, timeout_for};

    assert_eq!(timeout_for("/v1/projects/clone"), CLONE_TIMEOUT);
    assert_eq!(timeout_for("/v1/projects"), REQUEST_TIMEOUT);
}

#[test]
fn a_parent_folder_is_optional_and_absolute() {
    let id = ProjectId::new_v7();
    let set = clone_body(id, "https://h/o/r.git", "", " /Users/z/code ").unwrap();

    assert_eq!(parent_path("  ").unwrap(), None);
    assert_eq!(set.parent_path.as_deref(), Some("/Users/z/code"));
    assert!(parent_path("code").is_err());
    assert!(parent_path("/a\nb").is_err());
    assert!(clone_body(id, "https://h/o/r.git", "", "~/code").is_err());
}
