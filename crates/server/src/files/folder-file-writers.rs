use std::collections::VecDeque;
use std::path::Path;
use std::sync::Mutex;

use markhor_contract::folder_files::FileWriter;

use crate::access::device_store::list_devices;
use crate::sync::poison_lock::lock;

const KEPT: usize = 64;
const HOST_NAME: &str = "this computer";

struct Saved {
    chat: String,
    path: String,
    hash: String,
    device_id: Option<String>,
}

/* in memory: a restart forgets who saved */
#[derive(Default)]
pub struct FileWriters {
    saved: Mutex<VecDeque<Saved>>,
}

impl FileWriters {
    pub fn record(&self, chat: &str, path: &str, hash: &str, device_id: Option<&str>) {
        let mut saved = lock(&self.saved);

        saved.retain(|each| each.chat != chat || each.path != path);

        if saved.len() == KEPT {
            saved.pop_front();
        }

        saved.push_back(Saved {
            chat: chat.to_owned(),
            path: path.to_owned(),
            hash: hash.to_owned(),
            device_id: device_id.map(str::to_owned),
        });
    }

    /* None: never saved here, so nobody to name */
    pub fn last(&self, data_dir: &Path, chat: &str, path: &str, hash: &str) -> Option<FileWriter> {
        let device_id = {
            let saved = lock(&self.saved);
            let found = saved
                .iter()
                .find(|each| each.chat == chat && each.path == path)?;

            if found.hash != hash {
                return Some(FileWriter::Other);
            }

            found.device_id.clone()
        };

        Some(FileWriter::Device {
            name: device_name_of(data_dir, device_id.as_deref()),
        })
    }
}

fn device_name_of(data_dir: &Path, device_id: Option<&str>) -> String {
    let Some(id) = device_id else {
        return HOST_NAME.to_owned();
    };

    match list_devices(data_dir) {
        Ok(devices) => devices
            .into_iter()
            .find(|device| device.device_id == id)
            .map_or_else(|| id.to_owned(), |device| device.name),
        Err(error) => {
            tracing::warn!(%error, "cannot read the device list for a file writer");

            id.to_owned()
        }
    }
}

#[cfg(test)]
#[path = "folder-file-writers-tests.rs"]
mod tests;
