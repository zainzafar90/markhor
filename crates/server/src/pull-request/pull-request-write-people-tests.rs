use super::*;

fn names(list: &[&str]) -> Vec<String> {
    list.iter().map(|name| (*name).to_owned()).collect()
}

#[test]
fn a_login_is_plain_and_cannot_look_like_an_option() {
    for good in ["zain", "a-b", "x1"] {
        assert!(login_ok(good), "{good}");
    }

    for bad in ["", "-x", "x-", "a--b", "a b", "a/b", "a,b", "--help", "a\n"] {
        assert!(!login_ok(bad), "{bad:?}");
    }
}

#[test]
fn label_names_refuse_commas_controls_blanks_and_long_names() {
    assert!(check_labels(&names(&["bug", "area: web", "-odd"]), &[]).is_ok());

    for bad in ["", "  ", "a,b", "a\0b", &"x".repeat(51)] {
        assert!(check_labels(&names(&[bad]), &[]).is_err(), "{bad:?}");
    }

    assert!(check_labels(&[], &[]).is_err());
    assert!(check_labels(&names(&["a"]), &names(&["a"])).is_err());
}

#[test]
fn reviewers_need_at_least_one_valid_login() {
    assert!(check_reviewers(&names(&["zain"]), &[]).is_ok());
    assert!(check_reviewers(&[], &[]).is_err());
    assert!(check_reviewers(&names(&["ok", "-bad"]), &[]).is_err());
}

#[test]
fn a_team_alone_is_a_valid_request() {
    assert!(check_reviewers(&[], &names(&["core-team"])).is_ok());
    assert!(check_reviewers(&names(&["ada"]), &names(&["Core"])).is_err());
}

#[test]
fn a_team_slug_uses_the_host_charset_and_length() {
    for good in ["core", "a-b_c.d", "t1", &"x".repeat(100)] {
        assert!(team_slug_ok(good), "{good}");
    }

    for bad in [
        "",
        "Core",
        "a b",
        "a/b",
        "a,b",
        "--help\n",
        &"x".repeat(101),
    ] {
        assert!(!team_slug_ok(bad), "{bad:?}");
    }

    let many: Vec<String> = (0..=NAMES_CAP).map(|n| format!("t{n}")).collect();

    assert!(check_reviewers(&[], &many).is_err());
}

#[test]
fn the_body_adds_team_reviewers_only_when_teams_are_named() {
    let logins = names(&["ada"]);

    assert_eq!(reviewers_body(&logins, &[]), r#"{"reviewers":["ada"]}"#);
    assert_eq!(
        reviewers_body(&logins, &names(&["core"])),
        r#"{"reviewers":["ada"],"team_reviewers":["core"]}"#
    );
}

#[test]
fn the_next_label_set_keeps_order_and_applies_both_sides() {
    let live = names(&["bug", "web", "old"]);
    let next = next_labels(&live, &names(&["new", "web"]), &names(&["old"]));

    assert_eq!(next, names(&["bug", "web", "new"]));
}

#[test]
fn an_old_client_body_has_no_teams() {
    let write: markhor_contract::pull_request_write::PrWrite =
        serde_json::from_str(r#"{"kind":"reviewers","logins":["ada"],"on":true}"#).unwrap();

    assert!(matches!(
        write,
        markhor_contract::pull_request_write::PrWrite::Reviewers { team_slugs, .. }
            if team_slugs.is_empty()
    ));
}
