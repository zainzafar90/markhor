use markhor_contract::ids::BlobId;
use rusqlite::{OptionalExtension, params};

use crate::op_error::OpError;
use crate::store::handle::Store;

pub async fn read_blob(store: &Store, blob_id: BlobId) -> Result<String, OpError> {
    store
        .read(move |conn| {
            let content: Option<String> = conn
                .query_row(
                    "SELECT content FROM blobs WHERE blob_id = ?1",
                    params![blob_id.0],
                    |row| row.get(0),
                )
                .optional()?;

            content.ok_or_else(|| OpError::not_found("blob not found"))
        })
        .await
}
