use markhor_contract::ids::ProjectId;
use markhor_contract::project_script::{ProjectScript, SetProjectScripts};

use crate::op_error::OpError;
use crate::project::row::live_project;
use crate::scripts::rules::check_scripts;
use crate::scripts::store::{load_scripts, replace_scripts};
use crate::store::handle::Store;

pub async fn project_scripts(
    store: &Store,
    project: ProjectId,
) -> Result<Vec<ProjectScript>, OpError> {
    store
        .read(move |conn| {
            live_project(conn, project)?;
            load_scripts(conn, project)
        })
        .await
}

/* the same list twice is a no-op */
pub async fn set_project_scripts(
    store: &Store,
    project: ProjectId,
    body: SetProjectScripts,
) -> Result<Vec<ProjectScript>, OpError> {
    check_scripts(&body.scripts)?;

    store
        .write(move |tx| {
            live_project(tx, project)?;
            replace_scripts(tx, project, &body.scripts)?;
            load_scripts(tx, project)
        })
        .await
}
