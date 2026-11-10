use super::*;

fn files() -> Vec<String> {
    ["README.md", "src/main.rs", "src/lib.rs", "docs/my notes.md"]
        .iter()
        .map(|path| (*path).to_owned())
        .collect()
}

#[test]
fn an_empty_query_shows_the_top_level() {
    let (found, more) = rank(&index(&files()), "");
    let labels: Vec<&str> = found.iter().map(|each| each.label.as_str()).collect();

    assert_eq!(labels, ["docs/", "src/", "README.md"]);
    assert!(!more);
}

#[test]
fn a_name_match_beats_a_path_match() {
    let (found, _) = rank(&index(&files()), "main");

    assert_eq!(found[0].label, "src/main.rs");
    assert_eq!(found[0].insert, "@src/main.rs ");
}

#[test]
fn folders_insert_without_a_space_and_spaces_are_quoted() {
    let (found, _) = rank(&index(&files()), "src/");

    assert_eq!(found[0].insert, "@src/");
    assert!(found[0].folder);

    let (spaced, _) = rank(&index(&files()), "notes");

    assert_eq!(spaced[0].insert, "@\"docs/my notes.md\" ");
}

#[test]
fn the_list_is_capped_and_says_so() {
    let many: Vec<String> = (0..30).map(|n| format!("f{n}.rs")).collect();
    let (found, more) = rank(&index(&many), "f");

    assert_eq!(found.len(), LIMIT);
    assert!(more);
}
