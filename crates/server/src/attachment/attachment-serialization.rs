use std::future::Future;

use zenro_contract::ids::AttachmentId;

use crate::attachment::files::AttachmentDir;
use crate::op_error::OpError;

/* cancellation cannot release ownership during filesystem writes */
pub async fn serialized<T, F>(dir: AttachmentDir, id: AttachmentId, work: F) -> Result<T, OpError>
where
    T: Send + 'static,
    F: Future<Output = Result<T, OpError>> + Send + 'static,
{
    tokio::spawn(async move {
        let _guard = dir.lock(id).await;

        work.await
    })
    .await
    .map_err(|error| OpError::Persistence(format!("attachment operation failed: {error}")))?
}
