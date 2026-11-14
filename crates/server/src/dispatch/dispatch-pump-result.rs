use super::Pump;
use crate::attachment::tool_image::{discard_files, keep_files};
use crate::op_error::OpError;
use crate::run::tools::record_tool_result;

impl Pump<'_> {
    pub(super) async fn record_result(
        &mut self,
        tool_id: String,
        is_error: bool,
        output: String,
    ) -> Result<(), OpError> {
        let scope = self.scope;
        let exit = self.exits.remove(&tool_id);
        let images = self.images.remove(&tool_id).unwrap_or_default();
        let dir = &self.ctx.attachments;

        self.ctx.store.live_outputs().finish(scope.run_id, &tool_id);
        self.break_text().await?;

        /* a lost image never fails the result */
        let kept = keep_files(&self.ctx.store, dir, scope.conversation_id, images)
            .await
            .unwrap_or_else(|error| {
                tracing::warn!(%error, run_id = %scope.run_id, "tool images dropped");

                Vec::new()
            });
        let recorded = kept.clone();
        let written = self
            .write(move |tx| record_tool_result(tx, &scope, tool_id, is_error, output, exit, &kept))
            .await;

        if written.is_err()
            && !recorded.is_empty()
            && let Err(error) = discard_files(dir, recorded).await
        {
            tracing::warn!(%error, "orphaned tool images were not removed");
        }

        written
    }
}
