use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

pub struct Raw {
    pub status: u16,
    pub head: String,
    pub body: String,
}

impl Raw {
    pub fn header(&self, name: &str) -> Option<String> {
        self.head.lines().skip(1).find_map(|line| {
            let (key, value) = line.split_once(':')?;

            key.trim()
                .eq_ignore_ascii_case(name)
                .then(|| value.trim().to_owned())
        })
    }

    pub fn headers(&self, name: &str) -> Vec<String> {
        self.head
            .lines()
            .skip(1)
            .filter_map(|line| line.split_once(':'))
            .filter(|(key, _)| key.trim().eq_ignore_ascii_case(name))
            .map(|(_, value)| value.trim().to_owned())
            .collect()
    }
}

pub fn parse(bytes: &[u8]) -> Raw {
    let text = String::from_utf8_lossy(bytes).into_owned();
    let (head, body) = text.split_once("\r\n\r\n").unwrap_or((&text, ""));
    let status = head
        .split_whitespace()
        .nth(1)
        .and_then(|code| code.parse().ok())
        .unwrap_or(0);

    Raw {
        status,
        head: head.to_owned(),
        body: body.to_owned(),
    }
}

/* one request on a fresh connection, read until the gateway closes it */
pub async fn raw(port: u16, request: &str) -> Raw {
    let mut socket = TcpStream::connect(("127.0.0.1", port)).await.unwrap();
    let mut bytes = Vec::new();

    socket.write_all(request.as_bytes()).await.unwrap();

    let read = tokio::time::timeout(Duration::from_secs(5), socket.read_to_end(&mut bytes)).await;

    read.unwrap().unwrap();
    parse(&bytes)
}

pub fn get(path: &str, cookie: Option<&str>) -> String {
    let cookie = cookie
        .map(|each| format!("cookie: {each}\r\n"))
        .unwrap_or_default();

    format!("GET {path} HTTP/1.1\r\nhost: 100.64.0.9:9\r\n{cookie}connection: close\r\n\r\n")
}

/* true once nothing listens on the port any more */
pub async fn refused(port: u16) -> bool {
    for _ in 0..20 {
        if TcpStream::connect(("127.0.0.1", port)).await.is_err() {
            return true;
        }

        tokio::time::sleep(Duration::from_millis(50)).await;
    }

    false
}
