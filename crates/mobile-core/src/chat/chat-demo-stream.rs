use markhor_contract::event::RunEndStatus;

use crate::chat::chat_notifier::ChatChange;
use std::sync::{Arc, Weak};
use std::time::Duration;

use crate::chat::chat_ctx::ChatCtx;
use crate::ffi::ffi_records_chat::{RowBody, RunEndKind};
use crate::rich::rich_model::RichBlock;
use crate::rich::rich_stream::RichStream;

const TOKEN_GAP: Duration = Duration::from_millis(40);

fn step(ctx: &Arc<ChatCtx>, key: &str, run: &str, blocks: Vec<RichBlock>, last: bool) -> bool {
    let mut state = ctx.lock();

    /* stopped tasks never touch the next run */
    if !state.running || state.run_id.as_deref() != Some(run) {
        return false;
    }

    let body = RowBody::Assistant {
        blocks,
        streaming: !last,
    };

    state.rows.push(key, body);

    if last {
        state.running = false;
        state.run_id = None;
        state.rows.push(
            &format!("end:{key}"),
            RowBody::RunEnd {
                kind: RunEndKind::Completed,
                label: "Finished".to_owned(),
            },
        );
    }

    drop(state);

    if last {
        ctx.settle_summary(Some(RunEndStatus::Completed));
    }

    ctx.changed(&[ChatChange::Rows, ChatChange::Header, ChatChange::Composer]);

    true
}

async fn run(weak: Weak<ChatCtx>, key: String, run_id: String, words: Vec<&'static str>) {
    let (mut rich, mut text, mut held) = (RichStream::default(), String::new(), Vec::new());

    for (n, word) in words.iter().enumerate() {
        let Some(ctx) = weak.upgrade() else {
            return;
        };

        if n > 0 {
            text.push(' ');
        }

        text.push_str(word);

        let last = n + 1 == words.len();

        held = rich.render_onto(&text, !last, std::mem::take(&mut held));

        if !step(&ctx, &key, &run_id, held.clone(), last) {
            return;
        }

        drop(ctx);
        tokio::time::sleep(TOKEN_GAP).await;
    }
}

pub fn start(ctx: &Arc<ChatCtx>, key: &str, run_id: &str, words: Vec<&'static str>) {
    ctx.spawn(run(
        Arc::downgrade(ctx),
        key.to_owned(),
        run_id.to_owned(),
        words,
    ));
}
