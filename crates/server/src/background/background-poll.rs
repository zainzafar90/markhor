use markhor_contract::harness::Harness;

use crate::adapter_select::Adapters;
use crate::store::handle::Store;

/* the warm reaper's tick; agents that push nothing are asked */
pub async fn poll_background_tasks(store: &Store, adapters: &Adapters) {
    let background = store.background_tasks();

    for harness in adapters.harnesses() {
        if !background.shown().shows(harness) {
            continue;
        }

        let Some(adapter) = adapters.get(harness) else {
            continue;
        };

        for (conversation_id, tasks) in adapter.poll_background().await {
            background.set_tasks(conversation_id, harness, tasks);
        }
    }
}

/* a stopped chat keeps nothing, and no agent is asked about it */
pub fn forget_background_tasks(
    store: &Store,
    adapters: &Adapters,
    conversation_id: markhor_contract::ids::ConversationId,
    harness: Harness,
) {
    store.background_tasks().clear(conversation_id);

    if let Some(adapter) = adapters.get(harness) {
        adapter.forget_background(conversation_id);
    }
}
