use std::path::Path;
use std::sync::{Arc, PoisonError, RwLock, RwLockReadGuard};

use markhor_contract::acp_agent::{AcpAgentCapabilities, AcpAgentId, AcpAgentInfo};
use markhor_contract::adapter::{
    Adapter, AdapterError, Capabilities, ProbeReply, TurnHandle, TurnRequest, probe_answer,
};
use markhor_contract::model_list::{ModelInfo, ModelSource, ProbedModels};

use crate::acp_adapter::AcpAdapter;
use crate::acp_caps::fixed;
use crate::acp_spec::AcpAgentSpec;
use crate::acp_timeouts::Timeouts;

type Agents = Vec<(AcpAgentId, Arc<AcpAdapter>)>;

struct State {
    agents: Agents,
    /* retired adapters live on: dropping interrupts turns */
    retired: Vec<Arc<AcpAdapter>>,
}

pub struct AcpDirectory {
    state: RwLock<State>,
    timeouts: Timeouts,
}

/* unchanged spec keeps its adapter */
fn build(specs: Vec<AcpAgentSpec>, timeouts: Timeouts, current: &Agents) -> Result<Agents, String> {
    let mut agents: Agents = Vec::new();

    for spec in specs {
        let id = spec.id.clone();

        if agents.iter().any(|(seen, _)| *seen == id) {
            return Err(format!("ACP agent {id} is configured twice"));
        }

        let kept = current
            .iter()
            .find(|(known, adapter)| *known == id && *adapter.spec() == spec);
        let adapter = match kept {
            Some((_, adapter)) => Arc::clone(adapter),
            None => Arc::new(AcpAdapter::new(spec, timeouts).map_err(|error| error.to_string())?),
        };

        agents.push((id, adapter));
    }

    Ok(agents)
}

impl AcpDirectory {
    pub fn new(specs: Vec<AcpAgentSpec>, timeouts: Timeouts) -> Result<Self, String> {
        let agents = build(specs, timeouts, &Vec::new())?;

        Ok(Self {
            state: RwLock::new(State {
                agents,
                retired: Vec::new(),
            }),
            timeouts,
        })
    }

    pub fn replace(&self, specs: Vec<AcpAgentSpec>) -> Result<(), String> {
        let mut state = self.state.write().unwrap_or_else(PoisonError::into_inner);
        let next = build(specs, self.timeouts, &state.agents)?;
        let dropped: Vec<Arc<AcpAdapter>> = state
            .agents
            .iter()
            .filter(|(_, old)| !next.iter().any(|(_, kept)| Arc::ptr_eq(kept, old)))
            .map(|(_, old)| Arc::clone(old))
            .collect();

        state.retired.extend(dropped);
        state.agents = next;

        Ok(())
    }

    fn read(&self) -> RwLockReadGuard<'_, State> {
        self.state.read().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn is_empty(&self) -> bool {
        self.read().agents.is_empty()
    }

    pub fn infos(&self) -> Vec<AcpAgentInfo> {
        self.read()
            .agents
            .iter()
            .map(|(id, adapter)| {
                let caps = adapter.capabilities();

                AcpAgentInfo {
                    id: id.clone(),
                    label: adapter.spec().label.clone(),
                    status: Some(adapter.status()),
                    capabilities: Some(AcpAgentCapabilities {
                        steer: caps.steer,
                        fork: caps.fork,
                        model_in_place: caps.model_in_place,
                    }),
                }
            })
            .collect()
    }

    pub fn agent(&self, id: &AcpAgentId) -> Option<Arc<dyn Adapter>> {
        self.read()
            .agents
            .iter()
            .find(|(known, _)| known == id)
            .map(|(_, adapter)| Arc::clone(adapter) as Arc<dyn Adapter>)
    }

    pub fn spec(&self, id: &AcpAgentId) -> Option<AcpAgentSpec> {
        self.read()
            .agents
            .iter()
            .find(|(known, _)| known == id)
            .map(|(_, adapter)| adapter.spec().clone())
    }

    pub fn specs(&self) -> Vec<AcpAgentSpec> {
        self.read()
            .agents
            .iter()
            .map(|(_, adapter)| adapter.spec().clone())
            .collect()
    }

    pub fn knows(&self, id: &AcpAgentId) -> bool {
        self.read().agents.iter().any(|(known, _)| known == id)
    }
}

impl Adapter for AcpDirectory {
    fn capabilities(&self) -> Capabilities {
        fixed()
    }

    fn capabilities_for(&self, agent: Option<&AcpAgentId>) -> Capabilities {
        agent
            .and_then(|id| self.agent(id))
            .map_or_else(fixed, |adapter| adapter.capabilities())
    }

    fn start_turn(&self, request: TurnRequest) -> Result<TurnHandle, AdapterError> {
        let Some(id) = request.spawn.acp_agent.clone() else {
            return Err(AdapterError::InvalidRequest(
                "an acp turn needs an agent id".to_owned(),
            ));
        };

        match self.agent(&id) {
            Some(adapter) => adapter.start_turn(request),
            None => Err(AdapterError::InvalidRequest(format!(
                "no ACP agent named {id} is configured"
            ))),
        }
    }

    fn probe_models(&self, _cwd: &Path) -> ProbeReply<ProbedModels> {
        probe_answer::<ProbedModels>(Ok(ProbedModels {
            source: ModelSource::Static,
            models: vec![ModelInfo {
                id: "default".to_owned(),
                label: "Default".to_owned(),
                is_default: true,
                efforts: None,
                context_window: None,
                accepts_images: None,
            }],
        }))
    }
}

#[cfg(test)]
#[path = "acp-directory-tests.rs"]
mod tests;
