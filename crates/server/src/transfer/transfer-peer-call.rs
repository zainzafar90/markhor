use std::time::Duration;

use axum::body::Body;
use axum::http::{Method, Request, StatusCode, header};
use serde::de::DeserializeOwned;
use zenro_contract::reply::{ErrorCode, ErrorReply};

use crate::peer::client::PeerClient;
use crate::peer::store::Peer;
use crate::transfer::step_error::StepError;

const ERROR_BODY_LIMIT: usize = 64 * 1024;

/* the hub's side of one peer: its token, explicit deadlines, no retries */
pub struct PeerCall<'a> {
    pub client: &'a PeerClient,
    pub peer: &'a Peer,
}

pub enum Payload {
    Nothing,
    Json(Vec<u8>),
    Bytes(Vec<u8>),
}

impl PeerCall<'_> {
    async fn send(
        &self,
        method: Method,
        path: &str,
        payload: Payload,
        deadline: Duration,
    ) -> Result<axum::http::Response<hyper::body::Incoming>, StepError> {
        let mut builder = Request::builder()
            .method(method)
            .uri(format!("{}/v1/{path}", self.peer.url))
            .header(header::AUTHORIZATION, format!("Bearer {}", self.peer.token));
        let body = match payload {
            Payload::Nothing => Body::empty(),
            Payload::Json(bytes) => {
                builder = builder.header(header::CONTENT_TYPE, "application/json");

                Body::from(bytes)
            }
            Payload::Bytes(bytes) => {
                builder = builder.header(header::CONTENT_TYPE, "application/octet-stream");

                Body::from(bytes)
            }
        };
        let request = builder.body(body).map_err(|error| {
            StepError::Broken(format!("cannot build the peer request: {error}"))
        })?;
        let reply = self
            .client
            .send(request, deadline)
            .await
            .map_err(|failure| StepError::from_failure(&self.peer.name, failure))?;

        match reply.status() {
            status if status.is_success() => Ok(reply),
            status => Err(self.refusal(status, reply, deadline).await),
        }
    }

    async fn refusal(
        &self,
        status: StatusCode,
        reply: axum::http::Response<hyper::body::Incoming>,
        deadline: Duration,
    ) -> StepError {
        let read = axum::body::to_bytes(Body::new(reply.into_body()), ERROR_BODY_LIMIT);
        let bytes = tokio::time::timeout(deadline, read).await;
        let parsed = bytes
            .ok()
            .and_then(Result::ok)
            .and_then(|bytes| serde_json::from_slice::<ErrorReply>(&bytes).ok());

        match parsed {
            Some(error) if error.error == ErrorCode::HubOnly => self.rejected(&format!(
                "does not treat this hub as the hub; {}",
                error.message
            )),
            _ if matches!(status, StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN) => {
                self.rejected("refused the hub's token; mint a new one there")
            }
            Some(error) => StepError::refused(error.error, error.message),
            None => StepError::Broken(format!("{} answered {status}", self.peer.name)),
        }
    }

    fn rejected(&self, what: &str) -> StepError {
        StepError::Refused {
            code: ErrorCode::PeerRejected,
            message: format!("{} {what}", self.peer.name),
        }
    }

    async fn body(
        &self,
        reply: axum::http::Response<hyper::body::Incoming>,
        limit: usize,
        deadline: Duration,
    ) -> Result<Vec<u8>, StepError> {
        let read = axum::body::to_bytes(Body::new(reply.into_body()), limit);

        match tokio::time::timeout(deadline, read).await {
            Err(_) => Err(StepError::NoReply(format!(
                "{} stopped sending its answer",
                self.peer.name
            ))),
            Ok(Err(error)) => Err(StepError::NoReply(format!(
                "{} cut off its answer: {error}",
                self.peer.name
            ))),
            Ok(Ok(bytes)) => Ok(bytes.to_vec()),
        }
    }

    pub async fn json<R: DeserializeOwned>(
        &self,
        method: Method,
        path: &str,
        payload: Payload,
        deadline: Duration,
        limit: usize,
    ) -> Result<R, StepError> {
        let reply = self.send(method, path, payload, deadline).await?;
        let bytes = self.body(reply, limit, deadline).await?;

        serde_json::from_slice(&bytes).map_err(|error| {
            StepError::Broken(format!(
                "{} sent an unreadable answer: {error}",
                self.peer.name
            ))
        })
    }

    pub async fn bytes(
        &self,
        path: &str,
        deadline: Duration,
        limit: usize,
    ) -> Result<Vec<u8>, StepError> {
        let reply = self
            .send(Method::GET, path, Payload::Nothing, deadline)
            .await?;

        self.body(reply, limit, deadline).await
    }

    /* a small OK reply; its content is not used */
    pub async fn ack(
        &self,
        method: Method,
        path: &str,
        payload: Payload,
        deadline: Duration,
    ) -> Result<(), StepError> {
        self.json::<serde_json::Value>(method, path, payload, deadline, ERROR_BODY_LIMIT)
            .await
            .map(|_| ())
    }
}
