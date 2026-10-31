use std::fmt;
use std::net::SocketAddr;
use std::time::Duration;

use markhor_contract::wire_repair::parse_lenient;
use serde_json::Value;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::time::timeout;

use crate::reply::{Dechunker, Framing, parse_head};

const MAX_REPLY: usize = 32 * 1024 * 1024;

#[derive(Debug, Clone)]
pub struct Endpoint {
    pub addr: SocketAddr,
    pub authorization: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HttpError {
    /* the request never left this process */
    Unreachable(String),
    /* the server may have acted on it */
    Unanswered(String),
}

impl fmt::Display for HttpError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unreachable(reason) | Self::Unanswered(reason) => f.write_str(reason),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reply {
    pub status: u16,
    pub body: String,
}

impl Reply {
    pub fn is_success(&self) -> bool {
        (200..300).contains(&self.status)
    }

    pub fn json(&self) -> Result<Value, String> {
        if self.body.trim().is_empty() {
            return Ok(Value::Null);
        }

        parse_lenient(&self.body).map_err(|error| format!("reply is not JSON: {error}"))
    }

    pub fn excerpt(&self) -> String {
        format!("HTTP {} {:.300}", self.status, self.body.trim())
    }
}

impl Endpoint {
    pub fn request_head(&self, method: &str, path: &str, directory: Option<&str>) -> String {
        let mut head = format!(
            "{method} {path} HTTP/1.1\r\nHost: {}\r\nAuthorization: {}\r\nConnection: close\r\n",
            self.addr, self.authorization
        );

        if let Some(directory) = directory {
            head.push_str(&format!(
                "x-opencode-directory: {}\r\n",
                encode_directory(directory)
            ));
        }

        head
    }

    pub async fn call(
        &self,
        method: &str,
        path: &str,
        directory: Option<&str>,
        body: Option<&Value>,
        limit: Duration,
    ) -> Result<Reply, HttpError> {
        let body = body.map(Value::to_string).unwrap_or_default();
        let mut raw = self.request_head(method, path, directory);

        if method != "GET" {
            raw.push_str("Content-Type: application/json\r\n");
            raw.push_str(&format!("Content-Length: {}\r\n", body.len()));
        }

        raw.push_str("\r\n");
        raw.push_str(&body);

        let mut stream = match timeout(limit, TcpStream::connect(self.addr)).await {
            Ok(Ok(stream)) => stream,
            Ok(Err(error)) => return Err(HttpError::Unreachable(format!("{path}: {error}"))),
            Err(_) => return Err(HttpError::Unreachable(format!("{path}: connect timed out"))),
        };

        match timeout(limit, exchange(&mut stream, raw.as_bytes())).await {
            Ok(result) => {
                result.map_err(|reason| HttpError::Unanswered(format!("{path}: {reason}")))
            }
            Err(_) => Err(HttpError::Unanswered(format!(
                "{method} {path}: no reply within {limit:?}"
            ))),
        }
    }
}

async fn exchange(stream: &mut TcpStream, raw: &[u8]) -> Result<Reply, String> {
    stream
        .write_all(raw)
        .await
        .map_err(|error| error.to_string())?;

    let mut bytes = Vec::new();
    let mut buffer = [0u8; 16 * 1024];

    loop {
        let read = stream
            .read(&mut buffer)
            .await
            .map_err(|error| error.to_string())?;

        bytes.extend_from_slice(&buffer[..read]);

        if bytes.len() > MAX_REPLY {
            return Err(format!("reply exceeds {MAX_REPLY} bytes"));
        }

        if let Some(reply) = complete_reply(&bytes, read == 0)? {
            return Ok(reply);
        }

        if read == 0 {
            return Err("connection closed mid-reply".to_owned());
        }
    }
}

/* servers may ignore Connection: close */
fn complete_reply(bytes: &[u8], closed: bool) -> Result<Option<Reply>, String> {
    let Some(head) = parse_head(bytes)? else {
        return Ok(None);
    };

    let body = &bytes[head.body_start..];

    let body = match head.framing {
        Framing::Length(length) if body.len() >= length => body[..length].to_vec(),
        Framing::Length(_) => return Ok(None),
        Framing::Chunked => {
            let mut chunks = Dechunker::default();
            let decoded = chunks.push(body)?;

            if !chunks.done {
                return Ok(None);
            }

            decoded
        }
        Framing::UntilClose if closed => body.to_vec(),
        Framing::UntilClose => return Ok(None),
    };

    let body = String::from_utf8(body).map_err(|_| "reply body is not UTF-8")?;

    Ok(Some(Reply {
        status: head.status,
        body,
    }))
}

/* the official SDK percent-encodes this header */
pub fn encode_directory(directory: &str) -> String {
    let mut encoded = String::with_capacity(directory.len());

    for byte in directory.bytes() {
        if byte.is_ascii_alphanumeric() || b"-_.~/".contains(&byte) {
            encoded.push(char::from(byte));
        } else {
            encoded.push_str(&format!("%{byte:02X}"));
        }
    }

    encoded
}

#[cfg(test)]
#[path = "http-tests.rs"]
mod tests;
