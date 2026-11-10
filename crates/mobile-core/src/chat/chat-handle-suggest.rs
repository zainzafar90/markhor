use std::sync::Arc;

use crate::chat::chat_handle::ChatHandle;
use crate::chat::chat_mention_chips::{chips, without};
use crate::chat::chat_suggest_apply::apply;
use crate::chat::chat_suggest_trigger::find_trigger;
use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records_suggest::{
    AppliedSuggestion, ComposerTrigger, MentionChip, Suggestions,
};

#[uniffi::export]
pub fn composer_trigger(text: String, caret: u32, composing: bool) -> Option<ComposerTrigger> {
    find_trigger(&text, caret, composing)
}

#[uniffi::export]
pub fn apply_suggestion(text: String, found: ComposerTrigger, insert: String) -> AppliedSuggestion {
    apply(&text, &found, &insert)
}

#[uniffi::export]
pub fn mention_chips(text: String) -> Vec<MentionChip> {
    chips(&text)
}

#[uniffi::export]
pub fn remove_mention(text: String, path: String) -> String {
    without(&text, &path)
}

#[uniffi::export]
impl ChatHandle {
    pub async fn suggestions(&self, found: ComposerTrigger) -> Result<Suggestions, CoreError> {
        let ctx = Arc::clone(&self.ctx);

        self.run(async move { ctx.suggest_real(&found).await })
            .await
    }

    /* a queued message the server still holds */
    pub async fn edit_queued(&self, command_id: String, text: String) -> Result<(), CoreError> {
        let ctx = Arc::clone(&self.ctx);

        self.run(async move {
            if ctx.session.demo {
                return ctx.edit_queued_demo(&command_id, &text);
            }

            ctx.edit_queued_real(&command_id, &text).await
        })
        .await
    }
}
