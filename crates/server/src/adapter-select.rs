use std::sync::{Arc, OnceLock};

use markhor_adapter_acp::{AcpAgentSpec, AcpDirectory, Timeouts};
use markhor_adapter_claude::ClaudeAdapter;
use markhor_adapter_codex::CodexAdapter;
use markhor_adapter_cursor::CursorAdapter;
use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_adapter_opencode::OpenCodeAdapter;
use markhor_adapter_pi::PiAdapter;
use markhor_contract::acp_agent::{AcpAgentId, AcpAgentInfo};
use markhor_contract::adapter::Adapter;
use markhor_contract::harness::Harness;
use tokio::sync::Notify;

use crate::op_error::OpError;
use crate::process::replacement::replacement_owner;
use crate::store::handle::Store;

/* first entry is the default harness */
#[derive(Clone)]
pub struct Adapters {
    entries: Vec<(Harness, Arc<dyn Adapter>)>,
    replacement_store: Option<Arc<OnceLock<Store>>>,
    acp: Option<Arc<AcpDirectory>>,
    /* acp joins once its first agent exists */
    late_acp: Option<Arc<dyn Adapter>>,
    /* wakes the idle config watcher */
    acp_wake: Arc<Notify>,
}

impl Adapters {
    pub fn new(entries: Vec<(Harness, Arc<dyn Adapter>)>) -> Result<Self, String> {
        if entries.is_empty() {
            return Err("at least one harness must be enabled".to_owned());
        }

        for (index, (harness, _)) in entries.iter().enumerate() {
            if entries[..index].iter().any(|(seen, _)| seen == harness) {
                return Err(format!("harness {} is enabled twice", harness.as_str()));
            }
        }

        Ok(Self {
            entries,
            replacement_store: None,
            acp: None,
            late_acp: None,
            acp_wake: Arc::new(Notify::new()),
        })
    }

    pub fn with_acp(mut self, directory: Arc<AcpDirectory>) -> Result<Self, String> {
        if self.get(Harness::Acp).is_some() {
            return Err("harness acp is enabled twice".to_owned());
        }

        self.entries
            .push((Harness::Acp, Arc::clone(&directory) as Arc<dyn Adapter>));
        self.acp = Some(directory);

        Ok(self)
    }

    pub(crate) fn attach_store(&self, store: Store) -> Result<(), OpError> {
        if let Some(binding) = &self.replacement_store {
            binding
                .set(store)
                .map_err(|_| OpError::Persistence("adapters already own a server".into()))?;
        }

        Ok(())
    }

    pub fn default_harness(&self) -> Harness {
        self.entries[0].0
    }

    fn live(&self) -> impl Iterator<Item = (Harness, &Arc<dyn Adapter>)> {
        let late = self
            .late_acp
            .as_ref()
            .filter(|_| self.acp.as_ref().is_some_and(|acp| !acp.is_empty()))
            .map(|adapter| (Harness::Acp, adapter));

        self.entries
            .iter()
            .map(|(harness, adapter)| (*harness, adapter))
            .chain(late)
    }

    pub fn harnesses(&self) -> Vec<Harness> {
        self.live().map(|(harness, _)| harness).collect()
    }

    pub fn steer_harnesses(&self) -> Vec<Harness> {
        self.live()
            .filter(|(_, adapter)| adapter.capabilities().steer)
            .map(|(harness, _)| harness)
            .collect()
    }

    pub fn reference_harnesses(&self) -> Vec<Harness> {
        self.live()
            .filter(|(_, adapter)| adapter.capabilities().references)
            .map(|(harness, _)| harness)
            .collect()
    }

    pub fn get(&self, harness: Harness) -> Option<&Arc<dyn Adapter>> {
        self.live()
            .find(|(enabled, _)| *enabled == harness)
            .map(|(_, adapter)| adapter)
    }

    pub fn acp_agents(&self) -> Vec<AcpAgentInfo> {
        self.acp
            .as_ref()
            .map(|directory| directory.infos())
            .unwrap_or_default()
    }

    pub fn acp_specs(&self) -> Vec<AcpAgentSpec> {
        self.acp.as_ref().map(|acp| acp.specs()).unwrap_or_default()
    }

    pub fn acp_config_changed(&self) {
        self.acp_wake.notify_one();
    }

    pub async fn acp_changed(&self) {
        self.acp_wake.notified().await;
    }

    pub fn reload_acp(&self, specs: Vec<AcpAgentSpec>) -> Result<(), String> {
        match &self.acp {
            Some(directory) => directory.replace(specs),
            None => Err("harness acp is not enabled".to_owned()),
        }
    }

    pub fn acp_spec(&self, id: &AcpAgentId) -> Option<AcpAgentSpec> {
        self.acp.as_ref()?.spec(id)
    }

    pub fn acp_agent(&self, id: &AcpAgentId) -> Option<Arc<dyn Adapter>> {
        self.acp.as_ref()?.agent(id)
    }
}

pub fn select_adapters(harnesses: &[Harness], barriers: Arc<Barriers>) -> Result<Adapters, String> {
    select_adapters_with(harnesses, barriers, Vec::new())
}

pub fn select_adapters_with(
    harnesses: &[Harness],
    barriers: Arc<Barriers>,
    acp: Vec<AcpAgentSpec>,
) -> Result<Adapters, String> {
    let store = Arc::new(OnceLock::new());
    let directory = acp_directory(harnesses, acp)?;
    let entries = harnesses
        .iter()
        .map(|harness| {
            Ok((
                *harness,
                build_adapter(
                    *harness,
                    barriers.clone(),
                    store.clone(),
                    directory.as_ref(),
                )?,
            ))
        })
        .collect::<Result<_, String>>()?;
    let mut adapters = Adapters::new(entries)?;

    adapters.acp = directory;

    if adapters.acp.is_none() {
        let late = Arc::new(AcpDirectory::new(Vec::new(), Timeouts::default())?);

        adapters.late_acp = Some(Arc::clone(&late) as Arc<dyn Adapter>);
        adapters.acp = Some(late);
    }

    if harnesses
        .iter()
        .any(|harness| matches!(harness, Harness::Claude | Harness::Codex | Harness::Pi))
    {
        adapters.replacement_store = Some(store);
    }

    Ok(adapters)
}

fn acp_directory(
    harnesses: &[Harness],
    specs: Vec<AcpAgentSpec>,
) -> Result<Option<Arc<AcpDirectory>>, String> {
    if !harnesses.contains(&Harness::Acp) {
        return Ok(None);
    }

    let directory = AcpDirectory::new(specs, Timeouts::default())?;

    if directory.is_empty() {
        return Err("harness acp needs an agent; add one with markhor acp add".to_owned());
    }

    Ok(Some(Arc::new(directory)))
}

/* the one place a new adapter gets wired */
fn build_adapter(
    harness: Harness,
    barriers: Arc<Barriers>,
    store: Arc<OnceLock<Store>>,
    acp: Option<&Arc<AcpDirectory>>,
) -> Result<Arc<dyn Adapter>, String> {
    Ok(match harness {
        Harness::Claude => {
            let owner = replacement_owner(store);

            Arc::new(
                ClaudeAdapter::from_env()
                    .with_process_owner(owner.clone())
                    .with_start_owner(owner),
            )
        }
        Harness::Codex => {
            Arc::new(CodexAdapter::from_env().with_start_owner(replacement_owner(store)))
        }
        Harness::Fake => FakeAdapter::from_env(barriers)?,
        Harness::Opencode => Arc::new(OpenCodeAdapter::from_env()),
        Harness::Pi => Arc::new(PiAdapter::from_env().with_start_owner(replacement_owner(store))),
        Harness::Cursor => Arc::new(CursorAdapter::from_env()),
        Harness::Acp => match acp {
            Some(directory) => Arc::clone(directory) as Arc<dyn Adapter>,
            None => return Err("harness acp has no agent directory".to_owned()),
        },
    })
}
