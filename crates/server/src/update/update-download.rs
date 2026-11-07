use std::path::Path;
use std::time::Duration;

use reqwest::header::USER_AGENT;
use sha2::{Digest, Sha256};
use tokio::io::AsyncWriteExt;
use tokio::time::timeout;

use crate::update::source::user_agent;

const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
/* no bytes this long: the link is dead */
const STALL: Duration = Duration::from_secs(60);
const TOTAL: Duration = Duration::from_secs(20 * 60);
const MAX_PACKAGE: u64 = 1024 * 1024 * 1024;
const MAX_CHECKSUM_FILE: u64 = 4096;

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum DownloadError {
    #[error("download failed")]
    Network,
    #[error("download timed out")]
    TimedOut,
    #[error("download is larger than the limit")]
    TooLarge,
    #[error("download does not match its checksum")]
    Checksum,
    #[error("cannot write the download")]
    Disk,
}

impl From<std::io::Error> for DownloadError {
    fn from(_: std::io::Error) -> Self {
        Self::Disk
    }
}

pub fn client() -> Result<reqwest::Client, reqwest::Error> {
    reqwest::Client::builder()
        .connect_timeout(CONNECT_TIMEOUT)
        .build()
}

fn network(error: &reqwest::Error) -> DownloadError {
    match error.is_timeout() {
        true => DownloadError::TimedOut,
        false => DownloadError::Network,
    }
}

async fn next_chunk(
    response: &mut reqwest::Response,
) -> Result<Option<impl AsRef<[u8]>>, DownloadError> {
    match timeout(STALL, response.chunk()).await {
        Err(_) => Err(DownloadError::TimedOut),
        Ok(Err(error)) => Err(network(&error)),
        Ok(Ok(chunk)) => Ok(chunk),
    }
}

pub async fn read_capped(
    mut response: reqwest::Response,
    max: u64,
) -> Result<Vec<u8>, DownloadError> {
    if response.content_length().is_some_and(|size| size > max) {
        return Err(DownloadError::TooLarge);
    }

    let mut body = Vec::new();

    while let Some(chunk) = next_chunk(&mut response).await? {
        body.extend_from_slice(chunk.as_ref());

        if body.len() as u64 > max {
            return Err(DownloadError::TooLarge);
        }
    }

    Ok(body)
}

async fn get(url: &str, current: &str) -> Result<reqwest::Response, DownloadError> {
    let client = client().map_err(|_| DownloadError::Network)?;

    client
        .get(url)
        .header(USER_AGENT, user_agent(current))
        .timeout(TOTAL)
        .send()
        .await
        .and_then(reqwest::Response::error_for_status)
        .map_err(|error| network(&error))
}

pub async fn fetch_checksum_file(url: &str, current: &str) -> Result<String, DownloadError> {
    let body = read_capped(get(url, current).await?, MAX_CHECKSUM_FILE).await?;

    String::from_utf8(body).map_err(|_| DownloadError::Checksum)
}

/* file untrusted until the digest matches */
pub async fn download_verified(
    url: &str,
    current: &str,
    dest: &Path,
    sha256: &str,
) -> Result<(), DownloadError> {
    let mut response = get(url, current).await?;

    if response
        .content_length()
        .is_some_and(|size| size > MAX_PACKAGE)
    {
        return Err(DownloadError::TooLarge);
    }

    let mut file = tokio::fs::File::create(dest).await?;
    let mut digest = Sha256::new();
    let mut received = 0_u64;

    while let Some(chunk) = next_chunk(&mut response).await? {
        let chunk = chunk.as_ref();

        received += chunk.len() as u64;

        if received > MAX_PACKAGE {
            return Err(DownloadError::TooLarge);
        }

        digest.update(chunk);
        file.write_all(chunk).await?;
    }

    file.flush().await?;
    file.sync_all().await?;

    match format!("{:x}", digest.finalize()) == sha256 {
        true => Ok(()),
        false => Err(DownloadError::Checksum),
    }
}
