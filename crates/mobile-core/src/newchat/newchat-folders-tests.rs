use markhor_contract::browse::{BrowseEntry, BrowsePage};
use markhor_contract::ids::EnvironmentId;

use crate::newchat::newchat_folders::folder_page;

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
