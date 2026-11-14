use markhor_contract::event::Event;
use markhor_contract::ids::{CommandId, ConversationId, RunId};
use rusqlite::Connection;

use crate::journal::append::{NewEvent, append};
use crate::op_error::OpError;
use crate::run::record::RunScope;
use crate::store::open::EnvironmentMeta;

/* a turn's steps, or a self-started burst's */
#[derive(Debug, Clone, Copy)]
pub struct StepScope {
    pub meta: EnvironmentMeta,
    pub conversation_id: ConversationId,
    /* none: a burst nobody sent */
    pub command_id: Option<CommandId>,
    pub run_id: RunId,
}

impl StepScope {
    pub fn journal(&self, conn: &Connection, at: &str, event: Event) -> Result<(), OpError> {
        let new = NewEvent {
            conversation_id: self.conversation_id,
            run_id: Some(self.run_id),
            command_id: self.command_id,
            event,
        };

        append(conn, self.meta, at, new).map(|_| ())
    }
}

impl From<&RunScope> for StepScope {
    fn from(scope: &RunScope) -> Self {
        Self {
            meta: scope.meta,
            conversation_id: scope.conversation_id,
            command_id: Some(scope.command_id),
            run_id: scope.run_id,
        }
    }
}
