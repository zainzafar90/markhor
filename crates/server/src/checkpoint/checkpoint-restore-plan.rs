use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::time::Duration;

use zenro_contract::checkpoint::{RestoreAction, RestoreFile, RestoreState};
use zenro_contract::ids::{ConversationId, RunId};
use zenro_contract::reply::ErrorCode;

use crate::checkpoint::error::checkpoint_unavailable;
use crate::checkpoint::git::{Deadline, GitEnv};
use crate::checkpoint::restore_identity::identify;
use crate::checkpoint::restore_rows::{TurnRange, load_range};
use crate::checkpoint::restore_scope::validate_scope;
use crate::checkpoint::restore_tree::{Entry, current_oids, entries, missing_objects};
use crate::checkpoint::service::Checkpoints;
use crate::checkpoint::store::ProjectStore;
use crate::git::command::ToolError;
use crate::op_error::OpError;

const PLAN_BUDGET: Duration = Duration::from_secs(20);

/* one file the restore would write or delete, with the saved source */
#[derive(Debug, Clone)]
pub struct PlanItem {
    pub file: RestoreFile,
    pub source: Option<Entry>,
}

pub struct Plan {
    pub range: TurnRange,
    pub root: PathBuf,
    pub store: ProjectStore,
    pub items: Vec<PlanItem>,
}

impl Checkpoints {
    /* dry run: reads rows and objects, writes nothing */
    pub(super) async fn plan(&self, chat: ConversationId, run: RunId) -> Result<Plan, OpError> {
        let range = self
            .inner
            .store
            .read(move |conn| load_range(conn, chat, run))
            .await?;
        let root = PathBuf::from(&range.cwd);

        if !root.is_dir() {
            return Err(OpError::rejected(
                ErrorCode::PathNotFound,
                "this chat's folder is gone",
            ));
        }

        let store = ProjectStore::new(&self.inner.root, range.project);
        let deadline = Deadline::after(PLAN_BUDGET);

        /* legacy paths are relative to git's top level */
        if range.legacy {
            validate_scope(&root, None, deadline).await?;
        }

        let items = self
            .compare(&store, &root, &range, deadline)
            .await
            .map_err(unreadable)?;

        Ok(Plan {
            range,
            root,
            store,
            items,
        })
    }

    async fn compare(
        &self,
        store: &ProjectStore,
        root: &Path,
        range: &TurnRange,
        deadline: Deadline,
    ) -> Result<Vec<PlanItem>, ToolError> {
        let bare = GitEnv::bare(store.dir());
        let work = GitEnv::new(store.dir(), root, &store.dir().join("index/none"));
        let (paths, odd): (Vec<String>, Vec<String>) = range
            .paths
            .iter()
            .cloned()
            .partition(|path| !path.contains('\n'));
        let start = entries(&bare, &range.target_tree, &paths, deadline).await?;
        let last = entries(&bare, &range.last_end_tree, &paths, deadline).await?;
        let now = current_oids(&work, root, &paths, deadline).await?;
        let wanted: HashSet<String> = start.values().map(|entry| entry.oid.clone()).collect();
        let gone = missing_objects(&bare, &wanted, deadline).await?;
        let mut items = Vec::new();

        for path in paths {
            let source = start.get(&path).cloned();
            let current = now.get(&path).cloned().flatten();

            if range
                .skipped
                .iter()
                .any(|skip| Path::new(&path).starts_with(skip.trim_end_matches('/')))
            {
                items.push(item(path, source, RestoreState::Unavailable));

                continue;
            }

            if source.as_ref().map(|entry| &entry.oid) == current.as_ref() {
                continue;
            }

            let state = state_of(&source, &gone, last.get(&path), current.as_ref());

            items.push(item(path, source, state));
        }

        items.extend(
            odd.into_iter()
                .map(|path| item(path, None, RestoreState::Unavailable)),
        );
        items.sort_by(|a, b| a.file.path.cmp(&b.file.path));

        items
            .iter_mut()
            .for_each(|item| identify(root, item, range));

        Ok(items)
    }
}

fn state_of(
    source: &Option<Entry>,
    gone: &HashSet<String>,
    last: Option<&Entry>,
    current: Option<&String>,
) -> RestoreState {
    if source
        .as_ref()
        .is_some_and(|entry| gone.contains(&entry.oid))
    {
        return RestoreState::Unavailable;
    }

    if last.map(|entry| &entry.oid) != current {
        return RestoreState::ChangedSince;
    }

    RestoreState::Clean
}

fn item(path: String, source: Option<Entry>, state: RestoreState) -> PlanItem {
    let action = if source.is_some() {
        RestoreAction::Write
    } else {
        RestoreAction::Delete
    };

    PlanItem {
        file: RestoreFile {
            identity: String::new(),
            path,
            action,
            state,
        },
        source,
    }
}

fn unreadable(error: ToolError) -> OpError {
    checkpoint_unavailable(&format!("saved files could not be read: {error}"))
}

impl Checkpoints {
    /* the files a rewind would change, and what saving left out */
    pub async fn preview(
        &self,
        chat: ConversationId,
        run: RunId,
    ) -> Result<(Vec<RestoreFile>, Vec<String>), OpError> {
        let plan = self.plan(chat, run).await?;

        Ok((
            plan.items.into_iter().map(|item| item.file).collect(),
            plan.range.skipped,
        ))
    }
}
