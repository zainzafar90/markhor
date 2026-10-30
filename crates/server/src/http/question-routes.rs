use std::sync::Arc;

use axum::Json;
use axum::extract::rejection::JsonRejection;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use markhor_contract::ids::QuestionId;
use markhor_contract::question::{QuestionAnswerBody, QuestionReply};

use crate::http::error::ApiError;
use crate::http::write_routes::parse_id;
use crate::question::answer::answer_question;
use crate::server_app::App;

pub async fn post_question_answer(
    State(app): State<Arc<App>>,
    Path(question_id): Path<String>,
    body: Result<Json<QuestionAnswerBody>, JsonRejection>,
) -> Result<(StatusCode, Json<QuestionReply>), ApiError> {
    let env = app.environment_id();
    let question_id = QuestionId(parse_id(env, &question_id)?);
    let Json(body) = body.map_err(|error| ApiError::invalid(env, error.body_text()))?;
    let action = body.action;
    let result = answer_question(&app.store, &app.submit.active_runs, question_id, body).await;

    match &result {
        Ok(reply) => {
            tracing::info!(%question_id, ?action, status = ?reply.status, "question answered")
        }
        Err(error) => {
            tracing::info!(%question_id, ?action, code = ?error.code(), "question answer not applied")
        }
    }

    let reply = result.map_err(|error| ApiError::from_op(env, error))?;

    Ok((StatusCode::OK, Json(reply)))
}
