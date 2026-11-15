use super::*;

const SERVER: &str = "http://127.0.0.1:7420";

fn entry(text: &str) -> bool {
    Url::parse(text).is_ok_and(|url| is_shell_entry(SERVER, &url))
}

fn page(text: &str) -> bool {
    Url::parse(text).is_ok_and(|url| is_page_path(&url))
}

#[test]
fn only_the_shell_document_counts_as_the_shell() {
    for text in [
        "http://127.0.0.1:7420/",
        "http://127.0.0.1:7420",
        "http://127.0.0.1:7420/?c=01a172d9-dc64-743a-a601-c37457ba2e8d",
        "http://127.0.0.1:7420/#token=abc",
        "http://127.0.0.1:7420/index.html?view=x",
    ] {
        assert!(entry(text), "{text}");
    }
}

#[test]
fn pages_other_paths_and_other_origins_never_count() {
    for text in [
        "http://127.0.0.1:7420/page",
        "http://127.0.0.1:7420/page/",
        "http://127.0.0.1:7420/page/0123456789abcdef0123456789abcdef",
        "http://127.0.0.1:7420/page/0123456789abcdef0123456789abcdef/content",
        "http://127.0.0.1:7420/PAGE/0123456789abcdef0123456789abcdef",
        "http://127.0.0.1:7420/x/../page/0123456789abcdef0123456789abcdef",
        "http://127.0.0.1:7420/%2Fpage%2Fabc",
        "http://127.0.0.1:7420/page%2Fabc",
        "http://127.0.0.1:7420/index.html/x",
        "http://127.0.0.1:7420/index.htm",
        "http://127.0.0.1:7420/indexXhtml",
        "http://127.0.0.1:7420/assets/app.js",
        "http://127.0.0.1:7420/v1/environment",
        "http://localhost:7420/",
        "https://127.0.0.1:7420/",
        "http://127.0.0.1:7421/",
        "http://evil.test/",
        "tauri://localhost/index.html",
    ] {
        assert!(!entry(text), "{text}");
    }
}

#[test]
fn a_trailing_dot_is_the_same_address_only_where_the_url_spec_says() {
    let dotted_ip = Url::parse("http://127.0.0.1.:7420/").unwrap();
    let dotted_name = Url::parse("http://localhost.:7420/").unwrap();

    assert!(is_shell_entry(SERVER, &dotted_ip));
    assert!(!is_shell_entry("http://localhost:7420", &dotted_name));
    assert!(!is_page_path(
        &Url::parse("http://127.0.0.1.:7420/page./x").unwrap()
    ));
}

#[test]
fn every_spelling_of_a_page_path_is_a_page() {
    for text in [
        "http://127.0.0.1:7420/page",
        "http://127.0.0.1:7420/page/",
        "http://127.0.0.1:7420/PAGE/abc",
        "http://127.0.0.1:7420/Page/abc/content?still=1",
        "http://127.0.0.1:7420/x/../page/abc",
        "http://127.0.0.1:7420/%2Fpage/abc",
        "http://127.0.0.1:7420/page%2Fabc",
        "http://127.0.0.1:7420/page%2fabc",
        "https://other.test/page/abc",
    ] {
        assert!(page(text), "{text}");
    }

    for text in [
        "http://127.0.0.1:7420/",
        "http://127.0.0.1:7420/pages",
        "http://127.0.0.1:7420/pager/abc",
        "http://127.0.0.1:7420/x/page/abc",
        "http://127.0.0.1:7420/?next=/page/abc",
    ] {
        assert!(!page(text), "{text}");
    }
}

#[test]
fn a_pair_link_loads_the_shell_root_with_only_its_secret() {
    let cases = [
        (
            "https://mac.ts.net/#pair=ab12",
            "https://mac.ts.net/#pair=ab12",
        ),
        (
            "http://127.0.0.1:7420/page/0123456789abcdef0123456789abcdef#pair=x",
            "http://127.0.0.1:7420/#pair=x",
        ),
        (
            "http://127.0.0.1:7420/x/../page/abc?still=1#token=t&next=/page/abc",
            "http://127.0.0.1:7420/#token=t",
        ),
        (
            " http://127.0.0.1:7420/%2Fpage%2Fabc?c=1#x=1&pair=p&token=t ",
            "http://127.0.0.1:7420/#pair=p&token=t",
        ),
    ];

    for (link, loaded) in cases {
        assert_eq!(
            shell_pair_url(link).map(String::from),
            Ok(loaded.to_owned()),
            "{link}"
        );
    }
}

#[test]
fn a_pair_link_without_a_secret_or_server_is_refused() {
    for link in [
        "https://mac.ts.net/",
        "https://mac.ts.net/#pair=",
        "https://mac.ts.net/#paired=x",
        "file:///etc#pair=x",
        "nope#pair=x",
    ] {
        let error = shell_pair_url(link).err().unwrap_or_default();

        assert!(!error.is_empty() && !error.contains("x"), "{link}: {error}");
    }
}

#[test]
fn the_capability_scope_is_this_rule() {
    assert_eq!(
        shell_entry_pattern(SERVER),
        "http://127.0.0.1:7420/{index.html}?"
    );
}
