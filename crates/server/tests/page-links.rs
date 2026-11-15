#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use serde_json::Value;

use support::client::HttpReply;
use support::pages::{DEV, PAGE, fetch, mint, page_rig, page_url};

const FORBIDDEN: [&str; 4] = [
    "allow-same-origin",
    "allow-top-navigation",
    "allow-popups",
    "'unsafe-eval'",
];

fn policy(reply: &HttpReply) -> &str {
    reply.header("content-security-policy").unwrap()
}

fn assert_guarded(reply: &HttpReply) {
    assert_eq!(
        reply.header("content-type"),
        Some("text/html; charset=utf-8")
    );
    assert_eq!(reply.header("x-content-type-options"), Some("nosniff"));
    assert_eq!(reply.header("cache-control"), Some("no-store"));
    assert_eq!(reply.header("referrer-policy"), Some("no-referrer"));
    assert_eq!(
        reply.header("cross-origin-opener-policy"),
        Some("same-origin")
    );
    assert_eq!(
        reply.header("cross-origin-resource-policy"),
        Some("same-site")
    );
    assert!(
        reply
            .header("permissions-policy")
            .unwrap()
            .contains("camera=()")
    );
    assert_eq!(reply.header("access-control-allow-origin"), None);
    assert_eq!(reply.header("set-cookie"), None);
    assert_eq!(reply.header("x-frame-options"), None);

    for token in FORBIDDEN {
        assert!(!policy(reply).contains(token), "{token}");
    }

    assert!(policy(reply).ends_with(&format!("; frame-ancestors 'self' {DEV}")));
}

#[tokio::test]
async fn a_minted_page_plays_and_previews_with_the_sandbox_headers() {
    let rig = page_rig().await;
    let reply = mint(&rig.client, rig.chat, "index.html").await;
    let link: Value = reply.value();
    let url = link["url"].as_str().unwrap();
    let id = link["link_id"].as_str().unwrap();
    let play = fetch(&rig.anonymous, "GET", url).await;
    let still = fetch(&rig.anonymous, "GET", &format!("{url}?still=1")).await;

    assert_eq!(reply.status, 200, "{}", reply.body);
    assert_eq!(id.len(), 32);
    assert_eq!(url, format!("/page/{id}"));
    assert_eq!(link["title"], "Moons & more");
    assert_eq!(link["size"], PAGE.len());
    assert_eq!(link["expires_in_secs"], 600);
    assert_eq!((play.status, play.body.as_str()), (200, PAGE));
    assert_guarded(&play);
    assert!(policy(&play).starts_with(
        "sandbox allow-scripts allow-forms allow-pointer-lock allow-modals; default-src 'none';"
    ));
    assert!(policy(&play).contains("; connect-src 'none'; form-action 'none'; base-uri 'none';"));
    assert_eq!((still.status, still.body.as_str()), (200, PAGE));
    assert_guarded(&still);
    assert!(policy(&still).starts_with("sandbox; default-src 'none'; script-src 'none';"));
}

#[tokio::test]
async fn a_page_without_a_title_is_named_after_its_file_and_bad_queries_are_refused() {
    let rig = page_rig().await;
    let reply = mint(&rig.client, rig.chat, "./bare.htm").await;
    let url = page_url(&rig, "index.html").await;

    assert_eq!(reply.value()["title"], "bare.htm");

    for query in ["?still=2", "?still=yes", "?other=1"] {
        let refused = fetch(&rig.anonymous, "GET", &format!("{url}{query}")).await;

        assert_eq!(
            (refused.status, refused.body.as_str()),
            (400, ""),
            "{query}"
        );
    }
}

#[tokio::test]
async fn only_get_and_head_reach_a_page() {
    let rig = page_rig().await;
    let url = page_url(&rig, "index.html").await;
    let head = fetch(&rig.anonymous, "HEAD", &url).await;

    assert_eq!((head.status, head.body.as_str()), (200, ""));
    assert_guarded(&head);

    for method in ["POST", "PUT", "DELETE", "PATCH", "OPTIONS"] {
        assert_eq!(
            fetch(&rig.anonymous, method, &url).await.status,
            405,
            "{method}"
        );
    }
}

#[tokio::test]
async fn the_route_ignores_bearer_tokens_cookies_and_origins() {
    let rig = page_rig().await;
    let url = page_url(&rig, "index.html").await;
    let token = format!("Bearer {}", rig.server.token);
    let asks = [
        vec![("Cookie", "session=1")],
        vec![("Authorization", "Bearer wrong")],
        vec![("Authorization", token.as_str()), ("Cookie", "a=b")],
        vec![("Origin", DEV)],
        vec![("Origin", "null")],
    ];

    for headers in asks {
        let reply = rig.anonymous.send("GET", &url, &headers, None).await;

        assert_eq!(
            (reply.status, reply.body.as_str()),
            (200, PAGE),
            "{headers:?}"
        );
        assert_guarded(&reply);
    }
}

#[tokio::test]
async fn unknown_and_junk_ids_are_bare_404s() {
    let rig = page_rig().await;
    let url = page_url(&rig, "index.html").await;

    for path in [
        "/page/0123456789abcdef0123456789abcdef".to_owned(),
        url.to_uppercase().replace("/PAGE/", "/page/"),
        format!("{url}0"),
        "/page/nope".to_owned(),
        "/page/%FF".to_owned(),
    ] {
        let reply = fetch(&rig.anonymous, "GET", &path).await;

        assert_eq!((reply.status, reply.body.as_str()), (404, ""), "{path}");
        assert_eq!(reply.header("cache-control"), Some("no-store"));
        assert_eq!(reply.header("x-content-type-options"), Some("nosniff"));
    }

    assert_eq!(fetch(&rig.anonymous, "GET", &url).await.status, 200);
}
