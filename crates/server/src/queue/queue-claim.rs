use std::path::PathBuf;

use markhor_contract::acp_agent::AcpAgentId;
use markhor_contract::adapter::SessionCut;
use markhor_contract::agent_controls::TurnControls;
use markhor_contract::chat_settings::Subagents;
use markhor_contract::harness::Harness;
use markhor_contract::ids::{CommandId, ConversationId, NativeSessionId, RunId};
use rusqlite::{Connection, OptionalExtension, params};

use crate::account::spawn::config_dir;
use crate::account::store::stored_account;
use crate::command::receipt::{parse_harness, parse_uuid};
use crate::conversation::acp::stored_acp_agent;
use crate::conversation::controls::{effort_arg, parse_mode, parse_plan};
use crate::conversation::create::DEFAULT_MODEL;
use crate::conversation::settings::parse_subagents;
use crate::conversation::settings_options::parse_options;
use crate::journal::append::now;
use crate::op_error::OpError;
use crate::queue::claim_session::{UNBOUNDED_FORK, is_unbounded, session_for, unspent_id};
use crate::queue::ready::READY;
use crate::schedule::guards::scheduled_over_cap;

#[derive(Debug, Clone)]
pub struct Claim {
    pub conversation_id: ConversationId,
    pub command_id: CommandId,
    pub run_id: RunId,
    pub harness: Harness,
    pub text: String,
    pub model: Option<String>,
    pub cwd: String,
    pub native_session_id: NativeSessionId,
    pub resume: bool,
    pub subagents: Subagents,
    pub controls: TurnControls,
    pub cut: Option<SessionCut>,
    pub acp_agent: Option<AcpAgentId>,
    /* the account's config folder; none: the Default account */
    pub config_dir: Option<PathBuf>,
    pub switching: bool,
    /* the chat whose agent started this one */
    pub parent: Option<ConversationId>,
    /* set: end the command instead of running it */
    pub refusal: Option<&'static str>,
}

/* step 1: claim; held agents are skipped */
pub fn claim_next(
    conn: &Connection,
    conversation_id: ConversationId,
    run_id: RunId,
    held: &[Harness],
) -> Result<Option<Claim>, OpError> {
    /* a pick ignores the old agent's cut */
    let sql = format!(
        "SELECT q.command_id, COALESCE(q.edited_text, r.text),
                CASE WHEN r.harness = c.harness AND r.seq > COALESCE(
                    (SELECT MAX(j.seq) FROM journal j
                     WHERE j.type = 'conversation.agent_switched'
                       AND j.conversation_id = c.conversation_id), 0)
                    THEN r.snapshot_model ELSE c.default_model END,
                r.cwd, c.native_session_id, c.resume_session_id, c.harness, c.subagents,
                c.permission_mode, c.plan, c.effort,
                CASE WHEN c.pending_switch IS NULL THEN c.cut END, c.acp_agent,
                c.pending_switch IS NOT NULL, c.account_id,
                (SELECT a.parent_conversation_id FROM agent_creations a
                 WHERE a.result_id = c.conversation_id AND a.kind = 'chat'), c.agent_options
         FROM command_states q
         JOIN conversations c ON c.conversation_id = q.conversation_id
         JOIN receipts r ON r.command_id = q.command_id
         WHERE q.conversation_id = ?1 AND {READY}
         ORDER BY q.queue_position LIMIT 1"
    );

    let next = conn
        .query_row(&sql, params![conversation_id.to_string()], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
                row.get::<_, String>(4)?,
                row.get::<_, Option<String>>(5)?,
                row.get::<_, String>(6)?,
                row.get::<_, String>(7)?,
                [row.get::<_, String>(8)?, row.get(9)?, row.get(10)?],
                row.get::<_, Option<String>>(11)?,
                row.get::<_, Option<String>>(12)?,
                row.get::<_, bool>(13)?,
                row.get::<_, Option<String>>(14)?,
                row.get::<_, Option<String>>(15)?,
                row.get::<_, Option<String>>(16)?,
            ))
        })
        .optional()?;

    let Some((
        command_id,
        text,
        model,
        cwd,
        generated,
        reported,
        harness,
        subagents,
        controls,
        stored_cut,
        acp_agent,
        switching,
        account,
        parent,
        options,
    )) = next
    else {
        return Ok(None);
    };

    let harness_kind = parse_harness(&harness)?;

    if held.contains(&harness_kind) {
        return Ok(None);
    }

    let controls = TurnControls {
        options: parse_options(options.as_deref())?,
        ..parse_controls(controls)?
    };

    let refusal = scheduled_over_cap(conn, &command_id, harness_kind, controls.permission_mode)?
        .then_some("A scheduled run does not start in full access; set the chat back first.");

    let generated = unspent_id(conn, conversation_id, generated, reported.as_ref())?;
    let (native_session_id, resume, cut) = session_for(generated, reported, stored_cut)?;
    let refusal = refusal.or_else(|| is_unbounded(cut.as_ref()).then_some(UNBOUNDED_FORK));
    let config_dir = config_dir(conn, stored_account(account.clone())?)?;

    let claimed = conn.execute(
        "UPDATE command_states SET status = 'dispatching', run_id = ?2
         WHERE command_id = ?1 AND status = 'queued'",
        params![command_id, run_id.to_string()],
    )?;

    if claimed != 1 {
        return Ok(None);
    }

    conn.execute(
        "INSERT INTO run_dispatches (run_id, command_id, native_session_id, resume, dispatched_at,
             recovery_session_id, harness, acp_agent, account_id)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        params![
            run_id.to_string(),
            command_id,
            native_session_id,
            resume,
            now(conn)?,
            cut.is_none().then_some(&native_session_id),
            harness,
            acp_agent,
            account
        ],
    )?;

    Ok(Some(Claim {
        conversation_id,
        command_id: CommandId(parse_uuid(&command_id)?),
        run_id,
        harness: harness_kind,
        text,
        model: (model != DEFAULT_MODEL).then_some(model),
        cwd,
        native_session_id: NativeSessionId(native_session_id),
        resume,
        subagents: parse_subagents(&subagents)?,
        controls,
        cut,
        acp_agent: stored_acp_agent(acp_agent)?,
        config_dir,
        switching,
        parent: parent
            .map(|id| parse_uuid(&id).map(ConversationId))
            .transpose()?,
        refusal,
    }))
}

fn parse_controls([mode, plan, effort]: [String; 3]) -> Result<TurnControls, OpError> {
    Ok(TurnControls {
        permission_mode: parse_mode(&mode)?,
        plan: parse_plan(&plan)?,
        effort: effort_arg(effort),
        options: Default::default(),
    })
}

#[cfg(test)]
#[path = "queue-claim-tests.rs"]
mod tests;
