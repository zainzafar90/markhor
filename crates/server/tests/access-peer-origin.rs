#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::time::Duration;

use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpStream;

use support::binary::{markhor_exit, spawn_markhor_with};
use support::client::{Client, HttpReply};

const PEER: &str = "https://mac.tail1234.ts.net";
const DEV: &str = "http://localhost:5173";

async fn preflight(client: &Client, origin: &str, path: &str) -> HttpReply {
    let headers = [
        ("Origin", origin),
        ("Access-Control-Request-Method", "GET"),
        ("Access-Control-Request-Headers", "authorization"),
    ];

    client.send("OPTIONS", path, &headers, None).await
}

/* the stream never ends; read headers only */
async fn event_stream_allow_origin(client: &Client, origin: &str) -> Option<String> {
    let mut stream = TcpStream::connect(client.addr).await.unwrap();
    let raw = client.raw_request("GET", "/v1/events?after=0", &[("Origin", origin)], None);

    stream.write_all(raw.as_bytes()).await.unwrap();

    let mut reader = BufReader::new(stream);
    let mut allow = None;

    loop {
        let mut line = String::new();
        let read = reader.read_line(&mut line);

        tokio::time::timeout(Duration::from_secs(10), read)
            .await
            .unwrap()
            .unwrap();

        if line == "\r\n" {
            return allow;
        }

        if let Some((name, value)) = line.split_once(':')
            && name.eq_ignore_ascii_case("access-control-allow-origin")
        {
            allow = Some(value.trim().to_owned());
        }
    }
}

#[tokio::test]
async fn a_peer_origin_reaches_the_api_and_event_stream_with_its_token() {
    let dir = tempfile::tempdir().unwrap();
    let args = [
        "--harness",
        "fake",
        "--peer-origin",
        PEER,
        "--dev-origin",
        DEV,
    ];
    let server = spawn_markhor_with(dir.path(), &args, &[]).await;
    let client = &server.client;

    for path in ["/v1/environment", "/v1/events?after=0"] {
        let allowed = preflight(client, PEER, path).await;

        assert_eq!(allowed.header("access-control-allow-origin"), Some(PEER));
    }

    let dev = preflight(client, DEV, "/v1/environment").await;

    assert_eq!(dev.header("access-control-allow-origin"), Some(DEV));

    let read = client
        .send("GET", "/v1/environment", &[("Origin", PEER)], None)
        .await;

    assert_eq!(read.status, 200);
    assert_eq!(read.header("access-control-allow-origin"), Some(PEER));
    assert_eq!(
        event_stream_allow_origin(client, PEER).await.as_deref(),
        Some(PEER)
    );
}

#[tokio::test]
async fn origins_not_listed_get_no_cors_grant() {
    let dir = tempfile::tempdir().unwrap();
    let args = ["--harness", "fake", "--peer-origin", PEER];
    let server = spawn_markhor_with(dir.path(), &args, &[]).await;
    let client = &server.client;

    for other in [
        "http://mac.tail1234.ts.net",
        "https://mac.tail1234.ts.net:8443",
        "https://evil.tail1234.ts.net",
        "https://mac.tail1234.ts.net.evil.example",
    ] {
        let denied = preflight(client, other, "/v1/environment").await;

        assert_eq!(
            denied.header("access-control-allow-origin"),
            None,
            "{other}"
        );
        assert_eq!(
            event_stream_allow_origin(client, other).await,
            None,
            "{other}"
        );
    }

    let anonymous = Client {
        token: None,
        ..server.client.clone()
    };
    let reply = anonymous
        .send("GET", "/v1/environment", &[("Origin", PEER)], None)
        .await;

    assert_eq!(reply.status, 401, "the origin is not a credential");
}

#[tokio::test]
async fn malformed_peer_origins_refuse_to_start() {
    let dir = tempfile::tempdir().unwrap();

    for bad in [
        "https://mac.ts.net/",
        "https://*.ts.net",
        "*",
        "ftp://mac.ts.net",
        "https://MAC.ts.net",
        "https://mac.ts.net:443",
    ] {
        let args = ["--harness", "fake", "--peer-origin", bad];
        let (status, stderr) = markhor_exit(dir.path(), &args).await;

        assert!(!status.success(), "{bad}");
        assert!(stderr.contains("--peer-origin"), "{bad}: {stderr}");
    }
}
