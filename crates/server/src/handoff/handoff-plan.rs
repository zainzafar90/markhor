use markhor_contract::handoff::{
    AgentRef, AgentSwitched, PendingSwitch, SwitchKind, SwitchSession,
};
use markhor_contract::ids::NativeSessionId;

use crate::conversation::create::DEFAULT_MODEL;
use crate::handoff::controls::carry;
use crate::handoff::key::AgentKey;
use crate::handoff::sessions::SessionEntry;
use crate::handoff::state::ChatAgent;
use crate::op_error::OpError;

/* the pick, already validated at the edge */
pub struct Pick {
    pub target: AgentKey,
    pub model: Option<String>,
    pub effort: Option<String>,
    pub fresh: bool,
}

pub struct PlanInput<'a> {
    pub chat: &'a ChatAgent,
    pub pick: &'a Pick,
    /* the target agent's own session in this chat */
    pub entry: Option<SessionEntry>,
    pub has_history: bool,
    pub new_session: NativeSessionId,
}

pub enum Plan {
    Unchanged,
    Switch(Box<AgentSwitched>),
}

fn fresh_session(id: NativeSessionId) -> SwitchSession {
    SwitchSession {
        native_session_id: id,
        resume_session_id: None,
    }
}

fn resumed(entry: &SessionEntry) -> SwitchSession {
    SwitchSession {
        native_session_id: entry.native_session_id.clone(),
        resume_session_id: Some(entry.native_session_id.clone()),
    }
}

/* the same agent on another account keeps its model */
fn same_family(a: &AgentKey, b: &AgentKey) -> bool {
    a.harness == b.harness && a.acp_agent == b.acp_agent
}

fn agent_of(pick: &Pick, model: String) -> AgentRef {
    AgentRef {
        harness: pick.target.harness,
        acp_agent: pick.target.acp_agent.clone(),
        model,
        account: pick.target.account,
    }
}

/* the chat has no turns: nothing to hand over, no divider */
fn plain_change(input: &PlanInput<'_>) -> Result<Plan, OpError> {
    let (chat, pick) = (input.chat, input.pick);
    let changes = pick.target != chat.key;

    if !changes && !pick.fresh {
        return Ok(Plan::Unchanged);
    }

    let carried = carry(
        &chat.controls,
        &pick.target,
        pick.effort.as_deref(),
        changes,
    )?;
    let kept = same_family(&pick.target, &chat.key).then(|| chat.model.clone());
    let model = pick
        .model
        .clone()
        .or(kept)
        .unwrap_or_else(|| DEFAULT_MODEL.to_owned());

    Ok(Plan::Switch(Box::new(AgentSwitched {
        agent: agent_of(pick, model),
        controls: carried.controls,
        session: fresh_session(input.new_session.clone()),
        pending: None,
    })))
}

/* picking the agent the last turn ran on puts everything back */
fn undo_pick(input: &PlanInput<'_>) -> Result<Plan, OpError> {
    let (from, from_controls) = input.chat.baseline();
    let model = input.pick.model.clone().unwrap_or(from.model);
    let session = match &input.entry {
        Some(entry) if !entry.stale => resumed(entry),
        _ => fresh_session(input.new_session.clone()),
    };

    Ok(Plan::Switch(Box::new(AgentSwitched {
        agent: agent_of(input.pick, model),
        controls: from_controls,
        session,
        pending: None,
    })))
}

fn kind_of(same_agent: bool, entry: Option<&SessionEntry>) -> SwitchKind {
    match (same_agent, entry) {
        (true, _) => SwitchKind::Fresh,
        (false, Some(entry)) if entry.stale => SwitchKind::StartedFresh,
        _ => SwitchKind::Switched,
    }
}

fn hand_over(input: &PlanInput<'_>) -> Result<Plan, OpError> {
    let (from, from_controls) = input.chat.baseline();
    let pick = input.pick;
    let same_agent = pick.target == AgentKey::of(&from);
    let carried = carry(
        &from_controls,
        &pick.target,
        pick.effort.as_deref(),
        !same_agent,
    )?;
    let usable = input
        .entry
        .as_ref()
        .filter(|entry| !entry.stale && !same_agent);
    let model = pick.model.clone().unwrap_or_else(|| {
        match same_family(&pick.target, &AgentKey::of(&from)) {
            true => from.model.clone(),
            false => DEFAULT_MODEL.to_owned(),
        }
    });

    Ok(Plan::Switch(Box::new(AgentSwitched {
        agent: agent_of(pick, model),
        controls: carried.controls,
        session: usable.map_or_else(|| fresh_session(input.new_session.clone()), resumed),
        pending: Some(PendingSwitch {
            from,
            from_controls,
            kind: kind_of(same_agent, input.entry.as_ref()),
            resumes: usable.is_some(),
            mode_note: carried.note,
            moved_from: None,
        }),
    })))
}

pub fn plan_switch(input: &PlanInput<'_>) -> Result<Plan, OpError> {
    let (chat, pick) = (input.chat, input.pick);

    if !input.has_history {
        return plain_change(input);
    }

    let at_baseline = pick.target == AgentKey::of(&chat.baseline().0);

    match (at_baseline, pick.fresh, chat.pending.is_some()) {
        (true, false, true) => undo_pick(input),
        (true, false, false) => Err(OpError::invalid(
            "the chat is already on this agent; change the model from the model picker",
        )),
        _ => hand_over(input),
    }
}

#[cfg(test)]
#[path = "handoff-plan-account-tests.rs"]
mod account_tests;
#[cfg(test)]
#[path = "handoff-plan-tests.rs"]
mod tests;
