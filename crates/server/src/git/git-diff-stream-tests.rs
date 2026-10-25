use super::read_sections;

#[tokio::test]
async fn sections_split_at_each_file_and_drop_headers() {
    let text = "diff --git a/x b/x\nindex 1..2 100644\n--- a/x\n+++ b/x\n@@ -1 +1 @@\n-a\n+b\n\
                diff --git a/p.png b/p.png\nBinary files a/p.png and b/p.png differ\n";
    let (sections, complete) = read_sections(text.as_bytes(), 10).await.unwrap();

    assert!(complete);
    assert_eq!(sections.len(), 2);
    assert_eq!(sections[0].path, "x");
    assert_eq!(sections[0].text.as_deref(), Some("@@ -1 +1 @@\n-a\n+b\n"));
    assert!(sections[1].binary);

    let (first, complete) = read_sections(text.as_bytes(), 1).await.unwrap();

    assert!(!complete);
    assert_eq!(first.len(), 1);
}

#[tokio::test]
async fn a_typechange_is_one_section_with_both_halves() {
    let text = "diff --git a/f b/f\ndeleted file mode 100644\n@@ -1 +0,0 @@\n-plain\n\
                diff --git a/f b/f\nnew file mode 120000\n@@ -0,0 +1 @@\n+elsewhere\n\
                diff --git a/g b/g\n@@ -1 +1 @@\n-a\n+b\n";
    let (sections, _) = read_sections(text.as_bytes(), 10).await.unwrap();
    let paths: Vec<&str> = sections.iter().map(|s| s.path.as_str()).collect();

    assert_eq!(paths, ["f", "g"]);
    assert_eq!(
        sections[0].text.as_deref(),
        Some("@@ -1 +0,0 @@\n-plain\n@@ -0,0 +1 @@\n+elsewhere\n")
    );

    let (capped, complete) = read_sections(text.as_bytes(), 1).await.unwrap();

    assert!(!complete);
    assert_eq!(capped[0].path, "f");
    assert!(capped[0].text.as_deref().unwrap().contains("+elsewhere"));
}

#[tokio::test]
async fn a_rename_is_named_by_its_new_path() {
    let text = "diff --git a/old name b/new name\nsimilarity index 90%\n\
                rename from old name\nrename to new name\n@@ -1 +1 @@\n-a\n+b\n";
    let (sections, _) = read_sections(text.as_bytes(), 10).await.unwrap();

    assert_eq!(sections[0].path, "new name");
}

#[tokio::test]
async fn an_unreadable_header_is_an_error_not_a_guess() {
    let text = "diff --git a/one b/two\n@@ -1 +1 @@\n-a\n+b\n";

    assert!(read_sections(text.as_bytes(), 10).await.is_err());
}
