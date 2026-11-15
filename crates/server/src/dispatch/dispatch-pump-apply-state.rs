use markhor_contract::agent_commands::AgentCommand;
use markhor_contract::block::{compaction_block_id, notice_block_id};
use markhor_contract::context_window::Compaction;
use markhor_contract::run_end::RunNotice;

use super::Pump;
use crate::composer::chat_commands::chat_agent;
use crate::op_error::OpError;
use crate::run::context::{record_commands_changed, record_compacted};
use crate::run::notice::record_notice;

impl Pump<'_> {
    pub(super) async fn apply_compacted(&mut self, compaction: Compaction) -> Result<(), OpError> {
        let scope = self.scope;

        self.break_text().await?;

        let block_id = compaction_block_id(scope.run_id, self.compactions);
        let trigger = self.compacting.take();

        self.compactions += 1;
        self.write(move |tx| record_compacted(tx, &scope, block_id, (compaction, trigger)))
            .await
    }

    pub(super) async fn apply_commands(
        &mut self,
        commands: Vec<AgentCommand>,
    ) -> Result<(), OpError> {
        let scope = self.scope;
        let chat = scope.conversation_id;
        let key = self
            .ctx
            .store
            .read(move |conn| chat_agent(conn, chat))
            .await?;

        let changed = self.ctx.commands.push(key, commands.clone());
        let unheard = self.told_commands.as_ref() != Some(&commands);

        self.told_commands = Some(commands);

        if changed || unheard {
            self.write(move |tx| record_commands_changed(tx, &scope))
                .await?;
        }

        Ok(())
    }

    pub(super) async fn apply_notice(&mut self, notice: RunNotice) -> Result<(), OpError> {
        let scope = self.scope;

        self.break_text().await?;

        let block_id = notice_block_id(scope.run_id, self.notices);

        self.notices += 1;
        self.write(move |tx| record_notice(tx, &scope, block_id, notice))
            .await
    }
}
