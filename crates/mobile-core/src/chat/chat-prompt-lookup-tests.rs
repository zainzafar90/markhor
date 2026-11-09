use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use serde_json::json;

use crate::chat::chat_delivery_kit::{Rig, down, ok, rig, rig_with_pages};
use crate::chat::chat_steer::{SteerInput, steer_gate};
use crate::ffi::ffi_records_composer::SteerAvailability;

const RUN: &str = "01920000-0000-7000-8000-0000000000a1";
const CMD: &str = "01920000-0000-7000-8000-0000000000b1";
const ENV: &str = "01920000-0000-7000-8000-000000000001";

fn tail() -> String {
    json!({
        "environment_id": ENV, "journal_generation": 1, "seq": 5, "next_before": 100,
        "blocks": [{
            "block_id": "msg:1", "ordinal": 900, "command_id": null, "run_id": RUN,
            "kind": "assistant_text", "text": "working",
        }],
        "active_run": {
            "run_id": RUN, "started_at": "2026-10-29T10:00:00Z", "command_id": CMD,
        },
    })
    .to_string()
}

fn prompt() -> String {
    json!({
        "block_id": format!("cmd:{CMD}"), "ordinal": 1, "command_id": CMD, "run_id": null,
        "kind": "user_text", "text": "build it", "status": "running", "recovery": null,
    })
    .to_string()
}

fn steer_ready(rig: &Rig) -> bool {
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

    matches!(gate, SteerAvailability::Ready { .. })
}

#[tokio::test(start_paused = true)]
async fn a_far_prompt_is_fetched_by_id_in_one_request() {
    let lookups = Arc::new(AtomicUsize::new(0));
    let pages = Arc::new(AtomicUsize::new(0));
    let (seen_lookups, seen_pages) = (lookups.clone(), pages.clone());
    let rig = rig_with_pages(move |request, _| {
        if request.path.contains(&format!("/blocks/cmd:{CMD}")) {
            seen_lookups.fetch_add(1, Ordering::SeqCst);

            return ok(&prompt());
        }

        seen_pages.fetch_add(1, Ordering::SeqCst);

        ok(&tail())
    });

    rig.ctx.load_tail().await.unwrap();

    assert_eq!(rig.ctx.lock().turn_text.as_deref(), Some("build it"));
    assert!(steer_ready(&rig));
    assert_eq!(lookups.load(Ordering::SeqCst), 1);
    assert_eq!(pages.load(Ordering::SeqCst), 1);
}

#[tokio::test(start_paused = true)]
async fn a_failed_lookup_keeps_steer_off() {
    let rig = rig(|_, _| down());

    rig.ctx.install_page(serde_json::from_str(&tail()).unwrap());
    rig.ctx.find_prompt().await;

    assert!(rig.ctx.lock().turn_text.is_none());
    assert!(!steer_ready(&rig));
}
