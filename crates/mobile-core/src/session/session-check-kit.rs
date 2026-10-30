use std::path::Path;
use std::sync::{Arc, Mutex};

use markhor_contract::block::{ConversationList, ConversationSummary};
use tokio::runtime::Handle;

use crate::ffi::ffi_listener::Notifier;
use crate::ffi::ffi_traits::{CredentialVault, VaultError};
use crate::inbox::inbox_kit::{unread, waiting};
use crate::pair::pair_record::{Pairing, encode};
use crate::session::session_core::{Options, Session};
use crate::session::session_dispatch_kit::Quiet;
use crate::wire::wire_request::Request;
use crate::wire::wire_stub::{Stub, gone, ok};
use crate::wire::wire_transport::Transport;

/* one vault shared by every client, like the keychain */
#[derive(Default)]
pub struct MemVault(pub Mutex<Option<String>>);

impl CredentialVault for MemVault {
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

pub fn pairing(origin: &str) -> Pairing {
    Pairing::new(origin.to_owned(), Some("token".to_owned()))
}

pub fn save_pairing(vault: &MemVault, pairing: &Pairing) {
    *vault.0.lock().unwrap() = Some(encode(Some(pairing)).unwrap());
}

pub fn list_of(chats: Vec<ConversationSummary>) -> String {
    let base: ConversationList =
        crate::demo::demo_fixtures::load("chats", crate::demo::demo_fixtures::CHATS).unwrap();

    serde_json::to_string(&ConversationList {
        environment_id: base.environment_id,
        conversations: chats,
    })
    .unwrap()
}

/* two asks and a plain unread chat */
pub fn asking_chats() -> Vec<ConversationSummary> {
    vec![waiting(3), waiting(9), unread(5)]
}

/* answers the list with `body`, or 401 when none; counts what it saw */
pub fn stub(body: Option<String>) -> (Stub, Arc<Mutex<Vec<Request>>>) {
    let stub = Stub::new(move |request, _| match (&body, request.path.as_str()) {
        (Some(body), "/v1/conversations") => ok(body),
        (None, _) => gone(401),
        _ => gone(404),
    });
    let seen = stub.seen.clone();

    (stub, seen)
}

/* a client over `dir` that already holds `pairing` and a scripted transport */
pub fn client(dir: &Path, vault: &Arc<MemVault>, pairing: &Pairing, stub: Stub) -> Arc<Session> {
    let notifier = Notifier::new(Arc::new(Quiet), Handle::current()).unwrap();
    let options = Options {
        user_agent: "test".into(),
        cache_dir: dir.to_str().unwrap().into(),
        allow_loopback_http: false,
    };
    let session = Session::new(Handle::current(), notifier, vault.clone(), options).unwrap();

    session
        .lock()
        .begin_pairing(Arc::new(Transport::Stub(stub)), pairing.clone(), false);

    session
}
