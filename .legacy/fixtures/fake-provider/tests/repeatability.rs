#[path = "support/process.rs"]
mod process;

use std::fs;
use std::io::Write;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_DIRECTORY: AtomicU64 = AtomicU64::new(0);

fn run(seed: u64) -> (String, String, String) {
    let unique = NEXT_DIRECTORY.fetch_add(1, Ordering::Relaxed);
    let directory =
        std::env::temp_dir().join(format!("zenro-fake-repeat-{}-{unique}", std::process::id()));
    fs::create_dir(&directory).unwrap();
    let counter = directory.join("counter");
    let mut child = Command::new(env!("CARGO_BIN_EXE_zenro-fake-provider"))
        .args(["--seed", &seed.to_string(), "--counter"])
        .arg(&counter)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(b"submit 7 plain\nrelease before_accept\nrelease before_ack\nrelease before_effect\nrelease after_effect\nrelease before_terminal\nquit\n")
        .unwrap();
    process::wait_for_exit(&mut child);
    let output = child.wait_with_output().unwrap();
    let stdout = String::from_utf8(output.stdout).unwrap();
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(output.status.success(), "{stderr}");
    assert!(stdout.contains("\"type\":\"fake.ack\""));
    assert!(stdout.contains("\"outcome\":\"succeeded\""));
    let count = fs::read_to_string(&counter).unwrap();
    fs::remove_dir_all(directory).unwrap();
    (stdout, stderr, count)
}

#[test]
fn seed_and_script_reproduce_events_and_one_persisted_effect() {
    for seed in [0, 42] {
        let first = run(seed);
        let second = run(seed);
        assert_eq!(first, second);
        assert_eq!(first.2, "1\n");
    }
    assert_ne!(run(0).0, run(42).0);
}
