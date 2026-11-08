use markhor_contract::ids::ConversationId;

use super::Previews;
use crate::preview::access::{AccessError, Grant};
use crate::preview::registry_types::{Issued, TicketError};

impl Previews {
    /* the live check shares the lock cut_device takes */
    pub async fn ticket<F>(
        &self,
        chat: ConversationId,
        slot: u8,
        grant: Grant,
        still_on: F,
    ) -> Result<Issued, TicketError>
    where
        F: FnOnce() -> Result<bool, String> + Send + 'static,
    {
        let table = self.inner.table.lock().await;
        let entry = table
            .get(usize::from(slot))
            .and_then(Option::as_ref)
            .filter(|entry| entry.chat == chat)
            .ok_or(TicketError::NoSuchSlot)?;

        match tokio::task::spawn_blocking(still_on).await {
            Ok(Ok(true)) => {}
            Ok(Ok(false)) => return Err(TicketError::Off),
            Ok(Err(reason)) => return Err(TicketError::Failed(reason)),
            Err(error) => return Err(TicketError::Failed(error.to_string())),
        }

        let ticket = entry
            .shared
            .access
            .issue_ticket(grant, std::time::Instant::now())
            .map_err(|error| match error {
                AccessError::Full => TicketError::TooMany,
                AccessError::Unusable(reason) => TicketError::Failed(reason),
            })?;

        Ok(Issued {
            gateway_port: entry.shared.gateway_port,
            ticket,
        })
    }
}
