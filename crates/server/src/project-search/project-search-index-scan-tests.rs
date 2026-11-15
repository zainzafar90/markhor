use std::time::Duration;

use super::*;
use crate::project_search::index_entry::Budget;
use crate::project_search::index_load::load_all;
use crate::project_search::index_safe::Safe;
use crate::project_search::request::SearchRequest;

fn request(text: &str) -> SearchRequest {
    SearchRequest {
        text: text.to_owned(),
        case_sensitive: false,
        whole_word: false,
        regex: false,
        within: None,
    }
}

fn index_of(root: &Path, files: &[&str], cap: usize) -> Index {
    let paths: Vec<String> = files.iter().map(|file| (*file).to_owned()).collect();
    let entries = load_all(root, &paths, None, &Budget::new(cap)).unwrap();

    Index::new(entries, Duration::ZERO)
}

fn run(index: &Index, root: &Path, text: &str, within: Option<&str>) -> Vec<(String, u32)> {
    let matcher = Matcher::new(&request(text)).unwrap();
    let cancel = AtomicBool::new(false);
    let ctx = Scan {
        root,
        matcher: &matcher,
        within,
        cancel: &cancel,
        deadline: Instant::now() + Duration::from_secs(5),
    };
    let mut safe = Safe::open(root).unwrap();
    let mut out = Vec::new();

    scan(index, &ctx, &mut safe, &mut |record| {
        out.push((record.path, record.line));

        Flow::Continue
    });

    out
}

#[test]
fn matches_come_back_in_index_order_with_their_line_numbers() {
    let dir = crate::files::real_tempdir::real_tempdir();

    std::fs::write(dir.path().join("a.txt"), "x\nneedle\n").unwrap();
    std::fs::write(dir.path().join("b.txt"), "needle\n").unwrap();

    let index = index_of(dir.path(), &["a.txt", "b.txt"], 1 << 20);

    assert_eq!(
        run(&index, dir.path(), "needle", None),
        [("a.txt".to_owned(), 2), ("b.txt".to_owned(), 1)]
    );
}

#[test]
fn an_edited_file_shows_its_new_text_and_never_the_old_hit() {
    let dir = crate::files::real_tempdir::real_tempdir();

    std::fs::write(dir.path().join("a.txt"), "needle\n").unwrap();

    let index = index_of(dir.path(), &["a.txt"], 1 << 20);

    std::fs::write(dir.path().join("a.txt"), "other\nneedle moved\n").unwrap();

    assert_eq!(
        run(&index, dir.path(), "needle", None),
        [("a.txt".to_owned(), 2)]
    );
}

#[test]
fn a_file_deleted_after_indexing_is_dropped_from_the_answer() {
    let dir = crate::files::real_tempdir::real_tempdir();

    std::fs::write(dir.path().join("a.txt"), "needle\n").unwrap();

    let index = index_of(dir.path(), &["a.txt"], 1 << 20);

    std::fs::remove_file(dir.path().join("a.txt")).unwrap();

    assert!(run(&index, dir.path(), "needle", None).is_empty());
}

#[test]
fn files_over_the_memory_budget_are_still_searched_from_disk() {
    let dir = crate::files::real_tempdir::real_tempdir();

    std::fs::write(dir.path().join("a.txt"), "needle\n").unwrap();

    let index = index_of(dir.path(), &["a.txt"], 0);

    assert_eq!(index.uncached, 1);
    assert_eq!(
        run(&index, dir.path(), "needle", None),
        [("a.txt".to_owned(), 1)]
    );
}

#[test]
fn a_folder_filter_matches_whole_path_parts_only() {
    assert!(in_scope("src/ui/a.tsx", Some("src/ui")));
    assert!(in_scope("src/ui", Some("src/ui")));
    assert!(!in_scope("src/uix/a.tsx", Some("src/ui")));
    assert!(!in_scope("src", Some("src/ui")));
    assert!(in_scope("anything", None));
}

#[test]
fn the_sink_can_stop_the_scan_and_a_cancel_flag_ends_it() {
    let dir = crate::files::real_tempdir::real_tempdir();

    std::fs::write(dir.path().join("a.txt"), "needle\n").unwrap();
    std::fs::write(dir.path().join("b.txt"), "needle\n").unwrap();

    let index = index_of(dir.path(), &["a.txt", "b.txt"], 1 << 20);
    let matcher = Matcher::new(&request("needle")).unwrap();
    let cancel = AtomicBool::new(false);
    let ctx = Scan {
        root: dir.path(),
        matcher: &matcher,
        within: None,
        cancel: &cancel,
        deadline: Instant::now() + Duration::from_secs(5),
    };
    let mut safe = Safe::open(dir.path()).unwrap();
    let mut seen = 0;
    let done = scan(&index, &ctx, &mut safe, &mut |_| {
        seen += 1;

        Flow::Stop
    });

    assert_eq!((done, seen), (Done::Stopped, 1));

    cancel.store(true, Ordering::Relaxed);

    assert_eq!(
        scan(&index, &ctx, &mut safe, &mut |_| Flow::Continue),
        Done::Cancelled
    );
}

#[test]
fn a_cached_nonmatching_file_that_gains_a_match_is_found() {
    let dir = crate::files::real_tempdir::real_tempdir();

    std::fs::write(dir.path().join("a.txt"), "other\n").unwrap();

    let index = index_of(dir.path(), &["a.txt"], 1 << 20);

    std::fs::write(dir.path().join("a.txt"), "other\nneedle here\n").unwrap();

    assert_eq!(
        run(&index, dir.path(), "needle", None),
        [("a.txt".to_owned(), 2)]
    );
}

#[test]
fn a_passed_deadline_ends_the_scan_as_timed_out() {
    let dir = crate::files::real_tempdir::real_tempdir();

    std::fs::write(dir.path().join("a.txt"), "needle\n").unwrap();

    let index = index_of(dir.path(), &["a.txt"], 1 << 20);
    let matcher = Matcher::new(&request("needle")).unwrap();
    let cancel = AtomicBool::new(false);
    let ctx = Scan {
        root: dir.path(),
        matcher: &matcher,
        within: None,
        cancel: &cancel,
        deadline: Instant::now(),
    };
    let mut safe = Safe::open(dir.path()).unwrap();

    assert_eq!(
        scan(&index, &ctx, &mut safe, &mut |_| Flow::Continue),
        Done::TimedOut
    );
}
