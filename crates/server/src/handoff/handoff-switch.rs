use markhor_contract::agent_options::AgentOptions;
use markhor_contract::event::Event;
use markhor_contract::handoff::{AgentSwitched, SwitchAgentReply, SwitchAgentRequest};
use markhor_contract::ids::{ConversationId, NativeSessionId};
use markhor_contract::reply::ErrorCode;
use rusqlite::Connection;

use crate::account::store::require_active;
use crate::adapter_select::Adapters;
use crate::command::active::active_run;
use crate::conversation::acp::acp_choice;
use crate::conversation::controls::valid_effort;
use crate::conversation::settings::valid_model_name;
use crate::conversation::settings_options::save_options;
use crate::conversation::settings_stored::stored_settings;
use crate::handoff::apply::apply_switched;
use crate::handoff::key::AgentKey;
use crate::handoff::plan::{Pick, Plan, PlanInput, plan_switch};
use crate::handoff::sessions::find_entry;
use crate::handoff::state::{ChatAgent, has_history, read_agent};
use crate::journal::append::{NewEvent, append, now};
use crate::op_error::OpError;
use crate::rewind::turns::last_shown_ordinal;
use crate::store::handle::Store;
use crate::store::open::EnvironmentMeta;
use crate::transfer::moves::refuse_if_leaving;

pub const RUNNING_TEXT: &str = "Wait for the turn to end, or Stop it";
const STALE_TEXT: &str = "This chat changed. Pick the agent again.";

fn refuse_if_running(conn: &Connection, chat: ConversationId) -> Result<(), OpError> {
    if active_run(conn, chat)?.is_some() {
        return Err(OpError::rejected(ErrorCode::SwitchRunning, RUNNING_TEXT));
    }

    Ok(())
}

/* account must be live and belong to agent */
fn require_account(conn: &Connection, request: &SwitchAgentRequest) -> Result<(), OpError> {
    let Some(id) = request.account else {
        return Ok(());
    };
    let row = require_active(conn, id)?;

    if row.harness != request.harness {
        return Err(OpError::invalid(format!(
            "{} is an account of {}, not {}",
            row.label,
            row.harness.as_str(),
            request.harness.as_str()
        )));
    }

    Ok(())
}

fn validated(
    conn: &Connection,
    request: &SwitchAgentRequest,
    adapters: &Adapters,
) -> Result<Pick, OpError> {
    if adapters.get(request.harness).is_none() {
        return Err(OpError::rejected(
            ErrorCode::Unsupported,
            format!("{} is not enabled on this server", request.harness.as_str()),
        ));
    }

    let acp = acp_choice(request.harness, request.acp_agent.as_ref(), adapters)?;

    require_account(conn, request)?;

    Ok(Pick {
        target: AgentKey {
            harness: request.harness,
            acp_agent: acp,
            account: request.account,
        },
        model: request.model.as_deref().map(valid_model_name).transpose()?,
        effort: request.effort.as_deref().map(valid_effort).transpose()?,
        fresh: request.fresh,
    })
}

/* another device switched since the sheet opened */
fn refuse_if_agent_moved(
    request: &SwitchAgentRequest,
    chat_agent: &ChatAgent,
) -> Result<(), OpError> {
    let Some(expected) = &request.expected_agent else {
        return Ok(());
    };

    if AgentKey::of(expected) != chat_agent.key {
        return Err(OpError::rejected(ErrorCode::SwitchStale, STALE_TEXT));
    }

    Ok(())
}

/* in caller's transaction; journals pick and changed settings */
pub fn switch_in(
    tx: &Connection,
    meta: EnvironmentMeta,
    adapters: &Adapters,
    chat: ConversationId,
    request: &SwitchAgentRequest,
) -> Result<Option<AgentSwitched>, OpError> {
    refuse_if_leaving(tx, chat)?;
    refuse_if_running(tx, chat)?;

    if last_shown_ordinal(tx, chat)? != request.last_ordinal {
        return Err(OpError::rejected(ErrorCode::SwitchStale, STALE_TEXT));
    }

    let chat_agent = read_agent(tx, chat)?;

    refuse_if_agent_moved(request, &chat_agent)?;

    let pick = validated(tx, request, adapters)?;
    let input = PlanInput {
        chat: &chat_agent,
        entry: find_entry(tx, chat, &pick.target)?,
        has_history: has_history(tx, chat)?,
        new_session: NativeSessionId(uuid::Uuid::now_v7().to_string()),
        pick: &pick,
    };
    let Plan::Switch(switched) = plan_switch(&input)? else {
        return Ok(None);
    };
    let switched = *switched;
    let subagents = stored_settings(tx, chat)?.current.subagents;
    let at = now(tx)?;

    apply_switched(tx, chat, &switched)?;
    save_options(tx, chat, AgentOptions::default())?;
    journal(
        tx,
        meta,
        &at,
        chat,
        Event::ConversationAgentSwitched(switched.clone()),
    )?;
    journal(
        tx,
        meta,
        &at,
        chat,
        Event::ConversationSettingsChanged {
            subagents,
            default_model: switched.agent.model.clone(),
            permission_mode: switched.controls.permission_mode,
            plan: switched.controls.plan,
            effort: switched.controls.effort.clone(),
            agent_options: Default::default(),
        },
    )?;

    Ok(Some(switched))
}

fn journal(
    tx: &Connection,
    meta: EnvironmentMeta,
    at: &str,
    chat: ConversationId,
    event: Event,
) -> Result<(), OpError> {
    let new = NewEvent {
        conversation_id: chat,
        run_id: None,
        command_id: None,
        event,
    };

    append(tx, meta, at, new).map(|_| ())
}

pub async fn switch_agent(
    store: &Store,
    adapters: &Adapters,
    chat: ConversationId,
    request: SwitchAgentRequest,
) -> Result<SwitchAgentReply, OpError> {
    let meta = store.meta();
    let adapters = adapters.clone();

    store
        .write(move |tx| {
            let changed = switch_in(tx, meta, &adapters, chat, &request)?;
            let switched = match changed.clone() {
                Some(switched) => switched,
                None => read_agent(tx, chat)?.snapshot(),
            };

            Ok(SwitchAgentReply {
                environment_id: meta.environment_id,
                changed: changed.is_some(),
                switched,
            })
        })
        .await
}
