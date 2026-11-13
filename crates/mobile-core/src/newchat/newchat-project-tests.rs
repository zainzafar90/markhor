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
        "zain/site",
        "zain/site.git",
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
        "a/b/c",
        "../x",
        "a/..",
        "-a/b",
    ] {
        assert!(clone_url(bad).is_err(), "{bad}");
    }
}

#[test]
fn shorthand_names_the_folder_after_the_repo() {
    let body = clone_body(ProjectId::new_v7(), "zain/site", "", "").unwrap();

    assert_eq!(body.name.as_deref(), Some("site"));
    assert_eq!(body.url, "zain/site");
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
    assert!(CLONE_TIMEOUT > std::time::Duration::from_secs(600));
}

fn sent_ids(rig: &crate::newchat::newchat_kit::Rig, ends: &str) -> Vec<String> {
    rig.bodies(ends)
        .iter()
        .map(|body| body["project_id"].as_str().unwrap().to_owned())
        .collect()
}

#[tokio::test]
async fn a_retried_create_after_a_lost_reply_keeps_its_project_id() {
    use crate::newchat::newchat_kit::{down, rig};

    let rig = rig(|_, _| down());

    assert!(rig.session.create_project("site".into()).await.is_err());
    assert!(rig.session.create_project("site".into()).await.is_err());
    assert!(rig.session.create_project("other".into()).await.is_err());

    let ids = sent_ids(&rig, "/v1/projects");

    assert_eq!(ids[0], ids[1]);
    assert_ne!(ids[1], ids[2]);
}

#[tokio::test(start_paused = true)]
async fn a_retried_clone_after_a_lost_reply_keeps_its_project_id() {
    use crate::newchat::newchat_kit::{down, rig};

    let rig = rig(|_, _| down());
    let url = "https://h/o/r.git";

    for _ in 0..2 {
        assert!(
            rig.session
                .clone_project(url.into(), String::new(), String::new())
                .await
                .is_err()
        );
    }

    let ids = sent_ids(&rig, "/v1/projects/clone");

    assert_eq!(ids[0], ids[1]);
}

#[tokio::test]
async fn a_refused_create_does_not_pin_its_project_id() {
    use crate::newchat::newchat_kit::rig;
    use crate::wire::wire_request::Reply;

    let rig = rig(|_, _| {
        Ok(Reply {
            status: 409,
            body: r#"{"environment_id":"01a196a2-633a-7496-b428-a94a4c54a056","error":"project_exists","message":"taken"}"#
                .to_owned(),
            retry_after_ms: None,
        })
    });

    for _ in 0..2 {
        assert!(rig.session.create_project("site".into()).await.is_err());
    }

    let ids = sent_ids(&rig, "/v1/projects");

    assert_ne!(ids[0], ids[1]);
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
