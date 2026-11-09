use markhor_contract::adapter::{AdapterEvent, TurnRequest};
use markhor_contract::ids::NativeSessionId;
use tokio::sync::mpsc;

use crate::acp_auth::sign_in_text;
use crate::acp_call::await_response;
use crate::acp_caps::Learned;
use crate::acp_end::TurnEnd;
use crate::acp_init::{AgentCaps, initialize_params, parse_init};
use crate::acp_io::Conn;
use crate::acp_mode::apply_mode;
use crate::acp_model::{apply_model, refresh_model};
use crate::acp_parked::Session;
use crate::acp_session::{OpenError, Opened, describe, open_session};
use crate::acp_spec::AcpAgentSpec;
use crate::acp_timeouts::Timeouts;

pub type Prepared = (Opened, Option<String>, AgentCaps);

/* warm: session open, handshake done */
pub async fn prepare(
    conn: &mut Conn,
    spec: &AcpAgentSpec,
    request: &TurnRequest,
    events: &mpsc::Sender<AdapterEvent>,
    (timeouts, warm, learned): (Timeouts, Option<Session>, &Learned),
) -> Result<Prepared, TurnEnd> {
    if let Some(Session { mut opened, caps }) = warm {
        refresh_model(conn, &mut opened);

        return configure(conn, spec, request, events, (opened, caps, timeouts)).await;
    }

    let caps = match handshake(conn, &spec.label, timeouts).await {
        Ok(caps) => caps,
        Err(end) => {
            note_failure(learned, &end);

            return Err(end);
        }
    };

    learned.record(&caps);
    let opened = match open_session(conn, &caps, request, &timeouts).await {
        Ok(mut opened) => {
            /* ignore modes replayed by session load */
            conn.watch.forget_mode();
            conn.watch.session = Some(opened.session_id.clone());
            refresh_model(conn, &mut opened);

            opened
        }
        Err(OpenError::Auth) => {
            let text = sign_in_text(&spec.id, &spec.label, &spec.command, &caps.auth_methods);

            return Err(TurnEnd::signed_out(text));
        }
        Err(OpenError::Failed(message)) => return Err(TurnEnd::failed(message)),
    };

    configure(conn, spec, request, events, (opened, caps, timeouts)).await
}

/* a sign-in demand still reached the agent */
fn note_failure(learned: &Learned, end: &TurnEnd) {
    if let (true, Some(error)) = (end.reason.is_none(), end.error.as_deref()) {
        learned.record_failure(error);
    }
}

async fn configure(
    conn: &mut Conn,
    spec: &AcpAgentSpec,
    request: &TurnRequest,
    events: &mpsc::Sender<AdapterEvent>,
    (mut opened, caps, timeouts): (Opened, AgentCaps, Timeouts),
) -> Result<Prepared, TurnEnd> {
    let started = AdapterEvent::SessionStarted {
        native_session_id: NativeSessionId(opened.session_id.clone()),
        model: opened
            .current_model
            .clone()
            .unwrap_or_else(|| "default".to_owned()),
    };

    events
        .send(started)
        .await
        .map_err(|_| TurnEnd::interrupted())?;

    /* a parked session must not repeat it */
    if let Some(lost) = opened.lost.take() {
        events
            .send(AdapterEvent::Notice(lost))
            .await
            .map_err(|_| TurnEnd::interrupted())?;
    }

    if let Err(message) = apply_model(conn, request.model.as_deref(), &opened, &timeouts).await {
        return Err(TurnEnd::failed(message));
    }

    if let Some(model) = request.model.as_deref() {
        opened.current_model = Some(model.to_owned());
    }

    let ceiling = request.controls.permission_mode;
    let held = match apply_mode(conn, (spec, &caps), ceiling, &opened, &timeouts).await {
        Ok(held) => held,
        Err(message) => return Err(TurnEnd::failed(message)),
    };

    if let (Some(modes), Some(mode)) = (opened.modes.as_mut(), held.as_ref()) {
        modes.current = Some(mode.clone());
    }

    Ok((opened, held, caps))
}

async fn handshake(conn: &mut Conn, label: &str, timeouts: Timeouts) -> Result<AgentCaps, TurnEnd> {
    let id = conn.request("initialize", &initialize_params());
    let reply = await_response(conn, id, timeouts.initialize, |_, _| {}).await;
    let result = reply.map_err(|error| match error.is_auth_required() {
        true => TurnEnd::signed_out(format!("Sign in to {label}.")),
        false => TurnEnd::failed(describe("initialize", &error)),
    })?;

    parse_init(&result).map_err(TurnEnd::failed)
}
