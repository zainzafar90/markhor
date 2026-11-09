use std::collections::HashMap;
use std::path::PathBuf;
use std::time::SystemTime;

use markhor_contract::ids::AttachmentId;

const MAX_HELD: usize = 8;

/* a changed file or name starts a new upload */
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct ResumeKey {
    path: PathBuf,
    size: u64,
    modified: Option<SystemTime>,
    name: String,
    mime: String,
}

impl ResumeKey {
    pub fn of_file(path: &std::path::Path, size: u64, name: &str, mime: &str) -> Self {
        let modified = std::fs::metadata(path)
            .and_then(|meta| meta.modified())
            .ok();

        Self {
            path: path.to_owned(),
            size,
            modified,
            name: name.to_owned(),
            mime: mime.to_owned(),
        }
    }
}

/* unfinished file uploads; the server holds their offsets */
#[derive(Default)]
pub struct Resumes {
    held: HashMap<ResumeKey, AttachmentId>,
    order: Vec<ResumeKey>,
}

impl Resumes {
    pub fn id_for(&mut self, key: &ResumeKey) -> AttachmentId {
        if let Some(id) = self.held.get(key) {
            return *id;
        }

        if self.order.len() >= MAX_HELD {
            let oldest = self.order.remove(0);

            self.held.remove(&oldest);
        }

        let id = AttachmentId::new_v7();

        self.held.insert(key.clone(), id);
        self.order.push(key.clone());

        id
    }

    pub fn forget(&mut self, key: &ResumeKey) {
        self.held.remove(key);
        self.order.retain(|held| held != key);
    }
}

#[cfg(test)]
#[path = "chat-live-resume-tests.rs"]
mod tests;
