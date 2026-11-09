use markhor_contract::ids::TransferId;
use markhor_contract::transfer_steps::TargetQuery;

use crate::transfer::drive::{Halt, halt};
use crate::transfer::hub_store::Transfer;
use crate::transfer::machines::Machines;
use crate::transfer::preview::refusal_text;

/* both plan first, so refusal costs nothing */
pub async fn preflight(pair: &Machines<'_>, transfer: &Transfer) -> Result<(), Halt> {
    let facts = pair
        .source
        .source_plan(TransferId::new_v7(), transfer.conversation_id)
        .await
        .map_err(|error| halt(error, false))?;
    let query = TargetQuery {
        harness: facts.harness,
        acp_agent: facts.acp_agent.clone(),
        account: transfer.target_account,
        folder: facts.folder.clone(),
    };
    let target = pair
        .target
        .target_plan(&query)
        .await
        .map_err(|error| halt(error, false))?;
    let refusals = refusal_text(&facts, &target, pair.target.name());

    match refusals.is_empty() {
        true => Ok(()),
        false => Err(Halt::Failed(refusals.join("; "))),
    }
}
