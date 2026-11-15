use std::path::Path;
use std::sync::Arc;

use axum::Router;
use axum::extract::DefaultBodyLimit;
use axum::handler::Handler;
use axum::http::HeaderValue;
use axum::middleware::from_fn_with_state;
use axum::routing::{get, post};
use markhor_contract::attachment::MAX_CHUNK_BYTES;
use markhor_contract::reply::ErrorCode;

use crate::access::auth::guard_api;
use crate::http::agent_command_routes::get_agent_commands;
use crate::http::attachment_budget_gate::{UploadGate, limit_chunk_puts, reserve_upload};
use crate::http::attachment_routes::{
    get_attachment, get_attachment_content, get_attachment_thumbnail, post_attachment,
    post_attachment_copy, post_attachment_remove, put_attachment_content,
};
use crate::http::background_routes::{get_background_tasks, post_background_tasks};
use crate::http::bookmark_routes::{get_bookmarks, post_bookmark};
use crate::http::error::ApiError;
use crate::http::event_stream::get_events;
use crate::http::favourite_routes::{get_favourites, post_favourite};
use crate::http::find_routes::{get_find, get_turn_preview, get_turns};
use crate::http::idle_compaction_routes::{get_idle_compaction, post_idle_compaction};
use crate::http::import_routes::{
    get_import, get_import_candidates, get_sessions, get_todos, post_session_import,
};
use crate::http::marks_routes::post_marks;
use crate::http::mcp_login_routes::post_mcp_authenticate;
use crate::http::project_routes::{
    get_browse, get_project_file, get_project_icon, get_projects, post_project, post_project_clone,
    post_project_open, post_project_remove, post_project_update,
};
use crate::http::question_routes::post_question_answer;
use crate::http::queue_routes::{post_edit, post_move, post_steer};
use crate::http::read_routes::{
    get_blob, get_block, get_blocks, get_conversations, get_environment, get_search,
};
use crate::http::recovery_routes::{post_abandon, post_send_again};
use crate::http::router_features::{feature_router, open_router, with_pages};
use crate::http::script_routes::{
    get_project_scripts, get_script_runs, post_project_scripts, post_script_run, post_script_stop,
};
use crate::http::settings_routes::post_settings;
use crate::http::shelf_routes::{get_shelf, post_shelf};
use crate::http::stash_routes::{
    get_stash, post_stash, post_stash_ack, post_stash_remove, post_stash_take,
};
use crate::http::usage_routes::{get_chat_usage, get_models, get_usage_limits, get_usage_summary};
use crate::http::warm_routes::{get_warm_chats, post_warm_chats};
use crate::http::web_dir::serve_web_dir;
use crate::http::worktree_routes::{
    get_worktrees, post_archive, post_unarchive, post_worktree_remove,
};
use crate::http::write_routes::{
    post_approval_decision, post_command, post_conversation, post_queue_resume, post_resolve,
    post_title,
};
use crate::peer::proxy::proxy_peer;
use crate::peer::status::get_peers;
use crate::server_app::App;

pub fn build_router(app: Arc<App>, web_dir: Option<&Path>, dev_origins: &[HeaderValue]) -> Router {
    let env = app.environment_id();

    let open = open_router(app.clone());

    let api = Router::new()
        .route("/environment", get(get_environment))
        .route(
            "/conversations",
            get(get_conversations).post(post_conversation),
        )
        .route("/conversations/{id}/commands", post(post_command))
        .route("/conversations/{id}/queue/resume", post(post_queue_resume))
        .route("/conversations/{id}/title", post(post_title))
        .route("/conversations/{id}/settings", post(post_settings))
        .route("/conversations/{id}/marks", post(post_marks))
        .route(
            "/conversations/{id}/bookmarks",
            get(get_bookmarks).post(post_bookmark),
        )
        .route("/conversations/{id}/blocks", get(get_blocks))
        .route("/conversations/{id}/blocks/{block_id}", get(get_block))
        .route("/conversations/{id}/find", get(get_find))
        .route("/conversations/{id}/turns", get(get_turns))
        .route("/conversations/{id}/import", get(get_import))
        .route("/conversations/{id}/todos", get(get_todos))
        .route(
            "/conversations/{id}/turns/{ordinal}/preview",
            get(get_turn_preview),
        )
        .route("/conversations/{id}/attachments", post(post_attachment))
        .route("/attachments/{id}", get(get_attachment))
        .route(
            "/attachments/{id}/content",
            get(get_attachment_content)
                .put(put_attachment_content.layer(from_fn_with_state(
                    UploadGate::new(app.uploads.budget.clone(), env),
                    reserve_upload,
                )))
                .layer(DefaultBodyLimit::max(MAX_CHUNK_BYTES)),
        )
        .route("/attachments/{id}/thumbnail", get(get_attachment_thumbnail))
        .route("/attachments/{id}/copy", post(post_attachment_copy))
        .route("/attachments/{id}/remove", post(post_attachment_remove))
        .route("/commands/{command_id}/resolve", post(post_resolve))
        .route("/commands/{command_id}/send-again", post(post_send_again))
        .route(
            "/conversations/{id}/commands/{command_id}/abandon",
            post(post_abandon),
        )
        .route("/commands/{command_id}/edit", post(post_edit))
        .route("/commands/{command_id}/move", post(post_move))
        .route("/commands/{command_id}/steer", post(post_steer))
        .route(
            "/approvals/{approval_id}/decision",
            post(post_approval_decision),
        )
        .route(
            "/questions/{question_id}/answer",
            post(post_question_answer),
        )
        .route("/projects", get(get_projects).post(post_project))
        .route("/projects/{project_id}/icon", get(get_project_icon))
        .route("/projects/{project_id}/file", get(get_project_file))
        .route("/projects/open", post(post_project_open))
        .route("/projects/clone", post(post_project_clone))
        .route("/projects/{project_id}/update", post(post_project_update))
        .route("/projects/{project_id}/remove", post(post_project_remove))
        .route("/projects/{project_id}/sessions", get(get_sessions))
        .route(
            "/projects/{project_id}/sessions/import",
            post(post_session_import),
        )
        .route("/import/candidates", get(get_import_candidates))
        .route("/browse", get(get_browse))
        .route("/conversations/{id}/archive", post(post_archive))
        .route("/conversations/{id}/unarchive", post(post_unarchive))
        .route("/conversations/{id}/usage", get(get_chat_usage))
        .route(
            "/conversations/{id}/mcp/{server}/authenticate",
            post(post_mcp_authenticate),
        )
        .merge(feature_router(app.clone()))
        .route("/worktrees", get(get_worktrees))
        .route(
            "/worktrees/{worktree_id}/remove",
            post(post_worktree_remove),
        )
        .route("/blobs/{blob_id}", get(get_blob))
        .route("/search", get(get_search))
        .route("/models", get(get_models))
        .route(
            "/models/favourites",
            get(get_favourites).post(post_favourite),
        )
        .route(
            "/projects/{project_id}/scripts",
            get(get_project_scripts).post(post_project_scripts),
        )
        .route(
            "/conversations/{id}/script-runs",
            get(get_script_runs).post(post_script_run),
        )
        .route("/script-runs/{run_id}/stop", post(post_script_stop))
        .route(
            "/conversations/{id}/agent-commands",
            get(get_agent_commands),
        )
        .route("/stash", get(get_stash).post(post_stash))
        .route("/stash/{stash_id}/take", post(post_stash_take))
        .route("/stash/{stash_id}/ack", post(post_stash_ack))
        .route("/stash/{stash_id}/remove", post(post_stash_remove))
        .route("/usage/limits", get(get_usage_limits))
        .route("/usage/summary", get(get_usage_summary))
        .route(
            "/settings/background-tasks",
            get(get_background_tasks).post(post_background_tasks),
        )
        .route(
            "/settings/idle-compaction",
            get(get_idle_compaction).post(post_idle_compaction),
        )
        .route("/settings/shelf", get(get_shelf).post(post_shelf))
        .route(
            "/settings/warm-chats",
            get(get_warm_chats).post(post_warm_chats),
        )
        .route("/events", get(get_events))
        .route("/peers", get(get_peers))
        .route(
            "/peers/{peer_id}/v1/{*rest}",
            get(proxy_peer).post(proxy_peer).put(proxy_peer),
        )
        .fallback(
            move || async move { ApiError::new(Some(env), ErrorCode::NotFound, "no such route") },
        )
        .layer(from_fn_with_state(app.clone(), guard_api))
        .layer(from_fn_with_state(app.clone(), limit_chunk_puts))
        .with_state(app.clone());

    let router = Router::new().nest("/v1", open.merge(api));
    let router = serve_web_dir(router, web_dir);

    with_pages(app, router, dev_origins)
}
