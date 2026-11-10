use std::sync::Arc;

use axum::Json;
use axum::extract::rejection::JsonRejection;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use markhor_contract::conversation_marks::{MarkChange, MarksReply};
use markhor_contract::ids::ConversationId;

use crate::conversation::marks::mark_conversation;
use crate::http::error::ApiError;
use crate::http::schedule_routes::now;
use crate::http::write_routes::{Reply, parse_id};
use crate::schedule::auto_resume::mark_auto_resume;
use crate::server_app::App;

pub async fn post_marks(
    State(app): State<Arc<App>>,
    Path(conversation_id): Path<String>,
    body: Result<Json<MarkChange>, JsonRejection>,
) -> Reply<MarksReply> {
    let env = app.environment_id();
    let conversation_id = ConversationId(parse_id(env, &conversation_id)?);
    let Json(change) = body.map_err(|error| ApiError::invalid(env, error.body_text()))?;
    let result = match change {
        MarkChange::AutoResume { auto_resume } => {
            let adapters = app.submit.adapters.clone();
            let made = mark_auto_resume(
                &app.store,
                adapters,
                conversation_id,
                auto_resume,
                now(&app)?,
            )
            .await;

            app.schedule_wake.notify_one();
            made
        }
        change => mark_conversation(&app.store, conversation_id, change).await,
    };

    if let Err(error) = &result {
        tracing::info!(%conversation_id, code = ?error.code(), "chat marks not changed");
    }

    let reply = result.map_err(|error| ApiError::from_op(env, error))?;

    Ok((StatusCode::OK, Json(reply)))
}
