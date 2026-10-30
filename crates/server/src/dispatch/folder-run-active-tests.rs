use std::path::Path;

use super::shares_folder;

#[test]
fn the_same_folder_a_parent_and_a_child_all_share_but_a_name_prefix_does_not() {
    let app = Path::new("/home/z/app");

    assert!(shares_folder(app, Path::new("/home/z/app")));
    assert!(shares_folder(app, Path::new("/home/z")));
    assert!(shares_folder(
        app,
        Path::new("/home/z/app/.markhor-worktrees/x")
    ));
    assert!(!shares_folder(app, Path::new("/home/z/app-two")));
}
