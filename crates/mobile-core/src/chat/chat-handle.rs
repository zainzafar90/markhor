use std::future::Future;
use std::sync::Arc;

use zenro_contract::block::ConversationSummary;
use zenro_contract::harness::Harness;

use crate::chat::chat_composer::{Facts, compose};
use crate::chat::chat_ctx::ChatCtx;
use crate::chat::chat_demo_misc::demo_tool_detail;
use crate::chat::chat_demo_ops::demo_load_older;
use crate::chat::chat_notifier::ChatSubscription;
use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records::ConnectionState;
use crate::ffi::ffi_records_chat::{ChatHeader, ChatRow, RowDelta, ToolDetail};
use crate::ffi::ffi_records_composer::ComposerState;
use crate::ffi::ffi_traits::ChatListener;

#[derive(uniffi::Object)]
pub struct ChatHandle {
    pub(crate) ctx: Arc<ChatCtx>,
}

pub fn unavailable() -> CoreError {
    CoreError::invalid("chat is not wired to the server yet")
}

impl ChatHandle {
    pub(crate) async fn run<T, F>(&self, work: F) -> Result<T, CoreError>
    where
        T: Send + 'static,
        F: Future<Output = Result<T, CoreError>> + Send + 'static,
    {
        self.ctx
            .session
            .handle
            .spawn(work)
            .await
            .map_err(|error| CoreError::internal(format!("task: {error}")))?
    }

    pub(crate) fn facts(&self, summary: &ConversationSummary) -> Facts {
        let connection = self.ctx.session.lock().connection;

        Facts {
            can_steer: matches!(summary.harness, Harness::Claude | Harness::Codex),
            offline: matches!(
                connection,
                ConnectionState::Offline | ConnectionState::Unpaired
            ),
            awaiting_user: summary.pending_ask.is_some(),
        }
    }
}

#[uniffi::export]
impl ChatHandle {
    pub fn subscribe(
        &self,
        listener: Arc<dyn ChatListener>,
    ) -> Result<Arc<ChatSubscription>, CoreError> {
        self.ctx.notifier.subscribe(listener)
    }

    pub fn header(&self) -> Result<ChatHeader, CoreError> {
        self.ctx
            .header()
            .ok_or_else(|| CoreError::invalid("this chat is not in the list"))
    }

    pub fn row_keys(&self) -> Vec<String> {
        self.ctx.lock().rows.keys()
    }

    pub fn rows_since(&self, revision: u64) -> RowDelta {
        self.ctx.lock().rows.delta_since(revision)
    }

    pub fn row(&self, key: String) -> Option<ChatRow> {
        self.ctx.lock().rows.get(&key).cloned()
    }

    pub fn rows(&self, keys: Vec<String>) -> Vec<ChatRow> {
        let state = self.ctx.lock();

        keys.iter()
            .filter_map(|key| state.rows.get(key).cloned())
            .collect()
    }

    pub fn has_older(&self) -> bool {
        self.ctx.lock().has_older()
    }

    pub async fn load_older(&self) -> Result<(), CoreError> {
        let ctx = Arc::clone(&self.ctx);

        self.run(async move {
            if ctx.session.demo {
                return demo_load_older(&ctx);
            }

            Err(unavailable())
        })
        .await
    }

    pub async fn tool_detail(&self, key: String) -> Result<ToolDetail, CoreError> {
        let ctx = Arc::clone(&self.ctx);

        self.run(async move {
            if ctx.session.demo {
                return demo_tool_detail(&key);
            }

            Err(unavailable())
        })
        .await
    }

    pub fn composer_state(&self, text: String, staged: u32) -> Result<ComposerState, CoreError> {
        let summary = self
            .ctx
            .summary()
            .ok_or_else(|| CoreError::invalid("this chat is not in the list"))?;
        let facts = self.facts(&summary);

        Ok(compose(&self.ctx.lock(), &facts, &text, staged))
    }

    pub fn draft(&self) -> String {
        self.ctx.session.drafts.get(&self.ctx.id)
    }

    pub fn set_draft(&self, text: String) -> Result<(), CoreError> {
        self.ctx.session.drafts.set(&self.ctx.id, &text)
    }
}
