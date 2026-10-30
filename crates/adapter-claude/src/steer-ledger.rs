use std::collections::VecDeque;
use std::time::Duration;

use markhor_contract::ids::{CommandId, RunId};
use markhor_contract::turn_input::SteerInput;
use markhor_contract::usage::Usage;

use crate::ending::TurnEnd;
use crate::steer_held::{Ending, HeldEnd};
use crate::steer_inbox::SteerInbox;
use crate::steer_uuid::steer_uuid;
use crate::wire::Frame;
use crate::wire_control::steer_line;

/* no lifecycle reports: nothing will confirm it */
const UNREPORTED_SETTLE: Duration = Duration::from_secs(5);
/* the CLI never acknowledged the written steer */
const UNACKNOWLEDGED_SETTLE: Duration = Duration::from_secs(30);

struct Waiting {
    uuid: String,
    command_id: CommandId,
    queued: bool,
}

#[derive(Debug, Default, PartialEq)]
pub struct Taken {
    pub delivered: Vec<CommandId>,
    pub released: Option<Ending>,
}

/* steers of one turn; dies with it */
pub struct SteerLedger {
    /* every steer's native uuid derives from it */
    pub run_id: RunId,
    pub inbox: SteerInbox,
    waiting: VecDeque<Waiting>,
    held: HeldEnd,
    delivered_any: bool,
    /* cleared by a stop, maybe still queued */
    abandoned: bool,
}

impl Default for SteerLedger {
    fn default() -> Self {
        Self {
            run_id: RunId(uuid::Uuid::nil()),
            inbox: SteerInbox::default(),
            waiting: VecDeque::new(),
            held: HeldEnd::default(),
            delivered_any: false,
            abandoned: false,
        }
    }
}

impl SteerLedger {
    /* now would abort a running tool */
    pub fn write(&mut self, steer: SteerInput, tools_idle: bool) -> String {
        let uuid = steer_uuid(self.run_id, steer.command_id).to_string();
        let line = steer_line(&steer.text, &uuid, tools_idle);

        self.waiting.push_back(Waiting {
            uuid,
            command_id: steer.command_id,
            queued: false,
        });

        line
    }

    pub fn observe(&mut self, frame: &Frame) -> Taken {
        let uuid = match frame {
            Frame::Lifecycle(lifecycle) => {
                return self.lifecycle(&lifecycle.command_uuid, &lifecycle.state);
            }
            Frame::User(user) if user.parent_tool_use_id.is_none() => user.uuid.as_deref(),
            _ => None,
        };

        Taken {
            delivered: uuid.map(|uuid| self.take_up(uuid)).unwrap_or_default(),
            released: None,
        }
    }

    fn lifecycle(&mut self, uuid: &str, state: &str) -> Taken {
        match state {
            "queued" => {
                for waiting in self.waiting.iter_mut().filter(|w| w.uuid == uuid) {
                    waiting.queued = true;
                }

                Taken::default()
            }
            "started" | "completed" => Taken {
                delivered: self.take_up(uuid),
                released: None,
            },
            "cancelled" | "canceled" | "failed" => Taken {
                delivered: Vec::new(),
                released: self.refused(uuid, state),
            },
            _ => Taken::default(),
        }
    }

    /* the CLI runs messages in order */
    fn take_up(&mut self, uuid: &str) -> Vec<CommandId> {
        let Some(at) = self.waiting.iter().position(|w| w.uuid == uuid) else {
            return Vec::new();
        };

        self.held.superseded();
        self.delivered_any = true;

        self.waiting
            .drain(..=at)
            .map(|waiting| waiting.command_id)
            .collect()
    }

    /* every waiting steer gone: the held end stands */
    fn refused(&mut self, uuid: &str, state: &str) -> Option<Ending> {
        let at = self.waiting.iter().position(|w| w.uuid == uuid)?;
        let command_id = self.waiting.remove(at)?.command_id;

        tracing::warn!(%command_id, %state, "claude did not take the steer");

        match self.waiting.is_empty() {
            true => self.release(),
            false => None,
        }
    }

    /* None: a steer boundary, not the end */
    pub fn result(
        &mut self,
        end: TurnEnd,
        usage: Option<Usage>,
        aborted: bool,
        interrupted: bool,
    ) -> Option<Ending> {
        let ending = self.held.ending(end, usage);
        let waiting = !self.waiting.is_empty();
        let swallowed = aborted && self.delivered_any;

        if interrupted || !(waiting || swallowed) {
            return Some(ending);
        }

        self.held.keep(ending, waiting);

        None
    }

    /* quiet this long releases a held end */
    pub fn settle(&self, reports_lifecycle: bool) -> Option<Duration> {
        if !self.held.is_held() {
            return None;
        }

        if !reports_lifecycle {
            return Some(UNREPORTED_SETTLE);
        }

        match self.waiting.iter().any(|w| w.queued) {
            true => None,
            false => Some(UNACKNOWLEDGED_SETTLE),
        }
    }

    /* waiting steers stay undelivered: the server requeues */
    pub fn release(&mut self) -> Option<Ending> {
        let ending = self.held.release()?;

        for waiting in &self.waiting {
            tracing::warn!(command_id = %waiting.command_id, "turn ended before claude took the steer");
        }

        Some(ending)
    }

    /* a stopped turn takes no more steers */
    pub fn clear(&mut self) {
        self.abandoned |= !self.waiting.is_empty();
        self.waiting.clear();
    }

    /* false: a written steer may still run */
    pub fn settled(&self) -> bool {
        self.waiting.is_empty() && !self.abandoned
    }
}

#[cfg(test)]
#[path = "steer-ledger-tests.rs"]
mod tests;
