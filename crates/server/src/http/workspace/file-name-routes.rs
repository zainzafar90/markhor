use std::sync::Arc;

use axum::Json;
use axum::extract::rejection::JsonRejection;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use markhor_contract::file_write::{
    FileCreateRequest, FileRenameReply, FileRenameRequest, FileSaved, FileWriteReply,
};

use crate::files::name_ops::{create_file, rename_file};
use crate::http::file_write_locked::write_in_chat_folder;
use crate::http::file_write_routes::announce;
use crate::http::input::json_body;
use crate::http::write_routes::Reply;
use crate::server_app::App;

pub async fn post_file_create(
    State(app): State<Arc<App>>,
    Path(conversation_id): Path<String>,
    body: Result<Json<FileCreateRequest>, JsonRejection>,
) -> Reply<FileWriteReply> {
    let env = app.environment_id();
    let request = json_body(env, body)?;
    let path = request.path.clone();
    let (id, made) = write_in_chat_folder(&app, &conversation_id, move |root| {
        create_file(root, &request.path)
    })
    .await?;

    tracing::info!(conversation_id = %id, "file created");
    announce(
        &app,
        id,
        FileSaved {
            path: path.clone(),
            hash: made.hash.clone(),
            size: made.size,
        },
    )
    .await;

    Ok((
        StatusCode::OK,
        Json(FileWriteReply {
            environment_id: env,
            path,
            hash: made.hash,
            size: made.size,
        }),
    ))
}

pub async fn post_file_rename(
    State(app): State<Arc<App>>,
    Path(conversation_id): Path<String>,
    body: Result<Json<FileRenameRequest>, JsonRejection>,
) -> Reply<FileRenameReply> {
    let env = app.environment_id();
    let request = json_body(env, body)?;
    let (from, to) = (request.from.clone(), request.to.clone());
    let (id, ()) = write_in_chat_folder(&app, &conversation_id, move |root| {
        rename_file(root, &request.from, &request.to)
    })
    .await?;

    tracing::info!(conversation_id = %id, "file renamed");

    Ok((
        StatusCode::OK,
        Json(FileRenameReply {
            environment_id: env,
            from,
            to,
        }),
    ))
}
