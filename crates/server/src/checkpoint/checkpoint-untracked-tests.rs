use super::{MAX_FILE_BYTES, MAX_FILES, SKIP_PATHS_KEPT, SkipWhy, Unit, plan_untracked};

fn file(path: &str) -> Unit {
    Unit::File(path.as_bytes().to_vec())
}

fn dir(path: &str, files: &[&str]) -> Unit {
    Unit::Dir {
        path: path.as_bytes().to_vec(),
        files: Some(files.iter().map(|name| name.as_bytes().to_vec()).collect()),
    }
}

#[test]
fn a_file_over_eight_mib_is_skipped_and_named_while_a_small_one_is_kept() {
    let size = |path: &str| {
        Some(if path == "big.bin" {
            MAX_FILE_BYTES + 1
        } else {
            10
        })
    };
    let plan = plan_untracked(vec![file("big.bin"), file("small.txt")], &size);

    assert_eq!(plan.accepted, vec!["small.txt".to_owned()]);
    assert_eq!(plan.skipped[0].why, SkipWhy::TooBig);
    assert_eq!(plan.skipped_total, 1);
}

#[test]
fn a_big_folder_goes_whole_so_the_loose_source_files_beside_it_keep_showing() {
    let build: Vec<String> = (0..MAX_FILES).map(|at| format!("build/o{at}")).collect();
    let names: Vec<&str> = build.iter().map(String::as_str).collect();
    let units = vec![dir("build/", &names), file("a.rs"), file("b.rs")];
    let plan = plan_untracked(units, &|_| Some(1));

    assert_eq!(plan.accepted, vec!["a.rs".to_owned(), "b.rs".to_owned()]);
    assert_eq!(plan.skipped[0].path, "build/");
    assert_eq!(plan.skipped[0].why, SkipWhy::OverBudget);
}

#[test]
fn a_folder_the_listing_gave_up_on_is_skipped_as_one_unit() {
    let giant = Unit::Dir {
        path: b"data/".to_vec(),
        files: None,
    };
    let plan = plan_untracked(vec![giant, file("keep.txt")], &|_| Some(1));

    assert_eq!(plan.accepted, vec!["keep.txt".to_owned()]);
    assert_eq!(plan.skipped[0].path, "data/");
}

#[test]
fn skips_past_the_kept_paths_are_still_counted() {
    let many: Vec<Unit> = (0..SKIP_PATHS_KEPT + 7)
        .map(|at| file(&format!("f{at}")))
        .collect();
    let plan = plan_untracked(many, &|_| Some(MAX_FILE_BYTES + 1));

    assert_eq!(plan.skipped_total, (SKIP_PATHS_KEPT + 7) as u64);
    assert_eq!(plan.skipped.len(), SKIP_PATHS_KEPT, "paths kept are capped");
}

#[test]
fn nested_repos_worktrees_gone_files_and_odd_names_never_enter_the_save() {
    let odd = Unit::File(vec![0xff, 0xfe]);
    let units = vec![
        file("lib/"),
        file(".markhor-worktrees/x/a.rs"),
        file("gone.txt"),
        odd,
    ];
    let plan = plan_untracked(units, &|path| (path != "gone.txt").then_some(1));

    assert!(plan.accepted.is_empty());
    assert_eq!(
        plan.skipped.iter().map(|skip| skip.why).collect::<Vec<_>>(),
        vec![SkipWhy::NestedRepo, SkipWhy::BadName],
        "the gone file and the worktrees folder are dropped without a trace"
    );
}
