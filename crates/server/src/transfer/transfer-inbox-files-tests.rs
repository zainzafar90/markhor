use markhor_contract::ids::AttachmentId;

use super::list_staged;

#[tokio::test]
async fn staged_sizes_list_the_patch_and_attachments_and_nothing_else() {
    let dir = tempfile::tempdir().unwrap();
    let id = AttachmentId::new_v7();

    std::fs::write(dir.path().join("patch"), b"12345").unwrap();
    std::fs::write(dir.path().join(format!("att-{id}")), b"123").unwrap();
    std::fs::write(dir.path().join("junk"), b"1").unwrap();

    let listed = list_staged(dir.path()).await.unwrap();
    let sizes: Vec<(String, u64)> = listed.into_iter().map(|f| (f.name, f.size)).collect();

    assert_eq!(
        sizes,
        vec![(format!("att-{id}"), 3), ("patch".to_owned(), 5)]
    );
}

#[tokio::test]
async fn a_move_that_staged_no_files_lists_none() {
    let dir = tempfile::tempdir().unwrap();

    assert!(
        list_staged(&dir.path().join("in"))
            .await
            .unwrap()
            .is_empty()
    );
}
