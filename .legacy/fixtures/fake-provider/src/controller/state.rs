use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::event::{Event, Kind, identifier};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    Idle,
    DispatchUnknown,
    NativeAccepted,
    AwaitingApproval,
    ApprovalResolved,
    ResultObserved,
    Succeeded,
    Denied,
    Unknown,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct State {
    pub version: u8,
    pub command_id: Option<String>,
    pub mode: Option<String>,
    pub run_id: Option<String>,
    pub request_id: Option<String>,
    pub outcome: Outcome,
    pub raw_events: Vec<Value>,
}

impl State {
    pub fn idle() -> Self {
        Self {
            version: 1,
            command_id: None,
            mode: None,
            run_id: None,
            request_id: None,
            outcome: Outcome::Idle,
            raw_events: Vec::new(),
        }
    }

    pub fn begin(&self, id: &str, mode: &str) -> Result<Self, String> {
        if self.outcome != Outcome::Idle || !matches!(mode, "plain" | "approval") {
            return Err("dispatch requires an idle controller and a valid mode".into());
        }
        identifier(id)?;
        let mut next = Self::idle();
        next.command_id = Some(id.into());
        next.mode = Some(mode.into());
        next.outcome = Outcome::DispatchUnknown;
        Ok(next)
    }

    pub fn unfinished(&self) -> bool {
        self.command_id.is_some() && !matches!(self.outcome, Outcome::Succeeded | Outcome::Denied)
    }

    pub fn observe(&self, raw: Value) -> Result<Self, String> {
        let event = Event::decode(&raw)?;
        if !self.unfinished() || self.raw_events.len() >= 5 {
            return Err("no unfinished intent or event limit reached".into());
        }
        if self.command_id.as_deref() != Some(event.command_id.as_str())
            || self.run_id.as_ref().is_some_and(|id| id != &event.run_id)
        {
            return Err("native event identity mismatch".into());
        }
        let last = self.raw_events.last();
        let kind = last.and_then(|value| value["type"].as_str());
        let approved = last.and_then(|value| value["approved"].as_bool());
        let outcome = match event.kind {
            Kind::Ack if last.is_none() => Outcome::NativeAccepted,
            Kind::ApprovalRequested
                if self.mode.as_deref() == Some("approval")
                    && matches!(kind, None | Some("fake.ack")) =>
            {
                Outcome::AwaitingApproval
            }
            Kind::ApprovalResolved
                if kind == Some("fake.approval_requested")
                    && self.request_id == event.request_id =>
            {
                Outcome::ApprovalResolved
            }
            Kind::Effect
                if (self.mode.as_deref() == Some("plain")
                    && matches!(kind, None | Some("fake.ack")))
                    || (kind == Some("fake.approval_resolved") && approved == Some(true)) =>
            {
                Outcome::ResultObserved
            }
            Kind::Completed
                if kind == Some("fake.side_effect_result")
                    && event.outcome.as_deref() == Some("succeeded") =>
            {
                Outcome::Succeeded
            }
            Kind::Completed
                if kind == Some("fake.approval_resolved")
                    && approved == Some(false)
                    && event.outcome.as_deref() == Some("denied") =>
            {
                Outcome::Denied
            }
            _ => return Err("native event order or outcome mismatch".into()),
        };
        let mut next = self.clone();
        next.run_id = Some(event.run_id);
        if event.request_id.is_some() {
            next.request_id = event.request_id;
        }
        next.outcome = outcome;
        next.raw_events.push(raw);
        Ok(next)
    }

    pub fn validate(&self) -> Result<(), String> {
        let mut rebuilt = Self::idle();
        match (&self.command_id, &self.mode) {
            (Some(id), Some(mode)) => rebuilt = rebuilt.begin(id, mode)?,
            (None, None) => {}
            _ => return Err("inconsistent intent".into()),
        }
        for event in &self.raw_events {
            rebuilt = rebuilt.observe(event.clone())?;
        }
        if self.outcome == Outcome::Unknown && rebuilt.unfinished() {
            rebuilt.outcome = Outcome::Unknown;
        }
        if self != &rebuilt {
            return Err("inconsistent persisted state".into());
        }
        Ok(())
    }
}
