use std::future::Future;

use zenro_contract::ids::{CommandId, ConversationId};

use crate::command::receipt::find_receipt;
use crate::conversation::folder::chat_folder;
use crate::dispatch::folder_locks::FolderLocks;
use crate::op_error::OpError;
use crate::store::handle::Store;

impl FolderLocks {
    pub async fn admit_folders<T>(
        &self,
        folders: impl Future<Output = Result<Vec<String>, OpError>>,
        work: impl Future<Output = T>,
    ) -> Result<T, OpError> {
        self.in_turn(async {
            self.require_available(&folders.await?)?;

            Ok(work.await)
        })
        .await
    }

    pub async fn admit_chat<T>(
        &self,
        store: &Store,
        chat: ConversationId,
        command: Option<CommandId>,
        work: impl Future<Output = T>,
    ) -> Result<T, OpError> {
        self.admit_folders(
            store.read(move |conn| {
                if let Some(command) = command
                    && find_receipt(conn, command)?.is_some()
                {
                    return Ok(Vec::new());
                }

                Ok(vec![chat_folder(conn, chat)?.cwd])
            }),
            work,
        )
        .await
    }
}
