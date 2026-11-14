use markhor_contract::block::{Block, BlockKind};
use markhor_contract::ids::{BlobId, BlockId};

use std::sync::{Arc, Mutex};

use crate::chat::chat_delivery_kit::{down, ok, rig};
use crate::ffi::ffi_error::CoreError;
use crate::session::session_core::Session;

fn tool(input: &str, output: Option<&str>, blob: Option<BlobId>) -> Block {
    Block {
        block_id: BlockId("tool:t1".into()),
        ordinal: 1,
        command_id: None,
        run_id: None,
        rewound: None,
        kind: BlockKind::Tool {
            tool_id: "t1".into(),
            name: "Bash".into(),
            input_preview: input.into(),
            input_blob_id: None,
            is_error: None,
            output_preview: output.map(str::to_owned),
            blob_id: blob,
            facts: Default::default(),
            images: Vec::new(),
        },
    }
}

#[tokio::test(start_paused = true)]
async fn previews_hide_the_pairing_token_and_secret_looking_values() {
    let rig = rig(|_, _| down());

    rig.ctx.lock().live.blocks.upsert(tool(
        "curl -H 'Authorization: Bearer abcdef0123456789' tok-in-input",
        Some("ghp_abcdefghijklmnopqrstuvwxyz and tok in output"),
        None,
    ));

    let detail = rig.ctx.tool_detail_real("tool:t1").await.unwrap();
    let output = detail.output.unwrap();

    assert!(!detail.input.contains("abcdef0123456789"));
    assert!(!output.contains("ghp_abcdef"));
    assert!(detail.input.contains("[hidden]") && output.contains("[hidden]"));
}

#[tokio::test(start_paused = true)]
async fn blob_text_is_masked_before_it_leaves_the_core() {
    let rig = rig(|_, _| ok("password=hunter2hunter2 sk-abcdefghijklmnopqrstuv tok"));
    let blob = BlobId("blob-1".into());

    rig.ctx
        .lock()
        .live
        .blocks
        .upsert(tool("ls", Some("short"), Some(blob)));

    let output = rig
        .ctx
        .tool_detail_real("tool:t1")
        .await
        .unwrap()
        .output
        .unwrap();

    assert!(!output.contains("hunter2hunter2"));
    assert!(!output.contains("sk-abcdef"));
    assert!(!output.split_whitespace().any(|word| word == "tok"));
}

#[tokio::test(start_paused = true)]
async fn a_401_mid_request_drops_the_result_instead_of_returning_it() {
    let rig = rig(|_, _| crate::wire::wire_stub::gone(401));
    let mut block = tool("run with tok inside", Some("done"), None);

    if let BlockKind::Tool { input_blob_id, .. } = &mut block.kind {
        *input_blob_id = Some(BlobId("blob-in".into()));
    }

    rig.ctx.lock().live.blocks.upsert(block);

    assert!(matches!(
        rig.ctx.tool_detail_real("tool:t1").await,
        Err(CoreError::Unpaired)
    ));
}

#[tokio::test(start_paused = true)]
async fn a_pairing_change_during_the_read_drops_the_result() {
    let slot: Arc<Mutex<Option<Arc<Session>>>> = Arc::default();
    let hook = Arc::clone(&slot);
    let rig = rig(move |_, _| {
        if let Some(session) = hook.lock().unwrap().take() {
            session.lock().pairing_gen += 1;
        }

        ok("plain output")
    });

    *slot.lock().unwrap() = Some(Arc::clone(&rig.session));
    rig.ctx
        .lock()
        .live
        .blocks
        .upsert(tool("ls", Some("short"), Some(BlobId("blob-1".into()))));

    assert!(matches!(
        rig.ctx.tool_detail_real("tool:t1").await,
        Err(CoreError::Unpaired)
    ));
}
