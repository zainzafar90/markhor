use std::sync::Arc;

use axum::extract::{Request, State};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use zenro_contract::reply::ErrorCode;
use zenro_contract::terminal::TerminalPermission;

use crate::access::auth::DeviceOwner;
use crate::access::device_capability::Capability;
use crate::access::local_only::local_only_gate;
use crate::http::error::ApiError;
use crate::server_app::App;
use crate::terminal::access::{permission, refusal};

#[derive(Clone)]
pub struct Gate {
    pub app: Arc<App>,
    pub capability: Capability,
}

fn hub_refusal(owner: &DeviceOwner) -> String {
    format!(
        "only the hub may do this; on this machine run: zenro device hub {} on",
        owner.label()
    )
}

/* runs inside guard_api, which sets the owner */
pub async fn require_capability(
    State(gate): State<Gate>,
    request: Request,
    next: Next,
) -> Response {
    let env = gate.app.environment_id();
    let Some(owner) = request.extensions().get::<DeviceOwner>() else {
        tracing::error!(path = %request.uri().path(), "capability gate ran before sign-in");

        return ApiError::new(
            None,
            ErrorCode::Unauthorized,
            "missing or invalid bearer token",
        )
        .into_response();
    };

    match gate.capability {
        Capability::Terminal => {
            let local_only = local_only_gate(&gate.app).is_ok();
            let allowed = permission(local_only, owner);

            if allowed != TerminalPermission::Allowed {
                tracing::warn!(device = owner.label(), path = %request.uri().path(), ?allowed, "terminal refused");

                return ApiError::new(Some(env), ErrorCode::TerminalOff, refusal(allowed))
                    .into_response();
            }
        }
        Capability::Hub => {
            if !owner.capabilities.has(Capability::Hub) {
                tracing::warn!(device = owner.label(), path = %request.uri().path(), "hub-only route refused");

                return ApiError::new(Some(env), ErrorCode::HubOnly, hub_refusal(owner))
                    .into_response();
            }
        }
    }

    let mut response = next.run(request).await;

    response.extensions_mut().insert(gate.capability);

    response
}
