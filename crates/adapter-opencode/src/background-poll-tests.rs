use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use serde_json::json;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

use super::*;
use crate::http::Endpoint;

async fn server(body: String) -> (Endpoint, Arc<AtomicUsize>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let seen = Arc::new(AtomicUsize::new(0));
    let counted = Arc::clone(&seen);

    tokio::spawn(async move {
        while let Ok((mut stream, _)) = listener.accept().await {
            let mut buffer = [0_u8; 2048];

            if stream.read(&mut buffer).await.is_err() {
                continue;
            }

            counted.fetch_add(1, Ordering::SeqCst);

            let reply = format!(
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );

            if stream.write_all(reply.as_bytes()).await.is_err() {
                continue;
            }
        }
    });

    let endpoint = Endpoint {
        addr,
        authorization: String::new(),
    };

    (endpoint, seen)
}

fn watched(endpoint: &Endpoint, directory: &str, children: &[&str]) -> Watched {
    Watched {
        endpoint: endpoint.clone(),
        directory: directory.to_owned(),
        children: children.iter().map(|child| (*child).to_owned()).collect(),
        limit: Duration::from_secs(5),
    }
}

fn put(list: &Watchlist, chat: ConversationId, watched: Watched) {
    list.put(chat, watched);
}

#[tokio::test]
async fn nobody_watched_means_no_request() {
    let (_endpoint, seen) = server("{}".to_owned()).await;

    assert!(poll(Arc::new(Watchlist::default())).await.is_empty());
    assert_eq!(seen.load(Ordering::SeqCst), 0);
}

#[tokio::test]
async fn many_chats_in_one_folder_cost_one_request() {
    let body = json!({"data": {"ses_a": {"type": "busy"}, "ses_b": {"type": "idle"}}});
    let (endpoint, seen) = server(body.to_string()).await;
    let list = Arc::new(Watchlist::default());
    let (first, second) = (ConversationId::new_v7(), ConversationId::new_v7());

    put(
        &list,
        first,
        watched(&endpoint, "/work", &["ses_a", "ses_b"]),
    );
    put(&list, second, watched(&endpoint, "/work", &["ses_b"]));

    let told: std::collections::HashMap<_, _> = poll(list.clone()).await.into_iter().collect();

    assert_eq!(seen.load(Ordering::SeqCst), 1);
    assert_eq!(told[&first].len(), 1);
    assert_eq!(told[&first][0].id, "ses_a");
    assert_eq!(told[&first][0].kind, BackgroundTaskKind::Agent);
    assert!(told[&second].is_empty());
}

#[tokio::test]
async fn a_chat_with_no_busy_child_is_told_empty_once_then_never_asked_again() {
    let (endpoint, seen) = server(json!({"data": {}}).to_string()).await;
    let list = Arc::new(Watchlist::default());
    let chat = ConversationId::new_v7();

    put(&list, chat, watched(&endpoint, "/work", &["ses_a"]));

    assert_eq!(poll(list.clone()).await, vec![(chat, Vec::new())]);
    assert!(poll(list.clone()).await.is_empty());
    assert_eq!(seen.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn a_still_busy_child_keeps_its_chat_watched() {
    let (endpoint, seen) = server(json!({"data": {"ses_a": {"type": "busy"}}}).to_string()).await;
    let list = Arc::new(Watchlist::default());
    let chat = ConversationId::new_v7();

    put(&list, chat, watched(&endpoint, "/work", &["ses_a"]));
    poll(list.clone()).await;
    poll(list.clone()).await;

    assert_eq!(seen.load(Ordering::SeqCst), 2);
    assert_eq!(list.all().len(), 1);
}

#[tokio::test]
async fn folders_are_asked_separately_and_a_failed_ask_changes_nothing() {
    let (endpoint, seen) = server(json!({"data": []}).to_string()).await;
    let list = Arc::new(Watchlist::default());

    put(
        &list,
        ConversationId::new_v7(),
        watched(&endpoint, "/a", &["ses_a"]),
    );
    put(
        &list,
        ConversationId::new_v7(),
        watched(&endpoint, "/b", &["ses_b"]),
    );

    assert!(poll(list.clone()).await.is_empty());
    assert_eq!(seen.load(Ordering::SeqCst), 2);
    assert_eq!(list.all().len(), 2);
}

#[test]
fn only_sessions_not_listed_as_idle_are_busy() {
    let ids = busy_ids(&json!({"data": {"a": {"type": "idle"}, "b": {"type": "retry"}}}));

    assert_eq!(ids, Ok(HashSet::from(["b".to_owned()])));
    assert!(busy_ids(&json!({"data": []})).is_err());
}
