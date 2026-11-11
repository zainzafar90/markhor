use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use tokio::runtime::Handle;

use crate::ffi::ffi_listener::Notifier;
use crate::ffi::ffi_records::ConnectionState;
use crate::pair::pair_record::Pairing;
use crate::session::session_core::{Options, Session};
use crate::session::session_dispatch_kit::Quiet;
use crate::session::session_pairing_kit::Gate;
use crate::wire::wire_request::{Method, Reply, Request};
use crate::wire::wire_stub::{Stub, gone, ok};
use crate::wire::wire_transport::Transport;

pub const ORIGIN: &str = "https://phone.test";
const CREATED: &str = include_str!("../../../contract/fixtures/conversation-created-reply.json");
const ACCEPTED: &str = include_str!("../../../contract/fixtures/reply-accepted.json");

pub struct Rig {
    pub session: Arc<Session>,
    pub seen: Arc<Mutex<Vec<Request>>>,
    pub _dir: tempfile::TempDir,
}

pub fn created() -> Result<Reply, String> {
    ok(CREATED)
}

pub fn accepted() -> Result<Reply, String> {
    ok(ACCEPTED)
}

pub fn not_found() -> Result<Reply, String> {
    Ok(Reply {
        status: 404,
        body: r#"{"environment_id":"01920000-0000-7000-8000-00000000e001","error":"not_found","message":"conversation not found"}"#
            .to_owned(),
        retry_after_ms: None,
    })
}

pub fn down() -> Result<Reply, String> {
    Err("network error".to_owned())
}

/* script answers creation, posts and projects; rest 404 */
pub fn rig(
    script: impl Fn(&Request, usize) -> Result<Reply, String> + Send + Sync + 'static,
) -> Rig {
    rig_in(tempfile::tempdir().unwrap(), script)
}

pub fn rig_in(
    dir: tempfile::TempDir,
    script: impl Fn(&Request, usize) -> Result<Reply, String> + Send + Sync + 'static,
) -> Rig {
    let options = Options {
        user_agent: "test".into(),
        cache_dir: dir.path().to_str().unwrap().into(),
        allow_loopback_http: false,
    };
    let notifier = Notifier::new(Arc::new(Quiet), Handle::current()).unwrap();
    let pairing = Pairing::new(ORIGIN.into(), Some("tok".into()));
    let session = Session::new(
        Handle::current(),
        notifier,
        Gate::holding(&pairing),
        options,
    )
    .unwrap();
    let stub = Stub::new(move |request, count| {
        let creates = request.method == Method::Post && request.path == "/v1/conversations";

        if creates
            || request.path.ends_with("/commands")
            || request.path.ends_with("/settings")
            || request.path.ends_with("/archive")
            || request.path.ends_with("/attachments")
            || request.path.starts_with("/v1/projects")
            || request.path.starts_with("/v1/models")
        {
            return script(request, count);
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
        state.environment_id = Some(markhor_contract::ids::EnvironmentId::new_v7());
    }

    Rig {
        session,
        seen,
        _dir: dir,
    }
}

impl Rig {
    /* bodies posted to a path, in order */
    pub fn bodies(&self, ends_with: &str) -> Vec<serde_json::Value> {
        self.seen
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .iter()
            .filter(|request| request.method == Method::Post && request.path.ends_with(ends_with))
            .filter_map(|request| request.body.as_deref())
            .map(|body| serde_json::from_str(body).unwrap())
            .collect()
    }

    pub fn creates(&self) -> Vec<serde_json::Value> {
        let all = self.bodies("/v1/conversations");

        all.into_iter()
            .filter(|body| body.get("conversation_id").is_some() && body.get("kind").is_none())
            .collect()
    }

    pub fn commands(&self) -> Vec<serde_json::Value> {
        self.bodies("/commands")
    }
}

pub async fn settle() {
    tokio::time::sleep(Duration::from_secs(2)).await;
}

/* the whole backoff, on a paused clock */
pub async fn exhaust() {
    tokio::time::sleep(Duration::from_secs(200)).await;
}
