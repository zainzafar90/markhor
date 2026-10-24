//! In-process loopback server plus a raw HTTP/1.1 client, so tests exercise
//! the real socket boundary and can drop a connection before the reply.

use std::net::SocketAddr;

use axum::Router;
use serde_json::Value;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::sync::oneshot;
use tokio::task::JoinHandle;
use zenro_intake::Store;
use zenro_intake::http::{AppState, Auth, bind_loopback, serve};

// Test-only principals; not credentials for any real service.
pub const MAC_TOKEN: &str = "test-mac-token-0123456789abcdef0123456789";
pub const PHONE_TOKEN: &str = "test-phone-token-0123456789abcdef012345678";
pub const ORIGIN: &str = "http://127.0.0.1:5173";

pub struct TestServer {
    pub addr: SocketAddr,
    stop: oneshot::Sender<()>,
    task: JoinHandle<std::io::Result<()>>,
}

pub fn test_state(store: Store) -> AppState {
    let auth = Auth::new([("mac", MAC_TOKEN), ("phone", PHONE_TOKEN)]).unwrap();
    AppState::new(store, auth, vec![ORIGIN.into()])
}

impl TestServer {
    pub async fn start(store: Store) -> Self {
        let listener = bind_loopback("127.0.0.1:0".parse().unwrap()).await.unwrap();
        let addr = listener.local_addr().unwrap();
        let (stop, stopped) = oneshot::channel::<()>();
        let task = tokio::spawn(serve(listener, test_state(store), async move {
            let _ = stopped.await;
        }));
        Self { addr, stop, task }
    }

    /// Serves a test-composed router (production router plus test-only
    /// layers) on loopback; production code gains no test configuration.
    pub async fn start_router(app: Router) -> Self {
        let listener = bind_loopback("127.0.0.1:0".parse().unwrap()).await.unwrap();
        let addr = listener.local_addr().unwrap();
        let (stop, stopped) = oneshot::channel::<()>();
        let task = tokio::spawn(async move {
            axum::serve(listener, app)
                .with_graceful_shutdown(async move {
                    let _ = stopped.await;
                })
                .await
        });
        Self { addr, stop, task }
    }

    /// Graceful shutdown; tests never leave a listener behind.
    pub async fn stop(self) {
        let _ = self.stop.send(());
        self.task.await.unwrap().unwrap();
    }
}

pub struct Req<'a> {
    pub method: &'a str,
    pub path: String,
    pub token: Option<&'a str>,
    pub origin: Option<&'a str>,
    pub content_type: &'a str,
    pub body: Vec<u8>,
    /// Extra request headers, e.g. `Access-Control-Request-Method`.
    pub headers: Vec<(&'a str, &'a str)>,
}

impl<'a> Req<'a> {
    pub fn post(path: impl Into<String>, token: &'a str, body: &Value) -> Self {
        Self {
            method: "POST",
            path: path.into(),
            token: Some(token),
            origin: None,
            content_type: "application/json",
            body: body.to_string().into_bytes(),
            headers: Vec::new(),
        }
    }

    pub fn get(path: impl Into<String>, token: &'a str) -> Self {
        Self {
            method: "GET",
            body: Vec::new(),
            ..Self::post(path, token, &Value::Null)
        }
    }

    fn encode(&self) -> Vec<u8> {
        let mut head = format!(
            "{} {} HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\nContent-Length: {}\r\n",
            self.method,
            self.path,
            self.body.len()
        );
        if self.method == "POST" {
            head.push_str(&format!("Content-Type: {}\r\n", self.content_type));
        }
        if let Some(t) = self.token {
            head.push_str(&format!("Authorization: Bearer {t}\r\n"));
        }
        if let Some(o) = self.origin {
            head.push_str(&format!("Origin: {o}\r\n"));
        }
        for (name, value) in &self.headers {
            head.push_str(&format!("{name}: {value}\r\n"));
        }
        head.push_str("\r\n");
        let mut bytes = head.into_bytes();
        bytes.extend_from_slice(&self.body);
        bytes
    }
}

pub async fn send(addr: SocketAddr, req: &Req<'_>) -> (u16, Value) {
    let reply = send_full(addr, req).await;
    (reply.status, reply.body)
}

/// Full reply, including response headers (names lowercased).
pub struct Reply {
    pub status: u16,
    pub headers: Vec<(String, String)>,
    pub body: Value,
}

impl Reply {
    pub fn header_values(&self, name: &str) -> Vec<&str> {
        self.headers
            .iter()
            .filter(|(n, _)| n == name)
            .map(|(_, v)| v.as_str())
            .collect()
    }
}

pub async fn send_full(addr: SocketAddr, req: &Req<'_>) -> Reply {
    let mut stream = TcpStream::connect(addr).await.unwrap();
    stream.write_all(&req.encode()).await.unwrap();
    let mut raw = Vec::new();
    stream.read_to_end(&mut raw).await.unwrap();
    let text = String::from_utf8_lossy(&raw);
    let status = text.split_whitespace().nth(1).unwrap().parse().unwrap();
    let (head, body) = text.split_once("\r\n\r\n").unwrap_or((text.as_ref(), ""));
    let headers = head
        .lines()
        .skip(1)
        .filter_map(|line| line.split_once(':'))
        .map(|(n, v)| (n.trim().to_ascii_lowercase(), v.trim().to_owned()))
        .collect();
    let body = serde_json::from_str(body).unwrap_or(Value::String(body.into()));
    Reply {
        status,
        headers,
        body,
    }
}

/// Writes a full request then closes without reading: the reply is lost.
pub async fn send_and_drop(addr: SocketAddr, req: &Req<'_>) {
    let mut stream = TcpStream::connect(addr).await.unwrap();
    stream.write_all(&req.encode()).await.unwrap();
    drop(stream);
}

pub fn commands_path(conversation: &str) -> String {
    format!("/v1/conversations/{conversation}/commands")
}
