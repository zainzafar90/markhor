use std::collections::{HashMap, HashSet, VecDeque};
use std::future::pending;

use markhor_contract::adapter::SteerInput;
use markhor_contract::ids::CommandId;
use tokio::sync::mpsc;
use tokio::task::{JoinError, JoinHandle};
use tokio::time::{Instant, sleep_until};

use crate::approval_drive::next_from;
use crate::bus::Native;
use crate::http::{HttpError, Reply};

pub type Posted = Result<Result<Reply, HttpError>, JoinError>;

pub struct Posting {
    pub inbox: String,
    pub command_id: CommandId,
    pub task: JoinHandle<Result<Reply, HttpError>>,
}

/* OpenCode may hold it until settled */
pub struct Sent {
    pub command_id: CommandId,
    /* a DELETE cannot prove it gone */
    pub unknown: Option<String>,
}

pub enum SteerWake {
    Received(Option<SteerInput>),
    Posted(String, CommandId, Posted),
    HoldExpired,
}

/* one turn's steers; dropped with the turn */
#[derive(Default)]
pub struct Steering {
    receiver: Option<mpsc::Receiver<SteerInput>>,
    pub(crate) waiting: VecDeque<(String, SteerInput)>,
    pub(crate) posting: Option<Posting>,
    /* posted or unknown, not yet settled */
    pub(crate) sent: HashMap<String, Sent>,
    settled: HashSet<String>,
    pub(crate) held: Option<(Native, Instant)>,
}

/* deterministic, so a retried steer is one item */
pub fn inbox_id(session: &str, command_id: &CommandId) -> String {
    format!("msg_markhor_steer_{session}:{command_id}")
}

impl Steering {
    pub fn new(receiver: Option<mpsc::Receiver<SteerInput>>) -> Self {
        Self {
            receiver,
            ..Self::default()
        }
    }

    pub fn is_known(&self, inbox: &str) -> bool {
        self.settled.contains(inbox)
            || self.sent.contains_key(inbox)
            || self
                .posting
                .as_ref()
                .is_some_and(|post| post.inbox == inbox)
            || self.waiting.iter().any(|(queued, _)| queued == inbox)
    }

    /* OpenCode may hold these in its inbox */
    pub fn in_opencode(&self) -> bool {
        self.posting.is_some() || !self.sent.is_empty()
    }

    pub fn delivered(&mut self, inbox: &str) -> Option<CommandId> {
        if self.settled.contains(inbox) {
            return None;
        }

        let posting = self.posting.as_ref().filter(|post| post.inbox == inbox);
        let command_id = match posting {
            Some(post) => Some(post.command_id),
            None => self
                .sent
                .remove(inbox)
                .map(|sent| sent.command_id)
                .or_else(|| {
                    let index = self
                        .waiting
                        .iter()
                        .position(|(queued, _)| queued == inbox)?;

                    self.waiting
                        .remove(index)
                        .map(|(_, steer)| steer.command_id)
                }),
        }?;

        self.settled.insert(inbox.to_owned());

        Some(command_id)
    }

    pub fn cancelled(&mut self, inbox: &str) -> bool {
        let known = self.sent.remove(inbox).is_some()
            || self
                .posting
                .as_ref()
                .is_some_and(|post| post.inbox == inbox);

        if known {
            self.settled.insert(inbox.to_owned());
        }

        known
    }

    /* the POST answered; settled frames may have won */
    pub fn posted(&mut self, inbox: String, sent: Option<Sent>) {
        if let Some(sent) = sent
            && !self.settled.contains(&inbox)
        {
            self.sent.insert(inbox, sent);
        }
    }

    pub fn release(&mut self) -> Option<Native> {
        if self.in_opencode() {
            return None;
        }

        self.held.take().map(|(native, _)| native)
    }

    pub fn expire_hold(&mut self) {
        if let Some((_, deadline)) = &mut self.held {
            *deadline = Instant::now();
        }
    }

    /* items a later turn must not see */
    pub fn stranded(&mut self) -> (Option<Posting>, Vec<(String, Sent)>) {
        let posting = self
            .posting
            .take()
            .filter(|post| !self.settled.contains(&post.inbox));

        (posting, self.sent.drain().collect())
    }

    pub async fn wake(&mut self) -> SteerWake {
        let deadline = self.held.as_ref().map(|(_, deadline)| *deadline);

        tokio::select! {
            steer = next_from(&mut self.receiver), if self.receiver.is_some() => {
                if steer.is_none() {
                    self.receiver = None;
                }

                SteerWake::Received(steer)
            }
            joined = poll_posting(&mut self.posting), if self.posting.is_some() => {
                match self.posting.take() {
                    Some(post) => SteerWake::Posted(post.inbox, post.command_id, joined),
                    None => pending().await,
                }
            }
            _ = sleep_until(deadline.unwrap_or_else(Instant::now)), if deadline.is_some() => {
                SteerWake::HoldExpired
            }
            else => pending().await,
        }
    }
}

async fn poll_posting(posting: &mut Option<Posting>) -> Posted {
    match posting {
        Some(post) => (&mut post.task).await,
        None => pending().await,
    }
}
