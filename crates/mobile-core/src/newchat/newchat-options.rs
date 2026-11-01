use markhor_contract::harness::Harness;
use markhor_contract::project::Project;

use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records::AgentKind;
use crate::ffi::ffi_records_newchat::{AgentOption, ProjectOption};
use crate::inbox::inbox_agent::agent_kind;
use crate::session::session_core::Session;
use crate::wire::wire_api_reads as api;

pub fn path_label(path: &str) -> String {
    let parts: Vec<&str> = path.split('/').filter(|part| !part.is_empty()).collect();
    let from = parts.len().saturating_sub(2);

    parts[from..].join("/")
}

/* iso utc strings sort in time order */
pub fn project_options(projects: &[Project]) -> Vec<ProjectOption> {
    let mut sorted: Vec<&Project> = projects.iter().collect();

    sorted.sort_by(|a, b| b.last_active_at.cmp(&a.last_active_at));

    sorted
        .into_iter()
        .map(|project| ProjectOption {
            id: project.project_id.to_string(),
            name: project.name.clone(),
            path_label: path_label(&project.path),
            default_agent: agent_kind(project.default_harness),
            last_active_at: Some(project.last_active_at.clone()),
        })
        .collect()
}

/* first agent is default; ACP agents excluded */
pub fn agent_options(harnesses: &[Harness]) -> Vec<AgentOption> {
    harnesses
        .iter()
        .filter(|harness| **harness != Harness::Acp)
        .enumerate()
        .map(|(index, harness)| AgentOption {
            agent: agent_kind(*harness),
            is_default: index == 0,
        })
        .collect()
}

pub fn harness_of(agent: AgentKind) -> Result<Harness, CoreError> {
    match agent {
        AgentKind::Claude => Ok(Harness::Claude),
        AgentKind::Codex => Ok(Harness::Codex),
        AgentKind::Opencode => Ok(Harness::Opencode),
        AgentKind::Pi => Ok(Harness::Pi),
        AgentKind::Cursor => Ok(Harness::Cursor),
        AgentKind::Fake => Ok(Harness::Fake),
        AgentKind::Acp => Err(CoreError::invalid("this agent cannot start from the phone")),
    }
}

impl Session {
    pub fn agent_options(&self) -> Vec<AgentOption> {
        agent_options(&self.lock().harnesses)
    }

    pub async fn project_options(
        self: &std::sync::Arc<Self>,
    ) -> Result<Vec<ProjectOption>, CoreError> {
        Ok(project_options(&self.all_projects().await?))
    }

    pub(crate) async fn all_projects(
        self: &std::sync::Arc<Self>,
    ) -> Result<Vec<Project>, CoreError> {
        let transport = self.transport()?;
        let mut found = Vec::new();
        let mut cursor: Option<String> = None;

        loop {
            let page = self.guard(&transport, api::projects(&transport, cursor.clone()).await)?;

            found.extend(page.projects);

            /* a repeated cursor would page forever */
            if page.next_cursor.is_none() || page.next_cursor == cursor {
                break;
            }

            cursor = page.next_cursor;
        }

        Ok(found)
    }
}
