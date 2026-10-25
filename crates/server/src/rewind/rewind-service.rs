use std::sync::Arc;

use tokio::sync::Notify;
use zenro_adapter_fake::Barriers;
use zenro_contract::ids::ConversationId;

use crate::adapter_select::Adapters;
use crate::checkpoint::Checkpoints;
use crate::dispatch::recovering::Recovering;
use crate::op_error::OpError;
use crate::store::handle::Store;
use crate::warm::chats::WarmChats;

/* rewind, undo and fork; each command owns its transaction */
#[derive(Clone)]
pub struct Rewinds {
    pub store: Store,
    pub adapters: Arc<Adapters>,
    pub checkpoints: Checkpoints,
    pub warm: Arc<WarmChats>,
    pub recovering: Arc<Recovering>,
    pub scheduler: Arc<Notify>,
    pub barriers: Arc<Barriers>,
}

/* the dispatcher skips the chat while this lives */
pub struct Hold<'a> {
    rewinds: &'a Rewinds,
    chat: ConversationId,
}

impl Rewinds {
    pub fn hold(&self, chat: ConversationId) -> Result<Hold<'_>, OpError> {
        if !self.recovering.try_hold(chat) {
            return Err(OpError::rejected(
                zenro_contract::reply::ErrorCode::RunActive,
                "This chat is busy; try again in a moment",
            ));
        }

        Ok(Hold {
            rewinds: self,
            chat,
        })
    }
}

impl Drop for Hold<'_> {
    fn drop(&mut self) {
        self.rewinds.recovering.release(self.chat);
        self.rewinds.scheduler.notify_one();
    }
}
