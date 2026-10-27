use tokio::sync::MutexGuard;

use crate::agent_cli::state::AgentCli;

impl AgentCli {
    /* update admission and claims take turns */
    pub async fn admission_turn(&self) -> MutexGuard<'_, ()> {
        self.admission.lock().await
    }

    /* queued until the update ends */
    pub fn is_updating(&self, harness: &str) -> bool {
        self.updates
            .running()
            .iter()
            .any(|each| each.as_str() == harness)
    }
}
