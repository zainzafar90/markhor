use markhor_contract::agent_cli::SignInState;
use markhor_contract::harness::Harness;
use markhor_contract::ids::AccountId;
use markhor_contract::transfer::{Refusal, RefusalReason, TargetAccount};

use crate::op_error::OpError;
use crate::server_app::App;
use crate::transfer::refusal::refused;
use crate::transfer::target_plan::refusal;

/* this machine's accounts for one agent */
pub async fn target_accounts(app: &App, harness: Harness) -> Result<Vec<TargetAccount>, OpError> {
    let listed = app.accounts.list(false).await?;

    Ok(listed
        .accounts
        .into_iter()
        .filter(|account| account.harness == harness)
        .map(|account| TargetAccount {
            account_id: account.account_id,
            label: account.label,
        })
        .collect())
}

/* none: the account can take the chat */
pub async fn account_refusal(
    app: &App,
    harness: Harness,
    account: AccountId,
) -> Result<Option<Refusal>, OpError> {
    /* fresh: a sign-in just done there must count */
    let listed = app.accounts.list(true).await?;
    let found = listed
        .accounts
        .into_iter()
        .find(|each| each.account_id == account && each.harness == harness);

    Ok(match found {
        None => Some(refusal(
            RefusalReason::AccountMissing,
            "That account is not there",
        )),
        Some(each) if each.sign_in == SignInState::SignedOut => Some(refusal(
            RefusalReason::AgentSignedOut,
            "The agent is signed out there",
        )),
        Some(_) => None,
    })
}

/* the sender is a peer: check again here */
pub async fn require_account(
    app: &App,
    harness: Harness,
    account: Option<AccountId>,
) -> Result<(), OpError> {
    let Some(account) = account else {
        return Ok(());
    };

    match account_refusal(app, harness, account).await? {
        Some(why) => Err(refused(&why.message)),
        None => Ok(()),
    }
}
