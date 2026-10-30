use std::collections::HashMap;

use markhor_contract::block::ConversationList;
use markhor_contract::harness::Harness;
use markhor_contract::ids::ProjectId;
use markhor_contract::project::ProjectList;
use markhor_contract::reply::EnvironmentInfo;
use markhor_contract::usage_limits::LimitsReply;

use crate::demo::demo_chats::demo_chats;
use crate::demo::demo_fixtures::{self as fx, load};
use crate::demo::demo_ids::{at, id};
use crate::demo::demo_pages::{fill_pages, fill_progress};
use crate::demo::demo_state::DemoState;
use crate::ffi::ffi_error::CoreError;

fn demo_limits(now_ms: i64) -> Result<LimitsReply, CoreError> {
    let mut limits: LimitsReply = load("limits", fx::LIMITS)?;

    for latest in limits
        .agents
        .iter_mut()
        .filter_map(|agent| agent.latest.as_mut())
    {
        latest.observed_at = at(now_ms, 1)?;

        for window in &mut latest.windows {
            window.resets_at = Some(at(now_ms, -132)?);
        }
    }

    Ok(limits)
}

const PROJECTS: [(&str, &str, Harness, i64); 4] = [
    (
        "markhor-site",
        "/Users/sam/projects/markhor-site",
        Harness::Claude,
        6,
    ),
    ("comet", "/Users/sam/projects/fun/comet", Harness::Codex, 90),
    (
        "billing-service",
        "/Users/sam/work/billing-service",
        Harness::Claude,
        2_880,
    ),
    ("dotfiles", "/Users/sam/dotfiles", Harness::Opencode, 10_080),
];

fn demo_projects(now_ms: i64) -> Result<Vec<markhor_contract::project::Project>, CoreError> {
    let list: ProjectList = load("projects", fx::PROJECTS)?;
    let base = list
        .projects
        .into_iter()
        .next()
        .ok_or_else(|| CoreError::internal("demo projects"))?;

    PROJECTS
        .iter()
        .zip(1u16..)
        .map(|((name, path, harness, ago), n)| {
            let mut project = base.clone();

            project.project_id = ProjectId(id('1', n)?);
            project.name = (*name).to_owned();
            project.path = (*path).to_owned();
            project.default_harness = *harness;
            project.references = Vec::new();
            project.last_active_at = at(now_ms, *ago)?;

            Ok(project)
        })
        .collect()
}

pub fn build(now_ms: i64) -> Result<DemoState, CoreError> {
    let list: ConversationList = load("chats", fx::CHATS)?;
    let base = list
        .conversations
        .into_iter()
        .next()
        .ok_or_else(|| CoreError::internal("demo chats"))?;
    let environment: EnvironmentInfo = load("environment", fx::ENVIRONMENT)?;
    let mut state = DemoState {
        environment_id: environment.environment_id,
        journal_generation: environment.journal_generation,
        seq: environment.seq,
        chats: demo_chats(&base, now_ms)?,
        pages: HashMap::new(),
        todos: HashMap::new(),
        turns: HashMap::new(),
        projects: demo_projects(now_ms)?,
        limits: demo_limits(now_ms)?,
    };

    fill_pages(&mut state)?;
    fill_progress(&mut state)?;

    Ok(state)
}
