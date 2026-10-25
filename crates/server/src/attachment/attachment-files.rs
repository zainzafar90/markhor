use std::fs::{File, OpenOptions};
use std::io::{ErrorKind, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use tokio::sync::{Mutex, MutexGuard};

use zenro_contract::ids::AttachmentId;

use crate::op_error::OpError;

const HEAD_BYTES: usize = 16;

/* named by id only; user names never touch paths */
#[derive(Debug, Clone)]
pub struct AttachmentDir(PathBuf, Arc<[Mutex<()>; 64]>);

impl AttachmentDir {
    pub fn open(data_dir: &Path) -> std::io::Result<Self> {
        let dir = data_dir.join("attachments");

        std::fs::create_dir_all(&dir)?;

        Ok(Self(dir, Arc::new(std::array::from_fn(|_| Mutex::new(())))))
    }

    pub async fn lock(&self, id: AttachmentId) -> MutexGuard<'_, ()> {
        self.1[usize::from(id.0.as_bytes()[15]) % self.1.len()]
            .lock()
            .await
    }

    pub fn stored(&self, id: AttachmentId) -> PathBuf {
        self.0.join(id.to_string())
    }

    fn partial(&self, id: AttachmentId) -> PathBuf {
        self.0.join(format!("{id}.part"))
    }

    /* positional, so a resent chunk overwrites itself */
    pub fn write_at(&self, id: AttachmentId, offset: u64, bytes: &[u8]) -> std::io::Result<()> {
        let mut file = OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(false)
            .open(self.partial(id))?;

        file.seek(SeekFrom::Start(offset))?;
        file.write_all(bytes)?;
        file.sync_data()
    }

    /* a crash after finish leaves only the stored file */
    pub fn head(&self, id: AttachmentId) -> std::io::Result<Vec<u8>> {
        let mut head = Vec::with_capacity(HEAD_BYTES);
        let file = File::open(self.partial(id)).or_else(|_| File::open(self.stored(id)))?;

        file.take(HEAD_BYTES as u64).read_to_end(&mut head)?;

        Ok(head)
    }

    pub fn finish(&self, id: AttachmentId, size: u64) -> std::io::Result<()> {
        let partial = self.partial(id);
        let stored = self.stored(id);
        let source = match std::fs::metadata(&partial) {
            Ok(metadata) => metadata,
            Err(error) if error.kind() == ErrorKind::NotFound => std::fs::metadata(&stored)?,
            Err(error) => return Err(error),
        };

        if source.len() != size {
            return Err(std::io::Error::other(
                "attachment length does not match upload",
            ));
        }

        match std::fs::hard_link(&partial, &stored) {
            Ok(()) => {}
            Err(error)
                if matches!(error.kind(), ErrorKind::AlreadyExists | ErrorKind::NotFound) =>
            {
                if std::fs::metadata(&stored)?.len() != size {
                    return Err(std::io::Error::other(
                        "stored attachment length does not match upload",
                    ));
                }
            }
            Err(error) => return Err(error),
        }

        match std::fs::remove_file(partial) {
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
            done => done,
        }
    }

    /* both forms; missing files are already gone */
    pub fn remove(&self, id: AttachmentId) -> std::io::Result<()> {
        for path in [self.partial(id), self.stored(id)] {
            match std::fs::remove_file(path) {
                Err(error) if error.kind() != ErrorKind::NotFound => return Err(error),
                _ => {}
            }
        }

        Ok(())
    }

    pub fn read(&self, id: AttachmentId) -> std::io::Result<Vec<u8>> {
        std::fs::read(self.stored(id))
    }
}

pub async fn blocking<T, F>(work: F) -> Result<T, OpError>
where
    T: Send + 'static,
    F: FnOnce() -> std::io::Result<T> + Send + 'static,
{
    match tokio::task::spawn_blocking(work).await {
        Ok(Ok(value)) => Ok(value),
        Ok(Err(error)) => Err(OpError::Persistence(format!("attachment file: {error}"))),
        Err(join) => Err(OpError::Persistence(format!(
            "attachment task failed: {join}"
        ))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chunks_land_at_their_offset_and_finish_moves_the_file() {
        let data = tempfile::tempdir().unwrap();
        let dir = AttachmentDir::open(data.path()).unwrap();
        let id = AttachmentId::new_v7();

        dir.write_at(id, 4, b"5678").unwrap();
        dir.write_at(id, 0, b"1234").unwrap();
        dir.write_at(id, 4, b"5678").unwrap();

        assert_eq!(dir.head(id).unwrap(), b"12345678");

        dir.finish(id, 8).unwrap();

        assert_eq!(dir.read(id).unwrap(), b"12345678");

        dir.remove(id).unwrap();
        dir.remove(id).unwrap();

        assert!(dir.read(id).is_err());
    }

    #[test]
    fn a_delayed_final_chunk_cannot_replace_published_bytes() {
        let data = tempfile::tempdir().unwrap();
        let dir = AttachmentDir::open(data.path()).unwrap();
        let id = AttachmentId::new_v7();

        dir.write_at(id, 0, b"1234").unwrap();
        dir.write_at(id, 4, b"5678").unwrap();
        dir.finish(id, 8).unwrap();

        dir.write_at(id, 4, b"5678").unwrap();
        dir.finish(id, 8).unwrap();

        assert_eq!(dir.read(id).unwrap(), b"12345678");
    }
}
