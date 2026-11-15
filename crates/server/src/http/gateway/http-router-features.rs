use std::sync::Arc;

use axum::Router;
use axum::http::HeaderValue;
use axum::routing::{get, post};

use crate::access::cors::cors_layer;

use crate::http::account_routes::account_router;
use crate::http::agent_cli_routes::agent_cli_router;
use crate::http::agent_tools_routes::agent_tools_router;
use crate::http::antigravity_routes::antigravity_router;
use crate::http::background_routes::{get_background_tasks, post_background_tasks};
use crate::http::chat_group_routes::chat_group_router;
use crate::http::checkpoint_routes::checkpoint_router;
use crate::http::device_routes::device_router;
use crate::http::file_media_link_routes::get_media_link;
use crate::http::file_routes::file_router;
use crate::http::git_routes::git_router;
use crate::http::handoff_routes::handoff_router;
use crate::http::idle_compaction_routes::{get_idle_compaction, post_idle_compaction};
use crate::http::merge_method_routes::merge_method_router;
use crate::http::page_routes::page_link_router;
use crate::http::page_serve_routes::page_router;
use crate::http::pair_routes::post_pair;
use crate::http::preview_routes::preview_router;
use crate::http::project_icon_routes::project_icon_router;
use crate::http::project_routes::post_project_clone_cancel;
use crate::http::project_search_routes::project_search_router;
use crate::http::pull_request_chat_routes::pull_request_chat_router;
use crate::http::pull_request_routes::pull_request_router;
use crate::http::pull_request_write_routes::pull_request_write_router;
use crate::http::push_routes::push_router;
use crate::http::rewind_routes::rewind_router;
use crate::http::schedule_routes::schedule_router;
use crate::http::settings_routes::agent_options_router;
use crate::http::share_routes::share_router;
use crate::http::shelf_routes::{get_shelf, post_shelf};
use crate::http::subagent_routes::post_subagent_stop;
use crate::http::tailnet_routes::tailnet_router;
use crate::http::terminal_routes::terminal_router;
use crate::http::theme_routes::theme_router;
use crate::http::transfer_routes::transfer_router;
use crate::http::turn_diff_routes::turn_diff_router;
use crate::http::update_routes::update_router;
use crate::http::warm_routes::{get_warm_chats, post_warm_chats};
use crate::http::worktree_router::worktree_router;
use crate::server_app::App;

pub fn feature_router(app: Arc<App>) -> Router<Arc<App>> {
    Router::new()
        .merge(git_router())
        .merge(worktree_router())
        .merge(merge_method_router())
        .merge(project_icon_router())
        .merge(pull_request_router())
        .merge(pull_request_write_router())
        .merge(pull_request_chat_router())
        .merge(checkpoint_router())
        .merge(rewind_router())
        .merge(turn_diff_router())
        .merge(schedule_router())
        .merge(chat_group_router())
        .merge(file_router())
        .merge(page_link_router())
        .merge(project_search_router())
        .merge(push_router())
        .merge(terminal_router(app.clone()))
        .merge(theme_router())
        .merge(device_router())
        .merge(agent_cli_router())
        .merge(antigravity_router())
        .merge(preview_router(app.clone()))
        .merge(agent_tools_router())
        .merge(share_router())
        .merge(handoff_router())
        .merge(account_router())
        .merge(update_router())
        .merge(tailnet_router())
        .merge(agent_options_router())
        .route(
            "/projects/{project_id}/clone-cancel",
            post(post_project_clone_cancel),
        )
        .route(
            "/runs/{run_id}/subagents/{task_id}/stop",
            post(post_subagent_stop),
        )
        .merge(transfer_router(app))
}

pub fn server_settings_router() -> Router<Arc<App>> {
    Router::new()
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
}

/* no bearer: each route holds its own credential */
pub fn open_router(app: Arc<App>) -> Router {
    Router::new()
        .route("/pair", post(post_pair))
        .route("/media-links/{id}", get(get_media_link))
        .with_state(app)
}

/* pages sit outside /v1 and its CORS */
pub fn with_pages(app: Arc<App>, api_and_web: Router, origins: &[HeaderValue]) -> Router {
    page_router(app, origins).merge(api_and_web.layer(cors_layer(origins)))
}
