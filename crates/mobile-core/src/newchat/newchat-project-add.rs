use std::sync::{Arc, PoisonError};
use std::time::Duration;

use markhor_contract::ids::ProjectId;
use markhor_contract::project::ProjectReply;

use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records_newchat::ProjectOption;
use crate::newchat::newchat_folders::{demo_project, first_option};
use crate::newchat::newchat_project_rules::{clone_body, create_body};
use crate::session::session_core::Session;
use crate::wire::wire_api_projects as api;
use crate::wire::wire_result::{ApiResult, Failure};
use crate::wire::wire_retry::{RetryOutcome, retry_idempotent};

/* same project id joins the running clone */
fn retried<T>(outcome: RetryOutcome<T>) -> ApiResult<T> {
    match outcome {
        RetryOutcome::Ok(value) => Ok(value),
        RetryOutcome::Unauthorized => Err(Failure::Unauthorized),
        RetryOutcome::Failed(failure) | RetryOutcome::Exhausted(failure) => Err(failure),
    }
}

fn option_of(reply: ProjectReply) -> Result<ProjectOption, CoreError> {
    first_option(std::slice::from_ref(&reply.project))
}

impl Session {
    fn project_id(&self, key: &str) -> ProjectId {
        self.new_chat
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .project_id_for(key)
    }

    /* only a lost reply keeps the id */
    fn settle_project<T>(&self, key: &str, id: ProjectId, result: &Result<T, CoreError>) {
        if matches!(result, Err(CoreError::Offline { .. })) {
            return;
        }

        self.new_chat
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .forget_project(key, id);
    }

    /* creates a git folder under projects root */
    pub async fn create_project(
        self: &Arc<Self>,
        name: String,
    ) -> Result<ProjectOption, CoreError> {
        let mut body = create_body(ProjectId::new_v7(), &name)?;

        let key = format!("create|{}", body.name);

        body.project_id = self.project_id(&key);

        if self.demo {
            return Ok(demo_project(&body.name));
        }

        let transport = self.transport()?;
        let reply = self.guard(&transport, api::create_project(&transport, &body).await);

        self.settle_project(&key, body.project_id, &reply);

        option_of(reply?)
    }

    /* empty name comes from the url */
    pub async fn clone_project(
        self: &Arc<Self>,
        url: String,
        name: String,
        parent: String,
    ) -> Result<ProjectOption, CoreError> {
        let mut body = clone_body(ProjectId::new_v7(), &url, &name, &parent)?;
        let key = format!("clone|{}|{:?}|{:?}", body.url, body.name, body.parent_path);

        body.project_id = self.project_id(&key);

        if self.demo {
            return Ok(demo_project(body.name.as_deref().unwrap_or("project")));
        }

        let transport = self.transport()?;

        self.begin_clone(body.project_id);

        let sent = retry_idempotent(
            || api::clone_project(&transport, &body),
            |ms| tokio::time::sleep(Duration::from_millis(ms)),
        )
        .await;

        self.end_clone();

        let reply = self.guard(&transport, retried(sent));

        self.settle_project(&key, body.project_id, &reply);

        option_of(reply?)
    }
}
