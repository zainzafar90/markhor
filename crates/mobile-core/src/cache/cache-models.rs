use std::path::Path;
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use markhor_contract::harness::Harness;
use markhor_contract::model_list::{AgentModels, ModelsReply};

use crate::cache::cache_file::{read_json, write_json};
use crate::ffi::ffi_error::CoreError;

/* ponytail: one lock for all servers */
static MERGING: Mutex<()> = Mutex::new(());

pub const FILE: &str = "new-chat-models.json";
/* one agent's refresh must not count as all */
pub const FETCHED: &str = "new-chat-models-fetched.json";

pub fn read(dir: &str) -> Option<ModelsReply> {
    read_json(dir, FILE).unwrap_or_else(|error: CoreError| {
        tracing::warn!(class = error.class(), "could not read saved models");

        None
    })
}

fn has_models(agent: &AgentModels) -> bool {
    agent
        .models
        .as_ref()
        .is_some_and(|models| !models.is_empty())
}

/* other agents' lists stay */
fn merge(
    dir: &str,
    reply: &ModelsReply,
    wanted: impl Fn(&AgentModels) -> bool,
) -> Result<(), CoreError> {
    let _merging = MERGING.lock().unwrap_or_else(PoisonError::into_inner);
    let mut merged = read(dir).unwrap_or_else(|| ModelsReply {
        environment_id: reply.environment_id,
        agents: Vec::new(),
    });
    let fresh: Vec<&AgentModels> = reply.agents.iter().filter(|each| wanted(each)).collect();

    merged
        .agents
        .retain(|each| fresh.iter().all(|new| new.harness != each.harness));
    merged.agents.extend(fresh.into_iter().cloned());

    write_json(dir, FILE, &merged)
}

pub fn save(dir: &str, harness: Harness, reply: &ModelsReply) -> Result<(), CoreError> {
    merge(dir, reply, |each| each.harness == harness)
}

pub fn save_all(dir: &str, reply: &ModelsReply) -> Result<(), CoreError> {
    merge(dir, reply, has_models)?;
    write_json(dir, FETCHED, &true)
}

pub fn is_fresh(dir: &str, ttl: Duration) -> bool {
    std::fs::metadata(Path::new(dir).join(FETCHED))
        .and_then(|file| file.modified())
        .ok()
        .and_then(|at| at.elapsed().ok())
        .is_some_and(|age| age < ttl)
}

#[cfg(test)]
#[path = "cache-models-tests.rs"]
mod tests;
