use markhor_contract::adapter::TurnRequest;
use serde_json::Value;

use crate::adapter::Timeouts;
use crate::fork_boundary::fork_from;
use crate::launch::model_ref;
use crate::model_list::default_model;
use crate::payload::model_name;
use crate::reference::with_rules;
use crate::server::{Live, Starting};
use crate::server_lease::Lease;
use crate::session_api::{SessionApi, SessionInfo, create_session};
use crate::session_busy::require_idle;
use crate::sse::EventStream;
use crate::subagents::retired_rules;
use crate::turn_controls::{agent_switch, retired_mode_rules, with_variant};

pub struct Prepared {
    pub live: Live,
    /* the server stays up while held */
    pub lease: Lease,
    pub stream: EventStream,
    pub api: SessionApi,
    pub model: String,
    /* resumed session was gone; this one is fresh */
    pub lost: bool,
    /* resumed session may vanish before prompt */
    pub fresh_model: Option<Value>,
}

pub async fn prepare(
    server: Starting,
    request: &TurnRequest,
    rules: &[Value],
    timeouts: &Timeouts,
) -> Result<Prepared, String> {
    let live = server.live().await?;

    let stream = EventStream::open(&live.endpoint, timeouts.request)
        .await
        .map_err(|error| format!("could not subscribe to OpenCode events: {error}"))?;

    let model = session_model(&live, request, timeouts).await?;

    let forking = request.resume && request.cut.is_some();
    let resumed = match (request.resume, forking) {
        (true, true) => Some(forked_session(&live, request, rules, model.clone(), timeouts).await?),
        (true, false) => resume_session(&live, request, rules, model.clone(), timeouts).await?,
        (false, _) => None,
    };
    let lost = request.resume && !forking && resumed.is_none();
    let guarded = resumed.is_some() && !request.compacts();
    let fresh_model = model.clone().filter(|_| guarded);

    if lost && request.compacts() {
        return Err("Nothing to compact: OpenCode no longer has this chat's session.".to_owned());
    }

    let info = match resumed {
        Some(info) => info,
        None => {
            create_session(&live.endpoint, &request.cwd, model, rules, timeouts.request).await?
        }
    };

    if request.resume && !lost && !forking && info.id != request.native_session_id.0 {
        return Err(format!(
            "session id mismatch: expected {}, got {}",
            request.native_session_id.0, info.id
        ));
    }

    let api = session_api(&live, &info.id, request, timeouts);
    if let Some(agent) = agent_switch(request.controls.plan, info.agent.as_deref()) {
        api.set_agent(agent).await?;
    }

    let model = request
        .model
        .clone()
        .or(info.model)
        .unwrap_or_else(|| "unknown".to_owned());

    Ok(Prepared {
        api,
        live,
        lease: server.lease,
        stream,
        model,
        lost,
        fresh_model,
    })
}

/* sessions keep a set model; Default must reset */
async fn session_model(
    live: &Live,
    request: &TurnRequest,
    timeouts: &Timeouts,
) -> Result<Option<Value>, String> {
    let effort = request.controls.effort.as_deref();

    let model = match request.model.as_deref().and_then(model_ref) {
        Some(model) => model,
        None if request.resume || effort.is_some() => {
            default_model(&live.endpoint, &request.cwd, timeouts.request).await?
        }
        None => return Ok(None),
    };

    Ok(Some(with_variant(model, effort)))
}

async fn resume_session(
    live: &Live,
    request: &TurnRequest,
    rules: &[Value],
    model: Option<Value>,
    timeouts: &Timeouts,
) -> Result<Option<SessionInfo>, String> {
    let lookup = session_api(live, &request.native_session_id.0, request, timeouts);
    let Some(info) = lookup.info().await? else {
        tracing::warn!(session = %lookup.session, "opencode lost the session; starting fresh");

        return Ok(None);
    };

    require_idle(&lookup).await?;

    configured(&lookup, info, request, rules, model)
        .await
        .map(Some)
}

/* cuts never fall back to a fresh session */
async fn forked_session(
    live: &Live,
    request: &TurnRequest,
    rules: &[Value],
    model: Option<Value>,
    timeouts: &Timeouts,
) -> Result<SessionInfo, String> {
    let source = session_api(live, &request.native_session_id.0, request, timeouts);

    if source.info().await?.is_none() {
        return Err("OpenCode no longer has the session to fork from".to_owned());
    }

    require_idle(&source).await?;

    let forked = fork_from(&source, request.cut.as_ref()).await?;
    let target = session_api(live, &forked.id, request, timeouts);

    if forked
        .directory
        .as_deref()
        .is_some_and(|dir| dir != request.cwd)
    {
        target.move_to(&request.cwd).await?;
    }

    configured(&target, forked, request, rules, model).await
}

/* this turn's model and rules replace the session's */
async fn configured(
    api: &SessionApi,
    info: SessionInfo,
    request: &TurnRequest,
    rules: &[Value],
    model: Option<Value>,
) -> Result<SessionInfo, String> {
    if let Some(model) = &model {
        api.set_model(model.clone()).await?;
    }

    let mut retired = retired_rules(request.subagents);

    retired.extend(retired_mode_rules(&request.controls));

    if let Some(permissions) = with_rules(&info.permissions, rules, &retired) {
        api.set_permissions(permissions).await?;
    }

    Ok(SessionInfo {
        model: model.as_ref().and_then(model_name).or(info.model),
        ..info
    })
}

pub(crate) fn session_api(
    live: &Live,
    session: &str,
    request: &TurnRequest,
    timeouts: &Timeouts,
) -> SessionApi {
    SessionApi {
        endpoint: live.endpoint.clone(),
        session: session.to_owned(),
        directory: request.cwd.clone(),
        limit: timeouts.request,
    }
}
