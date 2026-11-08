#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use markhor_contract::harness::Harness;

use support::agent_cli::{Fakes, SIGNED_IN, claude, fake, list, list_latest, server, view};

/* one canned version; counts hits */
fn registry(version: &'static str) -> (String, Arc<AtomicUsize>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let hits = Arc::new(AtomicUsize::new(0));
    let counted = hits.clone();

    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let mut stream = stream.unwrap();
            let mut buffer = [0u8; 2048];
            let read = stream.read(&mut buffer).unwrap();

            assert!(read > 0, "empty request");
            let body = format!(r#"{{"version":"{version}"}}"#);

            counted.fetch_add(1, Ordering::SeqCst);
            write!(
                stream,
                "HTTP/1.1 200 OK\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                body.len()
            )
            .unwrap();
        }
    });

    (url, hits)
}

#[tokio::test]
async fn the_agents_page_fills_the_update_flag_once_an_hour_and_refresh_asks_again() {
    let root = tempfile::tempdir().unwrap();
    let fakes = Fakes::new(root.path());
    let (url, hits) = registry("2.2.0");

    fakes.install("claude", &claude("2.1.310", SIGNED_IN, "true"));

    let mut config = fakes.config(Vec::new());

    config.registry = Some(url);

    let server = server(root.path(), &[fake(Harness::Claude)], config);
    let client = server.client();
    let first = list_latest(&client, false).await;
    let claude = view(&first, Harness::Claude);

    assert_eq!(claude.latest_version.as_deref(), Some("2.2.0"));
    assert_eq!(claude.update_available, Some(true));
    assert_eq!(view(&first, Harness::Cursor).update_available, None);

    list_latest(&client, false).await;

    assert_eq!(hits.load(Ordering::SeqCst), 1, "a repeat reads the cache");

    list_latest(&client, true).await;

    assert_eq!(hits.load(Ordering::SeqCst), 2, "Refresh looks again");
}

#[tokio::test]
async fn an_agent_already_on_the_newest_release_has_no_update() {
    let root = tempfile::tempdir().unwrap();
    let fakes = Fakes::new(root.path());
    let (url, _) = registry("2.1.310");

    fakes.install("claude", &claude("2.1.310", SIGNED_IN, "true"));

    let mut config = fakes.config(Vec::new());

    config.registry = Some(url);

    let server = server(root.path(), &[fake(Harness::Claude)], config);
    let agents = list_latest(&server.client(), false).await;

    assert_eq!(view(&agents, Harness::Claude).update_available, Some(false));
}

#[tokio::test]
async fn a_plain_agents_list_never_asks_the_registry() {
    let root = tempfile::tempdir().unwrap();
    let fakes = Fakes::new(root.path());
    let (url, hits) = registry("2.2.0");

    fakes.install("claude", &claude("2.1.310", SIGNED_IN, "true"));

    let mut config = fakes.config(Vec::new());

    config.registry = Some(url);

    let server = server(root.path(), &[fake(Harness::Claude)], config);
    let agents = list(&server.client(), true).await;

    assert_eq!(view(&agents, Harness::Claude).update_available, None);
    assert_eq!(hits.load(Ordering::SeqCst), 0, "onboarding stays offline");
}
