#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::process::Command;

use crate::project_search::args::{Mode, grep_args};
use crate::project_search::index_match::Matcher;
use crate::project_search::regex_fallback::regex_search;
use crate::project_search::request::SearchRequest;

struct Case {
    pattern: &'static str,
    line: &'static str,
    regex: bool,
    case_sensitive: bool,
    whole_word: bool,
    matches: bool,
}

const fn regex(pattern: &'static str, line: &'static str, matches: bool) -> Case {
    Case {
        pattern,
        line,
        regex: true,
        case_sensitive: true,
        whole_word: false,
        matches,
    }
}

const fn folded(pattern: &'static str, line: &'static str, matches: bool) -> Case {
    Case {
        pattern,
        line,
        regex: false,
        case_sensitive: false,
        whole_word: false,
        matches,
    }
}

const fn word(pattern: &'static str, line: &'static str, matches: bool) -> Case {
    Case {
        pattern,
        line,
        regex: false,
        case_sensitive: true,
        whole_word: true,
        matches,
    }
}

/* both searchers must give each row's answer */
const TABLE: &[Case] = &[
    regex(r"\d", "a1", true),
    regex(r"\d", "d", false),
    regex(r"\d", "\u{663}", false),
    regex(r"\w", "_", true),
    regex(r"\w", "\u{e9}", false),
    regex(r"^\w+$", "caf\u{e9}", false),
    regex(r"a\s+b", "a  b", true),
    folded("k", "K", true),
    folded("\u{c9}", "\u{e9}", false),
    word("cat", "a cat.", true),
    word("cat", "concat", false),
    word("cat", "caf\u{e9}cat", true),
];

fn request(case: &Case) -> SearchRequest {
    SearchRequest {
        text: case.pattern.to_owned(),
        case_sensitive: case.case_sensitive,
        whole_word: case.whole_word,
        regex: case.regex,
        within: None,
    }
}

fn index_says(case: &Case) -> bool {
    let matcher = Matcher::new(&request(case)).unwrap();

    matcher.is_match(&mut matcher.cache(), case.line.as_bytes())
}

fn write_line(dir: &std::path::Path, case: &Case) {
    std::fs::write(dir.join("f.txt"), format!("{}\n", case.line)).unwrap();
}

/* regex rows run fallback; git may lack PCRE */
async fn production_says(case: &Case) -> bool {
    let dir = crate::files::real_tempdir::real_tempdir();

    write_line(dir.path(), case);

    let searched = regex_search(dir.path(), &request(case)).await.unwrap();

    !searched.files.is_empty()
}

fn git_says(case: &Case) -> bool {
    let dir = crate::files::real_tempdir::real_tempdir();

    write_line(dir.path(), case);

    let args = grep_args(&request(case), Mode::NoIndex, &[]);
    let status = Command::new("git")
        .args(&args)
        .current_dir(dir.path())
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("LC_ALL", "C")
        .status()
        .unwrap();

    match status.code() {
        Some(0) => true,
        Some(1) => false,
        other => panic!("git grep {args:?} ended {other:?}"),
    }
}

#[test]
fn the_index_matcher_gives_each_table_answer() {
    for case in TABLE {
        assert_eq!(
            index_says(case),
            case.matches,
            "{} on {:?}",
            case.pattern,
            case.line
        );
    }
}

#[tokio::test]
async fn git_grep_or_the_fallback_gives_each_table_answer() {
    for case in TABLE {
        let answer = if case.regex {
            production_says(case).await
        } else {
            git_says(case)
        };

        assert_eq!(answer, case.matches, "{} on {:?}", case.pattern, case.line);
    }
}
