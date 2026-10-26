/* tracked plus untracked, ignores applied */
pub const LS_FILES: &[&str] = &[
    "ls-files",
    "-z",
    "--cached",
    "--others",
    "--exclude-standard",
];
