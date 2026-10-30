use crate::ffi::ffi_client::ZenroClient;
use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records_inbox::AttentionAlert;

#[uniffi::export]
impl ZenroClient {
    /* Done on Catch up: the Away row goes */
    pub fn dismiss_away(&self) {
        self.session.dismiss_away();
    }

    /* demo only; a paired client ignores it */
    pub fn demo_away(&self, minutes: u32) {
        self.session.fake_away(minutes);
    }

    /* one list read for a background run; no stream, no cache paint */
    pub async fn background_check(&self) -> Result<Vec<AttentionAlert>, CoreError> {
        let session = self.session.clone();

        self.run(async move { session.check_attention().await })
            .await
    }
}
