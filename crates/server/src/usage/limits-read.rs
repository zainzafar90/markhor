use markhor_contract::harness::Harness;
use markhor_contract::usage_limits::{AccountLimits, AgentLimits, LimitsReply, LimitsSource};

use crate::account::store::list_active;
use crate::op_error::OpError;
use crate::store::handle::Store;
use crate::usage::limits_record::stored_limits;

/* one row per agent; never observed is null */
pub async fn read_limits(
    store: &Store,
    agents: Vec<(Harness, LimitsSource)>,
) -> Result<LimitsReply, OpError> {
    let environment_id = store.meta().environment_id;

    store
        .read(move |conn| {
            let agents = agents
                .into_iter()
                .map(|(harness, source)| {
                    Ok(AgentLimits {
                        harness,
                        latest: stored_limits(conn, (harness, None))?,
                        source,
                    })
                })
                .collect::<Result<_, OpError>>()?;

            let accounts = list_active(conn)?
                .into_iter()
                .map(|row| {
                    Ok(AccountLimits {
                        account_id: row.account_id,
                        harness: row.harness,
                        label: row.label,
                        latest: stored_limits(conn, (row.harness, Some(row.account_id)))?,
                    })
                })
                .collect::<Result<_, OpError>>()?;

            Ok(LimitsReply {
                environment_id,
                agents,
                accounts,
            })
        })
        .await
}
