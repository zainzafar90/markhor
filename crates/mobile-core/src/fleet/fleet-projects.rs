use std::time::Duration;

use futures::future::join_all;
use tokio::time::timeout;

use crate::ffi::ffi_records_newchat::ServerProjects;
use crate::fleet::fleet_core::Fleet;

pub const PROJECTS_LIMIT: Duration = Duration::from_secs(4);

fn newest(entry: &ServerProjects) -> Option<&str> {
    entry
        .projects
        .iter()
        .filter_map(|project| project.last_active_at.as_deref())
        .max()
}

impl Fleet {
    /* an unreachable server has no project list */
    pub async fn projects(&self, limit: Duration) -> Vec<ServerProjects> {
        let servers = self.servers();
        let calls = servers.iter().filter_map(|server| {
            let slot = self.slot(&server.id)?;

            let session = slot.client.session.clone();

            Some(async move {
                let call = slot
                    .client
                    .run_abortable(async move { session.project_options().await });

                timeout(limit, call).await
            })
        });
        let results = join_all(calls).await;
        let mut found: Vec<ServerProjects> = servers
            .into_iter()
            .zip(results)
            .map(|(server, result)| {
                let projects = match result {
                    Ok(Ok(projects)) => Some(projects),
                    Ok(Err(error)) => {
                        tracing::warn!(class = error.class(), "a server's projects did not load");

                        None
                    }
                    Err(_) => None,
                };

                ServerProjects {
                    server_id: server.id,
                    name: server.name,
                    online: projects.is_some(),
                    projects: projects.unwrap_or_default(),
                }
            })
            .collect();

        found.sort_by(|left, right| newest(right).cmp(&newest(left)));

        found
    }
}
