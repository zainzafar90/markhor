use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::runtime::Handle;
use zenro_contract::ids::ApprovalId;

use super::session_core::{Options, Session};
use crate::ffi::ffi_listener::Notifier;
use crate::ffi::ffi_records::{ChangeScope, ConnectionState};
use crate::ffi::ffi_traits::{ClientListener, CredentialVault, VaultError};
use crate::wire::wire_http::{HttpTransport, build_client};
use crate::wire::wire_transport::Transport;

const APPROVAL: &str = "01920000-0000-7000-8000-00000000d001";
const ALLOWED: &str = r#"{"environment_id":"01920000-0000-7000-8000-00000000e001","approval_id":"01920000-0000-7000-8000-00000000d001","status":"allowed"}"#;

struct Quiet;

impl ClientListener for Quiet {
    fn on_change(&self, _scope: ChangeScope) {}
}

struct NoVault;

impl CredentialVault for NoVault {
    fn load(&self) -> Result<Option<String>, VaultError> {
        Ok(None)
    }

    fn save(&self, _record: String) -> Result<(), VaultError> {
        Ok(())
    }

    fn clear(&self) -> Result<(), VaultError> {
        Ok(())
    }
}

async fn server(hang: bool) -> (String, Arc<AtomicU32>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let origin = format!("http://{}", listener.local_addr().unwrap());
    let seen = Arc::new(AtomicU32::new(0));
    let counter = seen.clone();

    tokio::spawn(async move {
        while let Ok((mut socket, _)) = listener.accept().await {
            counter.fetch_add(1, Ordering::SeqCst);

            tokio::spawn(async move {
                let mut buffer = [0u8; 4096];
                let _ = socket.read(&mut buffer).await;

                if hang {
                    tokio::time::sleep(Duration::from_secs(30)).await;
                }

                let reply = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{ALLOWED}",
                    ALLOWED.len()
                );
                let _ = socket.write_all(reply.as_bytes()).await;
            });
        }
    });

    (origin, seen)
}

async fn connected_to(origin: String) -> Arc<Session> {
    let notifier = Notifier::new(Arc::new(Quiet), Handle::current()).unwrap();
    let options = Options {
        user_agent: "test".into(),
        cache_dir: String::new(),
        allow_loopback_http: true,
    };
    let session = Session::new(Handle::current(), notifier, Arc::new(NoVault), options).unwrap();
    let http = HttpTransport::new(build_client("test").unwrap(), origin, "tok".into());

    session.install(Some(Arc::new(Transport::Http(http))));
    session.lock().connection = ConnectionState::Connected;

    session
}

fn confirmed(session: &Session) {
    let mut state = session.lock();
    let link = state.link;

    assert!(state.confirm(APPROVAL, link, 24).0);
}

fn approval_id() -> ApprovalId {
    ApprovalId(uuid::Uuid::parse_str(APPROVAL).unwrap())
}

async fn quiet_period() {
    tokio::time::sleep(Duration::from_millis(150)).await;
}

#[tokio::test]
async fn an_unmoved_link_lets_the_allow_through() {
    let (origin, seen) = server(false).await;
    let session = connected_to(origin).await;

    confirmed(&session);

    let ticket = session.allow_ticket(APPROVAL).unwrap();
    let sent = session.send_allow(ticket, approval_id()).await;

    assert!(sent.is_some_and(|(_, result)| result.is_ok()));
    assert_eq!(seen.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn a_link_that_moves_after_the_ticket_means_allow_is_never_written() {
    let (origin, seen) = server(false).await;
    let session = connected_to(origin).await;

    confirmed(&session);

    let ticket = session.allow_ticket(APPROVAL).unwrap();

    session.lock().invalidate_link();

    assert!(session.send_allow(ticket, approval_id()).await.is_none());
    quiet_period().await;
    assert_eq!(
        seen.load(Ordering::SeqCst),
        0,
        "no request reached the server"
    );
}

#[tokio::test]
async fn a_disconnect_after_the_ticket_cancels_the_send_too() {
    let (origin, seen) = server(false).await;
    let session = connected_to(origin).await;

    confirmed(&session);

    let ticket = session.allow_ticket(APPROVAL).unwrap();

    session.set_connection(ConnectionState::Reconnecting);

    assert!(session.send_allow(ticket, approval_id()).await.is_none());
    quiet_period().await;
    assert_eq!(seen.load(Ordering::SeqCst), 0);
}

#[tokio::test]
async fn a_resync_while_the_request_is_in_flight_cancels_it() {
    let (origin, seen) = server(true).await;
    let session = connected_to(origin).await;

    confirmed(&session);

    let ticket = session.allow_ticket(APPROVAL).unwrap();
    let racing = Arc::clone(&session);
    let send = tokio::spawn(async move { racing.send_allow(ticket, approval_id()).await });

    while seen.load(Ordering::SeqCst) == 0 {
        tokio::time::sleep(Duration::from_millis(10)).await;
    }

    session.lock().invalidate_link();

    let ended = tokio::time::timeout(Duration::from_secs(2), send).await;

    assert!(ended.unwrap().unwrap().is_none());
}

#[tokio::test]
async fn a_second_ticket_needs_a_new_confirmation() {
    let (origin, _seen) = server(false).await;
    let session = connected_to(origin).await;

    confirmed(&session);
    session.allow_ticket(APPROVAL).unwrap();

    assert!(session.allow_ticket(APPROVAL).is_err());
}
