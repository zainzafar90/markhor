use tokio::time::Instant;

use super::Pump;
use markhor_contract::chat_settings::ChatSettings;

use crate::conversation::settings::apply_settings;
use crate::op_error::OpError;
use crate::run::coalesce::Chunk;
use crate::run::record::{DeltaKind, record_delta};
use crate::run::subagent::record_subagent;
use crate::run::subagent_hold::Ready;
use markhor_contract::subagent_update::SubagentUpdate;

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

    /* shown as the chat's model; a failed write never ends the run */
    pub(super) async fn agent_switched_model(&mut self, model: String) {
        let (scope, meta) = (self.scope, self.ctx.store.meta());
        let body = ChatSettings {
            subagents: None,
            default_model: Some(model),
            permission_mode: None,
            plan: None,
            effort: None,
            expected_settings_revision: None,
        };
        let saved = self
            .write(move |tx| apply_settings(tx, meta, scope.conversation_id, &body).map(drop))
            .await;

        if let Err(error) = saved {
            tracing::warn!(run_id = %scope.run_id, %error, "agent model change not shown");
        }
    }

    pub(super) async fn subagent_progress(
        &mut self,
        update: &SubagentUpdate,
    ) -> Result<(), OpError> {
        match self.subagents.push(update, Instant::now()) {
            Some(ready) => self.write_subagent(ready).await,
            None => Ok(()),
        }
    }

    pub(super) async fn flush_subagents_due(&mut self) -> Result<(), OpError> {
        for ready in self.subagents.take_due(Instant::now()) {
            self.write_subagent(ready).await?;
        }

        Ok(())
    }

    pub(super) async fn flush_subagents(&mut self) -> Result<(), OpError> {
        for ready in self.subagents.take_all(Instant::now()) {
            self.write_subagent(ready).await?;
        }

        Ok(())
    }

    async fn write_subagent(&self, (tool_id, facts): Ready) -> Result<(), OpError> {
        let scope = self.scope;

        self.write(move |tx| record_subagent(tx, &scope, tool_id, facts))
            .await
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
