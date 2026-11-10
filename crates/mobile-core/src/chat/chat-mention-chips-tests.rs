use super::{chips, without};

fn paths(text: &str) -> Vec<String> {
    chips(text).into_iter().map(|c| c.path).collect()
}

#[test]
fn finds_files_quoted_and_folders() {
    let found = chips("look at @src/main.rs, @\"my dir/a b.txt\" and (@docs/) ok");

    assert_eq!(
        found.iter().map(|c| c.path.as_str()).collect::<Vec<_>>(),
        ["src/main.rs", "my dir/a b.txt", "docs/"]
    );
    assert_eq!(found[0].name, "main.rs");
    assert_eq!(found[2].name, "docs");
    assert!(found[2].folder);
}

#[test]
fn ignores_people_emails_code_and_repeats() {
    assert!(paths("ping @alice").is_empty());
    assert!(paths("mail me@host.com").is_empty());
    assert!(paths("`@a.rs` and\n```\n@b.rs\n```").is_empty());
    assert_eq!(paths("@a.rs @a.rs"), ["a.rs"]);
}

#[test]
fn removes_mention_and_its_space() {
    assert_eq!(without("fix @a.rs now @a.rs", "a.rs"), "fix now ");
    assert_eq!(without("fix @a.rs now", "b.rs"), "fix @a.rs now");
}
