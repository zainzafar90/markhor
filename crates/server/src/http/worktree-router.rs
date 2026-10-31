use std::sync::Arc;

use axum::Router;
use axum::routing::{get, post};

use crate::http::worktree_config_routes::{
    get_bases, get_env_copy, get_new_chats, get_reusable, get_worktree_settings, post_env_copy,
    post_new_chats, post_worktree_settings,
};
use crate::http::worktree_edit_routes::{
    get_setup, post_cleanup, post_force_remove, post_move_to_local, post_move_to_worktree,
    post_rename_branch, post_setup_cancel, post_setup_rerun,
};
use crate::server_app::App;

pub fn worktree_router() -> Router<Arc<App>> {
    Router::new()
        .route(
            "/settings/worktrees",
            get(get_worktree_settings).post(post_worktree_settings),
        )
        .route(
            "/projects/{project_id}/worktree-env-copy",
            get(get_env_copy).post(post_env_copy),
        )
        .route(
            "/projects/{project_id}/new-chats",
            get(get_new_chats).post(post_new_chats),
        )
        .route("/projects/{project_id}/bases", get(get_bases))
        .route(
            "/projects/{project_id}/reusable-worktrees",
            get(get_reusable),
        )
        .route("/worktrees/cleanup", post(post_cleanup))
        .route(
            "/worktrees/{worktree_id}/rename-branch",
            post(post_rename_branch),
        )
        .route(
            "/worktrees/{worktree_id}/force-remove",
            post(post_force_remove),
        )
        .route("/conversations/{id}/worktree-setup", get(get_setup))
        .route(
            "/conversations/{id}/worktree-setup/cancel",
            post(post_setup_cancel),
        )
        .route(
            "/conversations/{id}/worktree-setup/rerun",
            post(post_setup_rerun),
        )
        .route(
            "/conversations/{id}/move-to-local",
            post(post_move_to_local),
        )
        .route(
            "/conversations/{id}/move-to-worktree",
            post(post_move_to_worktree),
        )
}
