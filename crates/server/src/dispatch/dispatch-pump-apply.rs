use markhor_contract::adapter::AdapterEvent;
use markhor_contract::block::{compaction_block_id, notice_block_id};

use super::Pump;
use crate::approval::request::record_approval;
use crate::approval::session_grant::confirm_session_grant;
use crate::composer::chat_commands::chat_agent;
use crate::dispatch::outcome::outcome_from_end;
use crate::journal::append::now;
use crate::op_error::OpError;
use crate::question::request::record_question;
use crate::rewind::native::record_native_turn;
use crate::run::context::{
    record_commands_changed, record_compacted, record_compacting, record_context,
    record_mcp_server, record_mcp_snapshot,
};
use crate::run::notice::record_notice;
use crate::run::record::{DeltaKind, RunOutcome, record_started};
use crate::run::steer::record_steer_delivered;
use crate::run::steer_refused::record_steer_refused;
use crate::run::steer_unknown::record_steer_unknown;
use crate::run::tools::{record_tool_call, record_tool_update};
use crate::run::usage::record_usage;
use crate::usage::limits_record::record_run_limits;

impl Pump<'_> {
    pub(super) async fn apply(
        &mut self,
        event: AdapterEvent,
    ) -> Result<Option<RunOutcome>, OpError> {
        let scope = self.scope;

        match event {
            AdapterEvent::TextDelta(text) => self.delta(DeltaKind::Text, &text).await?,
            AdapterEvent::ReasoningDelta(text) => self.delta(DeltaKind::Reasoning, &text).await?,
            AdapterEvent::SessionStarted {
                native_session_id,
                model,
            } => {
                if self.saw_session {
                    tracing::warn!(run_id = %scope.run_id, "duplicate SessionStarted ignored");

                    return Ok(None);
                }

                self.saw_session = true;
                self.flush().await?;
                self.write(move |tx| record_started(tx, &scope, native_session_id, model))
                    .await?;
            }
            AdapterEvent::ToolCall {
                tool_id,
                name,
                input,
            } => {
                self.break_text().await?;
                self.write(move |tx| record_tool_call(tx, &scope, tool_id, name, input))
                    .await?;
            }
            AdapterEvent::ToolUpdate {
                tool_id,
                name,
                input,
            } => {
                self.write(move |tx| record_tool_update(tx, &scope, tool_id, name, input))
                    .await?;
            }
            AdapterEvent::ToolOutput {
                tool_id,
                delta,
                replace,
            } => {
                let live = self.ctx.store.live_outputs();

                match replace {
                    true => live.replace(scope.run_id, tool_id, delta),
                    false => live.push(scope.run_id, tool_id, delta),
                }
            }
            AdapterEvent::ToolImages { tool_id, images } => {
                self.images.insert(tool_id, images);
            }
            AdapterEvent::ToolExit { tool_id, code } => {
                self.exits.insert(tool_id, code);
            }
            AdapterEvent::ToolResult {
                tool_id,
                is_error,
                output,
            } => {
                self.record_result(tool_id, is_error, output).await?;
            }
            AdapterEvent::ApprovalRequested {
                native_id,
                tool_name,
                summary,
                can_allow_session,
                origin,
            } => {
                self.break_text().await?;
                self.write(move |tx| {
                    record_approval(
                        tx,
                        &scope,
                        native_id,
                        tool_name,
                        summary,
                        can_allow_session,
                        origin,
                    )
                })
                .await?;
            }
            AdapterEvent::ApprovalSessionGranted { native_id } => {
                self.write(move |tx| {
                    confirm_session_grant(tx, scope.meta, scope.run_id, &native_id).map(|_| ())
                })
                .await?;
            }
            AdapterEvent::QuestionAsked {
                native_id,
                questions,
            } => {
                self.break_text().await?;
                self.write(move |tx| record_question(tx, &scope, native_id, questions))
                    .await?;
            }
            AdapterEvent::Usage(usage) => {
                self.flush().await?;
                self.write(move |tx| record_usage(tx, &scope, usage))
                    .await?;
            }
            AdapterEvent::Context(fill) => {
                self.write(move |tx| record_context(tx, &scope, fill))
                    .await?;
            }
            AdapterEvent::McpServer(server) => {
                self.write(move |tx| record_mcp_server(tx, &scope, server))
                    .await?;
            }
            AdapterEvent::McpSnapshot(servers) => {
                self.write(move |tx| record_mcp_snapshot(tx, &scope, servers))
                    .await?;
            }
            AdapterEvent::Compacting(trigger) => {
                self.compacting = Some(trigger);
                self.write(move |tx| record_compacting(tx, &scope, trigger))
                    .await?;
            }
            AdapterEvent::Compacted(compaction) => {
                self.break_text().await?;

                let block_id = compaction_block_id(scope.run_id, self.compactions);
                let trigger = self.compacting.take();

                self.compactions += 1;
                self.write(move |tx| record_compacted(tx, &scope, block_id, (compaction, trigger)))
                    .await?;
            }
            AdapterEvent::LimitsObserved(seen) => {
                self.write(move |tx| record_run_limits(tx, &scope, seen))
                    .await?;
            }
            AdapterEvent::Commands(commands) => {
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
            }
            AdapterEvent::SteerDelivered { command_id } => {
                self.break_text().await?;
                self.write(move |tx| record_steer_delivered(tx, &scope, command_id, &now(tx)?))
                    .await?;
            }
            AdapterEvent::SteerRefused { command_id, reason } => {
                self.write(move |tx| {
                    record_steer_refused(tx, &scope, command_id, &reason, &now(tx)?)
                })
                .await?;
            }
            AdapterEvent::SteerUnknown { command_id, reason } => {
                self.write(move |tx| {
                    record_steer_unknown(tx, &scope, command_id, &reason, &now(tx)?)
                })
                .await?;
            }
            AdapterEvent::NativeTurn { turn_ref } => {
                self.write(move |tx| record_native_turn(tx, &scope, turn_ref))
                    .await?;
            }
            AdapterEvent::Subagent(update) => self.subagent_progress(&update).await?,
            AdapterEvent::ModelChanged(model) => self.agent_switched_model(model).await,
            AdapterEvent::Parked => self.parked = true,
            AdapterEvent::Notice(notice) => {
                self.break_text().await?;

                let block_id = notice_block_id(scope.run_id, self.notices);

                self.notices += 1;
                self.write(move |tx| record_notice(tx, &scope, block_id, notice))
                    .await?;
            }
            AdapterEvent::EndReason(reason) => self.reason = Some(reason),
            AdapterEvent::ResumeLost => {
                self.lost_resume = true;

                return Ok(Some(RunOutcome::Unknown {
                    reason: "the agent's session was lost before the prompt".to_owned(),
                }));
            }
            AdapterEvent::Ended { status, error } => {
                return Ok(Some(outcome_from_end(status, error, self.reason)));
            }
        }

        Ok(None)
    }
}
