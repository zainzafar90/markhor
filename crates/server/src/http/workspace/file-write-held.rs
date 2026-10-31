use crate::dispatch::folder_locks::FolderGuard;
use crate::http::file_routes::blocking;
use crate::op_error::OpError;

pub async fn save_holding<T: Send + 'static>(
    guard: FolderGuard,
    work: impl FnOnce() -> Result<T, OpError> + Send + 'static,
) -> Result<T, OpError> {
    /* guard outlives a dropped request */
    blocking(move || {
        let done = work();

        drop(guard);

        done
    })
    .await
}

#[cfg(test)]
#[path = "file-write-held-tests.rs"]
mod tests;
