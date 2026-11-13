use super::{clone_url, folder_name, name_from_url};

#[test]
fn folder_names_follow_the_contract() {
    assert!(folder_name("markhor-site").is_ok());
    assert!(folder_name("a.b_c-1").is_ok());

    for bad in ["", ".hidden", "-x", "a/b", "..", &"a".repeat(65), "naïve"] {
        assert!(folder_name(bad).is_err(), "{bad}");
    }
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
        "file:///etc",
        "-uhttps://x/y",
        "/tmp/repo",
        "ext::sh -c touch",
        "https://host",
        "git@host:-oProxyCommand=x",
        "http://github.com/a/b",
    ] {
        assert!(clone_url(bad).is_err(), "{bad}");
    }
}

#[test]
fn https_urls_with_a_user_or_token_are_refused_without_echo() {
    for secret in [
        "https://user:s3cret@github.com/zain/site.git",
        "https://s3cret@github.com/zain/site.git",
    ] {
        let refused = clone_url(secret);

        assert!(
            refused.as_ref().is_err_and(|error| {
                let text = error.to_string();

                text.contains("credential") && !text.contains("s3cret")
            }),
            "{refused:?}"
        );
    }

    assert!(clone_url("https://github.com/zain/a@b.git").is_ok());
}

#[test]
fn github_shorthand_becomes_the_full_url() {
    assert_eq!(
        clone_url("zain/site.git").unwrap(),
        "https://github.com/zain/site.git"
    );
    assert_eq!(
        clone_url("Z_1.a/my-repo").unwrap(),
        "https://github.com/Z_1.a/my-repo"
    );
    assert_eq!(
        clone_url("git@github.com:zain/site.git").unwrap(),
        "git@github.com:zain/site.git"
    );

    for bad in [
        "-x/y", "x/-y", ".x/y", "a/b/c", "../x", "a/", "/b", "a/b c", "a\\b/c",
    ] {
        let refused = clone_url(bad);

        assert!(
            refused
                .as_ref()
                .is_err_and(|error| error.to_string().contains("owner/repo")),
            "{bad}: {refused:?}"
        );
    }
}

#[test]
fn clone_names_come_from_the_last_segment() {
    assert_eq!(
        name_from_url("git@github.com:zain/site.git").unwrap(),
        "site"
    );
    assert_eq!(
        name_from_url("https://github.com/zain/site/").unwrap(),
        "site"
    );
}
