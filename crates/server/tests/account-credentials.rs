#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::{Path, PathBuf};

/* names a login store would have; built so this file never matches itself */
fn credential_names() -> Vec<String> {
    vec![
        format!(".credentials{}", ".json"),
        format!("auth{}", ".json"),
        format!("Claude Code-{}", "credentials"),
        format!("find-generic-{}", "password"),
        format!("security {}", "add-generic"),
    ]
}

fn crates_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_path_buf()
}

/* shipped code only: tests and fixtures may print CLI output */
fn is_shipped_source(path: &Path) -> bool {
    let name = path.file_name().unwrap().to_string_lossy();
    let in_src = path.components().any(|part| part.as_os_str() == "src");

    in_src
        && name.ends_with(".rs")
        && !name.ends_with("-tests.rs")
        && !name.ends_with("_tests.rs")
        && !name.ends_with("-fixture.rs")
}

fn sources(dir: &Path, found: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();

        if path.is_dir() {
            let name = path.file_name().unwrap().to_string_lossy().into_owned();

            if name != "target" && name != "tests" {
                sources(&path, found);
            }
        } else if is_shipped_source(&path) {
            found.push(path);
        }
    }
}

#[test]
fn no_shipped_markhor_code_names_a_credential_file_or_the_keychain() {
    let mut files = Vec::new();

    sources(&crates_dir(), &mut files);

    assert!(files.len() > 100, "the scan found {} files", files.len());

    let mut hits = Vec::new();

    for file in files {
        let text = std::fs::read_to_string(&file).unwrap();

        for name in credential_names() {
            if text.contains(&name) {
                hits.push(format!("{} names {name}", file.display()));
            }
        }
    }

    assert!(hits.is_empty(), "{hits:#?}");
}

#[test]
fn the_account_code_changes_no_environment_it_only_reads_it() {
    let account = crates_dir().join("server/src/account");
    let mut files = Vec::new();

    sources(&account, &mut files);

    for file in files {
        let text = std::fs::read_to_string(&file).unwrap();

        for banned in [".env(", ".env_remove(", "env_clear", "set_var"] {
            assert!(
                !text.contains(banned),
                "{} uses {banned}; only the adapters set the config variable",
                file.display()
            );
        }
    }
}
