use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use serde_json::json;
use zenro_contract::ids::ConversationId;
use zenro_contract::preview::{PreviewServers, PreviewSlotReply, PreviewTicket};

use crate::support::client::{Client, HttpReply};

/* a tiny HTTP dev server on a free loopback port; prints the port */
pub const DEV_SERVER: &str = r#"
import socket
s = socket.socket()
s.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
s.bind(("127.0.0.1", 0))
s.listen(16)
print(s.getsockname()[1], flush=True)
while True:
    c, _ = s.accept()
    data = b""
    while b"\r\n\r\n" not in data:
        chunk = c.recv(4096)
        if not chunk:
            break
        data += chunk
    body = b"hello from the dev server"
    c.sendall(b"HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: %d\r\nConnection: close\r\n\r\n" % len(body) + body)
    c.close()
"#;

pub struct Dev {
    child: Child,
    pub port: u16,
}

impl Dev {
    /* origin is the ZENRO_ORIGIN the process is started with, if any */
    pub fn start(dir: &Path, origin: Option<&str>) -> Self {
        let file = dir.join("dev-server.py");

        std::fs::write(&file, DEV_SERVER).unwrap();

        let mut command = Command::new("python3");

        command
            .arg(&file)
            .env_remove("ZENRO_ORIGIN")
            .stdout(Stdio::piped());

        if let Some(origin) = origin {
            command.env("ZENRO_ORIGIN", origin);
        }

        let mut child = command.spawn().unwrap();
        let mut line = String::new();

        BufReader::new(child.stdout.take().unwrap())
            .read_line(&mut line)
            .unwrap();

        let port = line.trim().parse().unwrap();

        Self { child, port }
    }
}

impl Drop for Dev {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

pub fn gateway(port: u16) -> Client {
    Client {
        addr: ([127, 0, 0, 1], port).into(),
        token: None,
        prefix: String::new(),
    }
}

pub async fn servers(client: &Client, chat: ConversationId) -> PreviewServers {
    let reply = client
        .get(&format!("/v1/conversations/{chat}/preview/servers"))
        .await;

    assert_eq!(reply.status, 200, "{}", reply.body);

    reply.json()
}

/* polls until the scan lists the port, as the pane would every 2 s */
pub async fn wait_listed(client: &Client, chat: ConversationId, port: u16) -> Duration {
    let started = Instant::now();

    loop {
        if servers(client, chat)
            .await
            .servers
            .iter()
            .any(|each| each.port == port)
        {
            return started.elapsed();
        }

        assert!(
            started.elapsed() < Duration::from_secs(10),
            "port {port} never listed"
        );
        tokio::time::sleep(Duration::from_millis(250)).await;
    }
}

pub async fn open(client: &Client, chat: ConversationId, port: u16, confirmed: bool) -> HttpReply {
    client
        .post(
            &format!("/v1/conversations/{chat}/preview/slots"),
            &json!({ "port": port, "confirmed": confirmed }),
        )
        .await
}

pub async fn ticket(client: &Client, chat: ConversationId, slot: u8) -> HttpReply {
    client
        .send(
            "POST",
            &format!("/v1/conversations/{chat}/preview/slots/{slot}/ticket"),
            &[("Origin", "http://127.0.0.1:5173")],
            Some(&json!({ "path": "/" }).to_string()),
        )
        .await
}

/* open, ticket, enter: the cookie header value for the gateway */
pub async fn sign_in(
    client: &Client,
    chat: ConversationId,
    port: u16,
) -> (PreviewSlotReply, String) {
    let opened = open(client, chat, port, false).await;

    assert_eq!(opened.status, 201, "{}", opened.body);

    let slot: PreviewSlotReply = opened.json();
    let issued: PreviewTicket = ticket(client, chat, slot.slot.slot).await.json();
    let entered = gateway(slot.slot.gateway_port)
        .get(&issued.enter_path)
        .await;
    let cookie = entered
        .header("set-cookie")
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .to_owned();

    (slot, cookie)
}

pub async fn get_with_cookie(port: u16, path: &str, cookie: &str) -> HttpReply {
    gateway(port)
        .send("GET", path, &[("Cookie", cookie)], None)
        .await
}
