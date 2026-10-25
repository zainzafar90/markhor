use zenro_contract::harness::Harness;
use zenro_contract::usage_limits::{AgentLimits, LimitsReply, LimitsSource};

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
                        latest: stored_limits(conn, harness)?,
                        source,
                    })
                })
                .collect::<Result<_, OpError>>()?;

            Ok(LimitsReply {
                environment_id,
                agents,
            })
        })
        .await
}
