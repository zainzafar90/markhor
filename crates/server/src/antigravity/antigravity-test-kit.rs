use std::io::Write;
use std::path::Path;
use std::time::Duration;

use sha2::{Digest, Sha256};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::sync::watch;

use crate::antigravity::pin::Pin;

pub const ENTRY: &str = "agy_acp_server.par";
pub const HARNESS: &str = "localharness_external";

/* a local archive: no network, no Google */
pub fn zip_of(files: &[(&str, &[u8])]) -> Vec<u8> {
    let mut writer = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let options =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);

    for (name, body) in files {
        writer.start_file(*name, options).unwrap();
        writer.write_all(body).unwrap();
    }

    writer.finish().unwrap().into_inner()
}

pub fn sha256_of(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

pub fn pin_for(url: &str, archive: &[u8], version: &str) -> Pin {
    Pin {
        version: version.to_owned(),
        url: url.to_owned(),
        entry: ENTRY.to_owned(),
        harness: HARNESS.to_owned(),
        sha256: sha256_of(archive),
    }
}

#[derive(Clone)]
pub enum Reply {
    Whole(Vec<u8>),
    /* promises more bytes than sent, then hangs up */
    Truncated(Vec<u8>),
    /* sends half, then goes silent */
    Stalls(Vec<u8>),
}

async fn answer(mut socket: tokio::net::TcpStream, reply: Reply) {
    let mut head = [0_u8; 2048];

    if socket.read(&mut head).await.is_err() {
        return;
    }

    let (body, claimed, silent) = match reply {
        Reply::Whole(body) => (body.clone(), body.len(), false),
        Reply::Truncated(body) => (body[..body.len() / 2].to_vec(), body.len(), false),
        Reply::Stalls(body) => (body[..body.len() / 2].to_vec(), body.len(), true),
    };
    let header =
        format!("HTTP/1.1 200 OK\r\nContent-Length: {claimed}\r\nConnection: close\r\n\r\n");

    let _ = socket.write_all(header.as_bytes()).await;
    let _ = socket.write_all(&body).await;
    let _ = socket.flush().await;

    if silent {
        tokio::time::sleep(Duration::from_secs(60)).await;
    }
}

pub async fn serve(reply: Reply) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();

    tokio::spawn(async move {
        while let Ok((socket, _)) = listener.accept().await {
            tokio::spawn(answer(socket, reply.clone()));
        }
    });

    format!("http://{address}/agy.zip")
}

pub fn live() -> (watch::Sender<bool>, watch::Receiver<bool>) {
    watch::channel(false)
}

pub fn archive(entry_body: &str) -> Vec<u8> {
    zip_of(&[
        (ENTRY, entry_body.as_bytes()),
        (HARNESS, b"harness"),
        ("lib/helper", b"help"),
    ])
}

pub fn names(root: &Path) -> Vec<String> {
    let mut found: Vec<String> = std::fs::read_dir(root)
        .unwrap()
        .map(|item| item.unwrap().file_name().to_string_lossy().into_owned())
        .collect();

    found.sort();

    found
}
