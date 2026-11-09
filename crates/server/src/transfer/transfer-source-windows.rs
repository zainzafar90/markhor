use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use markhor_contract::ids::{ConversationId, TransferId};
use rusqlite::Connection;

use crate::op_error::OpError;
use crate::sync::poison_lock::lock;
use crate::transfer::source_blocks::{Window, window};

/* locked chat: one count serves all pages */
#[derive(Default, Clone)]
pub struct Windows {
    held: Arc<Mutex<HashMap<TransferId, Window>>>,
}

impl Windows {
    pub fn of(
        &self,
        conn: &Connection,
        tid: TransferId,
        chat: ConversationId,
    ) -> Result<Window, OpError> {
        if let Some(held) = lock(&self.held).get(&tid) {
            return Ok(held.clone());
        }

        let counted = window(conn, chat)?;

        lock(&self.held).insert(tid, counted.clone());

        Ok(counted)
    }

    pub fn forget(&self, tid: TransferId) {
        lock(&self.held).remove(&tid);
    }
}

#[cfg(test)]
#[path = "transfer-source-windows-tests.rs"]
mod tests;
