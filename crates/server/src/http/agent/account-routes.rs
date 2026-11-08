use std::sync::Arc;

use axum::extract::rejection::{JsonRejection, QueryRejection};
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::routing::{get, post, put};
use axum::{Json, Router};
use markhor_contract::account::{
    AccountList, AccountReply, AddAccountRequest, RemovedAccount, RenameAccountRequest,
};
use markhor_contract::ids::AccountId;
use serde::Deserialize;

use crate::http::error::ApiError;
use crate::http::write_routes::{Reply, parse_id};
use crate::server_app::App;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AccountsQuery {
    #[serde(default)]
    pub refresh: bool,
    #[serde(default)]
    pub settled: bool,
}

async fn get_accounts(
    State(app): State<Arc<App>>,
    query: Result<Query<AccountsQuery>, QueryRejection>,
) -> Result<Json<AccountList>, ApiError> {
    let env = app.environment_id();
    let Query(query) = query.map_err(|error| ApiError::invalid(env, error.body_text()))?;

    let listed = if query.settled {
        app.accounts.list_settled().await
    } else {
        app.accounts.list(query.refresh).await
    };

    listed
        .map(Json)
        .map_err(|error| ApiError::from_op(env, error))
}

async fn post_account(
    State(app): State<Arc<App>>,
    body: Result<Json<AddAccountRequest>, JsonRejection>,
) -> Reply<AccountReply> {
    let env = app.environment_id();
    let Json(body) = body.map_err(|error| ApiError::invalid(env, error.body_text()))?;
    let harness = body.harness;
    let added = app.accounts.add(body).await.inspect_err(|error| {
        tracing::info!(harness = harness.as_str(), code = ?error.code(), "account not added");
    });
    let account = added.map_err(|error| ApiError::from_op(env, error))?;

    tracing::info!(account_id = %account.account_id, "account added");

    Ok((
        StatusCode::CREATED,
        Json(AccountReply {
            environment_id: env,
            account,
        }),
    ))
}

async fn put_account(
    State(app): State<Arc<App>>,
    Path(id): Path<String>,
    body: Result<Json<RenameAccountRequest>, JsonRejection>,
) -> Reply<AccountReply> {
    let env = app.environment_id();
    let id = AccountId(parse_id(env, &id)?);
    let Json(body) = body.map_err(|error| ApiError::invalid(env, error.body_text()))?;
    let account = app
        .accounts
        .rename(id, body)
        .await
        .map_err(|error| ApiError::from_op(env, error))?;

    Ok((
        StatusCode::OK,
        Json(AccountReply {
            environment_id: env,
            account,
        }),
    ))
}

async fn remove_account(
    State(app): State<Arc<App>>,
    Path(id): Path<String>,
) -> Reply<RemovedAccount> {
    let env = app.environment_id();
    let account_id = AccountId(parse_id(env, &id)?);
    let removed = app.accounts.remove(account_id).await.inspect_err(|error| {
        tracing::info!(%account_id, code = ?error.code(), "account not removed");
    });
    let folder = removed.map_err(|error| ApiError::from_op(env, error))?;

    tracing::info!(%account_id, "account removed");

    Ok((
        StatusCode::OK,
        Json(RemovedAccount {
            environment_id: env,
            account_id,
            folder,
        }),
    ))
}

pub fn account_router() -> Router<Arc<App>> {
    Router::new()
        .route("/accounts", get(get_accounts).post(post_account))
        .route("/accounts/{id}", put(put_account))
        .route("/accounts/{id}/remove", post(remove_account))
}
