use std::time::Duration;

use serde_json::Value;
use tokio::time::timeout;

use crate::acp_io::{Conn, Recv};
use crate::acp_permission::cancelled;
use crate::acp_wire::{AUTH_REQUIRED, Incoming, METHOD_NOT_FOUND, RpcError};

#[derive(Debug, PartialEq)]
pub enum CallError {
    Rpc(RpcError),
    TimedOut,
    Closed(Option<String>),
}

impl CallError {
    pub fn is_auth_required(&self) -> bool {
        let Self::Rpc(error) = self else {
            return false;
        };

        let message = error.message.to_ascii_lowercase();

        error.code == AUTH_REQUIRED
            || message.contains("authentication required")
            || message.contains("auth_required")
            || message.contains("not authenticated")
    }
}

pub fn refuse_request(conn: &Conn, id: &Value, method: &str) {
    match method {
        "session/request_permission" => conn.reply(id, &cancelled()),
        _ => conn.reply_error(id, METHOD_NOT_FOUND, "method not found"),
    }
}

/* Some: this message ends the wait */
pub fn settle(
    conn: &mut Conn,
    id: u64,
    received: Recv,
    aside: &mut impl FnMut(&str, &Value),
) -> Option<Result<Value, CallError>> {
    match received {
        Recv::Closed(reason) => Some(Err(CallError::Closed(reason))),
        Recv::Msg(Incoming::Response { id: got, result }) if got == id => {
            Some(result.map_err(CallError::Rpc))
        }
        Recv::Msg(Incoming::Response { id: other, .. }) => {
            tracing::debug!(other, "response to a call nobody waits for");

            None
        }
        Recv::Msg(Incoming::Request {
            id: asked, method, ..
        }) => {
            refuse_request(conn, &asked, &method);

            None
        }
        Recv::Msg(Incoming::Notification { method, params }) => {
            conn.watch.note(&method, &params);
            aside(&method, &params);

            None
        }
    }
}

pub async fn await_response(
    conn: &mut Conn,
    id: u64,
    within: Duration,
    mut aside: impl FnMut(&str, &Value),
) -> Result<Value, CallError> {
    let waiting = async {
        loop {
            let received = conn.recv().await;

            if let Some(done) = settle(conn, id, received, &mut aside) {
                return done;
            }
        }
    };

    timeout(within, waiting)
        .await
        .unwrap_or(Err(CallError::TimedOut))
}

#[cfg(test)]
#[path = "acp-call-tests.rs"]
mod tests;
