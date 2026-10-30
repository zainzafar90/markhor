use crate::project::paths::WORKTREES_DIR;
use crate::project_search::request::SearchRequest;

/* -z: NUL after the path; -I: no binaries; caps bound output and workers */
const FIXED: &[&str] = &[
    "grep",
    "-I",
    "-n",
    "--column",
    "-z",
    "--no-color",
    "--max-count=200",
    "--threads=2",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Repo,
    NoIndex,
}

/* the query follows -e and every path follows --, so neither is an option */
pub fn grep_args(request: &SearchRequest, mode: Mode, oversized: &[String]) -> Vec<String> {
    let mut args: Vec<String> = FIXED.iter().map(|flag| (*flag).to_owned()).collect();

    args.push(if request.regex { "-E" } else { "-F" }.to_owned());

    if !request.case_sensitive {
        args.push("-i".to_owned());
    }

    if request.whole_word {
        args.push("-w".to_owned());
    }

    match mode {
        Mode::Repo => args.extend(["--untracked".to_owned(), "--exclude-standard".to_owned()]),
        Mode::NoIndex => args.push("--no-index".to_owned()),
    }

    args.extend(["-e".to_owned(), request.text.clone(), "--".to_owned()]);
    args.push(scope(request));
    args.push(format!(":(exclude){WORKTREES_DIR}"));
    args.extend(
        oversized
            .iter()
            .map(|path| format!(":(exclude,literal){path}")),
    );

    args
}

fn scope(request: &SearchRequest) -> String {
    match &request.within {
        Some(path) => format!(":(literal){}", path.to_string_lossy()),
        None => ".".to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    fn request(text: &str) -> SearchRequest {
        SearchRequest {
            text: text.to_owned(),
            case_sensitive: false,
            whole_word: false,
            regex: false,
            within: None,
        }
    }

    fn position(args: &[String], wanted: &str) -> usize {
        args.iter().position(|arg| arg == wanted).unwrap()
    }

    #[test]
    fn the_query_is_data_after_e_and_paths_come_after_the_separator() {
        for text in ["-rf", "--open-files-in-pager=sh", "$(id)"] {
            let args = grep_args(&request(text), Mode::Repo, &[]);
            let flag = position(&args, "-e");

            assert_eq!(args[flag + 1], text);
            assert!(flag < position(&args, "--"));
            assert_eq!(args.iter().filter(|arg| *arg == "-e").count(), 1);
        }
    }

    #[test]
    fn the_default_is_fixed_string_and_case_insensitive() {
        let args = grep_args(&request("x"), Mode::Repo, &[]);

        assert!(args.contains(&"-F".to_owned()) && args.contains(&"-i".to_owned()));
        assert!(!args.contains(&"-w".to_owned()) && !args.contains(&"-E".to_owned()));
    }

    #[test]
    fn the_toggles_map_to_flags() {
        let mut toggled = request("x");

        toggled.case_sensitive = true;
        toggled.whole_word = true;
        toggled.regex = true;

        let args = grep_args(&toggled, Mode::Repo, &[]);

        assert!(args.contains(&"-w".to_owned()) && args.contains(&"-E".to_owned()));
        assert!(!args.contains(&"-i".to_owned()) && !args.contains(&"-F".to_owned()));
    }

    #[test]
    fn a_repo_adds_untracked_files_and_a_plain_folder_skips_the_index() {
        let repo = grep_args(&request("x"), Mode::Repo, &[]);
        let plain = grep_args(&request("x"), Mode::NoIndex, &[]);

        assert!(repo.contains(&"--untracked".to_owned()));
        assert!(repo.contains(&"--exclude-standard".to_owned()));
        assert!(plain.contains(&"--no-index".to_owned()));
        assert!(!plain.contains(&"--untracked".to_owned()));
    }

    #[test]
    fn worktrees_are_excluded_and_a_folder_filter_is_a_literal_pathspec() {
        let mut filtered = request("x");

        filtered.within = Some(PathBuf::from(":(top)src"));

        let args = grep_args(&filtered, Mode::Repo, &[]);
        let tail = &args[position(&args, "--") + 1..];

        assert_eq!(
            tail,
            [":(literal):(top)src", ":(exclude).markhor-worktrees"]
        );
        assert_eq!(
            &grep_args(&request("x"), Mode::Repo, &[])
                [position(&grep_args(&request("x"), Mode::Repo, &[]), "--") + 1..],
            [".", ":(exclude).markhor-worktrees"]
        );
    }

    #[test]
    fn the_fixed_flags_skip_binaries_and_cap_each_file() {
        let args = grep_args(&request("x"), Mode::Repo, &[]);

        for flag in [
            "-I",
            "-n",
            "--column",
            "-z",
            "--no-color",
            "--max-count=200",
            "--threads=2",
        ] {
            assert!(args.contains(&flag.to_owned()), "{flag}");
        }

        assert_eq!(args[0], "grep");
    }

    #[test]
    fn oversized_files_are_excluded_as_literal_paths_after_the_separator() {
        let big = ["a/big.bin".to_owned(), ":(top)odd".to_owned()];
        let args = grep_args(&request("x"), Mode::Repo, &big);
        let tail = &args[position(&args, "--") + 1..];

        assert_eq!(
            tail[2..],
            [":(exclude,literal)a/big.bin", ":(exclude,literal):(top)odd"]
        );
    }
}
