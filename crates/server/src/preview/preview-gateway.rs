use std::convert::Infallible;
use std::sync::Arc;
use std::time::{Duration, Instant};

use axum::body::Body;
use hyper::body::Incoming;
use hyper::service::service_fn;
use hyper::{Request, Response};
use hyper_util::rt::{TokioIo, TokioTimer};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::OwnedSemaphorePermit;

use crate::preview::frame_nav::{is_frame_navigation, is_top_frame_navigation};
use crate::preview::gateway_enter::{enter, session_of};
use crate::preview::gateway_forward::forward;
use crate::preview::gateway_pages as pages;
use crate::preview::gateway_tunnel::ConnectionHold;
use crate::preview::slot::SlotShared;

const ENTER_PATH: &str = "/__markhor/enter";
const RESERVED: &str = "/__markhor";
const ACCEPT_BACKOFF: Duration = Duration::from_millis(100);

pub async fn serve(listener: TcpListener, shared: Arc<SlotShared>) {
    let mut closed = shared.close_signal();

    loop {
        let accepted = tokio::select! {
            _ = closed.wait_for(|stop| *stop) => return,
            accepted = listener.accept() => accepted,
        };
        let socket = match accepted {
            Ok((socket, _)) => socket,
            Err(error) => {
                tracing::warn!(slot = shared.index, %error, "preview accept failed");
                tokio::time::sleep(ACCEPT_BACKOFF).await;

                continue;
            }
        };
        if let Err(error) = socket.set_nodelay(true) {
            tracing::debug!(slot = shared.index, %error, "cannot set TCP_NODELAY");
        }

        let Ok(permit) = shared.connections.clone().try_acquire_owned() else {
            tracing::warn!(
                slot = shared.index,
                port = shared.gateway_port,
                "preview connection limit"
            );

            continue;
        };

        tokio::spawn(connection(shared.clone(), socket, permit));
    }
}

async fn connection(shared: Arc<SlotShared>, socket: TcpStream, permit: OwnedSemaphorePermit) {
    let hold = ConnectionHold::new(permit);
    let service = {
        let shared = shared.clone();

        service_fn(move |mut request| {
            request.extensions_mut().insert(hold.clone());

            handle(shared.clone(), request)
        })
    };
    let mut builder = hyper::server::conn::http1::Builder::new();

    builder
        .timer(TokioTimer::new())
        .header_read_timeout(shared.limits.header);

    let served = builder
        .serve_connection(TokioIo::new(socket), service)
        .with_upgrades();
    let mut closed = shared.close_signal();

    tokio::select! {
        _ = closed.wait_for(|stop| *stop) => {}
        result = served => {
            if let Err(error) = result {
                tracing::debug!(slot = shared.index, %error, "preview connection ended");
            }
        }
    }
}

async fn handle(
    shared: Arc<SlotShared>,
    request: Request<Incoming>,
) -> Result<Response<Body>, Infallible> {
    let started = Instant::now();
    let response = route(&shared, request).await;

    /* no path, query, body or cookie in logs */
    tracing::debug!(
        slot = shared.index,
        port = shared.gateway_port,
        status = response.status().as_u16(),
        millis = started.elapsed().as_millis(),
        "preview request"
    );

    Ok(response)
}

async fn route(shared: &Arc<SlotShared>, request: Request<Incoming>) -> Response<Body> {
    let path = request.uri().path();

    if path == ENTER_PATH {
        return enter(shared, &request);
    }

    if path.starts_with(RESERVED) {
        return pages::not_found();
    }

    let Some(session) = session_of(shared, request.headers()) else {
        return pages::signed_out();
    };

    if shared.is_stopped() {
        return pages::stopped();
    }

    if is_frame_navigation(request.method(), request.headers())
        && is_top_frame_navigation(request.headers())
        && let Some(target) = request.uri().path_and_query()
    {
        shared.frame.note(session.owner.as_deref(), target.as_str());
    }

    forward(shared, request, session).await
}
