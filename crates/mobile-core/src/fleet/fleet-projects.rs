use futures::future::join_all;

use crate::ffi::ffi_records_newchat::ServerProjects;
use crate::fleet::fleet_core::Fleet;

fn newest(entry: &ServerProjects) -> Option<&str> {
    entry
        .projects
        .iter()
        .filter_map(|project| project.last_active_at.as_deref())
        .max()
}

impl Fleet {
    /* an unreachable server has no project list */
    pub async fn projects(&self) -> Vec<ServerProjects> {
        let servers = self.servers();
        let calls = servers.iter().filter_map(|server| {
            let slot = self.slot(&server.id)?;

            Some(async move { slot.client.projects().await })
        });
        let results = join_all(calls).await;
        let mut found: Vec<ServerProjects> = servers
            .into_iter()
            .zip(results)
            .map(|(server, result)| {
                if let Err(error) = &result {
                    tracing::warn!(class = error.class(), "a server's projects did not load");
                }

                ServerProjects {
                    server_id: server.id,
                    name: server.name,
                    online: result.is_ok(),
                    projects: result.unwrap_or_default(),
                }
            })
            .collect();

        found.sort_by(|left, right| newest(right).cmp(&newest(left)));

        found
    }
}
