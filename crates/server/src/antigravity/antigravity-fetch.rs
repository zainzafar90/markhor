use std::path::Path;

use sha2::{Digest, Sha256};
use tokio::io::AsyncWriteExt;
use tokio::sync::watch;
use tokio::time::timeout;

use crate::antigravity::error::{InstallError, Limits};

pub fn is_cancelled(cancel: &watch::Receiver<bool>) -> bool {
    *cancel.borrow()
}

fn client(limits: &Limits) -> Result<reqwest::Client, InstallError> {
    reqwest::Client::builder()
        .connect_timeout(limits.connect)
        .timeout(limits.total)
        .build()
        .map_err(|_| InstallError::Download)
}

async fn next_chunk(
    response: &mut reqwest::Response,
    limits: &Limits,
    cancel: &mut watch::Receiver<bool>,
) -> Result<Option<impl AsRef<[u8]>>, InstallError> {
    tokio::select! {
        _ = cancel.wait_for(|stop| *stop) => Err(InstallError::Cancelled),
        chunk = timeout(limits.stall, response.chunk()) => match chunk {
            Err(_) => Err(InstallError::TimedOut),
            Ok(Err(_)) => Err(InstallError::Download),
            Ok(Ok(chunk)) => Ok(chunk),
        },
    }
}

/* the file is not trusted until the checksum matches */
pub async fn fetch(
    url: &str,
    dest: &Path,
    sha256: &str,
    limits: &Limits,
    cancel: &mut watch::Receiver<bool>,
) -> Result<(), InstallError> {
    let request = client(limits)?.get(url).send();
    let mut response = tokio::select! {
        _ = cancel.wait_for(|stop| *stop) => return Err(InstallError::Cancelled),
        sent = request => sent
            .and_then(reqwest::Response::error_for_status)
            .map_err(|_| InstallError::Download)?,
    };

    if response
        .content_length()
        .is_some_and(|size| size > limits.max_archive)
    {
        return Err(InstallError::TooLarge);
    }

    let mut file = tokio::fs::File::create(dest).await?;
    let mut digest = Sha256::new();
    let mut received = 0_u64;

    while let Some(chunk) = next_chunk(&mut response, limits, cancel).await? {
        let chunk = chunk.as_ref();
        received += chunk.len() as u64;

        if received > limits.max_archive {
            return Err(InstallError::TooLarge);
        }

        digest.update(chunk);
        file.write_all(chunk).await?;
    }

    file.flush().await?;
    file.sync_all().await?;

    match format!("{:x}", digest.finalize()).eq_ignore_ascii_case(sha256) {
        true => Ok(()),
        false => Err(InstallError::ChecksumMismatch),
    }
}
