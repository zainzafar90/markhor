use markhor_contract::command::{CommandKind, CommandSettings, SubmitCommand};
use markhor_contract::ids::{CommandId, ConversationId};

use crate::attachment::claim::claim_attachments;
use crate::attachment::row::claimed_by;
use crate::attachment::test_kit::{chat, ready_file};
use crate::store::handle::Store;

#[tokio::test]
async fn an_image_sent_as_a_file_says_so_on_its_ref_and_when_read_back() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("markhor.sqlite3"))
        .await
        .unwrap();
    let owner = ConversationId::new_v7();

    store
        .write(move |tx| {
            chat(tx, owner);

            let file = ready_file(tx, owner);
            let body = SubmitCommand {
                command_id: CommandId::new_v7(),
                kind: CommandKind::QueueNext,
                text: "go".to_owned(),
                settings: CommandSettings::default(),
                expected_run_id: None,
                expected_environment_id: None,
                attachments: vec![file],
                images_as_files: true,
                skip_idle_compaction: false,
                retry_of: None,
            };
            let refs = claim_attachments(tx, owner, &body).unwrap();
            let read = claimed_by(tx, body.command_id).unwrap();

            assert!(refs[0].as_file);
            assert!(read[0].reference.as_file);

            Ok(())
        })
        .await
        .unwrap();
}
