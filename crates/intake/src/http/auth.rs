//! Caller-provided bearer-token principals and origin policy. Tokens are
//! held only as SHA-256 digests in memory; nothing is persisted or printed.

use axum::extract::{Request, State};
use axum::http::{HeaderMap, StatusCode, header};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use sha2::{Digest, Sha256};

use super::{AppState, error_body};

pub const MIN_TOKEN_BYTES: usize = 32;

/// The authenticated device. Only this, never a submitted `device_id`, is
/// recorded as a command's origin.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Principal(pub String);

#[derive(Clone, Default)]
pub struct Auth {
    devices: Vec<([u8; 32], String)>,
}

impl Auth {
    pub fn new<I, D, T>(pairs: I) -> Result<Self, String>
    where
        I: IntoIterator<Item = (D, T)>,
        D: Into<String>,
        T: AsRef<str>,
    {
        let mut devices = Vec::new();
        for (device, token) in pairs {
            let device = device.into();
            if token.as_ref().len() < MIN_TOKEN_BYTES {
                return Err(format!(
                    "token for {device} is shorter than {MIN_TOKEN_BYTES} bytes"
                ));
            }
            devices.push((digest(token.as_ref()), device));
        }
        if devices.is_empty() {
            return Err("at least one device token is required".into());
        }
        Ok(Self { devices })
    }

    fn authenticate(&self, headers: &HeaderMap) -> Option<Principal> {
        let value = headers.get(header::AUTHORIZATION)?.to_str().ok()?;
        let token = value.strip_prefix("Bearer ")?;
        let presented = digest(token);
        // Compare every digest so timing does not reveal which device matched.
        let mut found = None;
        for (stored, device) in &self.devices {
            let equal = stored
                .iter()
                .zip(presented.iter())
                .fold(0u8, |acc, (a, b)| acc | (a ^ b))
                == 0;
            if equal {
                found = Some(Principal(device.clone()));
            }
        }
        found
    }
}

fn digest(token: &str) -> [u8; 32] {
    Sha256::digest(token.as_bytes()).into()
}

/// Origin, if sent, must be allow-listed (browsers always send it on
/// cross-origin mutations). Non-browser clients omit it and rely on the token.
pub async fn guard(State(state): State<AppState>, mut request: Request, next: Next) -> Response {
    if let Some(origin) = request.headers().get(header::ORIGIN) {
        let allowed = origin
            .to_str()
            .map(|o| state.allowed_origins.iter().any(|a| a == o))
            .unwrap_or(false);
        if !allowed {
            return error_body(
                StatusCode::FORBIDDEN,
                "origin_rejected",
                "origin is not allowed",
            )
            .into_response();
        }
    }
    match state.auth.authenticate(request.headers()) {
        Some(principal) => {
            request.extensions_mut().insert(principal);
            next.run(request).await
        }
        None => error_body(
            StatusCode::UNAUTHORIZED,
            "unauthenticated",
            "valid bearer token required",
        )
        .into_response(),
    }
}
