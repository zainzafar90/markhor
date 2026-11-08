use std::path::Path;
use std::sync::Arc;

use futures::future::join_all;
use markhor_contract::adapter::Adapter;
use markhor_contract::harness::Harness;
use markhor_contract::model_list::AgentModels;

use super::{AgentEntry, ModelCatalog};
use crate::probe_deadline::PROBE_DEADLINE;

impl ModelCatalog {
    /* only OpenCode lists per folder */
    pub async fn list_in_project(
        &self,
        agents: Vec<AgentEntry>,
        home: &Path,
        folder: &Path,
    ) -> Vec<AgentModels> {
        join_all(agents.into_iter().map(|(harness, adapter)| async move {
            match harness {
                Harness::Opencode => self.opencode_in(adapter, folder).await,
                _ => {
                    self.one((harness, None), adapter, home, PROBE_DEADLINE)
                        .await
                }
            }
        }))
        .await
    }

    async fn opencode_in(&self, adapter: Arc<dyn Adapter>, folder: &Path) -> AgentModels {
        let key = (
            Harness::Opencode,
            Some(folder.to_string_lossy().into_owned()),
        );

        self.one(key, adapter, folder, PROBE_DEADLINE).await
    }
}
