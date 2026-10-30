use std::path::Path;

use markhor_contract::account::{AccountView, RenameAccountRequest};
use markhor_contract::ids::AccountId;
use markhor_contract::reply::ErrorCode;

use crate::account::chat_counts::chats_using;
use crate::account::label::clean_label;
use crate::account::service::Accounts;
use crate::account::store::{mark_removed, rename, require_active};
use crate::journal::append::now;
use crate::op_error::OpError;

fn in_use(label: &str, chats: u64) -> OpError {
    let noun = if chats == 1 { "chat uses" } else { "chats use" };

    OpError::rejected(
        ErrorCode::AccountInUse,
        format!("{chats} {noun} {label}; archive them first"),
    )
}

impl Accounts {
    pub async fn rename(
        &self,
        id: AccountId,
        request: RenameAccountRequest,
    ) -> Result<AccountView, OpError> {
        let label = clean_label(&request.label)?;
        let (row, chats) = self
            .store
            .write(move |tx| {
                rename(tx, id, &label)?;

                Ok((require_active(tx, id)?, chats_using(tx, id)?))
            })
            .await?;

        self.view(&row, chats)
    }

    /* the folder stays on disk; its path is the answer */
    pub async fn remove(&self, id: AccountId) -> Result<String, OpError> {
        let at = self.store.read(|conn| now(conn)).await?;
        let row = self
            .store
            .write(move |tx| {
                let row = require_active(tx, id)?;
                let chats = chats_using(tx, id)?;

                if chats > 0 {
                    return Err(in_use(&row.label, chats));
                }

                mark_removed(tx, id, &at)?;

                Ok(row)
            })
            .await?;

        self.cache.forget(id);
        self.warm.release_config_dir(Path::new(&row.folder)).await;

        Ok(row.folder)
    }
}
