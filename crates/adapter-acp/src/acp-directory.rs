use std::path::Path;
use std::sync::Arc;

use zenro_contract::acp_agent::{AcpAgentId, AcpAgentInfo};
use zenro_contract::adapter::{
    Adapter, AdapterError, Capabilities, ProbeReply, TurnHandle, TurnRequest, probe_answer,
};
use zenro_contract::model_list::{ModelInfo, ModelSource, ProbedModels};

use crate::acp_adapter::AcpAdapter;
use crate::acp_spec::AcpAgentSpec;
use crate::acp_timeouts::Timeouts;

/* the one adapter behind the acp harness; routes a turn by agent id */
pub struct AcpDirectory {
    agents: Vec<(AcpAgentId, Arc<AcpAdapter>)>,
}

impl AcpDirectory {
    pub fn new(specs: Vec<AcpAgentSpec>, timeouts: Timeouts) -> Result<Self, String> {
        let mut agents: Vec<(AcpAgentId, Arc<AcpAdapter>)> = Vec::new();

        for spec in specs {
            let id = spec.id.clone();

            if agents.iter().any(|(seen, _)| *seen == id) {
                return Err(format!("ACP agent {id} is configured twice"));
            }

            let adapter = AcpAdapter::new(spec, timeouts).map_err(|error| error.to_string())?;

            agents.push((id, Arc::new(adapter)));
        }

        Ok(Self { agents })
    }

    pub fn is_empty(&self) -> bool {
        self.agents.is_empty()
    }

    pub fn infos(&self) -> Vec<AcpAgentInfo> {
        self.agents
            .iter()
            .map(|(id, adapter)| AcpAgentInfo {
                id: id.clone(),
                label: adapter.spec().label.clone(),
            })
            .collect()
    }

    pub fn agent(&self, id: &AcpAgentId) -> Option<Arc<dyn Adapter>> {
        self.agents
            .iter()
            .find(|(known, _)| known == id)
            .map(|(_, adapter)| Arc::clone(adapter) as Arc<dyn Adapter>)
    }

    pub fn knows(&self, id: &AcpAgentId) -> bool {
        self.agents.iter().any(|(known, _)| known == id)
    }
}

impl Adapter for AcpDirectory {
    fn capabilities(&self) -> Capabilities {
        Capabilities {
            steer: false,
            interrupt: true,
            model_in_place: false,
            fork: false,
        }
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
            }],
        }))
    }
}
