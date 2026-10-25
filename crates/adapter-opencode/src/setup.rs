use serde_json::Value;
use zenro_contract::adapter::TurnRequest;

use crate::adapter::Timeouts;
use crate::api::{SessionApi, SessionInfo, create_session};
use crate::launch::model_ref;
use crate::model_list::default_model;
use crate::payload::model_name;
use crate::reference::with_rules;
use crate::server::{Live, Starting};
use crate::sse::EventStream;
use crate::subagents::retired_rules;
use crate::turn_controls::{agent_switch, retired_mode_rules, with_variant};

pub struct Prepared {
    pub live: Live,
    pub stream: EventStream,
    pub api: SessionApi,
    pub model: String,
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

    let info = if request.resume {
        resume_session(&live, request, rules, model, timeouts).await?
    } else {
        create_session(&live.endpoint, &request.cwd, model, rules, timeouts.request).await?
    };

    if request.resume && info.id != request.native_session_id.0 {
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
        stream,
        model,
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
) -> Result<SessionInfo, String> {
    let lookup = session_api(live, &request.native_session_id.0, request, timeouts);
    let info = lookup.info().await?;

    if let Some(model) = &model {
        lookup.set_model(model.clone()).await?;
    }

    let mut retired = retired_rules(request.subagents);

    retired.extend(retired_mode_rules(&request.controls));

    if let Some(permissions) = with_rules(&info.permissions, rules, &retired) {
        lookup.set_permissions(permissions).await?;
    }

    Ok(SessionInfo {
        model: model.as_ref().and_then(model_name).or(info.model),
        ..info
    })
}

fn session_api(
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
