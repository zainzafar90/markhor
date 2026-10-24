use std::collections::{BTreeMap, HashMap, HashSet};

use zenro_contract::adapter::AdapterEvent;

use crate::payload::Tokens;
use crate::wire::{BusEvent, Frame, Kind, Native};

pub const NO_APPROVALS: &str = "Zenro has no approvals yet";

const MAX_CHILDREN: usize = 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rejection {
    pub session: String,
    pub permission: String,
}

#[derive(Debug, Default)]
pub struct Step {
    pub relevant: bool,
    pub events: Vec<AdapterEvent>,
    pub reject: Option<Rejection>,
    pub end: Option<Native>,
}

pub struct Normalizer {
    pub(crate) session: String,
    children: HashSet<String>,
    pub(crate) started: bool,
    /* after a reconnect text comes from snapshots */
    pub(crate) degraded: bool,
    pub(crate) names: HashMap<String, String>,
    pub(crate) sent_text: HashMap<(String, Kind), usize>,
    pub(crate) calls: HashSet<String>,
    pub(crate) results: HashSet<String>,
    pub(crate) usage: BTreeMap<String, Tokens>,
}

impl Normalizer {
    pub fn new(session: &str) -> Self {
        Self {
            session: session.to_owned(),
            children: HashSet::new(),
            started: false,
            degraded: false,
            names: HashMap::new(),
            sent_text: HashMap::new(),
            calls: HashSet::new(),
            results: HashSet::new(),
            usage: BTreeMap::new(),
        }
    }

    pub fn frame(&mut self, frame: Frame) -> Step {
        let own = frame.session == self.session;
        let child = self.children.contains(&frame.session);

        match frame.event {
            BusEvent::ChildCreated { parent } if parent == self.session => {
                if self.children.len() < MAX_CHILDREN {
                    self.children.insert(frame.session);
                }

                Step::relevant(Vec::new())
            }
            BusEvent::Permission { id, action, tool } if own || child => {
                self.permission(frame.session, id, &action, tool)
            }
            _ if child => Step::relevant(Vec::new()),
            _ if !own => Step::default(),
            event => self.own(event),
        }
    }

    fn own(&mut self, event: BusEvent) -> Step {
        let mut step = Step::relevant(Vec::new());

        match event {
            BusEvent::ExecutionStarted => self.started = true,
            BusEvent::ExecutionEnded(native) if self.started => step.end = Some(native),
            BusEvent::ExecutionEnded(_) => tracing::debug!("ignored terminal frame before start"),
            BusEvent::StepEnded { message, tokens } => {
                self.started = true;
                self.usage.insert(message, tokens);
            }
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
            BusEvent::ToolDone {
                tool,
                is_error,
                output,
            } => step.events.extend(self.result(tool, is_error, output)),
            _ => {}
        }

        step
    }

    fn permission(
        &mut self,
        session: String,
        id: String,
        action: &str,
        tool: Option<String>,
    ) -> Step {
        let tool_id = tool.unwrap_or_else(|| format!("permission:{id}"));
        let output = format!("Rejected permission request ({action}): {NO_APPROVALS}");

        let mut step = Step::relevant(self.result(tool_id, true, output).into_iter().collect());

        step.reject = Some(Rejection {
            session,
            permission: id,
        });

        step
    }
}

impl Step {
    pub fn relevant(events: Vec<AdapterEvent>) -> Self {
        Self {
            relevant: true,
            events,
            reject: None,
            end: None,
        }
    }
}
