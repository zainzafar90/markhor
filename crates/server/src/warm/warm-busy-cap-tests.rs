use markhor_contract::warm::{WarmCap, WarmChatsSettings};

use super::*;

#[test]
fn a_cap_never_evicts_running_background_work() {
    let candidates: Vec<_> = (0..4)
        .map(|generation| WarmCandidate {
            conversation_id: ConversationId::new_v7(),
            generation,
            busy: true,
            wakeup: false,
            last_seen: Instant::now(),
        })
        .collect();

    assert!(
        over_cap(
            &candidates,
            WarmChatsSettings {
                enabled: true,
                cap: WarmCap::Two,
            }
        )
        .is_empty()
    );
}
