use std::collections::HashMap;

use zenro_contract::block::ConversationList;
use zenro_contract::ids::ProjectId;
use zenro_contract::project::ProjectList;
use zenro_contract::reply::EnvironmentInfo;
use zenro_contract::usage_limits::LimitsReply;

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

fn demo_projects() -> Result<Vec<zenro_contract::project::Project>, CoreError> {
    let list: ProjectList = load("projects", fx::PROJECTS)?;
    let first = list
        .projects
        .into_iter()
        .next()
        .ok_or_else(|| CoreError::internal("demo projects"))?;
    let mut second = first.clone();

    second.project_id = ProjectId(id('1', 2)?);
    second.name = "comet".to_owned();

    Ok(vec![first, second])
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
        projects: demo_projects()?,
        limits: demo_limits(now_ms)?,
    };

    fill_pages(&mut state)?;
    fill_progress(&mut state)?;

    Ok(state)
}
