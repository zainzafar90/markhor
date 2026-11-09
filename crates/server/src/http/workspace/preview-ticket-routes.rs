use std::sync::Arc;

use axum::extract::rejection::JsonRejection;
use axum::extract::{Path, State};
use axum::http::{HeaderMap, header};
use axum::{Extension, Json};
use markhor_contract::ids::{ConversationId, EnvironmentId};
use markhor_contract::preview::{
    PreviewLocation, PreviewTicket, PreviewTicketRequest, TICKET_SECS,
};
use markhor_contract::reply::ErrorCode;
use markhor_contract::write::OkReply;

use crate::access::auth::DeviceOwner;
use crate::access::cors::parse_origin;
use crate::access::device_capability::Capability;
use crate::access::device_store::list_devices;
use crate::access::local_only::local_only_gate;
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

fn ui_origin(headers: &HeaderMap) -> Option<String> {
    let origin = headers.get(header::ORIGIN)?.to_str().ok()?;

    parse_origin("Origin", origin)
        .ok()
        .map(|_| origin.to_owned())
}

fn ticket_error(env: EnvironmentId, error: TicketError) -> ApiError {
    match error {
        TicketError::Off => off(env),
        TicketError::NoSuchSlot => slot_gone(env),
        TicketError::TooMany => {
            ApiError::rate_limited(env, "too many sign-ins are waiting; retry shortly", 5)
        }
        TicketError::Failed(reason) => {
            tracing::error!(%reason, "cannot issue a preview ticket");

            ApiError::persistence(env, "cannot sign in to the preview right now; retry")
        }
    }
}

/* the host has no switch */
fn preview_on_for(data_dir: &std::path::Path, device: Option<&str>) -> Result<bool, String> {
    let Some(id) = device else {
        return Ok(true);
    };

    Ok(list_devices(data_dir)?
        .iter()
        .any(|each| each.device_id == id && each.capabilities.has(Capability::Preview)))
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

    local_only_gate(&app).map_err(|_| off(env))?;

    check_landing(&body.path).map_err(|reason| ApiError::invalid(env, reason))?;

    let grant = Grant {
        owner: owner.id.clone(),
        path: body.path,
        ui_origin: ui_origin(&headers),
    };
    let data_dir = app.data_dir.clone();
    let device = owner.id.clone();
    let issued = app
        .previews
        .ticket(chat, slot, grant, move || {
            preview_on_for(&data_dir, device.as_deref())
        })
        .await
        .map_err(|error| ticket_error(env, error))?;

    tracing::info!(
        device = owner.label(),
        %chat,
        slot,
        "preview ticket issued"
    );

    Ok(Json(PreviewTicket {
        environment_id: env,
        gateway_port: issued.gateway_port,
        enter_path: format!("/__markhor/enter?ticket={}", issued.ticket),
        expires_in_secs: TICKET_SECS,
    }))
}

pub async fn get_location(
    State(app): State<Arc<App>>,
    Extension(owner): Extension<DeviceOwner>,
    Path((chat, slot)): Path<(String, u8)>,
) -> Result<Json<PreviewLocation>, ApiError> {
    let env = app.environment_id();
    let chat = ConversationId(parse_id(env, &chat)?);

    local_only_gate(&app).map_err(|_| off(env))?;

    let path = app
        .previews
        .frame_path(chat, slot, owner.id.as_deref())
        .await
        .map_err(|error| ticket_error(env, error))?;

    Ok(Json(PreviewLocation {
        environment_id: env,
        slot,
        path,
    }))
}

pub async fn post_close(
    State(app): State<Arc<App>>,
    Extension(owner): Extension<DeviceOwner>,
    Path((chat, slot)): Path<(String, u8)>,
) -> Result<Json<OkReply>, ApiError> {
    let env = app.environment_id();
    let chat = ConversationId(parse_id(env, &chat)?);

    if !app.previews.close(chat, slot, owner.id.as_deref()).await {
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
    fn a_switched_off_device_is_not_on_for_preview() {
        use crate::access::device_admin::switch_as;
        use crate::access::device_store::mint_device;

        let dir = tempfile::tempdir().unwrap();
        let phone = mint_device(dir.path(), "phone").unwrap();

        assert_eq!(preview_on_for(dir.path(), None), Ok(true));
        assert_eq!(
            preview_on_for(dir.path(), Some(&phone.device_id)),
            Ok(false)
        );

        switch_as(
            dir.path(),
            None,
            &phone.device_id,
            Capability::Preview,
            true,
        )
        .unwrap();

        assert_eq!(preview_on_for(dir.path(), Some(&phone.device_id)), Ok(true));

        switch_as(
            dir.path(),
            None,
            &phone.device_id,
            Capability::Preview,
            false,
        )
        .unwrap();

        assert_eq!(
            preview_on_for(dir.path(), Some(&phone.device_id)),
            Ok(false)
        );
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
