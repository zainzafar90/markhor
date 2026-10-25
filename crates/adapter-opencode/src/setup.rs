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

    let model = request.model.as_deref().and_then(model_ref);

    let info = if request.resume {
        let lookup = session_api(&live, &request.native_session_id.0, request, timeouts);
        let info = lookup.info().await?;

        /* sessions keep a set model; Default must reset */
        let model = match model {
            Some(model) => model,
            None => default_model(&live.endpoint, &request.cwd, timeouts.request).await?,
        };

        lookup.set_model(model.clone()).await?;

        let retired = retired_rules(request.subagents);

        if let Some(permissions) = with_rules(&info.permissions, rules, &retired) {
            lookup.set_permissions(permissions).await?;
        }

        SessionInfo {
            model: model_name(&model),
            ..info
        }
    } else {
        create_session(&live.endpoint, &request.cwd, model, rules, timeouts.request).await?
    };

    if request.resume && info.id != request.native_session_id.0 {
        return Err(format!(
            "session id mismatch: expected {}, got {}",
            request.native_session_id.0, info.id
        ));
    }

    let model = request
        .model
        .clone()
        .or(info.model)
        .unwrap_or_else(|| "unknown".to_owned());

    Ok(Prepared {
        api: session_api(&live, &info.id, request, timeouts),
        live,
        stream,
        model,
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
