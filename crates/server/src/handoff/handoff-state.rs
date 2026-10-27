use rusqlite::{Connection, OptionalExtension, params};
use zenro_contract::agent_controls::PlanMode;
use zenro_contract::handoff::{AgentRef, AgentSwitched, ControlSet, SwitchSession};
use zenro_contract::ids::{ConversationId, NativeSessionId};

use crate::conversation::controls::{parse_mode, parse_plan};
use crate::handoff::controls::carry;
use crate::handoff::key::AgentKey;
use crate::handoff::pending::{StoredPending, decode};
use crate::op_error::OpError;

/* what the chat's next turn would run on */
#[derive(Debug, Clone)]
pub struct ChatAgent {
    pub key: AgentKey,
    pub model: String,
    pub controls: ControlSet,
    pub native: NativeSessionId,
    pub resume: Option<NativeSessionId>,
    pub pending: Option<StoredPending>,
}

const SQL: &str = "SELECT harness, acp_agent, default_model, permission_mode, plan, effort,
        native_session_id, resume_session_id, pending_switch, account_id
    FROM conversations WHERE conversation_id = ?1";

type Raw = (
    (String, Option<String>, String, Option<String>),
    [String; 3],
    (String, Option<String>, Option<String>),
);

pub fn read_agent(conn: &Connection, chat: ConversationId) -> Result<ChatAgent, OpError> {
    let raw: Option<Raw> = conn
        .query_row(SQL, params![chat.to_string()], |row| {
            Ok((
                (row.get(0)?, row.get(1)?, row.get(2)?, row.get(9)?),
                [row.get(3)?, row.get(4)?, row.get(5)?],
                (row.get(6)?, row.get(7)?, row.get(8)?),
            ))
        })
        .optional()?;
    let Some(((harness, acp, model, account), [mode, plan, effort], (native, resume, pending))) =
        raw
    else {
        return Err(OpError::not_found("conversation not found"));
    };

    Ok(ChatAgent {
        key: AgentKey::from_columns(&harness, acp, account)?,
        model,
        controls: ControlSet {
            permission_mode: parse_mode(&mode)?,
            plan: parse_plan(&plan)?,
            effort,
        },
        native: NativeSessionId(native),
        resume: resume.map(NativeSessionId),
        pending: decode(pending.as_deref())?,
    })
}

/* a run, a reported session or a fork gives the chat turns to hand over */
pub fn has_history(conn: &Connection, chat: ConversationId) -> Result<bool, OpError> {
    let found = conn.query_row(
        "SELECT EXISTS (SELECT 1 FROM command_states WHERE conversation_id = ?1
                        AND run_id IS NOT NULL)
             OR EXISTS (SELECT 1 FROM conversations WHERE conversation_id = ?1
                        AND resume_session_id IS NOT NULL)
             OR EXISTS (SELECT 1 FROM forks WHERE conversation_id = ?1)
             OR EXISTS (SELECT 1 FROM chat_moves WHERE conversation_id = ?1
                        AND direction = 'from')",
        params![chat.to_string()],
        |row| row.get(0),
    )?;

    Ok(found)
}

impl ChatAgent {
    pub fn agent_ref(&self) -> AgentRef {
        AgentRef {
            harness: self.key.harness,
            acp_agent: self.key.acp_agent.clone(),
            model: self.model.clone(),
            account: self.key.account,
        }
    }

    /* the agent and controls the last turn ran with */
    pub fn baseline(&self) -> (AgentRef, ControlSet) {
        match &self.pending {
            Some(pending) => (
                pending.switch.from.clone(),
                self.capped(&pending.switch.from_controls),
            ),
            None => (self.agent_ref(), self.controls.clone()),
        }
    }

    /* what a hand-lowered mode or a plan turned on since the pick keeps */
    fn capped(&self, from: &ControlSet) -> ControlSet {
        let carried = carry(from, &self.key, None, false);
        let expected = carried.map_or(from.permission_mode, |c| c.controls.permission_mode);
        let chosen = self.controls.permission_mode;
        let mut capped = from.clone();

        if chosen != expected && chosen.rank() < from.permission_mode.rank() {
            capped.permission_mode = chosen;
        }

        if self.controls.plan == PlanMode::On {
            capped.plan = PlanMode::On;
        }

        capped
    }

    /* applying it again puts the chat back exactly here */
    pub fn snapshot(&self) -> AgentSwitched {
        AgentSwitched {
            agent: self.agent_ref(),
            controls: self.controls.clone(),
            session: SwitchSession {
                native_session_id: self.native.clone(),
                resume_session_id: self.resume.clone(),
            },
            pending: self.pending.as_ref().map(|stored| stored.switch.clone()),
        }
    }
}
