use axum::http::{HeaderMap, HeaderValue, Method};

use super::{FramePath, is_frame_navigation};
use crate::preview::test_raw::raw;
use crate::preview::test_rig::{Rig, Upstream, ok};

fn marked(dest: &str, mode: &str) -> HeaderMap {
    let mut headers = HeaderMap::new();

    headers.insert("sec-fetch-dest", HeaderValue::from_str(dest).unwrap());
    headers.insert("sec-fetch-mode", HeaderValue::from_str(mode).unwrap());

    headers
}

#[test]
fn only_a_get_document_load_in_a_frame_counts() {
    assert!(is_frame_navigation(
        &Method::GET,
        &marked("iframe", "navigate")
    ));
    assert!(!is_frame_navigation(
        &Method::POST,
        &marked("iframe", "navigate")
    ));
    assert!(!is_frame_navigation(
        &Method::GET,
        &marked("script", "no-cors")
    ));
    assert!(!is_frame_navigation(
        &Method::GET,
        &marked("document", "navigate")
    ));
    assert!(!is_frame_navigation(&Method::GET, &HeaderMap::new()));
}

#[test]
fn a_path_a_ticket_would_refuse_is_never_kept() {
    let frame = FramePath::default();

    frame.note("/a?x=1");
    frame.note("//evil.example");
    frame.note("/a b");

    assert_eq!(frame.current().as_deref(), Some("/a?x=1"));
}

fn nav_get(path: &str, cookie: &str, dest: &str) -> String {
    format!(
        "GET {path} HTTP/1.1\r\nhost: 100.64.0.9:9\r\ncookie: {cookie}\r\n\
         sec-fetch-dest: {dest}\r\nsec-fetch-mode: navigate\r\nconnection: close\r\n\r\n"
    )
}

#[tokio::test]
async fn a_link_clicked_inside_the_frame_becomes_the_slots_location() {
    let up = Upstream::start(|_| ok("", "page")).await;
    let rig = Rig::new();
    let slot = rig.open(&up).await;
    let cookie = rig.sign_in(&slot, Some("phone"), "/").await;

    assert_eq!(
        rig.previews.frame_path(rig.chat, slot.slot).await.unwrap(),
        None
    );

    raw(slot.gateway_port, &nav_get("/", &cookie, "iframe")).await;
    raw(
        slot.gateway_port,
        &nav_get("/docs?page=2", &cookie, "iframe"),
    )
    .await;
    raw(slot.gateway_port, &nav_get("/app.js", &cookie, "script")).await;

    let seen = rig.previews.frame_path(rig.chat, slot.slot).await.unwrap();

    assert_eq!(seen.as_deref(), Some("/docs?page=2"));
}
