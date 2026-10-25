use tokio::time::Instant;

use super::Pump;
use crate::op_error::OpError;
use crate::run::coalesce::Chunk;
use crate::run::record::{DeltaKind, record_delta};

impl Pump<'_> {
    pub(super) async fn delta(&mut self, kind: DeltaKind, text: &str) -> Result<(), OpError> {
        self.saw_output = true;

        let block_id = self.cursor.delta_block(kind);

        for chunk in self.coalescer.push(kind, block_id, text, Instant::now()) {
            self.write_chunk(chunk).await?;
        }

        Ok(())
    }

    pub(super) async fn break_text(&mut self) -> Result<(), OpError> {
        self.saw_output = true;
        self.cursor.close();

        self.flush().await
    }

    pub(super) async fn flush(&mut self) -> Result<(), OpError> {
        match self.coalescer.take() {
            Some(chunk) => self.write_chunk(chunk).await,
            None => Ok(()),
        }
    }

    pub(super) async fn write_chunk(&self, chunk: Chunk) -> Result<(), OpError> {
        let scope = self.scope;

        self.write(move |tx| record_delta(tx, &scope, chunk.kind, chunk.block_id, chunk.text))
            .await
    }

    pub(super) async fn write<F>(&self, op: F) -> Result<(), OpError>
    where
        F: FnOnce(&rusqlite::Transaction<'_>) -> Result<(), OpError> + Send + 'static,
    {
        self.ctx.store.write(op).await
    }
}
