use std::sync::Arc;

use markhor_contract::ids::ProjectId;
use markhor_contract::project::ProjectReply;

use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records_newchat::ProjectOption;
use crate::newchat::newchat_folders::{demo_project, first_option};
use crate::newchat::newchat_project_rules::{clone_body, create_body};
use crate::session::session_core::Session;
use crate::wire::wire_api_projects as api;

fn option_of(reply: ProjectReply) -> Result<ProjectOption, CoreError> {
    first_option(std::slice::from_ref(&reply.project))
}

impl Session {
    /* creates a git folder under projects root */
    pub async fn create_project(
        self: &Arc<Self>,
        name: String,
    ) -> Result<ProjectOption, CoreError> {
        let body = create_body(ProjectId::new_v7(), &name)?;

        if self.demo {
            return Ok(demo_project(&body.name));
        }

        let transport = self.transport()?;
        let reply = self.guard(&transport, api::create_project(&transport, &body).await)?;

        option_of(reply)
    }

    /* empty name comes from the url */
    pub async fn clone_project(
        self: &Arc<Self>,
        url: String,
        name: String,
        parent: String,
    ) -> Result<ProjectOption, CoreError> {
        let body = clone_body(ProjectId::new_v7(), &url, &name, &parent)?;

        if self.demo {
            return Ok(demo_project(body.name.as_deref().unwrap_or("project")));
        }

        let transport = self.transport()?;
        let reply = self.guard(&transport, api::clone_project(&transport, &body).await)?;

        option_of(reply)
    }
}
