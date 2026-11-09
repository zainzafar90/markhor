use serde_json::json;

use crate::commands::{listing, rig, run, turn_refs};
use crate::fake_opencode::{fake_with, text_of};

#[tokio::test]
async fn a_drop_before_delivery_still_records_the_command_message_id() {
    let fake = rig("command-drop");
    let events = run(&fake, "/hello WORLD").await;
    let refs = turn_refs(&events);

    assert_eq!(refs, ["msg_command_user"]);
    assert_eq!(text_of(&events), "HELLO WORLD");
}

#[tokio::test]
async fn a_drop_never_adopts_a_message_from_before_dispatch() {
    let fake = rig("command-drop-after-turn");
    let events = run(&fake, "/hello WORLD").await;
    let refs = turn_refs(&events);

    assert_eq!(refs, ["msg_command_user"]);
    assert_eq!(text_of(&events), "HELLO WORLD");
}

#[tokio::test]
async fn the_boundary_is_read_before_the_command_is_dispatched() {
    let fake = fake_with(
        "command-drop-after-turn",
        json!({ "command_list": listing(), "message_delay": 0.5 }),
    );
    let events = run(&fake, "/hello WORLD").await;
    let refs = turn_refs(&events);

    assert_eq!(refs, ["msg_command_user"]);
}
