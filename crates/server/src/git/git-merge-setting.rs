/* ported from T3 Code (MIT): apps/web/src/components/pullRequest/pullRequestDetail.logic.ts */
use markhor_contract::git_action::MergeMethod;
use markhor_contract::ids::ProjectId;
use markhor_contract::project_merge_method::{ProjectMergeMethod, SetProjectMergeMethod};
use rusqlite::Connection;

use crate::op_error::OpError;
use crate::store::handle::Store;
use crate::worktree::config::{get, put};

fn key(project: ProjectId) -> String {
    format!("merge_method:{project}")
}

fn read(conn: &Connection, project: ProjectId) -> Result<Option<MergeMethod>, OpError> {
    let Some(text) = get(conn, &key(project))? else {
        return Ok(None);
    };

    serde_json::from_value(serde_json::Value::String(text.clone()))
        .map(Some)
        .map_err(|_| OpError::Persistence(format!("stored project merge method {text} is unknown")))
}

pub async fn project_method(
    store: &Store,
    project: ProjectId,
) -> Result<Option<MergeMethod>, OpError> {
    store.read(move |conn| read(conn, project)).await
}

pub async fn read_setting(
    store: &Store,
    project: ProjectId,
) -> Result<ProjectMergeMethod, OpError> {
    let method = project_method(store, project).await?;

    Ok(reply(store, project, method))
}

pub async fn change_setting(
    store: &Store,
    project: ProjectId,
    body: SetProjectMergeMethod,
) -> Result<ProjectMergeMethod, OpError> {
    let method = body.method;

    store
        .write(move |tx| {
            let text = method.map(|method| format!("{method:?}").to_lowercase());

            put(tx, &key(project), text.as_deref())
        })
        .await?;

    Ok(reply(store, project, method))
}

fn reply(store: &Store, project: ProjectId, method: Option<MergeMethod>) -> ProjectMergeMethod {
    ProjectMergeMethod {
        environment_id: store.meta().environment_id,
        project_id: project,
        method,
    }
}

/* project pick beats last used when allowed */
pub fn preferred(
    allowed: &[MergeMethod],
    project: Option<MergeMethod>,
    last: Option<MergeMethod>,
) -> Option<MergeMethod> {
    project.filter(|method| allowed.contains(method)).or(last)
}

#[cfg(test)]
mod tests {
    use MergeMethod::{Merge, Rebase, Squash};

    use super::*;

    #[test]
    fn a_project_pick_beats_the_last_used_only_while_the_repo_allows_it() {
        let all = [Merge, Squash, Rebase];

        assert_eq!(preferred(&all, Some(Rebase), Some(Merge)), Some(Rebase));
        assert_eq!(
            preferred(&[Merge, Squash], Some(Rebase), Some(Merge)),
            Some(Merge)
        );
        assert_eq!(preferred(&all, None, Some(Merge)), Some(Merge));
        assert_eq!(preferred(&all, None, None), None);
    }
}
