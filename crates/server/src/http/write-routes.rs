use std::str::FromStr;
use std::sync::Arc;

use axum::Json;
use axum::extract::rejection::JsonRejection;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use markhor_contract::command::SubmitCommand;
use markhor_contract::ids::{ApprovalId, CommandId, ConversationId};
use markhor_contract::reply::AcceptedReply;
use markhor_contract::write::{
    ApprovalDecisionBody, ApprovalReply, ConversationCreatedReply, ConversationRenamedReply,
    CreateConversation, OkReply, RenameConversation, ResolveCommand,
};
use serde::Deserialize;
use uuid::Uuid;

use crate::approval::decide::decide_approval;
use crate::command::resolve::resolve_command;
use crate::command::submit::submit_command;
use crate::conversation::create::{CreateContext, create_conversation};
use crate::conversation::rename::rename_conversation;
use crate::http::error::ApiError;
use crate::queue::resume::resume_conversation_queue;
use crate::server_app::App;

pub type Reply<T> = Result<(StatusCode, Json<T>), ApiError>;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResumeBody {}

pub async fn post_conversation(
    State(app): State<Arc<App>>,
    body: Result<Json<CreateConversation>, JsonRejection>,
) -> Reply<ConversationCreatedReply> {
    let env = app.environment_id();
    let Json(body) = body.map_err(|error| ApiError::invalid(env, error.body_text()))?;
    let conversation_id = body.conversation_id;
    let ctx = CreateContext {
        store: &app.store,
        data_dir: &app.data_dir,
        adapters: &app.submit.adapters,
        barriers: &app.barriers,
        scripts: &app.scripts,
        worktrees: &app.worktrees,
    };
    let result = create_conversation(&ctx, body).await;

    if let Err(error) = &result {
        tracing::info!(%conversation_id, code = ?error.code(), "conversation not created");
    }

    let reply = result.map_err(|error| ApiError::from_op(env, error))?;

    tracing::info!(%conversation_id, replayed = reply.replayed, "conversation create");

    Ok((created_or_replayed(reply.replayed), Json(reply)))
}

pub async fn post_command(
    State(app): State<Arc<App>>,
    Path(conversation_id): Path<String>,
    body: Result<Json<SubmitCommand>, JsonRejection>,
) -> Reply<AcceptedReply> {
    let env = app.environment_id();
    let conversation_id = ConversationId(parse_id(env, &conversation_id)?);
    let Json(body) = body.map_err(|error| ApiError::invalid(env, error.body_text()))?;
    let command_id = body.command_id;
    let kind = body.kind;
    let result = submit_command(&app.submit, conversation_id, body).await;

    match &result {
        Ok(reply) => tracing::info!(
            %conversation_id,
            %command_id,
            ?kind,
            replayed = reply.replayed,
            seq = reply.receipt.seq,
            "command accepted"
        ),
        Err(error) => {
            tracing::info!(%conversation_id, %command_id, code = ?error.code(), "command not accepted")
        }
    }

    let reply = result.map_err(|error| ApiError::from_op(env, error))?;

    Ok((created_or_replayed(reply.replayed), Json(reply)))
}

pub async fn post_title(
    State(app): State<Arc<App>>,
    Path(conversation_id): Path<String>,
    body: Result<Json<RenameConversation>, JsonRejection>,
) -> Reply<ConversationRenamedReply> {
    let env = app.environment_id();
    let conversation_id = ConversationId(parse_id(env, &conversation_id)?);
    let Json(body) = body.map_err(|error| ApiError::invalid(env, error.body_text()))?;
    let result = rename_conversation(&app.store, conversation_id, body).await;

    match &result {
        Ok(reply) => {
            tracing::info!(%conversation_id, replayed = reply.replayed, "conversation renamed")
        }
        Err(error) => {
            tracing::info!(%conversation_id, code = ?error.code(), "conversation not renamed")
        }
    }

    let reply = result.map_err(|error| ApiError::from_op(env, error))?;

    Ok((StatusCode::OK, Json(reply)))
}

pub async fn post_queue_resume(
    State(app): State<Arc<App>>,
    Path(conversation_id): Path<String>,
    body: Result<Json<ResumeBody>, JsonRejection>,
) -> Reply<OkReply> {
    let env = app.environment_id();
    let conversation_id = ConversationId(parse_id(env, &conversation_id)?);

    let Json(ResumeBody {}) = body.map_err(|error| ApiError::invalid(env, error.body_text()))?;

    let reply = resume_conversation_queue(&app.store, app.scheduler.clone(), conversation_id)
        .await
        .map_err(|error| ApiError::from_op(env, error))?;

    tracing::info!(%conversation_id, "queue resume requested");

    Ok((StatusCode::OK, Json(reply)))
}

pub async fn post_resolve(
    State(app): State<Arc<App>>,
    Path(command_id): Path<String>,
    body: Result<Json<ResolveCommand>, JsonRejection>,
) -> Reply<OkReply> {
    let env = app.environment_id();
    let command_id = CommandId(parse_id(env, &command_id)?);
    let Json(body) = body.map_err(|error| ApiError::invalid(env, error.body_text()))?;
    let reply = resolve_command(&app.store, app.scheduler.clone(), command_id, body.action)
        .await
        .map_err(|error| ApiError::from_op(env, error))?;

    tracing::info!(%command_id, action = ?body.action, "command resolved");

    Ok((StatusCode::OK, Json(reply)))
}

pub async fn post_approval_decision(
    State(app): State<Arc<App>>,
    Path(approval_id): Path<String>,
    body: Result<Json<ApprovalDecisionBody>, JsonRejection>,
) -> Reply<ApprovalReply> {
    let env = app.environment_id();
    let approval_id = ApprovalId(parse_id(env, &approval_id)?);
    let Json(body) = body.map_err(|error| ApiError::invalid(env, error.body_text()))?;
    let result = decide_approval(
        &app.store,
        &app.submit.active_runs,
        approval_id,
        body.decision,
    )
    .await;

    match &result {
        Ok(reply) => {
            tracing::info!(%approval_id, decision = ?body.decision, status = ?reply.status, "approval decided")
        }
        Err(error) => {
            tracing::info!(%approval_id, decision = ?body.decision, code = ?error.code(), "approval decision not applied")
        }
    }

    let reply = result.map_err(|error| ApiError::from_op(env, error))?;

    Ok((StatusCode::OK, Json(reply)))
}

pub fn parse_id(env: markhor_contract::ids::EnvironmentId, text: &str) -> Result<Uuid, ApiError> {
    Uuid::from_str(text).map_err(|_| ApiError::invalid(env, "id must be a uuid"))
}

pub fn created_or_replayed(replayed: bool) -> StatusCode {
    if replayed {
        return StatusCode::OK;
    }

    StatusCode::CREATED
}
