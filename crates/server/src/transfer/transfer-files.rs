use std::os::unix::fs::FileExt;
use std::path::PathBuf;

use markhor_contract::ids::{AttachmentId, TransferId};
use markhor_contract::transfer_steps::FILE_CHUNK_BYTES;

use crate::op_error::OpError;
use crate::transfer::source_lock::transfer_dir;

/* the only two things a transfer moves as bytes */
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileName {
    Patch,
    Attachment(AttachmentId),
}

/* names land in paths, so only these two shapes pass */
pub fn parse_file_name(text: &str) -> Result<FileName, OpError> {
    if text == "patch" {
        return Ok(FileName::Patch);
    }

    let id = text
        .strip_prefix("att-")
        .and_then(|rest| uuid::Uuid::parse_str(rest).ok())
        .filter(|id| id.hyphenated().to_string() == text["att-".len()..]);

    match id {
        Some(id) => Ok(FileName::Attachment(AttachmentId(id))),
        None => Err(OpError::invalid("unknown transfer file")),
    }
}

impl FileName {
    pub fn text(self) -> String {
        match self {
            Self::Patch => "patch".to_owned(),
            Self::Attachment(id) => format!("att-{id}"),
        }
    }
}

pub fn check_chunk(len: u64) -> Result<(), OpError> {
    match len <= FILE_CHUNK_BYTES {
        true => Ok(()),
        false => Err(OpError::invalid("chunk is over the transfer chunk size")),
    }
}

pub fn staged_path(data_dir: &std::path::Path, transfer: TransferId, name: FileName) -> PathBuf {
    transfer_dir(data_dir, transfer)
        .join("in")
        .join(name.text())
}

/* short at the end of the file; empty past it */
pub async fn read_at(path: PathBuf, offset: u64, len: u64) -> Result<Vec<u8>, OpError> {
    check_chunk(len)?;

    tokio::task::spawn_blocking(move || {
        let file = std::fs::File::open(&path).map_err(|error| match error.kind() {
            std::io::ErrorKind::NotFound => OpError::not_found("no such transfer file"),
            _ => OpError::Persistence(format!("transfer file: {error}")),
        })?;
        let mut buffer = vec![0_u8; len as usize];
        let mut filled = 0;

        while filled < buffer.len() {
            let read = file
                .read_at(&mut buffer[filled..], offset + filled as u64)
                .map_err(|error| OpError::Persistence(format!("transfer file: {error}")))?;

            if read == 0 {
                break;
            }

            filled += read;
        }

        buffer.truncate(filled);

        Ok(buffer)
    })
    .await
    .map_err(|error| OpError::Persistence(format!("transfer read failed: {error}")))?
}

/* positional, so a resent chunk overwrites itself; no gaps, so length means whole */
pub async fn write_at(path: PathBuf, offset: u64, bytes: Vec<u8>) -> Result<(), OpError> {
    check_chunk(bytes.len() as u64)?;

    tokio::task::spawn_blocking(move || {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|error| OpError::Persistence(format!("transfer folder: {error}")))?;
        }

        let file = std::fs::OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(&path)
            .map_err(|error| OpError::Persistence(format!("transfer file: {error}")))?;
        let held = file
            .metadata()
            .map_err(|error| OpError::Persistence(format!("transfer file: {error}")))?
            .len();

        if offset > held {
            return Err(OpError::invalid(
                "the chunk starts past the end of the file",
            ));
        }

        file.write_all_at(&bytes, offset)
            .and_then(|()| file.sync_data())
            .map_err(|error| OpError::Persistence(format!("transfer file: {error}")))
    })
    .await
    .map_err(|error| OpError::Persistence(format!("transfer write failed: {error}")))?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_patch_and_attachment_ids_name_a_file() {
        let id = AttachmentId::new_v7();

        assert_eq!(parse_file_name("patch").unwrap(), FileName::Patch);
        assert_eq!(
            parse_file_name(&format!("att-{id}")).unwrap(),
            FileName::Attachment(id)
        );

        for hostile in [
            "",
            "..",
            "../patch",
            "att-..",
            "att-1",
            "patch/x",
            "att-{id}/x",
        ] {
            assert!(parse_file_name(hostile).is_err(), "{hostile}");
        }
    }

    #[tokio::test]
    async fn a_resent_chunk_lands_in_the_same_place() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("in").join("patch");

        write_at(path.clone(), 0, b"1234".to_vec()).await.unwrap();
        write_at(path.clone(), 4, b"5678".to_vec()).await.unwrap();
        write_at(path.clone(), 4, b"5678".to_vec()).await.unwrap();

        assert_eq!(read_at(path.clone(), 2, 100).await.unwrap(), b"345678");
        assert!(read_at(path, 100, 10).await.unwrap().is_empty());
    }

    #[tokio::test]
    async fn a_chunk_past_the_end_is_refused_so_no_hole_can_pass_for_a_whole_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("in").join("patch");

        assert!(write_at(path.clone(), 4, b"5678".to_vec()).await.is_err());

        write_at(path.clone(), 0, b"1234".to_vec()).await.unwrap();

        assert!(write_at(path.clone(), 5, b"6789".to_vec()).await.is_err());
        assert_eq!(read_at(path, 0, 100).await.unwrap(), b"1234");
    }
}
