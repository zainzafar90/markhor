use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

use markhor_contract::ids::ApprovalId;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::runtime::Handle;

use super::session_core::{Options, Session};
use crate::ffi::ffi_listener::Notifier;
use crate::ffi::ffi_records::{ChangeScope, ConnectionState};
use crate::ffi::ffi_traits::{ClientListener, CredentialVault, VaultError};
use crate::wire::wire_http::{HttpTransport, build_client};
use crate::wire::wire_transport::Transport;

pub const APPROVAL: &str = "01920000-0000-7000-8000-00000000d001";
const ALLOWED: &str = r#"{"environment_id":"01920000-0000-7000-8000-00000000e001","approval_id":"01920000-0000-7000-8000-00000000d001","status":"allowed"}"#;

pub(crate) struct Quiet;

impl ClientListener for Quiet {
    fn on_change(&self, _scope: ChangeScope) {}
}

pub(crate) struct NoVault;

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

pub async fn server(hang: bool) -> (String, Arc<AtomicU32>) {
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

pub async fn connected_to(origin: String) -> Arc<Session> {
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
    session.settle_now().await;

    session
}

pub fn confirmed(session: &Session) {
    let mut state = session.lock();
    let link = state.link;

    assert!(state.confirm(APPROVAL, link, 24).0);
}

pub fn approval_id() -> ApprovalId {
    ApprovalId(uuid::Uuid::parse_str(APPROVAL).unwrap())
}

pub async fn quiet_period() {
    tokio::time::sleep(Duration::from_millis(150)).await;
}
