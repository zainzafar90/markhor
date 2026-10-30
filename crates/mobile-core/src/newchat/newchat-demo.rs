use std::sync::Arc;

use markhor_contract::ids::ConversationId;

use crate::ffi::ffi_error::CoreError;
use crate::newchat::newchat_create::NewChat;
use crate::session::session_core::Session;
use crate::wire::wire_api_writes as writes;

const TITLE_CHARS: usize = 48;

/* the first line of the message, cut to fit a card */
pub fn title_of(text: &str) -> String {
    let line = text.lines().next().unwrap_or_default().trim();

    if line.chars().count() <= TITLE_CHARS {
        return line.to_owned();
    }

    let cut: String = line.chars().take(TITLE_CHARS).collect();

    format!("{}…", cut.trim_end())
}

impl Session {
    /* the demo server makes the chat; opening it streams a canned reply */
    pub async fn create_demo_chat(self: &Arc<Self>, input: &NewChat) -> Result<String, CoreError> {
        let transport = self.transport()?;
        let chat = ConversationId::new_v7();
        let mut body = input.body(chat);

        body.title = Some(title_of(&input.text)).filter(|title| !title.is_empty());

        let made = writes::create_conversation(&transport, &body).await;

        self.guard(&transport, made)?;
        self.lock()
            .demo_firsts
            .insert(chat.to_string(), input.text.clone());
        self.refresh_list().await?;

        Ok(chat.to_string())
    }
}
