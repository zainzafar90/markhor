use markhor_contract::acp_agent::AcpAgentId;
use markhor_contract::harness::Harness;
use markhor_contract::ids::RunId;
use rusqlite::{Connection, OptionalExtension, params};

use crate::handoff::key::AgentKey;
use crate::op_error::OpError;

/* none: a run with no dispatch row */
pub fn run_agent(
    conn: &Connection,
    run: RunId,
) -> Result<Option<(Harness, Option<AcpAgentId>)>, OpError> {
    let row: Option<(String, Option<String>)> = conn
        .query_row(
            "SELECT COALESCE(d.harness, r.harness), d.acp_agent
             FROM run_dispatches d JOIN receipts r ON r.command_id = d.command_id
             WHERE d.run_id = ?1",
            params![run.to_string()],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?;

    row.map(|(harness, acp)| {
        let agent = AgentKey::from_columns(&harness, acp, None)?;

        Ok((agent.harness, agent.acp_agent))
    })
    .transpose()
}
