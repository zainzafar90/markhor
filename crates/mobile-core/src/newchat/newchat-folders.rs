use std::sync::Arc;

use markhor_contract::browse::BrowsePage;
use markhor_contract::ids::ProjectId;
use markhor_contract::project::OpenProject;

use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records::AgentKind;
use crate::ffi::ffi_records_newchat::{FolderEntry, FolderPage, ProjectOption};
use crate::newchat::newchat_options::project_options;
use crate::session::session_core::Session;
use crate::wire::wire_api_reads as api;
use crate::wire::wire_api_writes as writes;

const DEMO_HOME: &str = "/Users/demo";
const DEMO_FOLDERS: [(&str, bool); 3] = [("projects", false), ("comet", true), ("notes", false)];

fn absolute_path(home: &str, path: &str) -> String {
    let home = home.trim_end_matches('/');

    if path.is_empty() {
        return home.to_owned();
    }

    format!("{home}/{path}")
}

/* projects are folders; files stay out */
pub fn folder_page(page: BrowsePage) -> FolderPage {
    FolderPage {
        absolute_path: absolute_path(&page.home, &page.path),
        path: page.path,
        entries: page
            .entries
            .into_iter()
            .filter(|entry| entry.is_dir)
            .map(|entry| FolderEntry {
                name: entry.name,
                is_git_repo: entry.is_git_repo,
            })
            .collect(),
        next_cursor: page.next_cursor,
    }
}

fn demo_page(path: String) -> FolderPage {
    let entries = if path.is_empty() {
        DEMO_FOLDERS
            .iter()
            .map(|(name, is_git_repo)| FolderEntry {
                name: (*name).to_owned(),
                is_git_repo: *is_git_repo,
            })
            .collect()
    } else {
        Vec::new()
    };

    FolderPage {
        absolute_path: absolute_path(DEMO_HOME, &path),
        path,
        entries,
        next_cursor: None,
    }
}

fn demo_project(path: &str) -> ProjectOption {
    let name = path.rsplit('/').next().unwrap_or(path).to_owned();

    ProjectOption {
        id: ProjectId::new_v7().to_string(),
        name: name.clone(),
        path_label: name,
        default_agent: AgentKind::Claude,
    }
}

impl Session {
    pub async fn browse_folders(
        self: &Arc<Self>,
        path: String,
        cursor: Option<String>,
    ) -> Result<FolderPage, CoreError> {
        if self.demo {
            return Ok(demo_page(path));
        }

        let transport = self.transport()?;
        let wanted = Some(path).filter(|path| !path.is_empty());
        let page = self.guard(&transport, api::browse(&transport, wanted, cursor).await)?;

        Ok(folder_page(page))
    }

    pub async fn open_folder(self: &Arc<Self>, path: String) -> Result<ProjectOption, CoreError> {
        if !path.starts_with('/') {
            return Err(CoreError::invalid("choose a folder on this computer"));
        }

        if self.demo {
            return Ok(demo_project(&path));
        }

        let transport = self.transport()?;
        let body = OpenProject {
            project_id: ProjectId::new_v7(),
            path,
            name: None,
            default_harness: None,
        };
        let reply = self.guard(&transport, writes::open_project(&transport, &body).await)?;

        project_options(std::slice::from_ref(&reply.project))
            .into_iter()
            .next()
            .ok_or_else(|| CoreError::invalid("the server sent no project back"))
    }
}
