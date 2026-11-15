#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use serde_json::Value;

use support::page_guard::{assert_content, assert_wrapper, policy};
use support::pages::{DEV, PAGE, content, fetch, framed_path, mint, page_rig, page_url, ticket_in};

#[tokio::test]
async fn a_minted_page_plays_and_previews_with_the_sandbox_headers() {
    let rig = page_rig().await;
    let reply = mint(&rig.client, rig.chat, "index.html").await;
    let link: Value = reply.value();
    let url = link["url"].as_str().unwrap();
    let id = link["link_id"].as_str().unwrap();
    let play = content(&rig.anonymous, url).await;
    let still = content(&rig.anonymous, &format!("{url}?still=1")).await;
    let wrapper = fetch(&rig.anonymous, "GET", url).await;
    let still_wrapper = fetch(&rig.anonymous, "GET", &format!("{url}?still=1")).await;

    assert_eq!(reply.status, 200, "{}", reply.body);
    assert_eq!(id.len(), 32);
    assert_eq!(url, format!("/page/{id}"));
    assert_eq!(link["title"], "Moons & more");
    assert_eq!(link["size"], PAGE.len());
    assert_eq!(link["expires_in_secs"], 600);
    assert_eq!((play.status, play.body.as_str()), (200, PAGE));
    assert_content(&play);
    assert!(policy(&play).starts_with(
        "sandbox allow-scripts allow-forms allow-pointer-lock allow-modals; default-src 'none';"
    ));
    assert!(policy(&play).contains("; connect-src 'none'; form-action 'none'; base-uri 'none';"));
    assert_eq!((still.status, still.body.as_str()), (200, PAGE));
    assert_content(&still);
    assert!(policy(&still).starts_with("sandbox; default-src 'none'; script-src 'none';"));
    assert_eq!(wrapper.status, 200);
    assert_wrapper(&wrapper);
    assert!(!wrapper.body.contains("hello"));
    let play_ticket = ticket_in(&wrapper.body);
    let still_ticket = ticket_in(&still_wrapper.body);

    assert!(wrapper.body.contains(&format!(
        "<iframe src=\"/page/{id}/content?t={play_ticket}\" sandbox=\"allow-scripts allow-forms allow-pointer-lock allow-modals\""
    )));
    assert!(policy(&wrapper).starts_with(
        "sandbox allow-scripts allow-forms allow-pointer-lock allow-modals; default-src 'none';"
    ));
    assert_eq!(still_wrapper.status, 200);
    assert_wrapper(&still_wrapper);
    assert!(still_wrapper.body.contains(&format!(
        "<iframe src=\"/page/{id}/content?still=1&amp;t={still_ticket}\" sandbox=\"\""
    )));
    assert!(policy(&still_wrapper).starts_with("sandbox; default-src 'none'; frame-src http://"));

    for wrapper in [&wrapper, &still_wrapper] {
        let frame_src = policy(wrapper)
            .split("; ")
            .find(|part| part.starts_with("frame-src "))
            .unwrap()
            .to_owned();
        let host = frame_src.split('/').nth(2).unwrap();

        assert_eq!(
            frame_src,
            format!("frame-src http://{host}/page/{id}/content https://{host}/page/{id}/content")
        );
        assert!(host.starts_with("127.0.0.1:"), "{frame_src}");
    }
}

#[tokio::test]
async fn a_page_without_a_title_is_named_after_its_file_and_bad_queries_are_refused() {
    let rig = page_rig().await;
    let reply = mint(&rig.client, rig.chat, "./bare.htm").await;
    let url = page_url(&rig, "index.html").await;

    assert_eq!(reply.value()["title"], "bare.htm");

    for query in ["?still=2", "?still=yes", "?other=1"] {
        let refused = fetch(&rig.anonymous, "GET", &format!("{url}{query}")).await;
        let framed = content(&rig.anonymous, &format!("{url}{query}")).await;

        assert_eq!(
            (refused.status, refused.body.as_str()),
            (400, ""),
            "{query}"
        );
        assert_eq!((framed.status, framed.body.as_str()), (400, ""), "{query}");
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
        let reply = rig
            .anonymous
            .send(
                "GET",
                &framed_path(&rig.anonymous, &url).await,
                &headers,
                None,
            )
            .await;
        let wrapper = rig.anonymous.send("GET", &url, &headers, None).await;

        assert_eq!(
            (reply.status, reply.body.as_str()),
            (200, PAGE),
            "{headers:?}"
        );
        assert_content(&reply);
        assert_eq!(wrapper.status, 200, "{headers:?}");
        assert_wrapper(&wrapper);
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
        for reply in [
            fetch(&rig.anonymous, "GET", &path).await,
            content(&rig.anonymous, &path).await,
        ] {
            assert_eq!((reply.status, reply.body.as_str()), (404, ""), "{path}");
            assert_eq!(reply.header("cache-control"), Some("no-store"));
            assert_eq!(reply.header("x-content-type-options"), Some("nosniff"));
        }
    }

    assert_eq!(fetch(&rig.anonymous, "GET", &url).await.status, 200);
    assert_eq!(content(&rig.anonymous, &url).await.status, 200);
}
