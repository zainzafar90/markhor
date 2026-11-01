use markhor_contract::model_list::ModelsReply;
use markhor_contract::project::ProjectList;
use markhor_contract::reply::{ErrorCode, ErrorReply};
use markhor_contract::worktree_base::BaseList;

use crate::demo::demo_server::DemoServer;
use crate::wire::wire_request::Request;

fn server() -> DemoServer {
    DemoServer::new().unwrap()
}

fn project_id(server: &DemoServer, name: &str) -> String {
    let reply = server.handle(&Request::get("/v1/projects".into()));
    let list: ProjectList = serde_json::from_str(&reply.body).unwrap();

    list.projects
        .iter()
        .find(|project| project.name == name)
        .unwrap()
        .project_id
        .to_string()
}

#[test]
fn the_demo_lists_models_for_each_offered_agent() {
    let reply = server().handle(&Request::get("/v1/models?harness=claude".into()));
    let models: ModelsReply = serde_json::from_str(&reply.body).unwrap();
    let claude = &models.agents[0];

    assert_eq!(reply.status, 200);
    assert!(claude.models.as_ref().unwrap().len() > 1);
    assert!(models.agents.len() >= 3);
}

#[test]
fn a_demo_repo_lists_branches_and_a_plain_folder_says_it_is_not_a_repo() {
    let demo = server();
    let repo = project_id(&demo, "markhor-site");
    let plain = project_id(&demo, "dotfiles");
    let listed = demo.handle(&Request::get(format!("/v1/projects/{repo}/bases")));
    let bases: BaseList = serde_json::from_str(&listed.body).unwrap();
    let refused = demo.handle(&Request::get(format!("/v1/projects/{plain}/bases")));
    let error: ErrorReply = serde_json::from_str(&refused.body).unwrap();

    assert_eq!(bases.current.as_deref(), Some("main"));
    assert!(bases.bases.len() > 2);
    assert_eq!(error.error, ErrorCode::NotAGitRepo);
}
