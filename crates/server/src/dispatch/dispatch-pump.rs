use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use markhor_contract::adapter::TurnHandle;
use markhor_contract::agent_commands::AgentCommand;
use markhor_contract::event::RunEndStatus;
use markhor_contract::run_end::EndReason;
use markhor_contract::tool_image::ToolImage;
use tokio::sync::watch;
use tokio::time::{Instant, sleep_until};

use crate::dispatch::outcome::closed_outcome;
use crate::dispatch::scheduler::Dispatcher;
use crate::op_error::OpError;
use crate::run::coalesce::{BlockCursor, Coalescer};
use crate::run::record::{RunOutcome, RunScope};
use crate::run::subagent_hold::SubagentHold;
use crate::secrets::mask_stream::SecretMask;

#[path = "dispatch-pump-apply.rs"]
mod apply;
#[path = "dispatch-pump-apply-state.rs"]
mod apply_state;
#[path = "dispatch-pump-mask.rs"]
mod mask;
#[path = "dispatch-pump-result.rs"]
mod result;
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
    /* the trigger the next boundary carries */
    compacting: Option<markhor_contract::context_window::CompactTrigger>,
    notices: u32,
    /* the adapter's classification for its Ended */
    reason: Option<EndReason>,
    parked: bool,
    /* the adapter proved the resume target gone */
    lost_resume: bool,
    /* exit codes wait here for their tool result */
    exits: HashMap<String, i32>,
    /* images wait here for their tool result */
    images: HashMap<String, Vec<ToolImage>>,
    /* last command list this chat was told of */
    told_commands: Option<Vec<AgentCommand>>,
    subagents: SubagentHold,
    mask: mask::AgentMask,
}

pub enum Pumped {
    Ended { outcome: RunOutcome, parked: bool },
    /* nothing of this attempt was recorded */
    ResumeLost,
}

/* dispatch step 3: journal each event before SSE */
pub async fn pump_events(
    ctx: &Arc<Dispatcher>,
    scope: &RunScope,
    handle: TurnHandle,
    interrupt: watch::Receiver<bool>,
    hidden: &SecretMask,
) -> Result<Pumped, OpError> {
    let known = ctx.store.parked_masks();

    let mut pump = Pump {
        ctx,
        scope: *scope,
        cursor: BlockCursor::new(scope.run_id),
        coalescer: Coalescer::default(),
        saw_session: false,
        saw_output: false,
        compactions: 0,
        compacting: None,
        notices: 0,
        reason: None,
        parked: false,
        lost_resume: false,
        exits: HashMap::new(),
        images: HashMap::new(),
        told_commands: None,
        subagents: SubagentHold::new(handle.stops.is_some()),
        mask: mask::AgentMask::new(known.with_known(scope.conversation_id, hidden)),
    };

    let outcome = pump.run(handle, interrupt).await;

    ctx.store.live_outputs().finish_run(scope.run_id);

    let outcome = outcome?;

    pump.drain_parked_subagents().await;

    if pump.lost_resume {
        return Ok(Pumped::ResumeLost);
    }

    Ok(Pumped::Ended {
        outcome,
        parked: pump.parked,
    })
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
                    self.apply_held().await?;
                    self.flush().await?;

                    return Ok(RunOutcome::Ended {
                        status: RunEndStatus::Interrupted,
                        error: Some("adapter did not confirm the interrupt".to_owned()),
                        reason: None,
                    });
                }
                () = sleep_until(flush_at.unwrap_or_else(Instant::now)), if flush_at.is_some() => {
                    self.flush().await?;
                }
                event = handle.events.recv() => {
                    let Some(event) = event else {
                        self.apply_held().await?;
                        self.flush().await?;

                        return Ok(closed_outcome(self.saw_session || self.saw_output));
                    };

                    for event in self.mask.event(event) {
                        if let Some(outcome) = self.apply(event).await? {
                            self.flush().await?;

                            return Ok(outcome);
                        }
                    }
                }
            }
        }
    }
}
