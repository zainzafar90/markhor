use std::io::Read;
use std::path::PathBuf;

use sha2::{Digest, Sha256};

use markhor_contract::transfer_manifest::MovedAttachment;

use crate::op_error::OpError;
use crate::server_app::App;

/* lowercase hex, 64 characters */
pub fn validate_sha256(text: &str) -> Result<(), OpError> {
    let hex = |byte: u8| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte);

    match text.len() == 64 && text.bytes().all(hex) {
        true => Ok(()),
        false => Err(OpError::invalid("a file hash is not a sha-256")),
    }
}

pub fn sha256_bytes(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

pub async fn sha256_file(path: PathBuf) -> Result<String, OpError> {
    tokio::task::spawn_blocking(move || {
        let mut file = std::fs::File::open(&path)
            .map_err(|error| OpError::Persistence(format!("transfer file: {error}")))?;
        let mut hasher = Sha256::new();
        let mut buffer = vec![0_u8; 64 * 1024];

        loop {
            let read = file
                .read(&mut buffer)
                .map_err(|error| OpError::Persistence(format!("transfer file: {error}")))?;

            if read == 0 {
                return Ok(format!("{:x}", hasher.finalize()));
            }

            hasher.update(&buffer[..read]);
        }
    })
    .await
    .map_err(|error| OpError::Persistence(format!("transfer hash failed: {error}")))?
}

/* hashed at lock; target detects changes */
pub async fn seal_attachments(app: &App, files: &mut [MovedAttachment]) -> Result<(), OpError> {
    for file in files {
        let path = app.uploads.dir.stored(file.reference.attachment_id);

        file.sha256 = Some(sha256_file(path).await?);
    }

    Ok(())
}

/* absent: an older sender, which sealed nothing */
pub fn require_hash(actual: &str, expected: Option<&str>, what: &str) -> Result<(), OpError> {
    match expected {
        Some(wanted) if wanted != actual => {
            Err(OpError::invalid(format!("{what} does not match its hash")))
        }
        _ => Ok(()),
    }
}

#[cfg(test)]
#[path = "transfer-file-hash-tests.rs"]
mod tests;
