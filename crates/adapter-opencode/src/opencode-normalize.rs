use std::collections::{BTreeMap, HashMap, HashSet};

use markhor_contract::adapter::AdapterEvent;

use crate::approval::Ask;
use crate::bus::{BusEvent, Frame, Kind, Native, SteerNote};
use crate::context_window::{compacted, compaction_failed, step_fill};
use crate::payload::Tokens;

const MAX_CHILDREN: usize = 1024;

#[path = "normalize-retry.rs"]
mod retry;

#[derive(Debug, Default)]
pub struct Step {
    pub relevant: bool,
    pub events: Vec<AdapterEvent>,
    pub ask: Option<Ask>,
    pub steer: Option<SteerNote>,
    pub end: Option<Native>,
    /* tool id and the shell running it */
    pub shell: Option<(String, String)>,
}

pub struct Normalizer {
    pub(crate) session: String,
    pub(crate) children: HashSet<String>,
    pub(crate) asked: HashSet<String>,
    pub(crate) started: bool,
    /* after a reconnect text comes from snapshots */
    pub(crate) degraded: bool,
    pub(crate) names: HashMap<String, String>,
    pub(crate) sent_text: HashMap<(String, Kind), usize>,
    pub(crate) calls: HashSet<String>,
    pub(crate) results: HashSet<String>,
    pub(crate) usage: BTreeMap<String, Tokens>,
    pub(crate) session_total: Option<Tokens>,
    /* the last own step; a compaction clears it */
    pub(crate) last_fill: Option<u64>,
    /* stream and recovery may both report it */
    pub(crate) compacted: bool,
    pub(crate) retry_warned: bool,
}

impl Normalizer {
    pub fn new(session: &str) -> Self {
        Self {
            session: session.to_owned(),
            children: HashSet::new(),
            asked: HashSet::new(),
            started: false,
            degraded: false,
            names: HashMap::new(),
            sent_text: HashMap::new(),
            calls: HashSet::new(),
            results: HashSet::new(),
            usage: BTreeMap::new(),
            session_total: None,
            last_fill: None,
            compacted: false,
            retry_warned: false,
        }
    }

    pub(crate) fn compaction_seen(&mut self) -> Option<AdapterEvent> {
        if self.compacted {
            return None;
        }

        self.compacted = true;
        self.last_fill = None;

        Some(compacted())
    }

    /* nested sub-agents ask and spend too */
    fn watches(&self, session: &str) -> bool {
        session == self.session || self.children.contains(session)
    }

    pub(crate) fn watched_sessions(&self) -> Vec<String> {
        std::iter::once(self.session.clone())
            .chain(self.children.iter().cloned())
            .collect()
    }

    pub fn frame(&mut self, frame: Frame) -> Step {
        let own = frame.session == self.session;
        let child = self.children.contains(&frame.session);

        match frame.event {
            BusEvent::ChildCreated { parent } if self.watches(&parent) => {
                if self.children.len() < MAX_CHILDREN {
                    self.children.insert(frame.session);
                }

                Step::relevant(Vec::new())
            }
            BusEvent::Permission(asked) if own || child => self.permission(frame.session, asked),
            BusEvent::Question { id } if own || child => self.question(frame.session, id),
            BusEvent::Form { id, title, fields } if own || child => {
                self.form(frame.session, id, &title, &fields)
            }
            BusEvent::PermissionSettled { id } if own || child => {
                Step::asking(Vec::new(), Ask::Settled { id })
            }
            _ if child => Step::relevant(Vec::new()),
            _ if !own => Step::default(),
            BusEvent::Retry { attempt, failure } => self.retry(attempt, failure),
            event => self.own(event),
        }
    }

    fn own(&mut self, event: BusEvent) -> Step {
        let mut step = Step::relevant(Vec::new());

        match event {
            BusEvent::ExecutionStarted => {
                self.started = true;
                step.steer = Some(SteerNote::Resumed);
            }
            BusEvent::InboxDelivered(id) => step.steer = Some(SteerNote::Delivered(id)),
            BusEvent::InboxCancelled(id) => step.steer = Some(SteerNote::Cancelled(id)),
            BusEvent::ExecutionEnded(native) if self.started => step.end = Some(native),
            BusEvent::ExecutionEnded(_) => tracing::debug!("ignored terminal frame before start"),
            BusEvent::StepEnded { message, tokens } => {
                self.started = true;
                self.last_fill = Some(step_fill(&tokens));
                self.usage.insert(message, tokens);
            }
            BusEvent::CompactionStarted(trigger) => {
                step.events.push(AdapterEvent::Compacting(trigger));
            }
            BusEvent::Compacted => step.events.extend(self.compaction_seen()),
            BusEvent::CompactionFailed(failure) => step.events.push(compaction_failed(&failure)),
            BusEvent::SideUsage { id, tokens } => {
                self.usage.insert(format!("usage:{id}"), tokens);
            }
            BusEvent::SessionTotal(tokens) => self.session_total = Some(tokens),
            BusEvent::Delta {
                message,
                kind,
                text,
            } => {
                self.started = true;

                if !self.degraded {
                    step.events.extend(self.delta(message, kind, &text));
                }
            }
            BusEvent::ToolNamed { tool, name } => {
                self.names.insert(tool, name);
            }
            BusEvent::ToolCalled { tool, input } => {
                step.events.extend(self.call(tool, None, input))
            }
            BusEvent::ToolShell { tool, shell } => step.shell = Some((tool, shell)),
            BusEvent::ToolDone {
                tool,
                is_error,
                output,
            } => step.events.extend(self.result(tool, is_error, output)),
            _ => {}
        }

        step
    }
}

impl Step {
    pub fn relevant(events: Vec<AdapterEvent>) -> Self {
        Self {
            relevant: true,
            events,
            ask: None,
            steer: None,
            end: None,
            shell: None,
        }
    }

    pub fn asking(events: Vec<AdapterEvent>, ask: Ask) -> Self {
        Self {
            ask: Some(ask),
            ..Self::relevant(events)
        }
    }
}
