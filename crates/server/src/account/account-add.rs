use std::path::PathBuf;

use zenro_contract::account::{AccountView, AddAccountRequest, config_env_var};
use zenro_contract::harness::Harness;
use zenro_contract::ids::AccountId;
use zenro_contract::reply::ErrorCode;

use crate::account::folder::{check_existing_live, create_owned, owned_folder};
use crate::account::label::clean_label;
use crate::account::service::{Accounts, blocking};
use crate::account::store::{AccountRow, delete_new, folder_taken, insert};
use crate::agent_cli::spec::spec_of;
use crate::journal::append::now;
use crate::op_error::OpError;

impl Accounts {
    fn require_supported(&self, harness: Harness) -> Result<(), OpError> {
        if config_env_var(harness).is_none() || spec_of(harness).is_none() {
            return Err(OpError::invalid(format!(
                "{} has no accounts yet",
                harness.as_str()
            )));
        }

        match self.adapters.get(harness) {
            Some(_) => Ok(()),
            None => Err(OpError::rejected(
                ErrorCode::Unsupported,
                format!("{} is not enabled on this server", harness.as_str()),
            )),
        }
    }

    /* the folder: the user's own, or an empty one made after the row */
    async fn folder_for(
        &self,
        request: &AddAccountRequest,
        id: AccountId,
    ) -> Result<(PathBuf, bool), OpError> {
        let Some(text) = request.folder.clone() else {
            return Ok((owned_folder(&self.data_dir, request.harness, id), true));
        };
        let harness = request.harness;
        let real = blocking(move || check_existing_live(&text, harness)).await?;

        Ok((real, false))
    }

    pub async fn add(&self, request: AddAccountRequest) -> Result<AccountView, OpError> {
        let label = clean_label(&request.label)?;

        self.require_supported(request.harness)?;

        let id = AccountId::new_v7();
        let (folder, owned) = self.folder_for(&request, id).await?;
        let created_at = self.store.read(|conn| now(conn)).await?;
        let row = AccountRow {
            account_id: id,
            harness: request.harness,
            label,
            folder: folder.display().to_string(),
            created_at,
        };
        let stored = row.clone();

        self.store
            .write(move |tx| {
                if let Some(taken) = folder_taken(tx, &stored.folder)? {
                    return Err(OpError::invalid(format!(
                        "that folder is already the account {taken}"
                    )));
                }

                insert(tx, &stored)
            })
            .await?;

        if owned {
            self.make_folder(id, folder).await?;
        }

        self.check(&row).await;

        self.view(&row, 0)
    }

    /* a failed folder leaves no row that points at nothing */
    async fn make_folder(&self, id: AccountId, folder: PathBuf) -> Result<(), OpError> {
        let made = blocking(move || create_owned(&folder)).await;

        if let Err(error) = made {
            if let Err(cleanup) = self.store.write(move |tx| delete_new(tx, id)).await {
                tracing::error!(account_id = %id, %cleanup, "account row left without a folder");
            }

            return Err(error);
        }

        Ok(())
    }
}
