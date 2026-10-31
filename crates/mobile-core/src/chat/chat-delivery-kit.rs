use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use markhor_contract::block::{Block, BlockKind, BlockPage};
use markhor_contract::command::{CommandKind, CommandSettings, CommandStatus, SubmitCommand};
use markhor_contract::ids::{BlockId, CommandId};
use tokio::runtime::Handle;

use crate::chat::chat_ctx::ChatCtx;
use crate::chat::chat_open::open;
use crate::ffi::ffi_listener::Notifier;
use crate::ffi::ffi_records::ConnectionState;
use crate::ffi::ffi_records_chat::{RowBody, SendState};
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
}

pub fn accepted() -> Result<Reply, String> {
    ok(ACCEPTED)
}

pub fn down() -> Result<Reply, String> {
    Err("network error".to_owned())
}

/* the script answers command posts and blob reads; other routes are 404 */
pub fn rig(
    script: impl Fn(&Request, usize) -> Result<Reply, String> + Send + Sync + 'static,
) -> Rig {
    build(script, false)
}

/* the same, and block pages are the script's too */
pub fn rig_with_pages(
    script: impl Fn(&Request, usize) -> Result<Reply, String> + Send + Sync + 'static,
) -> Rig {
    build(script, true)
}

fn build(
    script: impl Fn(&Request, usize) -> Result<Reply, String> + Send + Sync + 'static,
    pages: bool,
) -> Rig {
    let dir = tempfile::tempdir().unwrap();

    let options = Options {
        user_agent: "test".into(),
        cache_dir: dir.path().to_str().unwrap().into(),
        allow_loopback_http: false,
    };

    let notifier = Notifier::new(Arc::new(Quiet), Handle::current()).unwrap();
    let pairing = Pairing::new(ORIGIN.into(), Some("tok".into()));
    let vault = Gate::holding(&pairing);
    let session = Session::new(Handle::current(), notifier, vault, options).unwrap();
    let posts = AtomicUsize::new(0);

    let stub = Stub::new(move |request, _| {
        if request.path.ends_with("/commands")
            || request.path.ends_with("/resolve")
            || request.path.ends_with("/abandon")
            || request.path.ends_with("/send-again")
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

/* the server's row for a command, as a page of blocks would carry it */
pub fn user_block(id: CommandId, text: &str, status: CommandStatus) -> Block {
    Block {
        block_id: BlockId(format!("cmd:{id}")),
        ordinal: 1,
        command_id: Some(id),
        run_id: None,
        rewound: None,
        kind: BlockKind::UserText {
            text: text.into(),
            status,
            recovery: None,
            attachments: Vec::new(),
            sent_at: None,
            bookmarked: false,
        },
    }
}

pub fn page_of(blocks: &[Block]) -> BlockPage {
    serde_json::from_value(serde_json::json!({
        "environment_id": "01920000-0000-7000-8000-000000000001",
        "journal_generation": 1, "seq": 1, "next_before": null,
        "blocks": serde_json::to_value(blocks).unwrap(),
    }))
    .unwrap()
}

/* the server holds the command, shown the way a synced page shows it */
pub fn server_has(rig: &Rig, id: CommandId, text: &str, status: CommandStatus) {
    rig.ctx
        .install_page(page_of(&[user_block(id, text, status)]));
}

/* the state of the user row the screen would show for this command */
pub fn row_state(rig: &Rig, id: &CommandId) -> Option<SendState> {
    match rig
        .ctx
        .lock()
        .rows
        .get(&format!("cmd:{id}"))
        .map(|row| &row.body)
    {
        Some(RowBody::User { state, .. }) => Some(*state),
        _ => None,
    }
}

/* the whole eight-attempt backoff, on a paused clock */
pub async fn exhaust() {
    tokio::time::sleep(Duration::from_secs(200)).await;
}
