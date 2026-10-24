//! Fault proxy in front of the real router. Normal requests pass through.
//! The armed one-shot mode applies to the next command POST only, so a
//! reply can be lost after a real commit, delayed, or never forwarded.

use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Request, Response, StatusCode};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use tokio::net::{TcpListener, TcpStream};
use tower::ServiceExt;

use crate::faults::{Entry, Faults, Mode};
use crate::wire::{RawRequest, read_request, to_request, write_response};

pub const SLOW_REPLY: Duration = Duration::from_secs(4);
/// Longer than the web client's 12 s timeout, so the browser gives up first.
pub const STALL: Duration = Duration::from_secs(20);

pub async fn run(listener: TcpListener, app: Router, faults: Arc<Faults>) {
    loop {
        let Ok((stream, _)) = listener.accept().await else {
            continue;
        };
        let (app, faults) = (app.clone(), faults.clone());
        tokio::spawn(async move {
            let _ = handle(stream, app, faults).await;
        });
    }
}

async fn handle(mut stream: TcpStream, app: Router, faults: Arc<Faults>) -> std::io::Result<()> {
    let raw = read_request(&mut stream).await?;
    if faults.link_down() {
        // Simulated transport loss for every proxied request (reads,
        // preflights, sends), checked before any one-shot mode is consumed.
        let mut entry = Entry::new(Mode::Pass, &raw.method, &raw.path, command_id(&raw));
        entry.delivery = "SIMULATED DISCONNECT: closed unanswered, nothing forwarded".into();
        faults.record(entry);
        return Ok(());
    }
    let is_send = raw.method == "POST"
        && raw.path.starts_with("/v1/conversations/")
        && raw.path.ends_with("/commands");
    let mode = if is_send { faults.take() } else { Mode::Pass };
    let mut entry = Entry::new(mode, &raw.method, &raw.path, command_id(&raw));

    if mode == Mode::DropBeforeForward {
        entry.delivery = "closed before forwarding; nothing reached the server".into();
        faults.record(entry);
        return Ok(());
    }
    if mode == Mode::Conflict {
        entry.note = Some(inject_conflict(&app, &raw).await);
    }
    let racer =
        (mode == Mode::RacePhone).then(|| tokio::spawn(phone_send(app.clone(), raw.path.clone())));

    let response = call(&app, to_request(&raw)?).await;
    let (parts, body) = response.into_parts();
    let bytes = to_bytes(body, usize::MAX).await.unwrap_or_default();
    summarize(&mut entry, parts.status, &bytes);
    if let Some(task) = racer {
        entry.note = Some(
            task.await
                .unwrap_or_else(|e| format!("phone send failed: {e}")),
        );
    }

    match mode {
        Mode::DropAfterCommit => {
            // Only a 2xx carrying a receipt proves a commit. Other statuses are
            // dropped too, with no successful receipt observed (a 409 may still
            // refer to an existing intent).
            let committed = parts.status.is_success() && entry.queue_position.is_some();
            entry.delivery = if committed {
                "reply dropped AFTER COMMIT (2xx receipt stored)".into()
            } else {
                format!(
                    "reply dropped; server answered {}: no successful receipt observed",
                    parts.status.as_u16()
                )
            };
            faults.record(entry);
            return Ok(());
        }
        Mode::StallThenDrop => {
            tokio::time::sleep(STALL).await;
            entry.delivery = format!("held {} s, then closed without a reply", STALL.as_secs());
            faults.record(entry);
            return Ok(());
        }
        Mode::SlowReply => {
            tokio::time::sleep(SLOW_REPLY).await;
            entry.delivery = format!("delivered after {} s", SLOW_REPLY.as_secs());
        }
        _ => {}
    }
    faults.record(entry);
    write_response(&mut stream, &parts, &bytes).await
}

async fn call(app: &Router, request: Request<Body>) -> Response<Body> {
    match app.clone().oneshot(request).await {
        Ok(response) => response,
        Err(never) => match never {},
    }
}

fn command_id(raw: &RawRequest) -> Option<String> {
    if let Some(id) = raw.path.strip_prefix("/v1/commands/") {
        return Some(id.to_owned());
    }
    let body: Value = serde_json::from_slice(&raw.body).ok()?;
    body.get("command_id")?.as_str().map(str::to_owned)
}

fn summarize(entry: &mut Entry, status: StatusCode, bytes: &[u8]) {
    entry.upstream_status = Some(status.as_u16());
    let Ok(body) = serde_json::from_slice::<Value>(bytes) else {
        return;
    };
    entry.replayed = body.get("replayed").and_then(Value::as_bool);
    entry.queue_position = body["receipt"]["queue_position"].as_i64();
    if entry.command_id.is_none() {
        entry.command_id = body["receipt"]["command_id"].as_str().map(str::to_owned);
    }
    // serde_json's Map is ordered by key, so equal receipts hash equally.
    if let Some(receipt) = body.get("receipt").filter(|r| r.is_object())
        && let Ok(canonical) = serde_json::to_vec(receipt)
    {
        let digest = Sha256::digest(&canonical);
        entry.receipt_sha256 = Some(digest.iter().map(|b| format!("{b:02x}")).collect());
    }
}

fn post(path: &str, body: &Value) -> Request<Body> {
    let mut request = Request::new(Body::from(body.to_string()));
    *request.method_mut() = axum::http::Method::POST;
    *request.uri_mut() = path.parse().unwrap_or_default();
    let headers = request.headers_mut();
    let bearer = format!("Bearer {}", crate::PHONE_TOKEN);
    if let Ok(value) = bearer.parse() {
        headers.insert("authorization", value);
    }
    headers.insert(
        "content-type",
        axum::http::HeaderValue::from_static("application/json"),
    );
    request
}

/// Stores a different payload under the same command ID first (as the phone
/// principal), so the browser's own send then meets a real 409.
async fn inject_conflict(app: &Router, raw: &RawRequest) -> String {
    let Ok(mut body) = serde_json::from_slice::<Value>(&raw.body) else {
        return "conflict not injected: unreadable request body".into();
    };
    let text = body["text"].as_str().unwrap_or_default().to_owned();
    body["text"] = Value::String(format!("{text} [fixture: conflicting copy]"));
    let status = call(app, post(&raw.path, &body)).await.status();
    format!("a different payload was stored first under the same ID (HTTP {status})")
}

/// A distinct real command from the phone principal, at the same moment.
pub async fn phone_send(app: Router, path: String) -> String {
    let millis = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis();
    let id = format!("fixture-phone-{millis}");
    let body = json!({
        "command_id": id,
        "kind": "queue_next",
        "text": "Synthetic message from the fixture phone principal",
    });
    let response = call(&app, post(&path, &body)).await;
    let status = response.status();
    let bytes = to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap_or_default();
    let position = serde_json::from_slice::<Value>(&bytes)
        .ok()
        .and_then(|v| v["receipt"]["queue_position"].as_i64());
    match position {
        Some(p) => format!("phone sent {id}: HTTP {status}, queue position {p}"),
        None => format!("phone sent {id}: HTTP {status}"),
    }
}
