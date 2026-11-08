use std::time::Duration;

use markhor_contract::antigravity::AntigravityStatus;
use serde_json::json;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

use crate::antigravity::service::Antigravity;
use crate::antigravity::service_rig::{Rig, rig, settled};

async fn waiting_sign_in(listener: &TcpListener) -> Rig {
    let port = listener.local_addr().unwrap().port();
    let url = format!(
        "https://accounts.google.com/o/oauth2/v2/auth?response_type=code\
         &redirect_uri=http%3A%2F%2F127.0.0.1%3A{port}%2F&state=abc"
    );
    let rig = rig(json!({ "auth_url": url, "authenticate_sleep": 30 })).await;

    rig.service.install().await.unwrap();
    settled(&rig.service).await;
    rig.service.sign_in().await.unwrap();

    for _ in 0..100 {
        if rig.service.view().await.authorization_url.is_some() {
            return rig;
        }

        tokio::time::sleep(Duration::from_millis(50)).await;
    }

    panic!("the agent never gave a sign-in link");
}

async fn ended(service: &Antigravity) {
    service.cancel().await;

    assert_eq!(settled(service).await.status, AntigravityStatus::SignedOut);
}

#[tokio::test]
async fn the_link_shows_while_signing_in_and_goes_when_it_ends() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let rig = waiting_sign_in(&listener).await;
    let view = rig.service.view().await;

    assert_eq!(view.status, AntigravityStatus::SigningIn);
    assert!(
        view.authorization_url
            .is_some_and(|url| url.starts_with("https://accounts.google.com/"))
    );

    ended(&rig.service).await;

    assert_eq!(rig.service.view().await.authorization_url, None);
}

#[tokio::test]
async fn a_pasted_redirect_reaches_the_agents_listener() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let rig = waiting_sign_in(&listener).await;
    let seen = tokio::spawn(async move {
        let (mut stream, _) = listener.accept().await.unwrap();
        let mut buffer = vec![0; 2048];
        let read = stream.read(&mut buffer).await.unwrap();

        stream
            .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\n\r\n")
            .await
            .unwrap();

        String::from_utf8_lossy(&buffer[..read]).into_owned()
    });
    let pasted = format!("http://127.0.0.1:{port}/?state=abc&code=the-code");

    rig.service.complete(&pasted).await.unwrap();

    assert!(
        seen.await
            .unwrap()
            .starts_with("GET /?state=abc&code=the-code HTTP/1.1")
    );

    ended(&rig.service).await;
}

#[tokio::test]
async fn a_foreign_redirect_is_refused_before_anything_connects() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let rig = waiting_sign_in(&listener).await;
    let wrong = format!("http://127.0.0.1:{port}/?state=other&code=x");

    assert!(rig.service.complete(&wrong).await.is_err());
    assert!(
        tokio::time::timeout(Duration::from_millis(200), listener.accept())
            .await
            .is_err()
    );

    ended(&rig.service).await;
}

#[tokio::test]
async fn pasting_with_no_sign_in_waiting_is_refused() {
    let rig = rig(json!({})).await;

    assert!(
        rig.service
            .complete("http://127.0.0.1:2000/?state=a&code=b")
            .await
            .is_err()
    );
}
