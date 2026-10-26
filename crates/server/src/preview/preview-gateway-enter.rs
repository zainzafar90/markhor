use std::sync::Arc;
use std::time::Instant;

use axum::body::Body;
use axum::http::{HeaderMap, Method, Request, Response, header};

use crate::preview::access::{AccessError, Session, TICKET_HEX_LEN};
use crate::preview::cookie::{cookie_value, session_cookie, slot_cookie_name};
use crate::preview::gateway_pages::{signed_in, signed_out, unavailable};
use crate::preview::slot::SlotShared;

const TICKET_PARAM: &str = "ticket=";

fn ticket_in(query: &str) -> Option<&str> {
    query
        .split('&')
        .find_map(|pair| pair.strip_prefix(TICKET_PARAM))
        .filter(|ticket| {
            ticket.len() == TICKET_HEX_LEN && ticket.bytes().all(|b| b.is_ascii_hexdigit())
        })
}

/* GET /__zenro/enter?ticket=...: the ticket becomes this slot's cookie */
pub fn enter<B>(shared: &Arc<SlotShared>, request: &Request<B>) -> Response<Body> {
    if request.method() != Method::GET {
        return signed_out();
    }

    let Some(ticket) = request.uri().query().and_then(ticket_in) else {
        return signed_out();
    };

    match shared.access.redeem(ticket, Instant::now()) {
        Ok(Some(redeemed)) => {
            let cookie = session_cookie(
                &slot_cookie_name(shared.gateway_port),
                &redeemed.cookie_value,
            );

            signed_in(&redeemed.path, &cookie).unwrap_or_else(|error| {
                tracing::error!(slot = shared.index, %error, "cannot build the sign-in reply");

                unavailable()
            })
        }
        Ok(None) => {
            tracing::info!(
                slot = shared.index,
                port = shared.gateway_port,
                "preview sign-in refused"
            );

            signed_out()
        }
        Err(error) => {
            tracing::error!(slot = shared.index, ?error, "preview sign-in failed");

            unavailable()
        }
    }
}

/* the cookie of this slot only, never another slot's */
pub fn session_of(
    shared: &SlotShared,
    headers: &HeaderMap,
) -> Result<Option<Session>, AccessError> {
    let values: Vec<&str> = headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .collect();
    let Some(cookie) = cookie_value(&values, &slot_cookie_name(shared.gateway_port)) else {
        return Ok(None);
    };

    shared.access.session(&cookie, Instant::now())
}
