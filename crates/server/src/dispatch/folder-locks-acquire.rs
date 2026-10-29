use super::*;

impl FolderLocks {
    pub async fn acquire_many_or_busy(
        self: &Arc<Self>,
        folders: &[&str],
        wait: Duration,
    ) -> Result<Vec<FolderGuard>, OpError> {
        self.acquire_many(folders, wait).await?.ok_or_else(|| {
            OpError::rejected(ErrorCode::GitBusy, "another operation holds these folders")
        })
    }

    pub(super) async fn acquire_many(
        self: &Arc<Self>,
        folders: &[&str],
        wait: Duration,
    ) -> Result<Option<Vec<FolderGuard>>, OpError> {
        self.acquire_with_admission(folders, wait, SendAdmission::Refuse)
            .await
    }

    pub async fn acquire_for_queue(
        self: &Arc<Self>,
        folder: &str,
        wait: Duration,
        busy: impl FnOnce() -> OpError,
    ) -> Result<FolderGuard, OpError> {
        self.acquire_with_admission(&[folder], wait, SendAdmission::Queue)
            .await?
            .and_then(|mut guards| guards.pop())
            .ok_or_else(busy)
    }

    async fn acquire_with_admission(
        self: &Arc<Self>,
        folders: &[&str],
        wait: Duration,
        admission: SendAdmission,
    ) -> Result<Option<Vec<FolderGuard>>, OpError> {
        let mut folders = folders
            .iter()
            .map(|folder| {
                Ok(folder_identity(Path::new(folder))?
                    .to_string_lossy()
                    .into_owned())
            })
            .collect::<Result<Vec<_>, OpError>>()?;

        folders.sort();
        folders.dedup();

        let deadline = tokio::time::Instant::now() + wait;

        loop {
            let notified = self.freed.notified();

            tokio::pin!(notified);
            notified.as_mut().enable();

            {
                let _turn = self.gate.lock().await;
                let mut held = self.lock();

                if folders
                    .iter()
                    .all(|folder| !is_held(&held, Path::new(folder)))
                {
                    held.extend(folders.iter().map(|folder| (folder.clone(), admission)));

                    return Ok(Some(
                        folders
                            .into_iter()
                            .map(|folder| FolderGuard {
                                locks: self.clone(),
                                folder,
                            })
                            .collect(),
                    ));
                }
            }

            if tokio::time::timeout_at(deadline, notified).await.is_err() {
                return Ok(None);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn overlapping_move_folders_are_reserved_together() {
        let locks = FolderLocks::new(Arc::new(Notify::new()));
        let guards = locks
            .acquire_many_or_busy(&["/a", "/a/worktree"], Duration::ZERO)
            .await
            .unwrap();

        assert_eq!(guards.len(), 2);
        assert!(
            locks
                .acquire("/a/sibling", Duration::ZERO)
                .await
                .unwrap()
                .is_none()
        );
        assert!(locks.require_available(&["/a/worktree".into()]).is_err());

        drop(guards);
        assert!(locks.require_available(&["/a/worktree".into()]).is_ok());
    }

    #[tokio::test]
    async fn waiting_for_one_folder_never_reserves_the_other() {
        let locks = FolderLocks::new(Arc::new(Notify::new()));
        let held = locks.acquire("/b", Duration::ZERO).await.unwrap();

        assert!(
            locks
                .acquire_many_or_busy(&["/a", "/b"], Duration::ZERO)
                .await
                .is_err()
        );
        assert!(locks.require_available(&["/a".into()]).is_ok());

        drop(held);

        let guards = locks
            .acquire_many_or_busy(&["/a", "/a", "/b"], Duration::ZERO)
            .await
            .unwrap();

        assert_eq!(guards.len(), 2);
    }
}
