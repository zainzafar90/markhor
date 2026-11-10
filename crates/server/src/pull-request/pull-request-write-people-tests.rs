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
    assert!(check_reviewers(&names(&["zain"])).is_ok());
    assert!(check_reviewers(&[]).is_err());
    assert!(check_reviewers(&names(&["ok", "-bad"])).is_err());
}

#[test]
fn the_next_label_set_keeps_order_and_applies_both_sides() {
    let live = names(&["bug", "web", "old"]);
    let next = next_labels(&live, &names(&["new", "web"]), &names(&["old"]));

    assert_eq!(next, names(&["bug", "web", "new"]));
}
