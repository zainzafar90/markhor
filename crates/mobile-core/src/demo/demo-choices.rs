use markhor_contract::harness::Harness;
use markhor_contract::ids::{EnvironmentId, ProjectId};
use markhor_contract::model_list::{AgentModels, ModelInfo, ModelSource, ModelsReply};
use markhor_contract::reply::ErrorCode;
use markhor_contract::worktree_base::{BaseCandidate, BaseKind, BaseList};

use crate::chat::chat_demo_settings::demo_models;
use crate::demo::demo_actions::Rejection;
use crate::demo::demo_state::DemoState;
use crate::inbox::inbox_agent::agent_kind;

const OFFERED: [Harness; 3] = [Harness::Claude, Harness::Codex, Harness::Opencode];
const BRANCHES: [&str; 4] = [
    "main",
    "release/1.2",
    "fix/login-redirect",
    "feature/dark-mode",
];

/* same list the chat settings show */
pub fn models(environment_id: EnvironmentId) -> ModelsReply {
    let agents = OFFERED
        .iter()
        .map(|harness| AgentModels {
            harness: *harness,
            source: Some(ModelSource::Static),
            fetched_at: None,
            models: Some(model_infos(*harness)),
            problem: None,
        })
        .collect();

    ModelsReply {
        environment_id,
        agents,
    }
}

fn model_infos(harness: Harness) -> Vec<ModelInfo> {
    demo_models(agent_kind(harness))
        .models
        .into_iter()
        .map(|each| ModelInfo {
            id: each.id,
            label: each.label,
            is_default: each.is_default,
            efforts: Some(each.efforts).filter(|efforts| !efforts.is_empty()),
            context_window: None,
            accepts_images: None,
        })
        .collect()
}

fn candidate(name: &str, kind: BaseKind) -> BaseCandidate {
    BaseCandidate {
        name: name.to_owned(),
        kind,
        commit: "4b825dc642cb".to_owned(),
        current: kind == BaseKind::Local && name == "main",
        is_default: name == "main" || name == "origin/main",
    }
}

/* the dotfiles folder is not a repo */
pub fn bases(state: &DemoState, id: ProjectId) -> Result<BaseList, Rejection> {
    let project = state
        .projects
        .iter()
        .find(|each| each.project_id == id)
        .ok_or((ErrorCode::NotFound, "project not found"))?;

    if project.path.ends_with("dotfiles") {
        return Err((ErrorCode::NotAGitRepo, "the folder is not a git repository"));
    }

    let locals = BRANCHES.iter().map(|name| candidate(name, BaseKind::Local));
    let remote = candidate("origin/main", BaseKind::Remote);

    Ok(BaseList {
        environment_id: state.environment_id,
        current: Some("main".to_owned()),
        default_branch: Some("main".to_owned()),
        detached: false,
        bases: locals.chain([remote]).collect(),
    })
}
