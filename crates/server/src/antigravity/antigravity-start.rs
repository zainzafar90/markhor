use std::path::Path;
use std::sync::Arc;

use markhor_contract::acp_agent::AcpAgentId;
use markhor_contract::antigravity::ANTIGRAVITY_ID;

use crate::adapter_select::Adapters;
use crate::antigravity::config::Config;
use crate::antigravity::service::Antigravity;

/* builds the service; it touches nothing until asked */
pub fn antigravity_for(data_dir: &Path, adapters: &Arc<Adapters>) -> Arc<Antigravity> {
    let (loaded, saved) = (adapters.clone(), adapters.clone());
    let is_loaded =
        move || AcpAgentId::parse(ANTIGRAVITY_ID).is_ok_and(|id| loaded.acp_agent(&id).is_some());

    Antigravity::new(Config::production(
        data_dir.to_path_buf(),
        Box::new(is_loaded),
        Box::new(move || saved.acp_config_changed()),
    ))
}
