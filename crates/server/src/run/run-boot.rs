use std::sync::Arc;

use markhor_contract::harness::Harness;

use crate::adapter_select::Adapters;
use crate::agent_cli::update_stop::interrupted_updates;
use crate::dispatch::recovering::Recovering;
use crate::notes::burst_close::close_open_bursts;
use crate::op_error::OpError;
use crate::process::leftovers::stop_leftover_processes;
use crate::run::reconcile::Asked;
use crate::run::reconcile_pending::pending_reconciles;
use crate::run::recovery::recover_unconfirmed_runs;
use crate::scripts::run_row::mark_unknown;
use crate::store::handle::Store;

pub struct BootRecovery {
    pub recovered: usize,
    pub recovering: Arc<Recovering>,
    pub asked: Vec<Asked>,
    pub interrupted_updates: Vec<Harness>,
    /* still recorded after the sweep: not confirmed gone */
    pub unconfirmed_updates: Vec<Harness>,
}

/* kill, then mark, then hold for reconciliation */
pub async fn recover_at_boot(store: &Store, adapters: &Adapters) -> Result<BootRecovery, OpError> {
    let cut_updates = interrupted_updates(store).await?;
    let stopped = stop_leftover_processes(store).await?;
    let unconfirmed_updates = interrupted_updates(store).await?;
    let scripts = store.write(|tx| mark_unknown(tx)).await?;
    let meta = store.meta();
    let bursts = store.write(move |tx| close_open_bursts(tx, meta)).await?;
    let recovered = recover_unconfirmed_runs(store).await?;

    for scope in &recovered {
        tracing::warn!(run_id = %scope.run_id, command_id = %scope.command_id, "marked dispatch_unknown at boot");
    }

    let pending = store
        .read(move |conn| pending_reconciles(conn, meta))
        .await?;
    let recovering = Arc::new(Recovering::default());
    let mut asked = Vec::new();

    for pending in pending {
        let Some(adapter) = adapters.get(pending.harness).cloned() else {
            tracing::warn!(
                run_id = %pending.scope.run_id,
                harness = pending.harness.as_str(),
                "harness not enabled; left dispatch_unknown"
            );

            continue;
        };

        recovering.hold(pending.scope.conversation_id);
        asked.push(Asked { pending, adapter });
    }

    tracing::info!(
        stopped,
        scripts,
        bursts,
        recovered = recovered.len(),
        reconciling = asked.len(),
        "boot recovery"
    );

    Ok(BootRecovery {
        recovered: recovered.len(),
        recovering,
        asked,
        interrupted_updates: cut_updates,
        unconfirmed_updates,
    })
}
