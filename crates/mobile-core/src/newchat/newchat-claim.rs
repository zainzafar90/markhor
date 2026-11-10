use std::sync::{Mutex, PoisonError};

use markhor_contract::ids::ConversationId;

use crate::newchat::newchat_memo::Memo;

/* released on drop unless the intent was saved */
pub(crate) struct Claim<'a> {
    memo: &'a Mutex<Memo>,
    chat: ConversationId,
    saved: bool,
}

impl<'a> Claim<'a> {
    /* claims under the caller's guard, so no close slips between */
    pub(crate) fn held(memo: &'a Mutex<Memo>, held: &mut Memo, chat: ConversationId) -> Self {
        held.claim(chat);

        Self {
            memo,
            chat,
            saved: false,
        }
    }

    pub(crate) fn commit(mut self) {
        self.saved = true;
    }
}

impl Drop for Claim<'_> {
    fn drop(&mut self) {
        if self.saved {
            return;
        }

        self.memo
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .release_claim(self.chat);
    }
}

#[cfg(test)]
#[path = "newchat-claim-tests.rs"]
mod tests;
