use std::sync::Arc;
use std::time::Duration;

use axum::Json;
use axum::extract::rejection::JsonRejection;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use zenro_contract::event::Event;
use zenro_contract::file_write::{
    FileEditsReply, FileEditsSettings, FileSaved, FileWriteReply, FileWriteRequest,
};
use zenro_contract::ids::ConversationId;
use zenro_contract::reply::ErrorCode;

use crate::files::save::{Save, save_file};
use crate::http::error::ApiError;
use crate::http::file_routes::{blocking, chat_root};
use crate::http::write_routes::{Reply, parse_id};
use crate::journal::append::{append_quiet, now};
use crate::op_error::OpError;
use crate::server_app::App;

/* a git action may hold the folder for minutes; a save waits briefly */
const LOCK_WAIT: Duration = Duration::from_secs(20);

fn edits_off() -> OpError {
    OpError::rejected(
        ErrorCode::Unsupported,
        "file edits are turned off for this server",
    )
}

/* the write is done; a lost event only delays other devices */
async fn announce(app: &App, id: ConversationId, saved: FileSaved) {
    let meta = app.store.meta();
    let journaled = app
        .store
        .write(move |tx| append_quiet(tx, meta, &now(tx)?, id, Event::FileSaved(saved)).map(|_| ()))
        .await;

    if let Err(error) = journaled {
        tracing::warn!(conversation_id = %id, %error, "could not journal file.saved");
    }
}

pub async fn post_file(
    State(app): State<Arc<App>>,
    Path(conversation_id): Path<String>,
    body: Result<Json<FileWriteRequest>, JsonRejection>,
) -> Reply<FileWriteReply> {
    let env = app.environment_id();
    let Json(request) = body.map_err(|error| ApiError::invalid(env, error.body_text()))?;
    let fail = |error: OpError| ApiError::from_op(env, error);

    if !app.file_edits.enabled() {
        return Err(fail(edits_off()));
    }

    let id = ConversationId(parse_id(env, &conversation_id)?);
    let root = chat_root(&app, &conversation_id).await?;
    let folder = root.to_string_lossy().into_owned();
    let guard = app
        .folder_locks
        .acquire_or(&folder, LOCK_WAIT, || {
            OpError::rejected(
                ErrorCode::GitBusy,
                "another operation is still using this folder",
            )
        })
        .await
        .map_err(fail)?;
    let path = request.path.clone();
    let saved = blocking(move || {
        save_file(
            &root,
            &Save {
                path: &request.path,
                text: &request.text,
                expected_hash: &request.expected_hash,
                overwrite: request.overwrite_confirmed,
            },
        )
    })
    .await;

    drop(guard);

    let saved = match saved {
        Ok(saved) => saved,
        Err(error) => {
            tracing::info!(conversation_id = %id, code = ?error.code(), "file not saved");

            return Err(fail(error));
        }
    };

    tracing::info!(conversation_id = %id, size = saved.size, "file saved");
    announce(
        &app,
        id,
        FileSaved {
            path: path.clone(),
            hash: saved.hash.clone(),
            size: saved.size,
        },
    )
    .await;

    Ok((
        StatusCode::OK,
        Json(FileWriteReply {
            environment_id: env,
            path,
            hash: saved.hash,
            size: saved.size,
        }),
    ))
}

fn edits_reply(app: &App) -> FileEditsReply {
    FileEditsReply {
        environment_id: app.environment_id(),
        enabled: app.file_edits.enabled(),
    }
}

pub async fn get_file_edits(State(app): State<Arc<App>>) -> Json<FileEditsReply> {
    Json(edits_reply(&app))
}

pub async fn post_file_edits(
    State(app): State<Arc<App>>,
    body: Result<Json<FileEditsSettings>, JsonRejection>,
) -> Reply<FileEditsReply> {
    let env = app.environment_id();
    let Json(settings) = body.map_err(|error| ApiError::invalid(env, error.body_text()))?;

    app.file_edits
        .set(settings.enabled)
        .map_err(|error| ApiError::from_op(env, error))?;
    tracing::info!(enabled = settings.enabled, "file edits switch applied");

    Ok((StatusCode::OK, Json(edits_reply(&app))))
}
