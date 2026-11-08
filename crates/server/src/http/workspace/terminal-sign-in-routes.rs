use std::sync::Arc;

use axum::extract::rejection::JsonRejection;
use axum::extract::{Path, State};
use axum::{Extension, Json};
use markhor_contract::acp_agent::AcpAgentId;
use markhor_contract::reply::ErrorCode;
use markhor_contract::terminal::{OpenSignInTerminal, TerminalReply};

use crate::access::auth::DeviceOwner;
use crate::http::error::ApiError;
use crate::http::input::json_body;
use crate::http::write_routes::{Reply, created_or_replayed};
use crate::op_error::OpError;
use crate::server_app::App;
use crate::terminal::sign_in::open_sign_in_terminal;

pub async fn post_sign_in_terminal(
    State(app): State<Arc<App>>,
    Extension(owner): Extension<DeviceOwner>,
    Path(agent): Path<String>,
    body: Result<Json<OpenSignInTerminal>, JsonRejection>,
) -> Reply<TerminalReply> {
    let env = app.environment_id();
    let body = json_body(env, body)?;
    let id =
        AcpAgentId::parse(&agent).map_err(|error| ApiError::invalid(env, error.to_string()))?;
    let spec = app.submit.adapters.acp_spec(&id).ok_or_else(|| {
        ApiError::from_op(
            env,
            OpError::rejected(ErrorCode::NotFound, "no ACP agent has that id"),
        )
    })?;

    let opened = open_sign_in_terminal(
        &app.terminals,
        &app.store,
        &spec,
        &app.data_dir,
        (owner.label(), body),
    )
    .await
    .inspect_err(|error| {
        tracing::warn!(device = owner.label(), agent = %id, code = ?error.code(), "sign-in terminal refused");
    })
    .map_err(|error| ApiError::from_op(env, error))?;

    tracing::info!(
        device = owner.label(),
        agent = %id,
        terminal_id = %opened.info.terminal_id,
        "sign-in terminal open"
    );

    Ok((
        created_or_replayed(opened.replayed),
        Json(TerminalReply {
            environment_id: env,
            replayed: opened.replayed,
            terminal: opened.info,
        }),
    ))
}
