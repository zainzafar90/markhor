use crate::ffi::ffi_client::MarkhorClient;
use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records_inbox::AttentionAlert;

#[uniffi::export]
impl MarkhorClient {
    /* Done on Catch up: the Away row goes */
    pub fn dismiss_away(&self) {
        self.session.dismiss_away();
    }

    /* demo only; a paired client ignores it */
    pub fn demo_away(&self, minutes: u32) {
        self.session.fake_away(minutes);
    }

    /* 30 quiet minutes open an away */
    pub fn note_input(&self) {
        self.session.note_input();
    }

    /* none when unpaired */
    pub fn pairing_id(&self) -> Option<String> {
        self.session.saved_pairing_id()
    }

    /* false: the pairing changed meanwhile */
    pub fn confirm_told(&self, pairing_id: String, keys: Vec<String>) -> bool {
        self.session.confirm_told(&pairing_id, &keys)
    }

    /* no stream, no cache paint */
    pub async fn background_check(&self) -> Result<Vec<AttentionAlert>, CoreError> {
        let session = self.session.clone();

        self.run(async move { session.check_attention().await })
            .await
    }
}
