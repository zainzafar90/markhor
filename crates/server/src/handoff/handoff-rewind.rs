/* ported from T3 Code (MIT): packages/client-runtime/src/handoff.ts */
use markhor_contract::handoff::{
    AgentRef, AgentSwitched, PendingSwitch, SwitchKind, SwitchSession,
};
use markhor_contract::ids::{ConversationId, NativeSessionId, RunId};
use rusqlite::{Connection, OptionalExtension, params};

use crate::handoff::controls::carry;
use crate::handoff::key::AgentKey;
use crate::handoff::sessions::find_entry;
use crate::handoff::state::{ChatAgent, read_agent};
use crate::op_error::OpError;
use crate::rewind::turns::Turn;

/* the agent and model one turn ran on */
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TurnAgent {
    pub key: AgentKey,
    pub model: String,
}

#[derive(Debug, Clone)]
pub enum Back {
    Stay,
    /* unseen: session never saw rewound turns */
    To {
        switched: Box<AgentSwitched>,
        unseen: bool,
    },
    Blocked(String),
}

/* harness, acp agent, account, receipt harness, model */
type DispatchRow = (
    Option<String>,
    Option<String>,
    Option<String>,
    String,
    String,
);

/* older runs record no agent; receipt has harness */
pub fn agent_of_run(
    conn: &Connection,
    run: RunId,
    current: &ChatAgent,
) -> Result<TurnAgent, OpError> {
    let found: Option<DispatchRow> = conn
        .query_row(
            "SELECT d.harness, d.acp_agent, d.account_id, r.harness,
                COALESCE((SELECT json_extract(j.envelope, '$.data.model') FROM journal j
                          WHERE j.run_id = d.run_id AND j.type = 'run.started'
                          ORDER BY j.seq DESC LIMIT 1), r.snapshot_model)
             FROM run_dispatches d JOIN receipts r ON r.command_id = d.command_id
             WHERE d.run_id = ?1",
            params![run.to_string()],
            |row| {
                Ok((
                    row.get(0)?,
                    row.get(1)?,
                    row.get(2)?,
                    row.get(3)?,
                    row.get(4)?,
                ))
            },
        )
        .optional()?;

    let Some((harness, acp, account, receipt_harness, model)) = found else {
        return Err(OpError::Persistence(format!(
            "run {run} has no dispatch record"
        )));
    };

    let harness = harness.unwrap_or(receipt_harness);

    let acp = acp.or_else(|| {
        (harness == "acp")
            .then(|| {
                current
                    .key
                    .acp_agent
                    .as_ref()
                    .map(|id| id.as_str().to_owned())
            })
            .flatten()
    });

    Ok(TurnAgent {
        key: AgentKey::from_columns(&harness, acp, account)?,
        model,
    })
}

/* where the rewind lands the agent's session */
enum Landing {
    /* unseen: the session never saw the rewound turns */
    Resumed { unseen: bool },
    /* its session is stale or gone; a brief carries the history */
    Fresh,
}

fn switched_to(
    current: &ChatAgent,
    turn: TurnAgent,
    session: SwitchSession,
    landing: Landing,
) -> Back {
    let (from, from_controls) = current.baseline();
    let changes = turn.key != current.key;

    match carry(&from_controls, &turn.key, None, changes) {
        Ok(carried) => {
            let (pending, unseen) = match landing {
                Landing::Resumed { unseen } => (None, unseen),
                Landing::Fresh => (
                    Some(PendingSwitch {
                        from,
                        from_controls,
                        kind: SwitchKind::StartedFresh,
                        resumes: false,
                        mode_note: carried.note,
                        moved_from: None,
                    }),
                    false,
                ),
            };

            Back::To {
                switched: Box::new(AgentSwitched {
                    agent: AgentRef {
                        harness: turn.key.harness,
                        acp_agent: turn.key.acp_agent,
                        model: turn.model,
                        account: turn.key.account,
                    },
                    controls: carried.controls,
                    session,
                    pending,
                }),
                unseen,
            }
        }
        Err(error) => Back::Blocked(error.to_string()),
    }
}

fn fresh_session() -> SwitchSession {
    SwitchSession {
        native_session_id: NativeSessionId(uuid::Uuid::now_v7().to_string()),
        resume_session_id: None,
    }
}

/* last kept turn decides agent; none keeps it */
pub fn back_to(
    conn: &Connection,
    chat: ConversationId,
    previous: Option<&Turn>,
    floor: u64,
) -> Result<Back, OpError> {
    let Some(previous) = previous else {
        return Ok(Back::Stay);
    };

    let current = read_agent(conn, chat)?;
    let turn = agent_of_run(conn, previous.run_id, &current)?;

    if turn.key == current.key && current.pending.is_none() {
        return Ok(Back::Stay);
    }

    let usable = find_entry(conn, chat, &turn.key)?.filter(|entry| !entry.stale);

    Ok(match usable {
        Some(entry) => switched_to(
            &current,
            turn,
            SwitchSession {
                native_session_id: entry.native_session_id.clone(),
                resume_session_id: Some(entry.native_session_id.clone()),
            },
            Landing::Resumed {
                unseen: entry.last_ordinal < floor,
            },
        ),
        None => switched_to(&current, turn, fresh_session(), Landing::Fresh),
    })
}
