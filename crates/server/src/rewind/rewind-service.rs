use std::sync::Arc;

use markhor_adapter_fake::Barriers;
use markhor_contract::ids::ConversationId;
use tokio::sync::Notify;

use crate::adapter_select::Adapters;
use crate::checkpoint::Checkpoints;
use crate::dispatch::folder_locks::FolderLocks;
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
    pub folders: Arc<FolderLocks>,
    pub scheduler: Arc<Notify>,
    pub barriers: Arc<Barriers>,
}

/* the dispatcher skips the chat while this lives */
pub struct Hold<'a> {
    rewinds: &'a Rewinds,
    chat: ConversationId,
}

impl Rewinds {
    /* the gate alone; blocked folders only stop file restores */
    pub async fn hold(&self, chat: ConversationId) -> Result<Hold<'_>, OpError> {
        let held = self
            .folders
            .in_turn(async { self.recovering.try_hold(chat) })
            .await;

        if !held {
            return Err(OpError::rejected(
                markhor_contract::reply::ErrorCode::RunActive,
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
