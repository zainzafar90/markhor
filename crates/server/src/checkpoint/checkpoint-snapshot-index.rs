use std::path::{Path, PathBuf};

use crate::checkpoint::locate::Located;
use crate::checkpoint::snapshot::CaptureFail;
use crate::checkpoint::store::ProjectStore;

/* store files, and the index; true when it was just borrowed from the checkout */
pub async fn prepare(
    store: &ProjectStore,
    index: &Path,
    warm: Option<PathBuf>,
    at: &Located,
) -> Result<bool, CaptureFail> {
    let (store, at, seeded) = (store.clone(), at.clone(), index.to_path_buf());

    tokio::task::spawn_blocking(move || {
        store.prepare(
            &at.common_dir.join("objects"),
            &at.common_dir.join("info/exclude"),
        )?;

        if seeded.exists() {
            return Ok::<bool, std::io::Error>(false);
        }

        /* the chat's own index keeps the stat cache warm */
        if let Some(chat_index) = warm.filter(|path| path.is_file()) {
            seed(&chat_index, &seeded)?;

            return Ok(false);
        }

        if !at.user_index.is_file() {
            return Ok(false);
        }

        seed(&at.user_index, &seeded)?;

        Ok(true)
    })
    .await
    .map_err(|error| CaptureFail::Failed(format!("store setup failed: {error}")))?
    .map_err(|error| CaptureFail::Failed(format!("store setup failed: {error}")))
}

fn seed(from: &Path, to: &Path) -> std::io::Result<()> {
    let part = to.with_extension("part");

    std::fs::copy(from, &part)?;
    std::fs::rename(&part, to)
}
