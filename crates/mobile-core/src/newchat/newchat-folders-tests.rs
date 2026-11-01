use markhor_contract::browse::{BrowseEntry, BrowsePage};
use markhor_contract::ids::EnvironmentId;

use crate::newchat::newchat_folders::folder_page;
use crate::newchat::newchat_kit::rig;
use crate::wire::wire_request::{Method, Reply};
use crate::wire::wire_stub::ok;

const PROJECTS: &str = include_str!("../../../contract/fixtures/project-list.json");
const LISTED: &str = "/home/zain/projects/markhor-site";
const TAKEN: &str = r#"{"environment_id":"01a196a2-633a-7496-b428-a94a4c54a056","error":"project_exists","message":"taken"}"#;

fn taken() -> Result<Reply, String> {
    Ok(Reply {
        status: 409,
        body: TAKEN.to_owned(),
        retry_after_ms: None,
    })
}

fn entry(name: &str, is_dir: bool, is_git_repo: bool) -> BrowseEntry {
    BrowseEntry {
        name: name.to_owned(),
        is_dir,
        is_git_repo,
    }
}

fn page(path: &str) -> BrowsePage {
    BrowsePage {
        environment_id: EnvironmentId::new_v7(),
        home: "/home/zain/".to_owned(),
        path: path.to_owned(),
        entries: vec![
            entry("src", true, false),
            entry("a.txt", false, false),
            entry("site", true, true),
        ],
        next_cursor: Some("next".to_owned()),
    }
}

#[test]
fn only_folders_are_offered() {
    let shown = folder_page(page("projects"));
    let names: Vec<&str> = shown
        .entries
        .iter()
        .map(|each| each.name.as_str())
        .collect();

    assert_eq!(names, ["src", "site"]);
    assert!(shown.entries[1].is_git_repo);
    assert_eq!(shown.next_cursor.as_deref(), Some("next"));
}

#[test]
fn the_absolute_path_joins_home_and_folder() {
    assert_eq!(
        folder_page(page("projects/site")).absolute_path,
        "/home/zain/projects/site"
    );
    assert_eq!(folder_page(page("")).absolute_path, "/home/zain");
}

#[tokio::test]
async fn a_folder_that_is_already_a_project_selects_that_project() {
    let rig = rig(|request, _| match request.method {
        Method::Post => taken(),
        _ => ok(PROJECTS),
    });
    let project = rig.session.open_folder(format!("{LISTED}/")).await.unwrap();

    assert_eq!(project.name, "markhor-site");
}

#[tokio::test]
async fn a_taken_folder_missing_from_the_list_says_so() {
    let rig = rig(|request, _| match request.method {
        Method::Post => taken(),
        _ => ok(PROJECTS),
    });

    assert!(
        rig.session
            .open_folder("/home/zain/other".to_owned())
            .await
            .is_err()
    );
}

#[tokio::test]
async fn a_relative_path_never_reaches_the_server() {
    let rig = rig(|_, _| panic!("no request should be sent"));

    assert!(
        rig.session
            .open_folder("projects/site".to_owned())
            .await
            .is_err()
    );
}
