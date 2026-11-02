use markhor_contract::harness::Harness;
use markhor_contract::model_list::ModelsReply;

use crate::cache::cache_file::{read_json, write_json};
use crate::ffi::ffi_error::CoreError;

pub const FILE: &str = "new-chat-models.json";

pub fn read(dir: &str) -> Option<ModelsReply> {
    read_json(dir, FILE).unwrap_or_else(|error: CoreError| {
        tracing::warn!(class = error.class(), "could not read saved models");

        None
    })
}

/* other agents' lists stay */
pub fn save(dir: &str, harness: Harness, reply: &ModelsReply) -> Result<(), CoreError> {
    let mut merged = read(dir).unwrap_or_else(|| ModelsReply {
        environment_id: reply.environment_id,
        agents: Vec::new(),
    });

    merged.agents.retain(|each| each.harness != harness);
    merged.agents.extend(
        reply
            .agents
            .iter()
            .filter(|each| each.harness == harness)
            .cloned(),
    );

    write_json(dir, FILE, &merged)
}
