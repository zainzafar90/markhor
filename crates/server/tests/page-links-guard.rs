#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::os::unix::fs::symlink;

use markhor_contract::reply::ErrorCode;
use serde_json::json;

use support::devices::{as_device, error_of, guest_device};
use support::pages::{DEV, PNG, PageRig, fetch, mint, page_rig, page_url};
use support::workspace::home;

const SIX_MIB: usize = 6 * 1024 * 1024;

fn big_page() -> String {
    format!("<html>{}", "a".repeat(SIX_MIB))
}

fn plant(rig: &PageRig) {
    let outside = home(&rig.server).join("secret.html");

    std::fs::write(&outside, "<html>OUTSIDE</html>").unwrap();
    std::fs::write(rig.repo.join(".env"), "SECRET=1").unwrap();
    std::fs::write(rig.repo.join("fake.html"), PNG).unwrap();
    std::fs::write(rig.repo.join("big.html"), big_page()).unwrap();
    std::fs::write(rig.repo.join("notes.txt"), "<html>").unwrap();
    std::fs::create_dir(rig.repo.join("folder.html")).unwrap();
    std::fs::create_dir(rig.repo.join("sub")).unwrap();
    std::fs::write(rig.repo.join("sub/page.html"), "<html>sub</html>").unwrap();
    symlink(".env", rig.repo.join("inside.html")).unwrap();
    symlink(&outside, rig.repo.join("outside.html")).unwrap();
    symlink("sub", rig.repo.join("linked")).unwrap();
}

#[tokio::test]
async fn minting_refuses_traversal_links_folders_big_and_fake_pages() {
    let rig = page_rig().await;

    plant(&rig);

    let cases = [
        ("../secret.html", 400, ErrorCode::Invalid),
        ("/etc/hosts.html", 400, ErrorCode::Invalid),
        ("inside.html", 403, ErrorCode::PathOutsideHome),
        ("outside.html", 403, ErrorCode::PathOutsideHome),
        ("linked/page.html", 403, ErrorCode::PathOutsideHome),
        ("folder.html", 400, ErrorCode::Invalid),
        ("big.html", 422, ErrorCode::FileTooLarge),
        ("fake.html", 422, ErrorCode::Unsupported),
        ("notes.txt", 422, ErrorCode::Unsupported),
        ("gone.html", 404, ErrorCode::PathNotFound),
    ];

    for (path, status, code) in cases {
        let reply = mint(&rig.client, rig.chat, path).await;

        assert_eq!(
            (reply.status, error_of(&reply)),
            (status, code),
            "{path}: {}",
            reply.body
        );
        assert!(!reply.body.contains("SECRET") && !reply.body.contains("OUTSIDE"));
    }

    assert_eq!(
        mint(&rig.client, rig.chat, "sub/page.html").await.status,
        200
    );
    assert_eq!(
        mint(&rig.anonymous, rig.chat, "index.html").await.status,
        401
    );
}

type Swap<'a> = Box<dyn Fn(&std::path::Path) + 'a>;

fn replace(rig: &PageRig, with: impl FnOnce(&std::path::Path)) {
    let path = rig.repo.join("index.html");

    std::fs::remove_file(&path).unwrap();
    with(&path);
}

#[tokio::test]
async fn every_read_reopens_the_file_and_refuses_a_swap() {
    let rig = page_rig().await;

    plant(&rig);

    let url = page_url(&rig, "index.html").await;
    let outside = home(&rig.server).join("secret.html");
    let swaps: [Swap<'_>; 4] = [
        Box::new(|path| symlink(".env", path).unwrap()),
        Box::new(|path| symlink(&outside, path).unwrap()),
        Box::new(|path| std::fs::write(path, PNG).unwrap()),
        Box::new(|path| std::fs::write(path, big_page()).unwrap()),
    ];

    for swap in swaps {
        replace(&rig, swap);

        let reply = fetch(&rig.anonymous, "GET", &url).await;

        assert_eq!((reply.status, reply.body.as_str()), (404, ""));
    }

    replace(&rig, |path| {
        std::fs::write(path, "<html>v2</html>").unwrap()
    });

    let reloaded = fetch(&rig.anonymous, "GET", &url).await;

    assert_eq!(
        (reloaded.status, reloaded.body.as_str()),
        (200, "<html>v2</html>")
    );
}

#[tokio::test]
async fn renewal_needs_a_signed_in_device_that_is_not_revoked() {
    let rig = page_rig().await;
    let url = page_url(&rig, "index.html").await;
    let renew = format!("/v1/pages/{}/renew", url.trim_start_matches("/page/"));
    let guest = guest_device(&rig.server, &rig.client, "").await;
    let guest_client = as_device(&rig.server, &guest.token);
    let allowed = guest_client.post(&renew, &json!({})).await;
    let anonymous = rig.anonymous.post(&renew, &json!({})).await;
    let revoke = format!("/v1/devices/{}/revoke", guest.device_id);

    assert_eq!(allowed.status, 200, "{}", allowed.body);
    assert_eq!(allowed.value(), json!({ "expires_in_secs": 600 }));
    assert_eq!(anonymous.status, 401);
    assert_eq!(rig.client.post(&revoke, &json!({})).await.status, 200);
    assert_eq!(guest_client.post(&renew, &json!({})).await.status, 401);

    for unknown in ["0123456789abcdef0123456789abcdef", "nope"] {
        let reply = rig
            .client
            .post(&format!("/v1/pages/{unknown}/renew"), &json!({}))
            .await;

        assert_eq!((reply.status, error_of(&reply)), (404, ErrorCode::NotFound));
    }
}

#[tokio::test]
async fn misses_and_reads_spend_separate_buckets() {
    let rig = page_rig().await;
    let url = page_url(&rig, "index.html").await;
    let mut misses = Vec::new();

    for _ in 0..40 {
        misses.push(fetch(&rig.anonymous, "GET", "/page/nope").await);
    }

    let last = misses.last().unwrap();

    assert_eq!(misses[0].status, 404);
    assert_eq!((last.status, last.body.as_str()), (429, ""));
    assert!(last.header("retry-after").is_some());

    let mut reads = Vec::new();

    for _ in 0..140 {
        reads.push(fetch(&rig.anonymous, "GET", &url).await.status);
    }

    assert_eq!(reads[0], 200);
    assert_eq!(reads.last(), Some(&429));
}

#[tokio::test]
async fn an_opaque_origin_gets_no_cors_and_no_api_without_a_token() {
    let rig = page_rig().await;
    let preflight = [
        ("Origin", "null"),
        ("Access-Control-Request-Method", "GET"),
        ("Access-Control-Request-Headers", "authorization"),
    ];
    let asked = rig
        .anonymous
        .send("OPTIONS", "/v1/environment", &preflight, None)
        .await;
    let plain = rig
        .anonymous
        .send("GET", "/v1/environment", &[("Origin", "null")], None)
        .await;
    let dev = rig
        .anonymous
        .send("GET", "/v1/environment", &[("Origin", DEV)], None)
        .await;

    assert_eq!(asked.header("access-control-allow-origin"), None);
    assert_eq!(plain.status, 401);
    assert_eq!(plain.header("access-control-allow-origin"), None);
    assert_eq!(dev.status, 401);
    assert_eq!(dev.header("access-control-allow-origin"), Some(DEV));
}
