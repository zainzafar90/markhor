use super::*;
use crate::project_search::parse::{MAX_SHOWN, PER_FILE};

fn folder_of_hits(files: usize) -> tempfile::TempDir {
    let dir = crate::files::real_tempdir::real_tempdir();

    for index in 0..files {
        let body = "needle\n".repeat(PER_FILE);

        std::fs::write(dir.path().join(format!("f{index}.txt")), body).unwrap();
    }

    dir
}

fn request() -> SearchRequest {
    SearchRequest {
        text: "needle".to_owned(),
        case_sensitive: true,
        whole_word: false,
        regex: false,
        within: None,
    }
}

#[tokio::test]
async fn many_references_share_one_hit_budget() {
    let first = folder_of_hits(15);
    let second = folder_of_hits(15);
    let roots = vec![
        ("a".to_owned(), Ok(first.path().to_path_buf())),
        ("b".to_owned(), Ok(second.path().to_path_buf())),
    ];
    let searched = search_references(roots, &request(), &IndexStore::default())
        .await
        .unwrap();
    let shown: usize = searched.files.iter().map(|file| file.hits.len()).sum();

    assert!(shown <= MAX_SHOWN, "{shown} hits shown");
    assert!(searched.capped);
}
