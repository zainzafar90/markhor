use markhor_contract::block::BlockPage;
use markhor_contract::event::EventEnvelope;
use serde_json::json;

use crate::chat::chat_delivery_kit::{CHAT, down, rig};

fn promoted(seq: u64) -> EventEnvelope {
    serde_json::from_value(json!({
        "environment_id": "01920000-0000-7000-8000-000000000001",
        "journal_generation": 1, "seq": seq, "conversation_id": CHAT,
        "at": "2026-10-29T10:00:00Z", "type": "command.promoted", "data": {},
    }))
    .unwrap()
}

fn page(seq: u64) -> BlockPage {
    serde_json::from_value(json!({
        "environment_id": "01920000-0000-7000-8000-000000000001",
        "journal_generation": 1, "seq": seq, "blocks": [], "next_before": null,
    }))
    .unwrap()
}

#[tokio::test(start_paused = true)]
async fn a_page_loaded_over_a_full_buffer_is_refetched_not_trusted() {
    let rig = rig(|_, _| down());

    for seq in 1..=4_001 {
        rig.ctx.on_event(promoted(seq));
    }

    assert!(rig.ctx.lock().live.overflowed);

    rig.ctx.install_page(page(10));

    let state = rig.ctx.lock();

    assert!(!state.live.loaded);
    assert!(!state.live.overflowed);
    assert!(state.live.buffer.is_empty());
}

#[tokio::test(start_paused = true)]
async fn a_page_with_room_to_spare_installs_as_before() {
    let rig = rig(|_, _| down());

    rig.ctx.on_event(promoted(1));
    rig.ctx.install_page(page(10));

    assert!(rig.ctx.lock().live.loaded);
}

#[tokio::test(start_paused = true)]
async fn a_restored_compact_run_keeps_steer_off() {
    use crate::chat::chat_steer::{SteerInput, steer_gate};
    use crate::ffi::ffi_records_composer::SteerAvailability;

    const RUN: &str = "01920000-0000-7000-8000-0000000000a1";
    const CMD: &str = "01920000-0000-7000-8000-0000000000b1";
    let rig = rig(|_, _| down());
    let page: BlockPage = serde_json::from_value(json!({
        "environment_id": "01920000-0000-7000-8000-000000000001",
        "journal_generation": 1, "seq": 5, "next_before": null,
        "blocks": [{
            "block_id": format!("cmd:{CMD}"), "ordinal": 1, "command_id": CMD, "run_id": RUN,
            "kind": "user_text", "text": "/compact", "status": "running", "recovery": null,
        }],
        "active_run": { "run_id": RUN, "started_at": "2026-10-29T10:00:00Z" },
    }))
    .unwrap();

    rig.ctx.install_page(page);

    let state = rig.ctx.lock();
    let gate = steer_gate(&SteerInput {
        run_id: state.run_id.as_deref(),
        turn_text: state.turn_text.as_deref(),
        can_steer: true,
        stopping: false,
        offline: false,
        staged: 0,
        text: "change course",
    });

    assert_eq!(state.turn_text.as_deref(), Some("/compact"));
    assert!(matches!(gate, SteerAvailability::Off { .. }));
}
