use markhor_contract::background_task::ShowBackgroundTasks;

use crate::background::settings_store::write_switches;
use crate::op_error::OpError;
use crate::store::handle::Store;

/* memory follows commit order */
pub async fn apply_switches(store: &Store, shown: ShowBackgroundTasks) -> Result<(), OpError> {
    let background = store.background_tasks();

    store
        .write_then(
            move |tx| write_switches(tx, shown),
            move |_| background.set_shown(shown),
        )
        .await
}
