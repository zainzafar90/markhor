use markhor_contract::adapter::{AdapterEvent, TurnEndStatus, TurnRequest};
use markhor_contract::ids::NativeSessionId;

use super::{Driver, Outcome};
use crate::agent_process::{Applied, Carry};
use crate::ending::TurnEnd;
use crate::normalize::Stop;
use crate::wire::Frame;
use crate::wire_control::{effort_line, set_model_line};

/* earlier output is not this turn's */
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fence {
    Open,
    /* until the CLI takes up this prompt uuid */
    Command(String),
    /* until a wake turn's result */
    Boundary,
}

impl Fence {
    pub fn for_reuse(carry: &Carry, prompt: &str) -> Self {
        match (carry.reports_lifecycle, carry.wake_open) {
            (true, _) => Self::Command(prompt.to_owned()),
            (false, true) => Self::Boundary,
            (false, false) => Self::Open,
        }
    }

    /* false: the frame belongs to an earlier turn */
    pub fn admits(&mut self, frame: &Frame) -> bool {
        let lifted = match (&*self, frame) {
            (Self::Open, _) => return true,
            (Self::Command(prompt), Frame::Lifecycle(lifecycle)) => {
                lifecycle.command_uuid == *prompt && lifecycle.taken_up()
            }
            (Self::Boundary, Frame::Result(_)) => true,
            _ => false,
        };

        if lifted {
            *self = Self::Open;
        }

        false
    }
}

/* the CLI may switch plan mode itself */
const PLAN_TOOLS: [&str; 2] = ["ExitPlanMode", "EnterPlanMode"];

pub fn is_plan_tool(name: &str) -> bool {
    PLAN_TOOLS.contains(&name)
}

pub(super) fn switches_plan(event: &AdapterEvent) -> bool {
    matches!(event, AdapterEvent::ToolCall { name, .. } if is_plan_tool(name))
}

impl Driver {
    /* settings, the start event, then held asks */
    pub async fn resume(&mut self, request: &TurnRequest, prompt: &str) -> Option<Outcome> {
        let wanted = Applied::of(request);
        let reported = match wanted.model != self.carry.applied.model {
            true => wanted.model.clone(),
            false => self.carry.model.clone(),
        };

        self.fence = Fence::for_reuse(&self.carry, prompt);
        self.apply_live(request, wanted);

        if let Some(model) = reported {
            self.normalizer.resume(&model);

            let started = AdapterEvent::SessionStarted {
                native_session_id: NativeSessionId(request.native_session_id.0.clone()),
                model,
            };

            if self.events.send(started).await.is_err() {
                return Some(Outcome::ConsumerGone);
            }
        }

        self.replay_held().await
    }

    pub async fn replay_held(&mut self) -> Option<Outcome> {
        for line in std::mem::take(&mut self.carry.held) {
            if let Some(outcome) = self.on_line(&line).await {
                return Some(outcome);
            }
        }

        None
    }

    /* written before the prompt, read in order */
    fn apply_live(&mut self, request: &TurnRequest, wanted: Applied) {
        if wanted.model != self.carry.applied.model {
            let id = format!("markhor-model-{}", request.run_id);

            self.stdin
                .send(set_model_line(&id, wanted.model.as_deref()));
            self.settings_requests.push(id);
        }

        if let (Some(effort), true) = (&wanted.effort, wanted.effort != self.carry.applied.effort) {
            let id = format!("markhor-effort-{}", request.run_id);

            self.stdin.send(effort_line(&id, effort));
            self.settings_requests.push(id);
        }

        self.carry.applied = wanted;
    }

    /* never finish a turn on the old model */
    pub(super) fn refused_settings(&mut self, frame: &Frame) -> Option<Outcome> {
        let Frame::ControlResponse(response) = frame else {
            return None;
        };
        let ours = self
            .settings_requests
            .iter()
            .any(|id| id == response.request_id());
        let error = response.failure().filter(|_| ours)?;
        let end = TurnEnd::new(
            TurnEndStatus::Failed,
            Some(format!(
                "Claude could not change its model or effort: {error}"
            )),
        );

        Some(Outcome::Stopped(Stop::Reject(end)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wire::parse_frame;

    fn frame(line: &str) -> Frame {
        parse_frame(line).unwrap()
    }

    #[test]
    fn a_lifecycle_fence_drops_everything_until_its_own_prompt_starts() {
        let mut fence = Fence::Command("ours".into());
        let stale = frame(r#"{"type":"result","subtype":"success"}"#);
        let other = frame(r#"{"type":"command_lifecycle","command_uuid":"x","state":"started"}"#);
        let ours = frame(r#"{"type":"command_lifecycle","command_uuid":"ours","state":"started"}"#);

        assert!(!fence.admits(&stale));
        assert!(!fence.admits(&other));
        assert!(!fence.admits(&ours));
        assert!(fence.admits(&stale), "the turn's own output passes");
    }

    #[test]
    fn a_boundary_fence_drops_the_open_wake_up_to_its_result() {
        let mut fence = Fence::Boundary;
        let text = frame(r#"{"type":"assistant","message":{"content":[]}}"#);
        let result = frame(r#"{"type":"result","subtype":"success"}"#);

        assert!(!fence.admits(&text));
        assert!(!fence.admits(&result));
        assert!(fence.admits(&text));
    }
}
