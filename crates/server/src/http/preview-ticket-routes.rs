use std::sync::Arc;

use axum::extract::rejection::JsonRejection;
use axum::extract::{Path, State};
use axum::http::{HeaderMap, header};
use axum::{Extension, Json};
use zenro_contract::ids::{ConversationId, EnvironmentId};
use zenro_contract::preview::{GatewayState, PreviewTicket, PreviewTicketRequest, TICKET_SECS};
use zenro_contract::reply::ErrorCode;
use zenro_contract::write::OkReply;

use crate::access::auth::DeviceOwner;
use crate::access::cors::parse_origin;
use crate::http::error::ApiError;
use crate::http::input::json_body;
use crate::http::preview_routes::off;
use crate::http::write_routes::parse_id;
use crate::preview::access::Grant;
use crate::preview::landing::check_landing;
use crate::preview::registry_types::TicketError;
use crate::server_app::App;

fn slot_gone(env: EnvironmentId) -> ApiError {
    ApiError::new(
        Some(env),
        ErrorCode::NotFound,
        "no such preview in this chat",
    )
}

/* the UI that asked is the only one the page may be framed by */
fn ui_origin(headers: &HeaderMap) -> Option<String> {
    let origin = headers.get(header::ORIGIN)?.to_str().ok()?;

    parse_origin("Origin", origin)
        .ok()
        .map(|_| origin.to_owned())
}

fn ticket_error(env: EnvironmentId, error: TicketError) -> ApiError {
    match error {
        TicketError::NoSuchSlot => slot_gone(env),
        TicketError::TooMany => {
            let mut busy = ApiError::new(
                Some(env),
                ErrorCode::RateLimited,
                "too many sign-ins are waiting; retry shortly",
            );

            busy.retry_after_secs = Some(5);
            busy
        }
        TicketError::Failed(reason) => {
            tracing::error!(%reason, "cannot issue a preview ticket");

            ApiError::new(
                Some(env),
                ErrorCode::PersistenceFailed,
                "cannot sign in to the preview right now; retry",
            )
        }
    }
}

pub async fn post_ticket(
    State(app): State<Arc<App>>,
    Extension(owner): Extension<DeviceOwner>,
    headers: HeaderMap,
    Path((chat, slot)): Path<(String, u8)>,
    body: Result<Json<PreviewTicketRequest>, JsonRejection>,
) -> Result<Json<PreviewTicket>, ApiError> {
    let env = app.environment_id();
    let chat = ConversationId(parse_id(env, &chat)?);
    let body = json_body(env, body)?;

    if app.previews.gateway() == GatewayState::PublicBind {
        return Err(off(env));
    }

    check_landing(&body.path).map_err(|reason| ApiError::invalid(env, reason))?;

    let grant = Grant {
        owner: owner.0.clone(),
        path: body.path,
        ui_origin: ui_origin(&headers),
    };
    let issued = app
        .previews
        .ticket(chat, slot, grant)
        .await
        .map_err(|error| ticket_error(env, error))?;

    tracing::info!(
        device = owner.0.as_deref().unwrap_or("host"),
        %chat,
        slot,
        "preview ticket issued"
    );

    Ok(Json(PreviewTicket {
        environment_id: env,
        gateway_port: issued.gateway_port,
        enter_path: format!("/__zenro/enter?ticket={}", issued.ticket),
        expires_in_secs: TICKET_SECS,
    }))
}

pub async fn post_close(
    State(app): State<Arc<App>>,
    Path((chat, slot)): Path<(String, u8)>,
) -> Result<Json<OkReply>, ApiError> {
    let env = app.environment_id();
    let chat = ConversationId(parse_id(env, &chat)?);

    if !app.previews.close(chat, slot).await {
        return Err(slot_gone(env));
    }

    Ok(Json(OkReply {
        environment_id: env,
    }))
}

#[cfg(test)]
mod tests {
    use axum::http::HeaderValue;

    use super::*;

    fn headers(origin: &str) -> HeaderMap {
        let mut map = HeaderMap::new();

        map.insert(header::ORIGIN, HeaderValue::from_str(origin).unwrap());
        map
    }

    #[test]
    fn only_a_plain_http_origin_may_frame_the_page() {
        assert_eq!(
            ui_origin(&headers("http://100.64.0.9:7420")).as_deref(),
            Some("http://100.64.0.9:7420")
        );

        for bad in [
            "null",
            "http://a b",
            "http://x;y",
            "http://x, http://y",
            "ftp://x",
        ] {
            assert_eq!(ui_origin(&headers(bad)), None, "{bad}");
        }

        assert_eq!(ui_origin(&HeaderMap::new()), None);
    }
}
