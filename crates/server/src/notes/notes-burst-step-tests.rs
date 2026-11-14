use markhor_contract::block::{Block, BlockKind, tool_block_id};
use markhor_contract::ids::{AttachmentId, RunId};

use super::*;
use crate::attachment::test_kit::chat;
use crate::history::block_page::read_block_page;
use crate::run::tools::PREVIEW_LIMIT;

async fn rig() -> (tempfile::TempDir, Store, ConversationId) {
    let data = tempfile::tempdir().unwrap();
    let store = Store::open(&data.path().join("markhor.sqlite3"))
        .await
        .unwrap();
    let owner = ConversationId::new_v7();

    store
        .write(move |tx| {
            chat(tx, owner);

            Ok(())
        })
        .await
        .unwrap();

    (data, store, owner)
}

fn call(tool_id: &str, input: &str) -> ParkedStep {
    ParkedStep::Call {
        tool_id: tool_id.to_owned(),
        name: "Read".to_owned(),
        input: input.to_owned(),
    }
}

fn result(tool_id: &str, output: String) -> ParkedStep {
    ParkedStep::Result {
        tool_id: tool_id.to_owned(),
        is_error: false,
        output,
        images: Vec::new(),
    }
}

async fn record(
    store: &Store,
    chat: ConversationId,
    burst: RunId,
    step: ParkedStep,
    kept: &[KeptImage],
) {
    let scope = StepScope {
        meta: store.meta(),
        conversation_id: chat,
        command_id: None,
        run_id: burst,
    };
    let kept = kept.to_vec();

    store
        .write(move |tx| record_burst_step(tx, &scope, step, &kept))
        .await
        .unwrap();
}

async fn blocks(store: &Store, chat: ConversationId) -> Vec<Block> {
    let mut blocks = read_block_page(store, chat, None, None)
        .await
        .unwrap()
        .blocks;

    blocks.sort_by_key(|block| block.ordinal);
    blocks
}

async fn journal_ids(store: &Store) -> Vec<(Option<String>, Option<String>, String)> {
    store
        .read(|conn| {
            let mut statement =
                conn.prepare("SELECT run_id, command_id, type FROM journal ORDER BY seq")?;
            let rows = statement
                .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))?
                .collect::<Result<Vec<_>, _>>()?;

            Ok(rows)
        })
        .await
        .unwrap()
}

#[tokio::test]
async fn a_burst_step_is_a_tool_block_with_previews_and_no_command() {
    let (_data, store, owner) = rig().await;
    let burst = RunId::new_v7();
    let long = "x".repeat(PREVIEW_LIMIT + 10);

    record(
        &store,
        owner,
        burst,
        call("t1", r#"{"file_path":"/tmp/a.png"}"#),
        &[],
    )
    .await;
    record(&store, owner, burst, result("t1", long), &[]).await;

    let [block] = blocks(&store, owner).await.try_into().unwrap();

    assert_eq!(block.block_id, tool_block_id(burst, "t1"));
    assert_eq!((block.run_id, block.command_id), (Some(burst), None));
    assert!(
        matches!(&block.kind, BlockKind::Tool { name, input_preview, is_error: Some(false),
        output_preview: Some(preview), blob_id: Some(_), facts, .. }
        if name == "Read" && input_preview.contains("/tmp/a.png")
            && preview.len() == PREVIEW_LIMIT && facts.target.as_deref() == Some("/tmp/a.png"))
    );

    let burst_text = burst.to_string();

    for (run, command, kind) in journal_ids(&store).await {
        assert_eq!(
            (run.as_deref(), command),
            (Some(burst_text.as_str()), None),
            "{kind}"
        );
    }

    let commands: i64 = store
        .read(|conn| {
            Ok(conn.query_row("SELECT COUNT(*) FROM command_states", [], |row| row.get(0))?)
        })
        .await
        .unwrap();

    assert_eq!(commands, 0);
}

#[tokio::test]
async fn kept_images_are_listed_on_the_burst_step() {
    let (_data, store, owner) = rig().await;
    let burst = RunId::new_v7();
    let kept = KeptImage {
        id: AttachmentId::new_v7(),
        mime: "image/png",
        size: 12,
    };

    record(&store, owner, burst, call("t1", "{}"), &[]).await;
    record(
        &store,
        owner,
        burst,
        result("t1", String::new()),
        std::slice::from_ref(&kept),
    )
    .await;

    let [block] = blocks(&store, owner).await.try_into().unwrap();

    assert!(matches!(&block.kind, BlockKind::Tool { images, .. }
        if images.len() == 1 && images[0].attachment_id == kept.id));
}
