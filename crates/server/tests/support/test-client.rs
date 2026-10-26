use std::net::SocketAddr;
use std::time::Duration;

use serde::de::DeserializeOwned;
use serde_json::Value;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

const REQUEST_TIMEOUT: Duration = Duration::from_secs(15);

#[derive(Debug, Clone)]
pub struct HttpReply {
    pub status: u16,
    pub headers: Vec<(String, String)>,
    pub body: String,
}

impl HttpReply {
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(key, _)| key.eq_ignore_ascii_case(name))
            .map(|(_, value)| value.as_str())
    }

    pub fn json<T: DeserializeOwned>(&self) -> T {
        serde_json::from_str(&self.body)
            .unwrap_or_else(|error| panic!("reply {} is not the expected type: {error}", self.body))
    }

    pub fn value(&self) -> Value {
        self.json()
    }
}

#[derive(Debug, Clone)]
/* prefix routes every path, e.g. through a hub */
pub struct Client {
    pub addr: SocketAddr,
    pub token: Option<String>,
    pub prefix: String,
}

impl Client {
    pub async fn get(&self, path: &str) -> HttpReply {
        self.send("GET", path, &[], None).await
    }

    /* for reads that may run to a tool deadline */
    pub async fn get_patient(&self, path: &str) -> HttpReply {
        let raw = self.raw_request("GET", path, &[], None);

        tokio::time::timeout(Duration::from_secs(40), exchange(self.addr, raw))
            .await
            .expect("request timed out")
    }

    /* for writes that may run to a tool deadline */
    pub async fn post_patient(&self, path: &str, body: &Value) -> HttpReply {
        let raw = self.raw_request("POST", path, &[], Some(&body.to_string()));

        tokio::time::timeout(Duration::from_secs(40), exchange(self.addr, raw))
            .await
            .expect("request timed out")
    }

    pub async fn post(&self, path: &str, body: &Value) -> HttpReply {
        self.send("POST", path, &[], Some(&body.to_string())).await
    }

    pub async fn send(
        &self,
        method: &str,
        path: &str,
        headers: &[(&str, &str)],
        body: Option<&str>,
    ) -> HttpReply {
        let raw = self.raw_request(method, path, headers, body);

        tokio::time::timeout(REQUEST_TIMEOUT, exchange(self.addr, raw))
            .await
            .expect("request timed out")
    }

    pub fn raw_request(
        &self,
        method: &str,
        path: &str,
        headers: &[(&str, &str)],
        body: Option<&str>,
    ) -> String {
        let mut raw = format!(
            "{method} {}{path} HTTP/1.1\r\nHost: {}\r\nConnection: close\r\n",
            self.prefix, self.addr
        );

        if let Some(token) = &self.token {
            raw.push_str(&format!("Authorization: Bearer {token}\r\n"));
        }

        for (name, value) in headers {
            raw.push_str(&format!("{name}: {value}\r\n"));
        }

        if let Some(body) = body {
            raw.push_str("Content-Type: application/json\r\n");
            raw.push_str(&format!("Content-Length: {}\r\n\r\n{body}", body.len()));
        } else {
            raw.push_str("\r\n");
        }

        raw
    }
}

async fn exchange(addr: SocketAddr, raw: String) -> HttpReply {
    let mut stream = TcpStream::connect(addr).await.expect("connect");

    stream
        .write_all(raw.as_bytes())
        .await
        .expect("write request");

    let mut bytes = Vec::new();

    stream.read_to_end(&mut bytes).await.expect("read reply");

    parse_reply(&String::from_utf8(bytes).expect("utf8 reply"))
}

pub fn parse_reply(text: &str) -> HttpReply {
    let (head, body) = text.split_once("\r\n\r\n").expect("reply has headers");
    let mut lines = head.split("\r\n");
    let status = lines
        .next()
        .and_then(|line| line.split(' ').nth(1))
        .and_then(|code| code.parse().ok())
        .expect("status line");
    let headers: Vec<(String, String)> = lines
        .filter_map(|line| line.split_once(':'))
        .map(|(name, value)| (name.trim().to_owned(), value.trim().to_owned()))
        .collect();
    let chunked = headers.iter().any(|(name, value)| {
        name.eq_ignore_ascii_case("transfer-encoding") && value.contains("chunked")
    });
    let body = if chunked {
        dechunk(body)
    } else {
        body.to_owned()
    };

    HttpReply {
        status,
        headers,
        body,
    }
}

fn dechunk(mut rest: &str) -> String {
    let mut body = String::new();

    while let Some((size, after)) = rest.split_once("\r\n") {
        let size = usize::from_str_radix(size.trim(), 16).expect("chunk size");

        if size == 0 {
            break;
        }

        body.push_str(&after[..size]);
        rest = &after[size + 2..];
    }

    body
}
