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

    frame.note(None, "/a?x=1");
    frame.note(None, "//evil.example");
    frame.note(None, "/a b");

    assert_eq!(frame.current(None).as_deref(), Some("/a?x=1"));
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
        rig.previews
            .frame_path(rig.chat, slot.slot, Some("phone"))
            .await
            .unwrap(),
        None
    );

    raw(slot.gateway_port, &nav_get("/", &cookie, "iframe")).await;
    raw(
        slot.gateway_port,
        &nav_get("/docs?page=2", &cookie, "iframe"),
    )
    .await;
    raw(slot.gateway_port, &nav_get("/app.js", &cookie, "script")).await;

    let seen = rig
        .previews
        .frame_path(rig.chat, slot.slot, Some("phone"))
        .await
        .unwrap();

    assert_eq!(seen.as_deref(), Some("/docs?page=2"));
}

fn nested_get(path: &str, cookie: &str) -> String {
    format!(
        "GET {path} HTTP/1.1\r\nhost: 100.64.0.9:9\r\ncookie: {cookie}\r\n\
         sec-fetch-dest: iframe\r\nsec-fetch-mode: navigate\r\n\
         sec-fetch-site: same-origin\r\nconnection: close\r\n\r\n"
    )
}

#[tokio::test]
async fn a_frame_the_page_loads_inside_itself_is_not_the_slots_location() {
    let up = Upstream::start(|_| ok("", "page")).await;
    let rig = Rig::new();
    let slot = rig.open(&up).await;
    let cookie = rig.sign_in(&slot, Some("phone"), "/").await;

    raw(slot.gateway_port, &nav_get("/", &cookie, "iframe")).await;
    raw(slot.gateway_port, &nested_get("/iframe.html", &cookie)).await;

    let seen = rig
        .previews
        .frame_path(rig.chat, slot.slot, Some("phone"))
        .await
        .unwrap();

    assert_eq!(seen.as_deref(), Some("/"));
}

#[tokio::test]
async fn a_click_inside_the_frame_still_moves_the_location() {
    let up = Upstream::start(|_| ok("", "page")).await;
    let rig = Rig::new();
    let slot = rig.open(&up).await;
    let cookie = rig.sign_in(&slot, Some("phone"), "/").await;
    let click = nested_get("/docs", &cookie)
        .replace("sec-fetch-site", "sec-fetch-user: ?1\r\nsec-fetch-site");

    raw(slot.gateway_port, &click).await;

    let seen = rig
        .previews
        .frame_path(rig.chat, slot.slot, Some("phone"))
        .await
        .unwrap();

    assert_eq!(seen.as_deref(), Some("/docs"));
}

#[tokio::test]
async fn another_devices_navigation_does_not_move_this_ones_location() {
    let up = Upstream::start(|_| ok("", "page")).await;
    let rig = Rig::new();
    let slot = rig.open(&up).await;
    let phone = rig.sign_in(&slot, Some("phone"), "/").await;
    let tablet = rig.sign_in(&slot, Some("tablet"), "/").await;

    raw(slot.gateway_port, &nav_get("/a", &phone, "iframe")).await;
    raw(slot.gateway_port, &nav_get("/b", &tablet, "iframe")).await;

    let phone_at = rig
        .previews
        .frame_path(rig.chat, slot.slot, Some("phone"))
        .await
        .unwrap();

    assert_eq!(phone_at.as_deref(), Some("/a"));
}
