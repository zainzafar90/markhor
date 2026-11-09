use std::sync::Arc;

use axum::Extension;
use axum::Json;
use axum::extract::rejection::JsonRejection;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use markhor_contract::event::Event;
use markhor_contract::file_write::{
    FileEditsReply, FileEditsSettings, FileSaved, FileWriteReply, FileWriteRequest,
};
use markhor_contract::ids::ConversationId;

use crate::access::auth::DeviceOwner;
use crate::files::save::{Save, save_file};
use crate::http::error::ApiError;
use crate::http::file_write_locked::write_in_chat_folder;
use crate::http::input::json_body;
use crate::http::write_routes::Reply;
use crate::journal::append::{append_quiet, now};
use crate::server_app::App;

/* a lost event only delays */
pub async fn announce(app: &App, id: ConversationId, saved: FileSaved) {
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
    Extension(owner): Extension<DeviceOwner>,
    Path(conversation_id): Path<String>,
    body: Result<Json<FileWriteRequest>, JsonRejection>,
) -> Reply<FileWriteReply> {
    let env = app.environment_id();
    let request = json_body(env, body)?;
    let path = request.path.clone();
    let (id, saved) = write_in_chat_folder(&app, &conversation_id, move |root| {
        save_file(
            root,
            &Save {
                path: &request.path,
                text: &request.text,
                expected_hash: &request.expected_hash,
                overwrite: request.overwrite_confirmed,
            },
        )
    })
    .await?;

    tracing::info!(conversation_id = %id, size = saved.size, "file saved");
    app.file_writers
        .record(&conversation_id, &path, &saved.hash, owner.id.as_deref());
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
    let settings = json_body(env, body)?;

    app.file_edits
        .set(settings.enabled)
        .map_err(|error| ApiError::from_op(env, error))?;
    tracing::info!(enabled = settings.enabled, "file edits switch applied");

    Ok((StatusCode::OK, Json(edits_reply(&app))))
}
