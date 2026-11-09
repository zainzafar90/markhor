use std::io::{Read, Seek, SeekFrom};
use std::path::PathBuf;

use markhor_contract::attachment::{MAX_CHUNK_BYTES, MAX_NAME_CHARS};

use crate::chat::chat_live_resume::ResumeKey;
use crate::ffi::ffi_error::CoreError;

pub enum Source {
    Bytes(Vec<u8>),
    File(PathBuf),
}

impl Source {
    pub fn size(&self) -> Result<u64, CoreError> {
        match self {
            Self::Bytes(bytes) => Ok(bytes.len() as u64),
            Self::File(path) => std::fs::metadata(path)
                .map(|meta| meta.len())
                .map_err(|_| CoreError::invalid("the file could not be read")),
        }
    }

    pub fn resume_key(&self, size: u64, name: &str, mime: &str) -> Option<ResumeKey> {
        match self {
            Self::Bytes(_) => None,
            Self::File(path) => Some(ResumeKey::of_file(path, size, name, mime)),
        }
    }

    pub fn chunk(&self, offset: u64) -> Result<Vec<u8>, CoreError> {
        let want = MAX_CHUNK_BYTES;

        match self {
            Self::Bytes(bytes) => {
                let from = usize::try_from(offset)
                    .unwrap_or(usize::MAX)
                    .min(bytes.len());

                Ok(bytes[from..(from + want).min(bytes.len())].to_vec())
            }
            Self::File(path) => {
                let read = |path: &PathBuf| -> std::io::Result<Vec<u8>> {
                    let mut file = std::fs::File::open(path)?;
                    let mut buffer = vec![0u8; want];

                    file.seek(SeekFrom::Start(offset))?;

                    let got = file.read(&mut buffer)?;

                    buffer.truncate(got);

                    Ok(buffer)
                };

                read(path).map_err(|_| CoreError::invalid("the file could not be read"))
            }
        }
    }
}

/* a name is one path-free line */
pub fn clean_name(name: &str) -> String {
    let base = name.rsplit(['/', '\\']).next().unwrap_or_default();
    let line: String = base.chars().filter(|ch| !ch.is_control()).collect();

    line.trim().chars().take(MAX_NAME_CHARS).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_lose_paths_and_control_characters() {
        assert_eq!(clean_name("../../etc/pass\nwd"), "passwd");
        assert_eq!(clean_name("C:\\x\\photo.png"), "photo.png");
        assert_eq!(clean_name("  a.txt \u{7}"), "a.txt");
        assert_eq!(clean_name(&"x".repeat(400)).chars().count(), MAX_NAME_CHARS);
    }

    #[test]
    fn a_file_source_reads_chunk_by_chunk_from_an_offset() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("f.bin");

        std::fs::write(&path, vec![7u8; MAX_CHUNK_BYTES + 10]).unwrap();

        let source = Source::File(path);

        assert_eq!(source.size().unwrap(), MAX_CHUNK_BYTES as u64 + 10);
        assert_eq!(source.chunk(0).unwrap().len(), MAX_CHUNK_BYTES);
        assert_eq!(source.chunk(MAX_CHUNK_BYTES as u64).unwrap().len(), 10);
    }
}
