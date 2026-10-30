use markhor_contract::harness::Harness;
use markhor_contract::project::{Project, ProjectList};

use crate::ffi::ffi_records::AgentKind;
use crate::newchat::newchat_options::{agent_options, harness_of, path_label, project_options};

fn project(name: &str, path: &str, active: &str) -> Project {
    let list: ProjectList =
        serde_json::from_str(include_str!("../../../contract/fixtures/project-list.json")).unwrap();
    let mut each = list.projects.into_iter().next().unwrap();

    each.name = name.into();
    each.path = path.into();
    each.last_active_at = active.into();
    each.project_id = markhor_contract::ids::ProjectId::new_v7();

    each
}

#[test]
fn the_most_recently_active_project_comes_first() {
    let options = project_options(&[
        project("old", "/a/old", "2026-10-01T00:00:00Z"),
        project("new", "/a/new", "2026-10-28T00:00:00Z"),
    ]);

    assert_eq!(options[0].name, "new");
    assert_eq!(options[1].name, "old");
}

#[test]
fn a_path_shows_its_last_two_folders() {
    assert_eq!(
        path_label("/Users/sam/projects/markhor"),
        "projects/markhor"
    );
    assert_eq!(path_label("/markhor"), "markhor");
    assert_eq!(path_label("/"), "");
}

#[test]
fn the_first_offered_agent_is_the_default_and_acp_is_left_out() {
    let options = agent_options(&[Harness::Acp, Harness::Codex, Harness::Claude]);

    assert_eq!(options.len(), 2);
    assert_eq!(options[0].agent, AgentKind::Codex);
    assert!(options[0].is_default);
    assert!(!options[1].is_default);
    assert!(agent_options(&[]).is_empty());
}

#[test]
fn an_acp_agent_cannot_start_a_chat() {
    assert!(harness_of(AgentKind::Acp).is_err());
    assert_eq!(harness_of(AgentKind::Pi).unwrap(), Harness::Pi);
    assert_eq!(harness_of(AgentKind::Cursor).unwrap(), Harness::Cursor);
}

#[tokio::test(start_paused = true)]
async fn the_picker_pages_past_two_hundred_projects() {
    use crate::newchat::newchat_kit::rig;
    use crate::wire::wire_stub::ok;

    let rig = rig(|request, _| {
        let page: usize = request
            .path
            .split("cursor=p")
            .nth(1)
            .and_then(|rest| rest.split('&').next()?.parse().ok())
            .unwrap_or(0);
        let more = page < 5;
        let projects: Vec<Project> = (0..50)
            .map(|n| project(&format!("p{page}-{n}"), "/a/b", "2026-10-01T00:00:00Z"))
            .collect();
        let list = ProjectList {
            environment_id: markhor_contract::ids::EnvironmentId::new_v7(),
            projects,
            next_cursor: more.then(|| format!("p{}", page + 1)),
        };

        ok(&serde_json::to_string(&list).unwrap())
    });
    let options = rig.session.project_options().await.unwrap();

    assert_eq!(options.len(), 300, "all six pages");
}
