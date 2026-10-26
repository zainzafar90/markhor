use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use zenro_adapter_acp::AcpAgentSpec;
use zenro_contract::acp_agent::AcpAgentId;

use crate::access::private_file::{lock_private, read_private_json, write_private_json};

const AGENTS_FILE: &str = "acp-agents.json";
const MAX_AGENTS: usize = 16;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct StoredAgent {
    id: String,
    label: String,
    command: PathBuf,
    args: Vec<String>,
    env_allow: Vec<String>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct AgentsFile {
    agents: Vec<StoredAgent>,
}

fn into_spec(stored: StoredAgent) -> Result<AcpAgentSpec, String> {
    let id = AcpAgentId::parse(&stored.id).map_err(|error| error.to_string())?;

    AcpAgentSpec {
        id,
        label: stored.label,
        command: stored.command,
        args: stored.args,
        env_allow: stored.env_allow,
    }
    .checked()
    .map_err(|error| error.to_string())
}

fn into_stored(spec: &AcpAgentSpec) -> StoredAgent {
    StoredAgent {
        id: spec.id.to_string(),
        label: spec.label.clone(),
        command: spec.command.clone(),
        args: spec.args.clone(),
        env_allow: spec.env_allow.clone(),
    }
}

/* no file means no agents; a bad file stops startup */
pub fn load_agents(data_dir: &Path) -> Result<Vec<AcpAgentSpec>, String> {
    let file: AgentsFile = read_private_json(&agents_path(data_dir))?.unwrap_or_default();

    if file.agents.len() > MAX_AGENTS {
        return Err(format!("{AGENTS_FILE} lists more than {MAX_AGENTS} agents"));
    }

    let mut specs: Vec<AcpAgentSpec> = Vec::new();

    for stored in file.agents {
        let spec = into_spec(stored)?;

        if specs.iter().any(|seen| seen.id == spec.id) {
            return Err(format!("{AGENTS_FILE} lists {} twice", spec.id));
        }

        specs.push(spec);
    }

    Ok(specs)
}

/* the same id replaces the old entry */
pub fn add_agent(data_dir: &Path, spec: AcpAgentSpec) -> Result<AcpAgentSpec, String> {
    let spec = spec.checked().map_err(|error| error.to_string())?;

    change(data_dir, |file| {
        let others = file
            .agents
            .iter()
            .filter(|existing| existing.id != spec.id.as_str())
            .count();

        if others >= MAX_AGENTS {
            return Err(format!("at most {MAX_AGENTS} ACP agents"));
        }

        file.agents
            .retain(|existing| existing.id != spec.id.as_str());
        file.agents.push(into_stored(&spec));

        Ok(())
    })??;

    Ok(spec)
}

pub fn remove_agent(data_dir: &Path, id: &AcpAgentId) -> Result<bool, String> {
    change(data_dir, |file| {
        let before = file.agents.len();

        file.agents.retain(|existing| existing.id != id.as_str());

        file.agents.len() < before
    })
}

fn change<T>(data_dir: &Path, edit: impl FnOnce(&mut AgentsFile) -> T) -> Result<T, String> {
    if !data_dir.is_dir() {
        return Err(format!("{} does not exist", data_dir.display()));
    }

    let path = agents_path(data_dir);
    let _lock = lock_private(&path)?;
    let mut file: AgentsFile = read_private_json(&path)?.unwrap_or_default();
    let value = edit(&mut file);

    write_private_json(&path, &file)?;

    Ok(value)
}

fn agents_path(data_dir: &Path) -> PathBuf {
    data_dir.join(AGENTS_FILE)
}

#[cfg(test)]
#[path = "acp-config-tests.rs"]
mod tests;
