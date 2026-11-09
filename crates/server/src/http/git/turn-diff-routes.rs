use std::sync::Arc;

use axum::Json;
use axum::Router;
use axum::extract::{Path, Query, State};
use axum::routing::get;
use markhor_contract::ids::{ConversationId, EnvironmentId, RunId};
use markhor_contract::turn_diff::{TurnDiffReply, TurnList, TurnPatchReply, TurnUntil};
use serde::Deserialize;

use crate::checkpoint::PatchAsk;
use crate::http::error::ApiError;
use crate::http::write_routes::parse_id;
use crate::server_app::App;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TurnDiffQuery {
    /* "end" (default), "now", or later run id */
    to: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TurnPatchQuery {
    to: Option<String>,
    /* the tree a now list named */
    tree: Option<String>,
    path: String,
    old_path: Option<String>,
    /* hex bytes of a name that is not utf-8 */
    path_hex: Option<String>,
    old_path_hex: Option<String>,
}

fn until_of(env: EnvironmentId, to: Option<&str>) -> Result<TurnUntil, ApiError> {
    match to {
        None | Some("end") => Ok(TurnUntil::End),
        Some("now") => Ok(TurnUntil::Now),
        Some(run) => Ok(TurnUntil::Run {
            run_id: RunId(parse_id(env, run)?),
        }),
    }
}

/* rows only from storage; no git runs */
pub async fn get_turns(
    State(app): State<Arc<App>>,
    Path(conversation_id): Path<String>,
) -> Result<Json<TurnList>, ApiError> {
    let env = app.environment_id();
    let chat = ConversationId(parse_id(env, &conversation_id)?);
    let turns = app
        .checkpoints
        .turn_list(chat)
        .await
        .map_err(|error| ApiError::from_op(env, error))?;

    Ok(Json(TurnList {
        environment_id: env,
        conversation_id: chat,
        turns,
    }))
}

pub async fn get_turn_diff(
    State(app): State<Arc<App>>,
    Path((conversation_id, run_id)): Path<(String, String)>,
    Query(query): Query<TurnDiffQuery>,
) -> Result<Json<TurnDiffReply>, ApiError> {
    let env = app.environment_id();
    let chat = ConversationId(parse_id(env, &conversation_id)?);
    let from = RunId(parse_id(env, &run_id)?);
    let until = until_of(env, query.to.as_deref())?;

    app.checkpoints
        .turn_diff(chat, from, until)
        .await
        .map(Json)
        .map_err(|error| ApiError::from_op(env, error))
}

/* one file of the same scope */
pub async fn get_turn_patch(
    State(app): State<Arc<App>>,
    Path((conversation_id, run_id)): Path<(String, String)>,
    Query(query): Query<TurnPatchQuery>,
) -> Result<Json<TurnPatchReply>, ApiError> {
    let env = app.environment_id();
    let chat = ConversationId(parse_id(env, &conversation_id)?);
    let from = RunId(parse_id(env, &run_id)?);
    let until = until_of(env, query.to.as_deref())?;
    let ask = PatchAsk {
        tree: query.tree,
        path: query.path,
        old_path: query.old_path,
        path_hex: query.path_hex,
        old_path_hex: query.old_path_hex,
    };

    app.checkpoints
        .turn_patch(chat, from, until, ask)
        .await
        .map(Json)
        .map_err(|error| ApiError::from_op(env, error))
}

pub fn turn_diff_router() -> Router<Arc<App>> {
    Router::new()
        .route("/conversations/{id}/turn-diffs", get(get_turns))
        .route(
            "/conversations/{id}/turn-diffs/{run_id}",
            get(get_turn_diff),
        )
        .route(
            "/conversations/{id}/turn-diffs/{run_id}/patch",
            get(get_turn_patch),
        )
}
