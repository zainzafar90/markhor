use std::net::SocketAddr;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::watch;
use zenro_contract::ids::ConversationId;
use zenro_contract::preview::PreviewSlot;

use crate::preview::access::Grant;
use crate::preview::listener_check::{Reader, system_reader};
use crate::preview::registry::Previews;
use crate::preview::scan::Found;
use crate::preview::slot::Limits;
use crate::preview::test_raw::raw;

pub enum Reply {
    Bytes(Vec<u8>),
    /* sends these bytes, then keeps the connection open */
    Hold(Vec<u8>),
    /* never answers; counts every byte it is sent */
    Count(Arc<AtomicUsize>),
    EchoUpgrade,
}

pub struct Upstream {
    pub addr: SocketAddr,
    pub seen: Arc<Mutex<Vec<String>>>,
    pub task: tokio::task::JoinHandle<()>,
}

pub fn ok(headers: &str, body: &str) -> Reply {
    let head = format!(
        "HTTP/1.1 200 OK\r\ncontent-length: {}\r\nconnection: close\r\n{headers}\r\n",
        body.len()
    );

    Reply::Bytes(format!("{head}{body}").into_bytes())
}

async fn read_head(socket: &mut TcpStream) -> Option<String> {
    let mut data = Vec::new();
    let mut chunk = [0; 4096];

    while !data.windows(4).any(|window| window == b"\r\n\r\n") {
        let count = socket.read(&mut chunk).await.ok()?;

        if count == 0 {
            return None;
        }

        data.extend_from_slice(&chunk[..count]);
    }

    Some(String::from_utf8_lossy(&data).into_owned())
}

impl Upstream {
    pub async fn start(handler: impl Fn(&str) -> Reply + Send + Sync + 'static) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let seen = Arc::new(Mutex::new(Vec::new()));
        let log = seen.clone();
        let handler = Arc::new(handler);
        let port = addr.port().to_string();
        let task = tokio::spawn(async move {
            loop {
                let Ok((mut socket, _)) = listener.accept().await else {
                    return;
                };
                let (log, handler, port) = (log.clone(), handler.clone(), port.clone());

                tokio::spawn(async move {
                    let Some(head) = read_head(&mut socket).await else {
                        return;
                    };

                    log.lock().unwrap().push(head.clone());

                    match handler(&head) {
                        Reply::Bytes(bytes) => {
                            let text = String::from_utf8_lossy(&bytes).replace("{PORT}", &port);

                            let _ = socket.write_all(text.as_bytes()).await;
                            tokio::time::sleep(Duration::from_millis(50)).await;
                        }
                        Reply::Hold(bytes) => {
                            let _ = socket.write_all(&bytes).await;
                            tokio::time::sleep(Duration::from_secs(30)).await;
                        }
                        Reply::Count(total) => {
                            let mut chunk = [0; 1024];

                            while let Ok(count) = socket.read(&mut chunk).await {
                                total.fetch_add(count, Ordering::SeqCst);

                                if count == 0 {
                                    return;
                                }
                            }
                        }
                        Reply::EchoUpgrade => echo(&mut socket).await,
                    }
                });
            }
        });

        Self { addr, seen, task }
    }

    pub fn heads(&self) -> Vec<String> {
        self.seen.lock().unwrap().clone()
    }
}

async fn echo(socket: &mut TcpStream) {
    let reply = "HTTP/1.1 101 Switching Protocols\r\nupgrade: websocket\r\nconnection: Upgrade\r\n\
                 sec-websocket-accept: abc\r\n\r\n";
    let mut chunk = [0; 1024];

    if socket.write_all(reply.as_bytes()).await.is_err() {
        return;
    }

    while let Ok(count) = socket.read(&mut chunk).await {
        if count == 0 || socket.write_all(&chunk[..count]).await.is_err() {
            return;
        }
    }
}

pub fn found(upstream: &Upstream, pid: u32) -> Found {
    Found {
        addr: upstream.addr,
        pid,
        label: "web",
    }
}

pub struct Rig {
    pub previews: Previews,
    pub chat: ConversationId,
    pub dir: tempfile::TempDir,
    pub stop: watch::Sender<bool>,
}

impl Rig {
    pub fn with(limits: Limits) -> Self {
        Self::reading(limits, system_reader)
    }

    pub fn reading(limits: Limits, reader: Reader) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let (stop, shutdown) = watch::channel(false);
        let host = Some("127.0.0.1".parse().unwrap());
        let previews = Previews::reading(host, dir.path().to_path_buf(), limits, shutdown, reader);

        Self {
            previews,
            chat: ConversationId::new_v7(),
            dir,
            stop,
        }
    }

    pub fn new() -> Self {
        Self::with(Limits::default())
    }

    pub async fn open(&self, upstream: &Upstream) -> PreviewSlot {
        let found = Found {
            addr: upstream.addr,
            pid: std::process::id(),
            label: "web",
        };

        self.previews.open(self.chat, found).await.unwrap().slot
    }

    pub async fn sign_in(&self, slot: &PreviewSlot, owner: Option<&str>, path: &str) -> String {
        let grant = Grant {
            owner: owner.map(str::to_owned),
            path: path.to_owned(),
            ui_origin: Some("http://100.64.0.9:7420".to_owned()),
        };
        let issued = self
            .previews
            .ticket(self.chat, slot.slot, grant)
            .await
            .unwrap();
        let request = format!(
            "GET /__zenro/enter?ticket={} HTTP/1.1\r\nhost: 127.0.0.1\r\nconnection: close\r\n\r\n",
            issued.ticket
        );
        let entered = raw(slot.gateway_port, &request).await;
        let cookie = entered.header("set-cookie").unwrap();

        cookie.split(';').next().unwrap().to_owned()
    }
}
