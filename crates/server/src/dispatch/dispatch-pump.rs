use std::sync::Arc;
use std::time::Duration;

use tokio::sync::watch;
use tokio::time::{Instant, sleep_until};
use zenro_contract::adapter::{AdapterEvent, TurnHandle};
use zenro_contract::block::compaction_block_id;
use zenro_contract::event::RunEndStatus;

use crate::approval::request::record_approval;
use crate::dispatch::outcome::{closed_outcome, outcome_from_end};
use crate::dispatch::scheduler::Dispatcher;
use crate::journal::append::now;
use crate::op_error::OpError;
use crate::question::request::record_question;
use crate::run::coalesce::{BlockCursor, Coalescer};
use crate::run::context::{record_compacted, record_context};
use crate::run::record::{DeltaKind, RunOutcome, RunScope, record_started};
use crate::run::steer::record_steer_delivered;
use crate::run::tools::{record_tool_call, record_tool_result};
use crate::run::usage::record_usage;
use crate::usage::limits_record::record_run_limits;

#[path = "dispatch-pump-write.rs"]
mod write;

const INTERRUPT_GRACE: Duration = Duration::from_secs(30);

struct Pump<'a> {
    ctx: &'a Arc<Dispatcher>,
    scope: RunScope,
    cursor: BlockCursor,
    coalescer: Coalescer,
    saw_session: bool,
    saw_output: bool,
    compactions: u32,
    parked: bool,
}

/* dispatch step 3: journal each event before SSE */
pub async fn pump_events(
    ctx: &Arc<Dispatcher>,
    scope: &RunScope,
    handle: TurnHandle,
    interrupt: watch::Receiver<bool>,
) -> Result<(RunOutcome, bool), OpError> {
    let mut pump = Pump {
        ctx,
        scope: *scope,
        cursor: BlockCursor::new(scope.run_id),
        coalescer: Coalescer::default(),
        saw_session: false,
        saw_output: false,
        compactions: 0,
        parked: false,
    };
    let outcome = pump.run(handle, interrupt).await?;

    Ok((outcome, pump.parked))
}

impl Pump<'_> {
    async fn run(
        &mut self,
        mut handle: TurnHandle,
        mut interrupt: watch::Receiver<bool>,
    ) -> Result<RunOutcome, OpError> {
        let mut watching_interrupt = true;
        let mut give_up_at: Option<Instant> = None;

        loop {
            let flush_at = self.coalescer.deadline();

            tokio::select! {
                biased;
                changed = interrupt.changed(), if watching_interrupt => {
                    watching_interrupt = false;

                    if changed.is_ok() && *interrupt.borrow() {
                        handle.request_interrupt();
                        give_up_at = Some(Instant::now() + INTERRUPT_GRACE);
                    }
                }
                () = sleep_until(give_up_at.unwrap_or_else(Instant::now)), if give_up_at.is_some() => {
                    self.flush().await?;

                    return Ok(RunOutcome::Ended {
                        status: RunEndStatus::Interrupted,
                        error: Some("adapter did not confirm the interrupt".to_owned()),
                    });
                }
                () = sleep_until(flush_at.unwrap_or_else(Instant::now)), if flush_at.is_some() => {
                    self.flush().await?;
                }
                event = handle.events.recv() => {
                    let Some(event) = event else {
                        self.flush().await?;

                        return Ok(closed_outcome(self.saw_session || self.saw_output));
                    };

                    if let Some(outcome) = self.apply(event).await? {
                        self.flush().await?;

                        return Ok(outcome);
                    }
                }
            }
        }
    }

    async fn apply(&mut self, event: AdapterEvent) -> Result<Option<RunOutcome>, OpError> {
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
            AdapterEvent::ToolResult {
                tool_id,
                is_error,
                output,
            } => {
                self.break_text().await?;
                self.write(move |tx| record_tool_result(tx, &scope, tool_id, is_error, output))
                    .await?;
            }
            AdapterEvent::ApprovalRequested {
                native_id,
                tool_name,
                summary,
            } => {
                self.break_text().await?;
                self.write(move |tx| record_approval(tx, &scope, native_id, tool_name, summary))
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
            AdapterEvent::Compacted(compaction) => {
                self.break_text().await?;

                let block_id = compaction_block_id(scope.run_id, self.compactions);

                self.compactions += 1;
                self.write(move |tx| record_compacted(tx, &scope, block_id, compaction))
                    .await?;
            }
            AdapterEvent::LimitsObserved(seen) => {
                self.write(move |tx| record_run_limits(tx, &scope, seen))
                    .await?;
            }
            AdapterEvent::SteerDelivered { command_id } => {
                self.break_text().await?;
                self.write(move |tx| record_steer_delivered(tx, &scope, command_id, &now(tx)?))
                    .await?;
            }
            AdapterEvent::Parked => self.parked = true,
            AdapterEvent::Ended { status, error } => {
                return Ok(Some(outcome_from_end(status, error)));
            }
        }

        Ok(None)
    }
}
