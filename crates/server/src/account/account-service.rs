use std::path::{Path, PathBuf};
use std::sync::Arc;

use futures::future::join_all;
use zenro_contract::account::{AccountList, AccountView};
use zenro_contract::agent_cli::SignInState;
use zenro_contract::ids::AccountId;

use crate::account::folder::found_folders;
use crate::account::login::login_command;
use crate::account::status::{AccountStatus, StatusCache, signed_out_now};
use crate::account::store::{AccountRow, all_ids, chats_using, list_active};
use crate::adapter_select::Adapters;
use crate::agent_cli::account_sign_in::account_sign_in;
use crate::agent_cli::config::AgentCliConfig;
use crate::agent_cli::spec::spec_of;
use crate::journal::append::now;
use crate::op_error::OpError;
use crate::store::handle::Store;
use crate::warm::chats::WarmChats;

pub struct Accounts {
    pub(super) store: Store,
    pub(super) data_dir: PathBuf,
    pub(super) cli: AgentCliConfig,
    pub(super) adapters: Arc<Adapters>,
    pub(super) warm: Arc<WarmChats>,
    pub(super) cache: StatusCache,
}

impl Accounts {
    pub fn new(
        store: Store,
        data_dir: PathBuf,
        cli: AgentCliConfig,
        adapters: Arc<Adapters>,
        warm: Arc<WarmChats>,
    ) -> Arc<Self> {
        Arc::new(Self {
            store,
            data_dir,
            cli,
            adapters,
            warm,
            cache: StatusCache::default(),
        })
    }

    /* refresh asks every CLI again; otherwise only accounts never asked */
    pub async fn list(&self, refresh: bool) -> Result<AccountList, OpError> {
        let (rows, counts) = self
            .store
            .read(|conn| {
                let rows = list_active(conn)?;
                let counts = rows
                    .iter()
                    .map(|row| chats_using(conn, row.account_id))
                    .collect::<Result<Vec<_>, _>>()?;

                Ok((rows, counts))
            })
            .await?;
        let asks = rows
            .iter()
            .filter(|row| refresh || self.cache.get(row.account_id).is_none())
            .map(|row| self.check(row));

        join_all(asks).await;

        let mut accounts = Vec::new();

        for (row, chats) in rows.iter().zip(counts) {
            accounts.push(self.view(row, chats)?);
        }

        let known = self.known_ids().await?;
        let data_dir = self.data_dir.clone();
        let found = blocking(move || found_folders(&data_dir, &known)).await?;

        Ok(AccountList {
            environment_id: self.store.meta().environment_id,
            accounts,
            found,
        })
    }

    pub(super) fn view(&self, row: &AccountRow, chats: u64) -> Result<AccountView, OpError> {
        let status = self.cache.get(row.account_id);
        let login = login_command(row.harness, Path::new(&row.folder))
            .ok_or_else(|| OpError::Persistence("a stored account has no login line".to_owned()))?;

        Ok(AccountView {
            account_id: row.account_id,
            harness: row.harness,
            label: row.label.clone(),
            folder: row.folder.clone(),
            created_at: row.created_at.clone(),
            sign_in: status
                .as_ref()
                .map_or(SignInState::Unknown, |status| status.sign_in),
            signed_in_as: status
                .as_ref()
                .and_then(|status| status.signed_in_as.clone()),
            checked_at: status.map(|status| status.checked_at),
            login_command: login,
            chats,
        })
    }

    /* ids of removed accounts count: their folders are known, not found */
    async fn known_ids(&self) -> Result<Vec<AccountId>, OpError> {
        self.store.read(|conn| all_ids(conn)).await
    }

    /* asks the CLI; a parked agent holding a signed-out login ends */
    pub(super) async fn check(&self, row: &AccountRow) {
        let Some(spec) = spec_of(row.harness) else {
            return;
        };
        let found = account_sign_in(spec, &self.cli, Path::new(&row.folder)).await;
        let at = match self.store.read(|conn| now(conn)).await {
            Ok(at) => at,
            Err(error) => {
                tracing::warn!(account_id = %row.account_id, %error, "account status not stored");

                return;
            }
        };
        let status = AccountStatus {
            sign_in: found.state,
            signed_in_as: found.account,
            checked_at: at,
        };
        let signed_out = signed_out_now(self.cache.get(row.account_id).as_ref(), &status);

        self.cache.put(row.account_id, status);

        if signed_out {
            self.warm.release_config_dir(Path::new(&row.folder)).await;
        }
    }
}

pub(super) async fn blocking<T: Send + 'static>(
    work: impl FnOnce() -> Result<T, OpError> + Send + 'static,
) -> Result<T, OpError> {
    tokio::task::spawn_blocking(work)
        .await
        .map_err(|error| OpError::Persistence(format!("a folder check stopped: {error}")))?
}
