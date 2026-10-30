use markhor_contract::block::BlockPage;
use serde_json::json;

use crate::chat::chat_delivery_kit::{down, ok, rig, rig_with_pages};
use crate::chat::chat_steer::{SteerInput, steer_gate};
use crate::ffi::ffi_records_composer::SteerAvailability;

const RUN: &str = "01920000-0000-7000-8000-0000000000a1";
const CMD: &str = "01920000-0000-7000-8000-0000000000b1";
const ENV: &str = "01920000-0000-7000-8000-000000000001";

fn page(blocks: serde_json::Value, before: Option<u64>) -> serde_json::Value {
    json!({
        "environment_id": ENV, "journal_generation": 1, "seq": 5, "next_before": before,
        "blocks": blocks,
        "active_run": { "run_id": RUN, "started_at": "2026-10-29T10:00:00Z" },
    })
}

fn prompt() -> serde_json::Value {
    json!([{
        "block_id": format!("cmd:{CMD}"), "ordinal": 1, "command_id": CMD, "run_id": RUN,
        "kind": "user_text", "text": "build it", "status": "running", "recovery": null,
    }])
}

fn tail_only() -> serde_json::Value {
    json!([{
        "block_id": "msg:1", "ordinal": 200, "command_id": null, "run_id": RUN,
        "kind": "assistant_text", "text": "working",
    }])
}

fn gate(rig: &crate::chat::chat_delivery_kit::Rig) -> SteerAvailability {
    let state = rig.ctx.lock();

    steer_gate(&SteerInput {
        run_id: state.run_id.as_deref(),
        turn_text: state.turn_text.as_deref(),
        can_steer: true,
        stopping: false,
        offline: false,
        staged: 0,
        text: "change course",
    })
}

#[tokio::test(start_paused = true)]
async fn a_prompt_outside_the_page_keeps_steer_off() {
    let rig = rig(|_, _| down());
    let tail: BlockPage = serde_json::from_value(page(tail_only(), Some(100))).unwrap();

    rig.ctx.install_page(tail);

    assert!(rig.ctx.lock().turn_text.is_none());
    assert!(matches!(gate(&rig), SteerAvailability::Off { .. }));
}

#[tokio::test(start_paused = true)]
async fn the_prompt_is_fetched_from_an_older_page_before_steer_opens() {
    let older = page(prompt(), None).to_string();
    let tail = page(tail_only(), Some(100)).to_string();
    let rig = rig_with_pages(move |request, _| {
        if request.path.contains("before=") {
            return ok(&older);
        }

        ok(&tail)
    });

    rig.ctx.load_tail().await.unwrap();

    assert_eq!(rig.ctx.lock().turn_text.as_deref(), Some("build it"));
    assert!(matches!(gate(&rig), SteerAvailability::Ready { .. }));
}
