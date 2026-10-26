use zenro_contract::git::{DIFF_FILE_CAP, DIFF_FILE_PATCH_CAP_BYTES, DiffFileStatus, DiffPatch};

use super::{Collector, DiffRead};

fn read(text: &str) -> DiffRead {
    let mut collector = Collector::default();

    for line in text.lines() {
        collector.push_line(line.as_bytes());
    }

    collector.finish(false)
}

const MODIFIED: &str = "diff --git a/src/a.ts b/src/a.ts\nindex 1..2 100644\n--- a/src/a.ts\n+++ b/src/a.ts\n@@ -1,2 +1,3 @@\n keep\n-old\n+new\n+more\n";

#[test]
fn a_modified_file_counts_its_added_and_removed_lines() {
    let done = read(MODIFIED);
    let file = &done.files[0];

    assert_eq!(
        (file.path.as_str(), file.status),
        ("src/a.ts", DiffFileStatus::Modified)
    );
    assert_eq!((file.additions, file.deletions), (Some(2), Some(1)));
    assert!(matches!(&done.patches[0], DiffPatch::Text { text } if text.starts_with("@@ -1,2")));
}

#[test]
fn new_deleted_and_renamed_files_get_their_status() {
    let text = "diff --git a/n.ts b/n.ts\nnew file mode 100644\n--- /dev/null\n+++ b/n.ts\n@@ -0,0 +1 @@\n+x\n\
diff --git a/d.ts b/d.ts\ndeleted file mode 100644\n--- a/d.ts\n+++ /dev/null\n@@ -1 +0,0 @@\n-x\n\
diff --git a/old.ts b/new.ts\nsimilarity index 90%\nrename from old.ts\nrename to new.ts\n@@ -1 +1 @@\n-a\n+b\n";
    let done = read(text);
    let status: Vec<_> = done.files.iter().map(|f| f.status).collect();

    assert_eq!(
        status,
        [
            DiffFileStatus::Added,
            DiffFileStatus::Deleted,
            DiffFileStatus::Renamed
        ]
    );
    assert_eq!(done.files[2].path, "new.ts");
    assert_eq!(done.files[2].old_path.as_deref(), Some("old.ts"));
}

#[test]
fn a_binary_file_has_null_counts_and_a_binary_patch() {
    let text = "diff --git a/i.png b/i.png\nnew file mode 100644\nBinary files /dev/null and b/i.png differ\n";
    let done = read(text);

    assert!(done.files[0].binary);
    assert_eq!(done.files[0].additions, None);
    assert_eq!(done.patches[0], DiffPatch::Binary);
}

#[test]
fn a_file_over_the_cap_is_too_large_but_still_counted() {
    let mut text = String::from(
        "diff --git a/big.txt b/big.txt\n--- a/big.txt\n+++ b/big.txt\n@@ -0,0 +1,9000 @@\n",
    );

    for _ in 0..9000 {
        text.push_str(&format!("+{}\n", "x".repeat(40)));
    }

    let done = read(&text);

    assert!(done.files[0].too_large);
    assert_eq!(done.files[0].additions, Some(9000));
    assert!(
        matches!(done.patches[0], DiffPatch::TooLarge { bytes } if bytes > DIFF_FILE_PATCH_CAP_BYTES)
    );
}

#[test]
fn files_past_the_file_cap_are_counted_and_not_listed() {
    let mut text = String::new();

    for index in 0..(DIFF_FILE_CAP + 100) {
        text.push_str(&format!(
            "diff --git a/f{index}.txt b/f{index}.txt\n--- a/f{index}.txt\n+++ b/f{index}.txt\n@@ -1 +1 @@\n-a\n+b\n"
        ));
    }

    let done = read(&text);

    assert_eq!(done.files.len(), DIFF_FILE_CAP);
    assert_eq!(done.total as usize, DIFF_FILE_CAP + 100);
}

#[test]
fn the_two_megabyte_total_turns_later_patches_too_large() {
    let mut text = String::new();
    let body = format!("+{}\n", "y".repeat(200 * 1024));

    for index in 0..12 {
        text.push_str(&format!(
            "diff --git a/f{index} b/f{index}\n--- a/f{index}\n+++ b/f{index}\n@@ -0,0 +1 @@\n{body}"
        ));
    }

    let done = read(&text);
    let large = done.files.iter().filter(|f| f.too_large).count();

    assert!((2..12).contains(&large), "{large}");
}

#[test]
fn a_quoted_path_is_unquoted() {
    let text = "diff --git \"a/sp\\303\\251.txt\" \"b/sp\\303\\251.txt\"\n--- \"a/sp\\303\\251.txt\"\n+++ \"b/sp\\303\\251.txt\"\n@@ -1 +1 @@\n-a\n+b\n";

    assert_eq!(read(text).files[0].path, "spé.txt");
}

#[test]
fn a_no_newline_marker_is_not_a_changed_line() {
    let text =
        "diff --git a/a b/a\n--- a/a\n+++ b/a\n@@ -1 +1 @@\n-a\n\\ No newline at end of file\n+b\n";
    let file = &read(text).files[0];

    assert_eq!((file.additions, file.deletions), (Some(1), Some(1)));
}

#[test]
fn a_diff_cut_by_the_byte_cap_marks_its_last_file_too_large() {
    let mut collector = Collector::default();

    for line in "diff --git a/a b/a\n--- a/a\n+++ b/a\n@@ -1 +1 @@\n-a\n+b".lines() {
        collector.push_line(line.as_bytes());
    }

    let done = collector.finish(true);

    assert!(done.files[0].too_large);
}

#[test]
fn a_token_in_a_patch_line_is_redacted_before_it_is_counted_or_cut() {
    let text = "diff --git a/a b/a\n--- a/a\n+++ b/a\n@@ -1 +1,2 @@\n-a\n+key ghp_abcDEF123456 and https://u:pw@host.example/x\n+b\n";
    let done = read(text);
    let DiffPatch::Text { text } = &done.patches[0] else {
        panic!("not a text patch");
    };

    assert!(!text.contains("ghp_abcDEF123456") && !text.contains("pw@"));
    assert!(text.contains("+key *** and https://host.example/x"));
    assert_eq!(
        (done.files[0].additions, done.files[0].deletions),
        (Some(2), Some(1))
    );
}

#[test]
fn a_token_in_a_file_name_is_redacted_in_the_list() {
    let text = "diff --git a/ghp_nameSECRET1/x.ts b/ghp_nameSECRET1/x.ts\n--- a/ghp_nameSECRET1/x.ts\n+++ b/ghp_nameSECRET1/x.ts\n@@ -1 +1 @@\n-a\n+b\n";

    assert!(!read(text).files[0].path.contains("nameSECRET1"));
}
