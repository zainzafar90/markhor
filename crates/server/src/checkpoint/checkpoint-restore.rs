use std::path::{Path, PathBuf};

use uuid::Uuid;
use zenro_adapter_fake::{Barriers, Point};
use zenro_contract::checkpoint::RestoreState;
use zenro_contract::ids::{ConversationId, RunId};
use zenro_contract::reply::ErrorCode;

use crate::checkpoint::busy::active_run_sharing_folder;
use crate::checkpoint::git::{Deadline, GitEnv};
use crate::checkpoint::restore_files::{delete_path, write_blobs};
use crate::checkpoint::restore_plan::{Plan, by_path};
use crate::checkpoint::restore_rows::{
    RestoreRow, find_restore, insert_restore, latest_checkpoint, restores_in, settle_restore,
};
use crate::checkpoint::restore_tree::{Entry, entries};
use crate::checkpoint::service::Checkpoints;
use crate::checkpoint::snapshot::capture;
use crate::checkpoint::store::ProjectStore;
use crate::op_error::OpError;

const SAFETY_BUDGET: std::time::Duration = std::time::Duration::from_secs(30);
const PUT_BACK_BUDGET: std::time::Duration = std::time::Duration::from_secs(30);

type Wanted = Vec<(String, Option<Entry>)>;

impl Checkpoints {
    /* a safety snapshot first; any failure puts the files back */
    pub async fn restore(
        &self,
        chat: ConversationId,
        run: RunId,
        request_id: Uuid,
        paths: Vec<String>,
        barriers: &Barriers,
    ) -> Result<u64, OpError> {
        let id = request_id.to_string();
        let seen = id.clone();

        if let Some(done) = self
            .inner
            .store
            .read(move |conn| find_restore(conn, &seen))
            .await?
        {
            return replayed(&done);
        }

        let plan = self.plan(chat, run).await?;
        let wanted = pick(&plan, &paths)?;

        refuse_if_busy(self, &plan.root).await?;

        let _held = self.chat_lock(chat).lock_owned().await;
        let safety = capture(
            &plan.store,
            chat,
            &plan.root,
            Deadline::after(SAFETY_BUDGET),
        )
        .await
        .map_err(|_| unavailable("a safety snapshot could not be taken; nothing was changed"))?;
        let row = RestoreRow {
            restore_id: id.clone(),
            conversation_id: chat,
            state: "started".to_owned(),
            safety_tree: safety.tree.clone(),
            after_checkpoint: 0,
            paths: paths.clone(),
        };

        self.inner
            .store
            .write(move |tx| insert_restore(tx, &row, run))
            .await?;
        refuse_if_busy(self, &plan.root).await?;

        if let Err(error) = apply(&plan.store, &plan.root, wanted, Some(barriers)).await {
            tracing::error!(conversation_id = %chat, %error, "restore failed; putting files back");
            log_put_back(
                self.put_back(&plan.store, &plan.root, &safety.tree, &paths)
                    .await,
            );
            self.settle(&id, "recovered", None).await?;

            return Err(unavailable(
                "the restore failed; files were put back as they were",
            ));
        }

        let latest = self
            .inner
            .store
            .read(move |conn| latest_checkpoint(conn, chat))
            .await?;

        self.settle(&id, "done", Some(latest)).await?;

        Ok(paths.len() as u64)
    }

    /* offered until the next turn starts in that chat */
    pub async fn undo(&self, chat: ConversationId, request_id: Uuid) -> Result<u64, OpError> {
        let id = request_id.to_string();
        let seen = id.clone();
        let found = self.inner.store.read(move |conn| {
            let row = find_restore(conn, &seen)?;
            let latest = latest_checkpoint(conn, chat)?;
            let place = crate::checkpoint::restore_rows::chat_place(conn, chat)?;

            Ok((row, latest, place))
        });
        let (row, latest, (cwd, project)) = found.await?;
        let Some(row) = row.filter(|row| row.conversation_id == chat) else {
            return Err(OpError::not_found("no such restore in this chat"));
        };

        if row.state != "done" || row.after_checkpoint != latest {
            return Err(unavailable(
                "a turn started since, so this restore can no longer be undone",
            ));
        }

        let root = PathBuf::from(cwd);

        refuse_if_busy(self, &root).await?;

        let _held = self.chat_lock(chat).lock_owned().await;
        let store = ProjectStore::new(&self.inner.root, project);

        self.put_back(&store, &root, &row.safety_tree, &row.paths)
            .await?;
        self.settle(&id, "undone", None).await?;

        Ok(row.paths.len() as u64)
    }

    /* boot: a restore that never finished goes back to how it was */
    pub async fn recover(&self) -> Result<usize, OpError> {
        let open = self
            .inner
            .store
            .read(|conn| restores_in(conn, "started", None))
            .await?;

        for row in &open {
            let chat = row.conversation_id;
            let place = self
                .inner
                .store
                .read(move |conn| crate::checkpoint::restore_rows::chat_place(conn, chat))
                .await;

            match place {
                Ok((cwd, project)) if Path::new(&cwd).is_dir() => {
                    let store = ProjectStore::new(&self.inner.root, project);

                    let back = self.put_back(&store, Path::new(&cwd), &row.safety_tree, &row.paths);

                    log_put_back(back.await);
                }
                _ => {
                    tracing::warn!(restore_id = %row.restore_id, "restore folder gone; nothing to put back")
                }
            }

            self.settle(&row.restore_id, "recovered", None).await?;
        }

        Ok(open.len())
    }

    async fn put_back(
        &self,
        store: &ProjectStore,
        root: &Path,
        tree: &str,
        paths: &[String],
    ) -> Result<(), OpError> {
        let bare = GitEnv::bare(store.dir());
        let deadline = Deadline::after(PUT_BACK_BUDGET);
        let found = entries(&bare, tree, paths, deadline)
            .await
            .map_err(|error| unavailable(&format!("the safety snapshot is unreadable: {error}")))?;
        let wanted = paths
            .iter()
            .map(|path| (path.clone(), found.get(path).cloned()))
            .collect();

        apply(store, root, wanted, None)
            .await
            .map_err(|error| unavailable(&format!("could not put files back: {error}")))
    }

    async fn settle(
        &self,
        id: &str,
        state: &'static str,
        after: Option<i64>,
    ) -> Result<(), OpError> {
        let id = id.to_owned();

        self.inner
            .store
            .write(move |tx| settle_restore(tx, &id, state, after))
            .await
    }
}

fn log_put_back(result: Result<(), OpError>) {
    if let Err(error) = result {
        tracing::error!(%error, "files could not be put back");
    }
}

fn replayed(row: &RestoreRow) -> Result<u64, OpError> {
    if row.state == "done" {
        return Ok(row.paths.len() as u64);
    }

    Err(OpError::invalid(format!("this restore is {}", row.state)))
}

/* only the ticked paths, and none the store has lost */
fn pick(plan: &Plan, paths: &[String]) -> Result<Wanted, OpError> {
    if paths.is_empty() {
        return Err(OpError::invalid("no files were chosen"));
    }

    let index = by_path(&plan.items);
    let mut wanted = Vec::new();
    let mut lost = Vec::new();

    for path in paths {
        let Some(item) = index.get(path.as_str()) else {
            return Err(OpError::invalid(format!(
                "{path} is not part of this restore"
            )));
        };

        if item.file.state == RestoreState::Unavailable {
            lost.push(path.as_str());
        }

        wanted.push((path.clone(), item.source.clone()));
    }

    if !lost.is_empty() {
        return Err(unavailable(&format!(
            "no longer available: {}",
            lost.join(", ")
        )));
    }

    Ok(wanted)
}

async fn refuse_if_busy(checkpoints: &Checkpoints, root: &Path) -> Result<(), OpError> {
    match active_run_sharing_folder(&checkpoints.inner.store, root).await? {
        None => Ok(()),
        Some(busy) => Err(OpError::rejected(
            ErrorCode::RunActive,
            format!("a run is active in this folder: {}", busy.title),
        )),
    }
}

/* deletes first, so a crash between the two halves is a real mid-state */
async fn apply(
    store: &ProjectStore,
    root: &Path,
    wanted: Wanted,
    barriers: Option<&Barriers>,
) -> std::io::Result<()> {
    let (writes, deletes): (Wanted, Wanted) =
        wanted.into_iter().partition(|(_, source)| source.is_some());

    for (path, _) in &deletes {
        delete_path(root, path)?;
    }

    if let Some(barriers) = barriers {
        barriers.reach(Point::MidRestore).await;
    }

    let blobs: Vec<(String, Entry)> = writes
        .into_iter()
        .filter_map(|(path, source)| source.map(|entry| (path, entry)))
        .collect();
    let env = GitEnv::bare(store.dir());

    write_blobs(&env, root, &blobs).await
}

fn unavailable(message: &str) -> OpError {
    OpError::rejected(ErrorCode::CheckpointUnavailable, message)
}
