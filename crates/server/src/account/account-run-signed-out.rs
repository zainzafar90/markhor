use std::path::Path;

use markhor_contract::agent_cli::SignInState;

use crate::account::service::Accounts;
use crate::account::status::AccountStatus;
use crate::account::store::list_active;
use crate::journal::append::now;

impl Accounts {
    /* a run came back signed out: say so now, end agents parked on that login */
    pub async fn run_signed_out(&self, folder: &Path) {
        let found = self
            .store
            .read(|conn| Ok((list_active(conn)?, now(conn)?)))
            .await;
        let (rows, at) = match found {
            Ok(found) => found,
            Err(error) => {
                tracing::warn!(%error, "signed-out run not recorded on its account");

                return;
            }
        };

        if let Some(row) = rows.iter().find(|row| Path::new(&row.folder) == folder) {
            self.cache.put(
                row.account_id,
                AccountStatus {
                    sign_in: SignInState::SignedOut,
                    signed_in_as: None,
                    checked_at: at,
                },
            );
        }

        self.warm.release_config_dir(folder).await;
    }
}
