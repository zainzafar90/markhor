use crate::ffi::ffi_client::MarkhorClient;
use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records_schedules::ScheduleRow;

#[uniffi::export]
impl MarkhorClient {
    pub async fn schedules(&self, ticket: Option<String>) -> Result<Vec<ScheduleRow>, CoreError> {
        let session = self.session.clone();

        self.run(async move { session.schedule_rows(ticket.as_deref()).await })
            .await
    }
}
