use tokio::task::Id;

use crate::chat::chat_delivery_kit::{down, rig};
use crate::ffi::ffi_records::ConnectionState;
use crate::session::session_core::Session;
use crate::session::session_demo_kit::demo;

fn stream_id(session: &Session) -> Option<Id> {
    session.lock().stream.as_ref().map(|task| task.id())
}

#[tokio::test(start_paused = true)]
async fn a_network_change_replaces_a_stranded_stream() {
    let rig = rig(|_, _| down());

    rig.session.start_stream(true);

    let stranded = stream_id(&rig.session);

    rig.session.network_changed();

    assert!(stranded.is_some());
    assert!(stream_id(&rig.session).is_some());
    assert_ne!(stream_id(&rig.session), stranded);
}

#[tokio::test(start_paused = true)]
async fn an_unpaired_client_stays_offline_when_the_network_changes() {
    let rig = rig(|_, _| down());

    rig.session.set_connection(ConnectionState::Unpaired);
    rig.session.network_changed();

    assert_eq!(stream_id(&rig.session), None);
}

#[tokio::test]
async fn the_demo_has_no_network_to_follow() {
    let session = demo().await;

    session.stop_stream();
    session.network_changed();

    assert_eq!(stream_id(&session), None);
}
