use std::time::Duration;

use crate::chat::chat_delivery_kit::{CHAT, accepted, command, down, rig};
use crate::chat::chat_open::open;
use crate::ffi::ffi_records_chat::SendState;

const OTHER: &str = "01920000-0000-7000-8000-0000000000c2";

#[tokio::test(start_paused = true)]
async fn a_failing_send_in_one_chat_does_not_delay_another_chat() {
    let rig = rig(|request, _| {
        if request.path.contains(CHAT) {
            return down();
        }

        accepted()
    });
    let other = open(rig.session.clone(), OTHER).unwrap();
    let stuck = command("stuck");
    let free = command("free");
    let free_id = free.command_id;

    rig.ctx.queue_pending(stuck).unwrap();
    other.queue_pending(free).unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;

    let delivered = other
        .lock()
        .live
        .pending
        .iter()
        .find(|each| each.command.command_id == free_id)
        .map(|each| each.state);

    assert_ne!(delivered, Some(SendState::Sending));
    assert!(
        rig.commands()
            .iter()
            .any(|body| body.contains(&free_id.to_string()))
    );
}
