#![allow(clippy::unwrap_used)]

use super::scan_patch;

fn new_file(path: &str, mode: &str) -> String {
    format!(
        "diff --git a/{path} b/{path}\nnew file mode {mode}\nindex 0000000..e69de29\n\
         --- /dev/null\n+++ b/{path}\n@@ -0,0 +1 @@\n+x\n"
    )
}

#[test]
fn plain_files_pass_and_links_and_submodules_are_refused() {
    assert!(scan_patch(new_file("a.txt", "100644").as_bytes()).is_ok());
    assert!(scan_patch(new_file("run.sh", "100755").as_bytes()).is_ok());

    for mode in ["120000", "160000", "0120000", "120755", "12000x", ""] {
        assert!(
            scan_patch(new_file("x", mode).as_bytes()).is_err(),
            "mode {mode}"
        );
    }
}

#[test]
fn changing_an_existing_link_is_refused_by_the_index_line_or_the_mode_change() {
    let edit = "diff --git a/l b/l\nindex 1111111..2222222 120000\n--- a/l\n+++ b/l\n";
    let chmod = "diff --git a/f b/f\nold mode 100644\nnew mode 120000\n";

    assert!(scan_patch(edit.as_bytes()).is_err());
    assert!(scan_patch(chmod.as_bytes()).is_err());
    assert!(scan_patch(b"diff --git a/f b/f\nindex 1111111..2222222 100644\n").is_ok());
}

#[test]
fn binary_content_that_expands_past_the_cap_is_refused() {
    let bomb = "GIT binary patch\nliteral 999999999\nzcmV\n\nliteral 0\nHcmV\n";
    let sane = "GIT binary patch\nliteral 2048\nzcmV\n\nliteral 0\nHcmV\n";

    assert!(scan_patch(bomb.as_bytes()).is_err());
    assert!(scan_patch(sane.as_bytes()).is_ok());
}

#[test]
fn a_binary_delta_is_refused_because_its_result_size_is_hidden() {
    let delta = "GIT binary patch\ndelta 12\nzcmV\n\ndelta 9\nHcmV\n";

    assert!(scan_patch(delta.as_bytes()).is_err());
}

#[test]
fn a_copy_or_rename_is_refused_because_it_makes_new_output_from_old_files() {
    let copy = "diff --git a/a b/b\nsimilarity index 100%\ncopy from a\ncopy to b\n";
    let rename = "diff --git a/l b/root\nrename from l\nrename to root\n";

    assert!(scan_patch(copy.as_bytes()).is_err());
    assert!(scan_patch(rename.as_bytes()).is_err());
}
