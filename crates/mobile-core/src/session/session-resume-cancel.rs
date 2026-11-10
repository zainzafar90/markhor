use std::sync::Arc;

use markhor_contract::ids::ScheduleTaskId;
use uuid::Uuid;

use crate::ffi::ffi_error::CoreError;
use crate::session::session_core::Session;
use crate::wire::wire_api_resume as resume;

pub fn task_id(text: &str) -> Result<ScheduleTaskId, CoreError> {
    Uuid::parse_str(text)
        .map(ScheduleTaskId)
        .map_err(|_| CoreError::invalid("the waiting resume is not a valid id"))
}

impl Session {
    pub async fn cancel_resume(
        self: &Arc<Self>,
        task: &str,
        ticket: Option<&str>,
    ) -> Result<(), CoreError> {
        let id = task_id(task)?;
        let transport = self.pinned_with_ticket(ticket)?;

        self.guard(
            &transport,
            resume::remove_task(&transport, &id.to_string()).await,
        )?;
        self.request_refresh(0);

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::task_id;
    use crate::wire::wire_api_resume::remove_task_path;

    const ID: &str = "0193a000-0000-7000-8000-000000000001";

    #[test]
    fn a_bad_task_id_is_refused_before_any_request() {
        assert!(task_id("../x").is_err());
        assert!(task_id(ID).is_ok());
    }

    #[test]
    fn the_route_is_the_one_the_web_posts() {
        assert_eq!(
            remove_task_path(ID),
            format!("/v1/schedule/tasks/{ID}/remove")
        );
    }
}
