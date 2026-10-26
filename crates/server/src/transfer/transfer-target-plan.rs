use std::path::{Path, PathBuf};
use std::time::Duration;

use zenro_contract::agent_cli::AgentCliStatus;
use zenro_contract::harness::Harness;
use zenro_contract::ids::ProjectId;
use zenro_contract::transfer::{Refusal, RefusalReason};
use zenro_contract::transfer_steps::{FolderFacts, TargetFacts, TargetProject, TargetQuery};

use crate::command::receipt::parse_uuid;
use crate::git::command::{Tool, run};
use crate::git::repo::git;
use crate::op_error::OpError;
use crate::server_app::App;
use crate::transfer::remote::remote_key;
use crate::transfer::validate::{validate_branch, validate_commit};

const FETCH: Duration = Duration::from_secs(60);
const READ: Duration = Duration::from_secs(10);
const PROJECTS_CHECKED: i64 = 200;

/* a project here whose remote is the source's remote */
pub struct Matched {
    pub project: TargetProject,
    pub path: PathBuf,
    pub remote: String,
}

fn refusal(reason: RefusalReason, message: &str) -> Refusal {
    Refusal {
        reason,
        message: message.to_owned(),
    }
}

async fn remote_named(path: &Path, key: &str) -> Result<Option<String>, OpError> {
    if !path.is_dir() {
        return Ok(None);
    }

    let names = match git(path, &["remote"]).await {
        Ok(names) => names,
        Err(_) => return Ok(None),
    };

    for name in names.lines().filter(|name| validate_branch(name).is_ok()) {
        let Ok(url) = git(path, &["remote", "get-url", name]).await else {
            continue;
        };

        if remote_key(&url).as_deref() == Some(key) {
            return Ok(Some(name.to_owned()));
        }
    }

    Ok(None)
}

pub async fn find_project(app: &App, folder: &FolderFacts) -> Result<Option<Matched>, OpError> {
    let Some(key) = remote_key(&folder.remote_url) else {
        return Ok(None);
    };
    let rows: Vec<(String, String, String)> = app
        .store
        .read(|conn| {
            let mut statement = conn.prepare_cached(
                "SELECT project_id, name, path FROM projects WHERE removed_at IS NULL
                 ORDER BY last_active_at DESC LIMIT ?1",
            )?;
            let rows = statement.query_map([PROJECTS_CHECKED], |row| {
                Ok((row.get(0)?, row.get(1)?, row.get(2)?))
            })?;

            Ok(rows.collect::<Result<_, _>>()?)
        })
        .await?;

    for (id, name, path) in rows {
        let path = PathBuf::from(path);

        if let Some(remote) = remote_named(&path, &key).await? {
            return Ok(Some(Matched {
                project: TargetProject {
                    project_id: ProjectId(parse_uuid(&id)?),
                    name,
                },
                path,
                remote,
            }));
        }
    }

    Ok(None)
}

/* fetches only the chat's branch; None means it is there and holds the head */
pub async fn check_branch(
    matched: &Matched,
    folder: &FolderFacts,
) -> Result<Option<Refusal>, OpError> {
    validate_branch(&folder.branch)?;
    validate_commit(&folder.head_commit)?;

    let tracking = format!("refs/remotes/{}/{}", matched.remote, folder.branch);
    let spec = format!("+refs/heads/{}:{tracking}", folder.branch);
    let fetched = run(
        Tool::Git,
        &matched.path,
        &["fetch", "--no-tags", "--quiet", &matched.remote, &spec],
        FETCH,
    )
    .await?;

    if !fetched.success {
        return Ok(Some(match fetched.stderr.contains("couldn't find remote ref") {
            true => refusal(
                RefusalReason::BranchNotOnRemote,
                "The branch is not on the remote. Push it first",
            ),
            false => refusal(
                RefusalReason::RemoteUnreachable,
                "The remote could not be reached from here",
            ),
        }));
    }

    let held = run(
        Tool::Git,
        &matched.path,
        &["merge-base", "--is-ancestor", &folder.head_commit, &tracking],
        READ,
    )
    .await?;

    Ok((!held.success).then(|| {
        refusal(
            RefusalReason::BranchNotPushed,
            "The branch has commits that are not pushed. Push first",
        )
    }))
}

async fn agent_status(app: &App, harness: Harness) -> Result<Option<AgentCliStatus>, OpError> {
    let views = app.agent_cli.list(false).await?;

    Ok(views
        .into_iter()
        .find(|view| view.harness == harness)
        .map(|view| view.status))
}

fn agent_refusal(enabled: bool, status: Option<AgentCliStatus>) -> Option<Refusal> {
    let (reason, message) = match (enabled, status) {
        (false, _) => (RefusalReason::AgentOff, "The agent is not enabled there"),
        (_, Some(AgentCliStatus::SignedOut)) => (RefusalReason::AgentSignedOut, "The agent is signed out there"),
        (_, Some(AgentCliStatus::TooOld)) => (RefusalReason::AgentTooOld, "The agent is too old there"),
        (_, Some(AgentCliStatus::NotInstalled)) => (RefusalReason::AgentMissing, "The agent is not installed there"),
        _ => return None,
    };

    Some(refusal(reason, message))
}

pub async fn plan_target(
    app: &App,
    query: &TargetQuery,
) -> Result<(TargetFacts, Option<Matched>), OpError> {
    let enabled = app.submit.adapters.get(query.harness).is_some();
    let status = agent_status(app, query.harness).await?;
    let mut refusals: Vec<Refusal> = agent_refusal(enabled, status).into_iter().collect();
    let mut matched = None;

    if let Some(folder) = &query.folder {
        match find_project(app, folder).await? {
            None => refusals.push(refusal(
                RefusalReason::ProjectMissing,
                "Add this repo there first",
            )),
            Some(found) => {
                refusals.extend(check_branch(&found, folder).await?);
                matched = Some(found);
            }
        }
    }

    let project = matched.as_ref().map(|found| found.project.clone());

    Ok((
        TargetFacts {
            environment_id: app.environment_id(),
            enabled,
            status,
            project,
            refusals,
        },
        matched,
    ))
}
