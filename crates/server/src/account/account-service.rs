use std::path::{Path, PathBuf};
use std::sync::Arc;

use futures::future::join_all;
use markhor_contract::account::{AccountList, AccountView};
use markhor_contract::agent_cli::SignInState;
use markhor_contract::event::Event;

use crate::account::chat_counts::chat_counts;
use crate::account::folder::found_folders;
use crate::account::login::login_command;
use crate::account::status::{AccountStatus, InFlight, StatusCache};
use crate::account::store::{AccountRow, all_ids, list_active};
use crate::agent_cli::account_sign_in::account_sign_in;
use crate::agent_cli::config::AgentCliConfig;
use crate::agent_cli::spec::spec_of;
use crate::journal::append::{append_project, now};
use crate::op_error::OpError;
use crate::store::handle::Store;
use crate::warm::chats::WarmChats;

pub struct Accounts {
    pub(super) store: Store,
    pub(super) data_dir: PathBuf,
    pub(super) cli: AgentCliConfig,
    pub(super) warm: Arc<WarmChats>,
    pub(super) cache: StatusCache,
    probing: InFlight,
}

impl Accounts {
    pub fn new(
        store: &Store,
        data_dir: &Path,
        cli: &AgentCliConfig,
        warm: &Arc<WarmChats>,
    ) -> Arc<Self> {
        Arc::new(Self {
            store: store.clone(),
            data_dir: data_dir.to_path_buf(),
            cli: cli.clone(),
            warm: warm.clone(),
            cache: StatusCache::default(),
            probing: InFlight::default(),
        })
    }

    /* refresh waits on every CLI */
    pub async fn list(self: &Arc<Self>, refresh: bool) -> Result<AccountList, OpError> {
        let (rows, counts, known) = self
            .store
            .read(|conn| Ok((list_active(conn)?, chat_counts(conn)?, all_ids(conn)?)))
            .await?;

        if refresh {
            join_all(rows.iter().map(|row| self.check(row))).await;
        } else {
            for row in rows
                .iter()
                .filter(|row| self.cache.get(row.account_id).is_none())
            {
                self.probe_later(row);
            }
        }

        let mut accounts = Vec::new();

        for row in &rows {
            let chats = counts.get(&row.account_id).copied().unwrap_or(0);

            accounts.push(self.view(row, chats)?);
        }

        let data_dir = self.data_dir.clone();
        let found = blocking(move || found_folders(&data_dir, &known)).await?;

        Ok(AccountList {
            environment_id: self.store.meta().environment_id,
            accounts,
            found,
        })
    }

    /* waits for the first list's probes */
    pub async fn list_settled(self: &Arc<Self>) -> Result<AccountList, OpError> {
        self.probing.settled().await;

        self.list(false).await
    }

    fn probe_later(self: &Arc<Self>, row: &AccountRow) {
        if !self.probing.claim(row.account_id) {
            return;
        }

        let service = self.clone();
        let row = row.clone();

        tokio::spawn(async move {
            service.check(&row).await;

            if service.probing.release(row.account_id) {
                service.announce_probes().await;
            }
        });
    }

    /* other clients learn the sign-in answers landed */
    async fn announce_probes(&self) {
        let meta = self.store.meta();
        let written = self
            .store
            .write(move |tx| append_project(tx, meta, &now(tx)?, Event::AccountsChanged {}))
            .await;

        if let Err(error) = written {
            tracing::warn!(%error, "accounts change not journaled");
        }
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

    /* signed-out result ends parked agents holding that login */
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
        let signed_out = status.sign_in == SignInState::SignedOut;

        self.cache.put(row.account_id, status);

        /* every signed-out check, since turns may park later */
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
