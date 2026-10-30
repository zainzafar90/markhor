use std::future::Future;

use markhor_contract::ids::{CommandId, ConversationId};

use crate::command::receipt::find_receipt;
use crate::conversation::folder::chat_folder;
use crate::dispatch::folder_locks::FolderLocks;
use crate::op_error::OpError;
use crate::store::handle::Store;

impl FolderLocks {
    pub async fn admit_send<T>(
        &self,
        store: &Store,
        chat: ConversationId,
        command: Option<CommandId>,
        work: impl Future<Output = T>,
    ) -> Result<T, OpError> {
        self.in_turn(async {
            let folders = store
                .read(move |conn| {
                    if let Some(command) = command
                        && find_receipt(conn, command)?.is_some()
                    {
                        return Ok(Vec::new());
                    }

                    Ok(vec![chat_folder(conn, chat)?.cwd])
                })
                .await?;

            self.require_send_available(&folders)?;

            Ok(work.await)
        })
        .await
    }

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

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::time::Duration;

    use tokio::sync::Notify;

    use super::*;

    #[tokio::test]
    async fn git_and_restore_locks_accept_sends_but_hold_dispatch() {
        let folders = FolderLocks::new(Arc::new(Notify::new()));
        let guard = folders
            .acquire_for_queue("/queued", Duration::ZERO, || OpError::invalid("busy"))
            .await
            .unwrap();

        for path in ["/queued", "/queued/child", "/"] {
            assert!(folders.require_send_available(&[path.into()]).is_ok());
            assert!(folders.require_available(&[path.into()]).is_err());
            assert!(
                folders
                    .claim_unless_held(path, async { true })
                    .await
                    .unwrap()
                    .is_none()
            );
        }

        drop(guard);

        assert_eq!(
            folders
                .claim_unless_held("/queued", async { true })
                .await
                .unwrap(),
            Some(true)
        );
    }

    #[tokio::test]
    async fn folder_changes_refuse_sends_until_the_guard_drops() {
        let folders = FolderLocks::new(Arc::new(Notify::new()));
        let guard = folders
            .acquire_or_busy("/changing", Duration::ZERO)
            .await
            .unwrap();

        for path in ["/changing", "/changing/child", "/"] {
            assert!(folders.require_send_available(&[path.into()]).is_err());
        }

        assert!(
            folders
                .require_send_available(&["/changing-two".into()])
                .is_ok()
        );
        drop(guard);
        assert!(
            folders
                .require_send_available(&["/changing".into()])
                .is_ok()
        );
    }

    #[tokio::test]
    async fn unreadable_folders_reach_dispatch_instead_of_rejecting_the_send() {
        let dir = tempfile::tempdir().unwrap();
        let looping = dir.path().join("loop");

        std::os::unix::fs::symlink(&looping, &looping).unwrap();

        let folders = FolderLocks::new(Arc::new(Notify::new()));
        let path = looping.join("work").to_string_lossy().into_owned();

        assert!(
            folders
                .require_send_available(std::slice::from_ref(&path))
                .is_ok()
        );
        assert!(
            folders
                .claim_unless_held(&path, async { true })
                .await
                .is_err()
        );
    }
}
