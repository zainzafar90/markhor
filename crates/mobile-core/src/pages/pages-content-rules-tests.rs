use regex_automata::meta::Regex;
use serde_json::Value;

use super::*;

const PAGE: &str = "http://127.0.0.1:7420/page/0123abcd";

fn rules(page: &str) -> Vec<Value> {
    let text = page_content_rules(page).unwrap();

    serde_json::from_str::<Value>(&text)
        .unwrap()
        .as_array()
        .unwrap()
        .clone()
}

fn filter(rule: &Value) -> String {
    rule["trigger"]["url-filter"].as_str().unwrap().to_owned()
}

/* the last rule that matches decides, as WebKit does */
fn allowed(page: &str, url: &str, kind: &str) -> bool {
    let mut allow = true;

    for rule in rules(page) {
        let types = rule["trigger"]["resource-type"].as_array();
        let typed = types.is_none_or(|types| types.iter().any(|t| t == kind));
        let matched = Regex::new(&filter(&rule)).unwrap().is_match(url);

        if typed && matched {
            allow = rule["action"]["type"] == "ignore-previous-rules";
        }
    }

    allow
}

#[test]
fn the_first_rule_blocks_every_load_of_every_type() {
    let first = rules(PAGE)[0].clone();

    assert_eq!(filter(&first), ".*");
    assert_eq!(first["action"]["type"], "block");
    assert!(first["trigger"].get("resource-type").is_none());
    assert!(first["trigger"].get("if-domain").is_none());
}

#[test]
fn only_the_wrapper_and_its_content_load_from_the_server() {
    assert!(allowed(PAGE, PAGE, "document"));
    assert!(allowed(PAGE, &format!("{PAGE}/content?t=fe09"), "document"));

    for url in [
        "http://127.0.0.1:7420/page/0123abcd/content",
        "http://127.0.0.1:7420/page/0123abcd/content?t=",
        "http://127.0.0.1:7420/page/0123abcd/content?t=fe09&x=1",
        "http://127.0.0.1:7420/page/0123abcd/content?still=1&t=fe09",
        "http://127.0.0.1:7420/page/0123abcd?t=fe09",
        "http://127.0.0.1:7420/v1/environment",
        "http://127.0.0.1:7420/page/0123abcd/content?still=1",
        "http://127.0.0.1:7420/page/0123abcd/contentx",
        "http://127.0.0.1:7420/page/0123abcde",
        "http://127.0.0.1:7420/page/other",
        "http://127.0.0.1:7421/page/0123abcd",
        "https://127.0.0.1:7420/page/0123abcd",
        "http://127.0.0.1:74200/page/0123abcd",
        "http://127.0.0.1:7420.evil.com/page/0123abcd",
        "http://127x0x0x1:7420/page/0123abcd",
        "ws://127.0.0.1:7420/page/0123abcd",
    ] {
        assert!(!allowed(PAGE, url, "document"), "{url}");
    }

    for kind in ["script", "image", "fetch", "raw", "websocket", "ping"] {
        assert!(!allowed(PAGE, PAGE, kind), "{kind}");
    }
}

#[test]
fn the_libraries_load_only_as_scripts_styles_fonts_and_images() {
    let script = "https://cdn.jsdelivr.net/npm/x@1/x.js";

    for kind in ["script", "style-sheet", "font", "image"] {
        assert!(allowed(PAGE, script, kind), "{kind}");
    }

    for kind in [
        "fetch",
        "raw",
        "websocket",
        "ping",
        "media",
        "document",
        "other",
    ] {
        assert!(!allowed(PAGE, script, kind), "{kind}");
    }

    assert!(allowed(PAGE, "https://fonts.gstatic.com/s/a.woff2", "font"));
}

#[test]
fn lookalike_and_plain_http_library_hosts_are_blocked() {
    for url in [
        "https://cdnjs.cloudflare.com.evil.com/x.js",
        "https://cdnjs.cloudflare.com@evil.com/x.js",
        "https://cdnjsxcloudflare.com/x.js",
        "https://evil.com/https://cdnjs.cloudflare.com/x.js",
        "https://xunpkg.com/x.js",
        "http://unpkg.com/x.js",
        "https://unpkg.com.evil.com/",
        "https://cdnjs.cloudflare.com:8443/x.js",
    ] {
        assert!(!allowed(PAGE, url, "script"), "{url}");
    }
}

#[test]
fn origins_are_escaped_and_anchored() {
    let six = rules("http://[::1]:7420/page/a_b-c");

    assert_eq!(filter(&six[1]), r"^http://\[::1\]:7420/page/a_b-c$");
    assert_eq!(
        filter(&six[2]),
        r"^http://\[::1\]:7420/page/a_b-c/content\?t=[0-9a-f]+$"
    );
    assert_eq!(filter(&rules(PAGE)[3]), r"^https://cdnjs\.cloudflare\.com/");
    assert_eq!(
        escaped(r"a.b*c+d?e^f$g(h)i[j]k{l}m|n\o"),
        r"a\.b\*c\+d\?e\^f\$g\(h\)i\[j\]k\{l\}m\|n\\o"
    );
    assert!(allowed(
        "https://mac.tail.ts.net/page/x",
        "https://mac.tail.ts.net/page/x",
        "document"
    ));
}

#[test]
fn a_url_that_is_not_one_plain_page_link_is_refused() {
    for url in [
        "",
        "not a url",
        "file:///page/x",
        "http://127.0.0.1:7420/page/",
        "http://127.0.0.1:7420/page/x/content",
        "http://127.0.0.1:7420/page/x?still=1",
        "http://127.0.0.1:7420/page/x#a",
        "http://127.0.0.1:7420/page/a.b",
        "http://127.0.0.1:7420/page/a%2Fb",
        "http://u@127.0.0.1:7420/page/x",
        "http://127.0.0.1:7420/v1/page/x",
    ] {
        assert!(page_content_rules(url).is_err(), "{url}");
    }
}

#[test]
fn the_exported_function_matches_the_pure_one() {
    assert_eq!(
        page_content_rule_list(PAGE.to_owned()).unwrap(),
        page_content_rules(PAGE).unwrap()
    );
}
