use markhor_contract::ids::AttachmentId;

use crate::chat::chat_delivery_kit::{Rig, STORED_NAME, command, down, exhaust, rig};

async fn unconfirmed_with_unknown_file(rig: &Rig) -> (String, AttachmentId) {
    let file = AttachmentId::new_v7();
    let mut sent = command("look");

    sent.attachments = vec![file];

    let id = sent.command_id.to_string();

    rig.ctx.queue_pending(sent).unwrap();
    exhaust().await;

    (id, file)
}

fn row_names(rig: &Rig) -> Vec<String> {
    let state = rig.ctx.lock();

    state.live.pending[0]
        .files
        .iter()
        .map(|file| file.name.clone())
        .collect()
}

fn saved_names(rig: &Rig) -> Vec<String> {
    rig.session
        .outbox
        .pending(crate::chat::chat_delivery_kit::ORIGIN)
        .unwrap()[0]
        .files
        .iter()
        .map(|file| file.name.clone())
        .collect()
}

#[tokio::test(start_paused = true)]
async fn a_file_the_phone_lost_the_name_of_gets_it_from_the_server() {
    let rig = rig(|_, _| down());

    unconfirmed_with_unknown_file(&rig).await;

    assert_eq!(row_names(&rig), [STORED_NAME]);
    assert_eq!(saved_names(&rig), [STORED_NAME]);
}

#[tokio::test(start_paused = true)]
async fn a_known_name_is_never_asked_for_again() {
    let rig = rig(|_, _| down());
    let file = AttachmentId::new_v7();
    let mut sent = command("look");

    sent.attachments = vec![file];
    rig.ctx.lock().live.staged.insert(
        file.to_string(),
        crate::cache::cache_outbox::StoredFile {
            attachment_id: file.to_string(),
            name: "mine.txt".to_owned(),
            mime: "text/plain".to_owned(),
            is_image: false,
            size: 5,
        },
    );
    rig.ctx.queue_pending(sent).unwrap();
    exhaust().await;

    assert_eq!(row_names(&rig), ["mine.txt"]);
    assert!(
        rig.seen
            .lock()
            .unwrap()
            .iter()
            .all(|request| !request.path.starts_with("/v1/attachments/"))
    );
}
