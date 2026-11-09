use std::sync::{Arc, Mutex};

use markhor_contract::reply::{ErrorCode, ErrorReply};
use tokio::runtime::Handle;

use super::session_core::{Options, Session};
use super::session_demo_kit::{card_titled, demo};
use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_listener::Notifier;
use crate::ffi::ffi_records::{ChangeScope, ConnectionState};
use crate::ffi::ffi_traits::{ClientListener, CredentialVault, VaultError};
use crate::pair::pair_record::Pairing;
use crate::wire::wire_result::Failure;

struct Quiet;

impl ClientListener for Quiet {
    fn on_change(&self, _scope: ChangeScope) {}
}

#[derive(Default)]
struct Vault(Mutex<Option<String>>);

impl CredentialVault for Vault {
    fn load(&self) -> Result<Option<String>, VaultError> {
        Ok(self.0.lock().unwrap().clone())
    }

    fn save(&self, record: String) -> Result<(), VaultError> {
        *self.0.lock().unwrap() = Some(record);
        Ok(())
    }

    fn clear(&self) -> Result<(), VaultError> {
        *self.0.lock().unwrap() = None;
        Ok(())
    }
}

fn live(saved: &str, allow_loopback_http: bool) -> (Arc<Session>, Arc<Vault>) {
    let vault = Arc::new(Vault(Mutex::new(Some(saved.to_owned()))));
    let notifier = Notifier::new(Arc::new(Quiet), Handle::current()).unwrap();
    let options = Options {
        user_agent: "test".into(),
        cache_dir: String::new(),
        allow_loopback_http,
    };
    let session = Session::new(Handle::current(), notifier, vault.clone(), options).unwrap();

    (session, vault)
}

#[tokio::test]
async fn a_detail_then_a_reconnect_refuses_allow_at_the_session_level() {
    let session = demo().await;
    let card = card_titled(&session, "Dark mode toggle");
    let detail = session.approval_detail(&card.id, None).await.unwrap();

    assert!(detail.can_allow);
    session.set_connection(ConnectionState::Reconnecting);
    session.set_connection(ConnectionState::Connected);
    session.settle_now().await;

    let refused = session
        .decide_approval(&detail.approval_id, true, None)
        .await;

    assert!(matches!(refused, Err(CoreError::Invalid { .. })));

    let again = session.approval_detail(&card.id, None).await.unwrap();

    assert!(
        session
            .decide_approval(&again.approval_id, true, None)
            .await
            .is_ok()
    );
}

#[tokio::test]
async fn an_answer_from_an_old_pairing_cannot_unpair_the_new_one() {
    let session = demo().await;
    let old = session.transport().unwrap();

    session.enter_demo().unwrap();

    let late_401 = session.guard(&old, Err::<(), _>(Failure::Unauthorized));

    assert!(matches!(late_401, Err(CoreError::Offline { .. })));
    assert_eq!(session.lock().connection, ConnectionState::Connected);
    assert!(matches!(
        session.guard(&old, Ok(1)),
        Err(CoreError::Offline { .. })
    ));
}

#[tokio::test]
async fn a_current_401_unpairs() {
    let session = demo().await;
    let now = session.transport().unwrap();
    let denied = session.guard(&now, Err::<(), _>(Failure::Unauthorized));

    assert!(matches!(denied, Err(CoreError::Unpaired)));
    assert_eq!(session.lock().connection, ConnectionState::Unpaired);
}

#[tokio::test]
async fn a_refresh_that_started_before_a_re_pair_does_not_repopulate() {
    let session = demo().await;
    let before = session.lock().snapshot(0).revision;

    session.forget().unwrap();
    session.enter_demo().unwrap();

    assert!(session.lock().chats.is_empty());
    assert!(session.lock().snapshot(0).revision > before);
}

#[tokio::test]
async fn a_saved_http_server_means_unpaired_and_the_vault_is_cleared() {
    let saved = r#"{"origin":"http://mac.ts.net","token":"tok"}"#;
    let (session, vault) = live(saved, false);

    session.resume();

    assert_eq!(session.lock().connection, ConnectionState::Unpaired);
    assert!(vault.0.lock().unwrap().is_none());
    assert!(session.transport().is_err());
}

#[tokio::test]
async fn saved_loopback_http_is_refused_without_the_flag() {
    let saved = r#"{"origin":"http://127.0.0.1:7420","token":"tok"}"#;
    let (session, vault) = live(saved, false);

    session.resume();

    assert_eq!(session.lock().connection, ConnectionState::Unpaired);
    assert!(vault.0.lock().unwrap().is_none());
}

#[tokio::test]
async fn errors_leaving_the_core_never_carry_the_live_token_even_unlabelled() {
    let (session, _vault) = live("null", false);

    session.lock().pairing = Some(Pairing::new(
        "https://a.test".into(),
        Some("zt_9f8e7d6c5b4a".into()),
    ));

    let rejected = Failure::Rejected {
        status: 400,
        error: ErrorReply {
            environment_id: None,
            error: ErrorCode::Invalid,
            message: "bad value zt_9f8e7d6c5b4a here".into(),
            detail: None,
            reset_at: None,
        },
        retry_after_ms: None,
    };
    let pinned = demo().await.transport().unwrap();
    let shown = session.scrubbed(crate::wire::wire_result::into_core(rejected));

    assert!(!shown.to_string().contains("zt_9f8e7d6c5b4a"));
    drop(pinned);
}
