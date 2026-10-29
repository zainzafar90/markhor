use std::sync::Arc;

use crate::chat::chat_ctx::ChatCtx;
use crate::chat::chat_demo::user;
use crate::chat::chat_demo_stream;
use crate::chat::chat_rows::RowStore;
use crate::chat::chat_state::ChatState;

const RUN: &str = "demo-run";

fn reply_words() -> Vec<&'static str> {
    "On it. I read your message, looked through the project, and **started with the smallest change** that works. I will run the tests next and tell you what I find."
        .split(' ')
        .collect()
}

/* a chat made on the phone opens with its first message already sent */
pub fn seed_first(state: &mut ChatState, text: &str) {
    let (key, body) = user(1, text);

    state.rows = RowStore::default();
    state.older.clear();
    state.rows.push(&key, body);
    state.running = true;
    state.run_id = Some(RUN.to_owned());
    state.turn_text = Some(text.to_owned());
    state.context = Some(3);
}

pub fn start_reply(ctx: &Arc<ChatCtx>) {
    chat_demo_stream::start(ctx, "a:first", RUN, reply_words());
}
