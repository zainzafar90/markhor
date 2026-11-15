use markhor_contract::command::{CommandKind, CommandSettings, SubmitCommand};
use markhor_contract::ids::{CommandId, ConversationId};

use crate::attachment::claim::claim_attachments;
use crate::attachment::test_kit::{chat, ready_file};
use crate::history::block_user::restore_as_file;
use crate::store::handle::Store;

#[tokio::test]
async fn an_old_block_without_as_file_gets_the_mode_from_its_claim() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("markhor.sqlite3"))
        .await
        .unwrap();
    let owner = ConversationId::new_v7();

    store
        .write(move |tx| {
            chat(tx, owner);

            let file = ready_file(tx, owner);
            let command_id = CommandId::new_v7();
            let body = SubmitCommand {
                command_id,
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
            let mut refs = claim_attachments(tx, owner, &body).unwrap();

            /* the shape stored before the field existed */
            refs[0].as_file = false;
            restore_as_file(tx, Some(command_id), &mut refs).unwrap();

            assert!(refs[0].as_file);

            Ok(())
        })
        .await
        .unwrap();
}
