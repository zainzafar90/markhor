use super::*;

fn names(paths: &[&str]) -> Vec<String> {
    paths.iter().map(|path| (*path).to_owned()).collect()
}

#[test]
fn symlinks_are_marked_and_plain_files_are_not() {
    let outside = tempfile::tempdir().unwrap();
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();

    std::fs::create_dir(root.join("src")).unwrap();
    std::fs::write(root.join("a.txt"), "x").unwrap();
    std::fs::write(root.join("src/b.txt"), "x").unwrap();
    std::os::unix::fs::symlink(root.join("a.txt"), root.join("link.txt")).unwrap();
    std::os::unix::fs::symlink(outside.path(), root.join("src/away")).unwrap();

    let pinned = Dir::open_root(root).unwrap();
    let files = names(&["a.txt", "link.txt", "src/away", "src/b.txt", "gone.txt"]);

    assert_eq!(links_among(&pinned, &files), ["link.txt", "src/away"]);
}

#[tokio::test]
async fn a_listing_keeps_its_files_and_gains_its_links() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();

    std::fs::write(root.join("a.txt"), "x").unwrap();
    std::os::unix::fs::symlink(root.join("a.txt"), root.join("link.txt")).unwrap();

    let pinned = Dir::open_root(root).unwrap();
    let listing = Listing {
        source: markhor_contract::folder_files::FileSource::Walk,
        files: names(&["a.txt", "link.txt"]),
        links: Vec::new(),
        truncated: true,
    };
    let marked = with_links(&pinned, listing).await.unwrap();

    assert_eq!(marked.files, ["a.txt", "link.txt"]);
    assert_eq!(marked.links, ["link.txt"]);
    assert!(marked.truncated);
}
