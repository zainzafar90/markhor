use markhor_contract::ids::{CommandId, ConversationId};

/* a retry of the same request keeps both ids, so nothing is made twice */
#[derive(Default)]
pub struct Memo {
    held: Option<(String, ConversationId, CommandId)>,
}

impl Memo {
    pub fn ids_for(&mut self, key: &str) -> (ConversationId, CommandId) {
        if let Some((held, chat, command)) = &self.held
            && held == key
        {
            return (*chat, *command);
        }

        let ids = (ConversationId::new_v7(), CommandId::new_v7());

        self.held = Some((key.to_owned(), ids.0, ids.1));

        ids
    }

    pub fn forget(&mut self) {
        self.held = None;
    }
}
