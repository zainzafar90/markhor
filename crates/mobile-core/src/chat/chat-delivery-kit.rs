use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use markhor_contract::command::{CommandKind, CommandSettings, SubmitCommand};
use markhor_contract::ids::CommandId;
use tokio::runtime::Handle;

use crate::chat::chat_ctx::ChatCtx;
use crate::chat::chat_open::open;
use crate::ffi::ffi_listener::Notifier;
use crate::ffi::ffi_records::ConnectionState;
use crate::ffi::ffi_records_chat::SendState;
use crate::ffi::ffi_traits::ClientListener;
use crate::pair::pair_record::Pairing;
use crate::session::session_core::{Options, Session};
use crate::session::session_dispatch_kit::Quiet;
use crate::session::session_pairing_kit::Gate;
use crate::wire::wire_request::{Reply, Request};
pub use crate::wire::wire_stub::ok;
use crate::wire::wire_stub::{Stub, gone};
use crate::wire::wire_transport::Transport;

pub const CHAT: &str = "01920000-0000-7000-8000-0000000000c1";
pub const ORIGIN: &str = "https://phone.test";
const ACCEPTED: &str = include_str!("../../../contract/fixtures/reply-accepted.json");

pub struct Rig {
    pub session: Arc<Session>,
    pub ctx: Arc<ChatCtx>,
    pub seen: Arc<Mutex<Vec<Request>>>,
    pub dir: tempfile::TempDir,
    pub vault: Arc<Gate>,
}

pub fn accepted() -> Result<Reply, String> {
    ok(ACCEPTED)
}

pub const STORED_NAME: &str = "report.pdf";

/* what the server kept for an upload */
fn stored_file(id: &str) -> String {
    serde_json::json!({
        "environment_id": "01920000-0000-7000-8000-0000000000e1",
        "attachment": {
            "attachment_id": id,
            "name": STORED_NAME,
            "mime": "application/pdf",
            "kind": "file",
            "size": 1234,
            "width": null,
            "height": null,
            "thumbnail": false,
        },
        "received": 1234,
        "state": "ready",
    })
    .to_string()
}

pub fn down() -> Result<Reply, String> {
    Err("network error".to_owned())
}

/* script answers posts and blob reads; rest 404 */
pub fn rig(
    script: impl Fn(&Request, usize) -> Result<Reply, String> + Send + Sync + 'static,
) -> Rig {
    build(script, false, Arc::new(Quiet))
}

/* rig whose listener sees every change scope */
pub fn rig_listening(
    script: impl Fn(&Request, usize) -> Result<Reply, String> + Send + Sync + 'static,
    listener: Arc<dyn ClientListener>,
) -> Rig {
    build(script, false, listener)
}

/* also serves block pages from the script */
pub fn rig_with_pages(
    script: impl Fn(&Request, usize) -> Result<Reply, String> + Send + Sync + 'static,
) -> Rig {
    build(script, true, Arc::new(Quiet))
}

fn build(
    script: impl Fn(&Request, usize) -> Result<Reply, String> + Send + Sync + 'static,
    pages: bool,
    listener: Arc<dyn ClientListener>,
) -> Rig {
    let dir = tempfile::tempdir().unwrap();

    let options = Options {
        user_agent: "test".into(),
        cache_dir: dir.path().to_str().unwrap().into(),
        allow_loopback_http: false,
    };

    let notifier = Notifier::new(listener, Handle::current()).unwrap();
    let pairing = Pairing::new(ORIGIN.into(), Some("tok".into()));
    let vault = Gate::holding(&pairing);
    let session = Session::new(Handle::current(), notifier, vault.clone(), options).unwrap();
    let posts = AtomicUsize::new(0);

    let stub = Stub::new(move |request, _| {
        if let Some(id) = request.path.strip_prefix("/v1/attachments/") {
            return ok(&stored_file(id));
        }

        if request.path.ends_with("/commands")
            || request.path.ends_with("/resolve")
            || request.path.ends_with("/abandon")
            || request.path.ends_with("/send-again")
            || request.path.ends_with("/agent")
            || request.path.ends_with("/handoff")
            || request.path.contains("/blobs/")
            || (pages && request.path.contains("/blocks"))
        {
            return script(request, posts.fetch_add(1, Ordering::SeqCst) + 1);
        }

        gone(404)
    });

    let seen = Arc::clone(&stub.seen);

    session.install(Some(Arc::new(Transport::Stub(stub))));

    session.outbox.open_for(&pairing.pairing_id);

    {
        let mut state = session.lock();

        state.pairing = Some(pairing);
        state.connection = ConnectionState::Connected;
    }

    let ctx = open(Arc::clone(&session), CHAT).unwrap();

    Rig {
        session,
        ctx,
        seen,
        dir,
        vault,
    }
}

pub fn command(text: &str) -> SubmitCommand {
    SubmitCommand {
        command_id: CommandId::new_v7(),
        kind: CommandKind::QueueNext,
        text: text.into(),
        settings: CommandSettings::default(),
        expected_run_id: None,
        expected_environment_id: None,
        attachments: Vec::new(),
        images_as_files: false,
        skip_idle_compaction: false,
        retry_of: None,
    }
}

impl Rig {
    pub fn posts(&self) -> usize {
        self.commands().len()
    }

    pub fn commands(&self) -> Vec<String> {
        self.seen
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .iter()
            .filter(|request| request.path.ends_with("/commands"))
            .filter_map(|request| request.body.clone())
            .collect()
    }

    pub fn state_of(&self, id: &CommandId) -> Option<SendState> {
        self.ctx
            .lock()
            .live
            .pending
            .iter()
            .find(|each| each.command.command_id == *id)
            .map(|each| each.state)
    }
}

/* the whole eight-attempt backoff, on a paused clock */
pub async fn exhaust() {
    tokio::time::sleep(Duration::from_secs(200)).await;
}
