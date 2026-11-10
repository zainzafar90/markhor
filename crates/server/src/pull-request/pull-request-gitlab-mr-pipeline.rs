use markhor_contract::pull_request_facts::PrFailure;
use serde::Deserialize;

use crate::pull_request::gitlab_sections::{Pipeline, head_pipeline};
use crate::pull_request::json::unreadable;

/* the mr's own head pipeline */
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MrPipeline {
    Unreported,
    Absent,
    Id(u64),
}

#[derive(Deserialize)]
struct Named {
    id: u64,
}

pub fn mr_pipeline_of(text: &str) -> Result<MrPipeline, PrFailure> {
    let view: serde_json::Value =
        serde_json::from_str(text).map_err(|error| unreadable("mr json", error))?;

    Ok(match view.get("head_pipeline") {
        None => MrPipeline::Unreported,
        Some(serde_json::Value::Null) => MrPipeline::Absent,
        Some(value) => Named::deserialize(value)
            .map(|named| MrPipeline::Id(named.id))
            .unwrap_or(MrPipeline::Unreported),
    })
}

/* merged-result pipelines run on a temporary commit */
pub fn confirmed_pipeline(
    text: &str,
    head: &str,
    named: MrPipeline,
) -> Result<Option<(u64, Option<u64>)>, PrFailure> {
    if let Some(found) = head_pipeline(text, head)? {
        return Ok(Some(found));
    }

    let newest: Vec<Pipeline> =
        serde_json::from_str(text).map_err(|error| unreadable("mr pipelines", error))?;
    let Some(newest) = newest.into_iter().next() else {
        return Ok(None);
    };

    match named {
        MrPipeline::Id(id) if id == newest.id && !newest.is_stale_for(head) => {
            Ok(Some((newest.id, newest.project_id)))
        }
        MrPipeline::Id(id) if id == newest.id => Err(unreadable(
            "mr checks",
            "head pipeline is for an older commit",
        )),
        MrPipeline::Unreported => Err(unreadable("mr checks", "head pipeline is unconfirmed")),
        MrPipeline::Id(_) | MrPipeline::Absent => Ok(None),
    }
}
