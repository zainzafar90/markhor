use std::sync::Arc;
use std::time::Duration;

use markhor_contract::adapter::Adapter;
use markhor_contract::reconcile::{ReconcileRequest, Reconciled};
use tokio::sync::Notify;

use crate::dispatch::recovering::Recovering;
use crate::run::reconcile_apply::apply_reconciled;
use crate::run::reconcile_mask::{mask_or_hide, recovery_mask};
use crate::run::reconcile_pending::PendingReconcile;
use crate::run::recovery_secrets::RecoverySecrets;
use crate::store::handle::Store;

pub const RECONCILE_TIMEOUT: Duration = Duration::from_secs(30);

pub struct Reconciler {
    pub store: Store,
    pub recovering: Arc<Recovering>,
    pub scheduler: Arc<Notify>,
    pub timeout: Duration,
}

pub struct Asked {
    pub pending: PendingReconcile,
    pub adapter: Arc<dyn Adapter>,
}

/* boot step 3: read-only questions, never a resend */
pub async fn reconcile_all(ctx: Reconciler, asked: Vec<Asked>) {
    let secrets = RecoverySecrets::projects(ctx.timeout);

    futures::future::join_all(
        asked
            .into_iter()
            .map(|asked| reconcile_one(&ctx, &secrets, asked)),
    )
    .await;
}

async fn reconcile_one(ctx: &Reconciler, secrets: &RecoverySecrets, asked: Asked) {
    let scope = asked.pending.scope;
    let (answer, mask) = tokio::join!(
        ask(asked.adapter, asked.pending.request, ctx.timeout),
        recovery_mask(&ctx.store, &scope, asked.pending.harness, secrets)
    );
    let answer = mask_or_hide(&scope, answer, mask);

    tracing::info!(
        run_id = %scope.run_id,
        outcome = ?answer.outcome(),
        "reconciled run from agent history"
    );

    match ctx
        .store
        .write(move |tx| apply_reconciled(tx, &scope, answer))
        .await
    {
        Ok(true) => {}
        Ok(false) => tracing::info!(run_id = %scope.run_id, "settled by the user first"),
        Err(error) => tracing::error!(
            run_id = %scope.run_id,
            %error,
            "could not apply reconciliation; run stays dispatch_unknown"
        ),
    }

    ctx.recovering.release(scope.conversation_id);
    ctx.scheduler.notify_one();
}

/* a timeout is an unknown outcome */
async fn ask(
    adapter: Arc<dyn Adapter>,
    request: ReconcileRequest,
    timeout: Duration,
) -> Reconciled {
    let asked = tokio::time::timeout(timeout, async move {
        match tokio::task::spawn_blocking(move || adapter.reconcile(request)).await {
            Err(join) => unknown(format!("reconcile panicked: {join}")),
            Ok(Err(error)) => unknown(format!("reconcile failed: {error}")),
            Ok(Ok(receiver)) => receiver
                .await
                .unwrap_or_else(|_| unknown("the adapter dropped its answer".to_owned())),
        }
    })
    .await;

    asked.unwrap_or_else(|_| unknown(format!("no answer within {timeout:?}")))
}

fn unknown(reason: String) -> Reconciled {
    Reconciled::Unknown { reason }
}
