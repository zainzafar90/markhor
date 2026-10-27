use std::sync::Arc;

use axum::body::Body;
use axum::http::{Method, StatusCode, Version};
use hyper::body::Incoming;
use hyper::upgrade::OnUpgrade;
use hyper::{Request, Response};

use crate::preview::access::Session;
use crate::preview::gateway_body::{Guarded, Limited};
use crate::preview::gateway_pages as pages;
use crate::preview::gateway_tunnel::ConnectionHold;
use crate::preview::gateway_upstream::{send, upstream_uri};
use crate::preview::headers::{
    Outgoing, is_websocket, public_host, request_headers, websocket_origin_ok,
};
use crate::preview::headers_response::{Returning, frame_policy, response_headers};
use crate::preview::slot::{ActiveGuard, SlotShared};

fn declared_length(request: &Request<Incoming>) -> Option<u64> {
    request
        .headers()
        .get(hyper::header::CONTENT_LENGTH)?
        .to_str()
        .ok()?
        .parse()
        .ok()
}

pub async fn forward(
    shared: &Arc<SlotShared>,
    mut request: Request<Incoming>,
    session: Session,
) -> Response<Body> {
    let Some(host) = public_host(request.headers()) else {
        return pages::bad_request();
    };

    if request.method() == Method::CONNECT {
        return pages::bad_request();
    }

    if declared_length(&request).is_some_and(|length| length > shared.limits.body) {
        return pages::too_large();
    }

    let websocket = is_websocket(request.headers());

    if websocket && !websocket_origin_ok(request.headers(), &host) {
        tracing::warn!(slot = shared.index, "preview websocket from another origin");

        return pages::forbidden();
    }

    let browser_upgrade = websocket.then(|| hyper::upgrade::on(&mut request));
    let outgoing = Outgoing {
        public_host: &host,
        upstream_port: shared.upstream.port(),
        websocket,
    };
    let headers = match request_headers(request.headers(), &outgoing) {
        Ok(headers) => headers,
        Err(error) => {
            tracing::warn!(slot = shared.index, %error, "cannot build the upstream headers");

            return pages::unavailable();
        }
    };
    let active = shared.begin();
    let hold = request.extensions().get::<ConnectionHold>().cloned();
    let (parts, body) = request.into_parts();
    let target = parts
        .uri
        .path_and_query()
        .map_or("/", |target| target.as_str());
    let uri = match upstream_uri(shared, target) {
        Ok(uri) => uri,
        Err(error) => {
            tracing::warn!(slot = shared.index, %error, "cannot address the preview upstream");

            return pages::bad_request();
        }
    };
    let mut outbound = Request::new(Limited::new(body, shared.limits.body, session.end.clone()));

    *outbound.method_mut() = parts.method;
    *outbound.version_mut() = Version::HTTP_11;
    *outbound.headers_mut() = headers;
    *outbound.uri_mut() = uri;

    /* a revoked session must not keep a request waiting on the dev server */
    let sent = tokio::select! {
        () = session.end.clone().ended() => return pages::signed_out(),
        sent = send(shared, outbound) => sent,
    };

    match sent {
        Ok(response) => reply(
            shared,
            &session,
            &host,
            response,
            (active, hold),
            browser_upgrade,
        ),
        Err(failure) => failure.page(),
    }
}

fn reply(
    shared: &Arc<SlotShared>,
    session: &Session,
    host: &str,
    mut response: Response<Incoming>,
    (active, hold): (ActiveGuard, Option<ConnectionHold>),
    browser: Option<OnUpgrade>,
) -> Response<Body> {
    let policy = match frame_policy(session.ui_origin.as_deref()) {
        Ok(policy) => policy,
        Err(error) => {
            tracing::error!(slot = shared.index, %error, "cannot build the frame policy");

            return pages::unavailable();
        }
    };
    let origin = format!("http://{host}");
    let upgraded = response.status() == StatusCode::SWITCHING_PROTOCOLS;
    let returning = Returning {
        upstream_port: shared.upstream.port(),
        public_origin: &origin,
        frame_policy: &policy,
        upgrade: upgraded,
    };
    let headers = response_headers(response.headers(), &returning);

    if upgraded {
        let Some(browser) = browser else {
            return pages::unavailable();
        };
        let upstream = hyper::upgrade::on(&mut response);
        tokio::spawn(crate::preview::gateway_tunnel::tunnel(
            shared.clone(),
            browser,
            upstream,
            active,
            hold,
            session.end.clone(),
        ));

        return with(StatusCode::SWITCHING_PROTOCOLS, headers, Body::empty());
    }

    let (parts, body) = response.into_parts();
    with(
        parts.status,
        headers,
        Body::new(Guarded::new(body, active, session.end.clone())),
    )
}

fn with(status: StatusCode, headers: axum::http::HeaderMap, body: Body) -> Response<Body> {
    let mut response = Response::new(body);

    *response.status_mut() = status;
    *response.headers_mut() = headers;
    response
}
