use std::fs::{File, OpenOptions};
use std::io::{ErrorKind, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

use zenro_contract::ids::AttachmentId;

const HEAD_BYTES: usize = 16;

/* named by id only; user names never touch paths */
#[derive(Debug, Clone)]
pub struct AttachmentDir(PathBuf);

impl AttachmentDir {
    pub fn open(data_dir: &Path) -> std::io::Result<Self> {
        let dir = data_dir.join("attachments");

        std::fs::create_dir_all(&dir)?;

        Ok(Self(dir))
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

    pub fn finish(&self, id: AttachmentId) -> std::io::Result<()> {
        match std::fs::rename(self.partial(id), self.stored(id)) {
            Err(error) if error.kind() == ErrorKind::NotFound && self.stored(id).is_file() => {
                Ok(())
            }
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

        dir.finish(id).unwrap();

        assert_eq!(dir.read(id).unwrap(), b"12345678");

        dir.remove(id).unwrap();
        dir.remove(id).unwrap();

        assert!(dir.read(id).is_err());
    }
}
