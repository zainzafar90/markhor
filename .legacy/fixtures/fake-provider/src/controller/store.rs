use std::fs::{File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::Path;

use super::state::{Outcome, State};

pub struct Store {
    file: File,
    pub state: State,
}

impl Store {
    pub fn open(path: &Path) -> Result<Self, String> {
        let (mut file, created) = match OpenOptions::new()
            .read(true)
            .write(true)
            .create_new(true)
            .open(path)
        {
            Ok(file) => (file, true),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => (
                OpenOptions::new()
                    .read(true)
                    .write(true)
                    .open(path)
                    .map_err(|e| e.to_string())?,
                false,
            ),
            Err(error) => return Err(error.to_string()),
        };
        file.try_lock()
            .map_err(|e| format!("controller ownership: {e}"))?;
        let state = if created {
            State::idle()
        } else {
            let mut bytes = Vec::new();
            (&mut file)
                .take(65537)
                .read_to_end(&mut bytes)
                .map_err(|e| e.to_string())?;
            if bytes.len() > 65536 {
                return Err("controller state exceeds fixture bound".into());
            }
            serde_json::from_slice::<State>(&bytes).map_err(|e| e.to_string())?
        };
        state.validate()?;
        let mut store = Self { file, state };
        let mut recovered = store.state.clone();
        if recovered.unfinished() {
            recovered.outcome = Outcome::Unknown;
        }
        if created || recovered != store.state {
            store.save(recovered)?;
        }
        Ok(store)
    }

    pub fn save(&mut self, state: State) -> Result<(), String> {
        state.validate()?;
        let bytes = serde_json::to_vec(&state).map_err(|e| e.to_string())?;
        self.file
            .seek(SeekFrom::Start(0))
            .map_err(|e| e.to_string())?;
        self.file.write_all(&bytes).map_err(|e| e.to_string())?;
        self.file
            .set_len(bytes.len() as u64)
            .map_err(|e| e.to_string())?;
        self.file.sync_all().map_err(|e| e.to_string())?;
        self.state = state;
        Ok(())
    }
}
