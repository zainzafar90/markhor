use std::fs::File;
use std::io::Write;
use std::path::{Path, PathBuf};

use crate::ffi::ffi_error::CoreError;

fn cannot_write() -> CoreError {
    CoreError::invalid("the file could not be written")
}

/* dropped unfinished, it deletes itself */
pub struct PartFile {
    path: PathBuf,
    file: Option<File>,
    done: bool,
}

impl PartFile {
    pub fn beside(dest: &str) -> Result<Self, CoreError> {
        if dest.is_empty() {
            return Err(CoreError::invalid("no destination"));
        }

        /* short name; dest plus suffix may exceed limit */
        let name = format!(
            ".markhor-{}.part",
            markhor_contract::ids::AttachmentId::new_v7()
        );
        let path = Path::new(dest).with_file_name(name);
        let file = File::create_new(&path).map_err(|_| cannot_write())?;

        Ok(Self {
            path,
            file: Some(file),
            done: false,
        })
    }

    pub fn write(&mut self, chunk: &[u8]) -> Result<(), String> {
        let file = self.file.as_mut().ok_or("write failed")?;

        file.write_all(chunk).map_err(|_| "write failed".to_owned())
    }

    pub fn sync(&mut self) -> Result<(), CoreError> {
        let file = self.file.take().ok_or_else(cannot_write)?;

        file.sync_all().map_err(|_| cannot_write())
    }

    /* the rename is the only moment dest changes */
    pub fn finish(mut self, dest: &str) -> Result<(), CoreError> {
        if self.file.is_some() {
            return Err(cannot_write());
        }

        std::fs::rename(&self.path, Path::new(dest)).map_err(|_| cannot_write())?;
        self.done = true;

        Ok(())
    }
}

impl Drop for PartFile {
    fn drop(&mut self) {
        self.file.take();

        if !self.done {
            let _ = std::fs::remove_file(&self.path);
        }
    }
}
