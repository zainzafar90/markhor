use std::future::Future;
use std::sync::Arc;

use markhor_contract::block::ConversationSummary;

use crate::chat::chat_composer::{Facts, compose};
use crate::chat::chat_ctx::ChatCtx;
use crate::chat::chat_demo_misc::demo_tool_detail;
use crate::chat::chat_demo_ops::demo_load_older;
use crate::chat::chat_notifier::ChatSubscription;
use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records::ConnectionState;
use crate::ffi::ffi_records_chat::{ChatHeader, ChatRow, RowDelta};
use crate::ffi::ffi_records_composer::ComposerState;
use crate::ffi::ffi_records_step::ToolDetail;
use crate::ffi::ffi_traits::ChatListener;

#[derive(uniffi::Object)]
pub struct ChatHandle {
    pub(crate) ctx: Arc<ChatCtx>,
}

pub fn unavailable() -> CoreError {
    CoreError::invalid("this chat is not in the list yet")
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

    /* chat not listed yet: nothing to steer */
    fn unlisted_facts(&self) -> Facts {
        let connection = self.ctx.session.lock().connection;

        Facts {
            can_steer: false,
            offline: matches!(
                connection,
                ConnectionState::Offline | ConnectionState::Unpaired
            ),
            awaiting_user: false,
        }
    }

    pub(crate) fn facts(&self, summary: &ConversationSummary) -> Facts {
        let connection = self.ctx.session.lock().connection;

        Facts {
            can_steer: self.ctx.session.lock().steer.contains(&summary.harness),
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
        if self.ctx.fence().is_err() {
            return Vec::new();
        }

        self.ctx.lock().rows.keys()
    }

    pub fn rows_since(&self, revision: u64) -> RowDelta {
        if self.ctx.fence().is_err() {
            return crate::chat::chat_rows::RowStore::default().delta_since(revision);
        }

        self.ctx.lock().rows.delta_since(revision)
    }

    pub fn row(&self, key: String) -> Option<ChatRow> {
        self.ctx.fence().ok()?;

        self.ctx.lock().rows.get(&key).cloned()
    }

    pub fn rows(&self, keys: Vec<String>) -> Vec<ChatRow> {
        if self.ctx.fence().is_err() {
            return Vec::new();
        }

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

            ctx.load_older_real().await
        })
        .await
    }

    pub async fn tool_detail(&self, key: String) -> Result<ToolDetail, CoreError> {
        let ctx = Arc::clone(&self.ctx);

        self.run(async move {
            if ctx.session.demo {
                return demo_tool_detail(&key);
            }

            ctx.tool_detail_real(&key).await
        })
        .await
    }

    pub fn composer_state(&self, text: String, staged: u32) -> Result<ComposerState, CoreError> {
        let facts = match self.ctx.summary() {
            Some(summary) => self.facts(&summary),
            None if self.ctx.live() => self.unlisted_facts(),
            None => return Err(CoreError::invalid("this chat is not in the list")),
        };

        Ok(compose(&self.ctx.lock(), &facts, &text, staged))
    }

    pub fn draft(&self) -> String {
        self.ctx.draft()
    }

    pub fn draft_problem(&self) -> Option<String> {
        self.ctx.session.drafts.problem()
    }

    pub fn set_draft(&self, text: String) -> Result<(), CoreError> {
        self.ctx.set_draft(&text)
    }

    pub fn save_draft_now(&self, text: String) -> Result<(), CoreError> {
        self.ctx.save_draft_now(&text)
    }
}
