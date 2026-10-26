use super::*;
use crate::git::capped_stderr::STDERR_KEPT;

fn collect(chunks: &[&[u8]], max_line: usize) -> Vec<Vec<u8>> {
    let mut lines = Lines::new(max_line);
    let mut seen = Vec::new();
    let mut sink = |line: &[u8]| {
        seen.push(line.to_vec());
        Flow::Continue
    };

    for chunk in chunks {
        lines.feed(chunk, &mut sink);
    }

    seen
}

#[test]
fn a_line_split_across_chunks_arrives_whole() {
    let seen = collect(&[b"ab", b"c\nd", b"e\n"], 100);

    assert_eq!(seen, [b"abc".to_vec(), b"de".to_vec()]);
}

#[test]
fn a_line_past_the_limit_keeps_only_its_start() {
    let seen = collect(&[b"abcdef", b"ghij\nok\n"], 4);

    assert_eq!(seen, [b"abcd".to_vec(), b"ok".to_vec()]);
}

#[test]
fn a_stop_from_the_sink_ends_feeding() {
    let mut lines = Lines::new(10);
    let mut count = 0;
    let mut sink = |_: &[u8]| {
        count += 1;
        Flow::Stop
    };

    assert_eq!(lines.feed(b"a\nb\nc\n", &mut sink), Flow::Stop);
    assert_eq!(count, 1);
}

fn limits(max_bytes: usize, timeout_ms: u64) -> Limits {
    Limits {
        max_bytes,
        max_line: 64,
        timeout: Duration::from_millis(timeout_ms),
    }
}

fn script(body: &str) -> Child {
    let mut command = tokio::process::Command::new("sh");

    command
        .args(["-c", body])
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .process_group(0)
        .kill_on_drop(true);

    command.spawn().unwrap()
}

async fn run(body: &str, limits: Limits) -> (Ended, Vec<String>) {
    let mut seen = Vec::new();
    let mut sink = |line: &[u8]| {
        seen.push(String::from_utf8_lossy(line).into_owned());
        Flow::Continue
    };
    let ended = run_child(script(body), limits, &mut sink).await.unwrap();

    (ended, seen)
}

#[tokio::test]
async fn a_finished_process_reports_its_exit_and_stderr() {
    let (ended, seen) = run(
        "echo one; echo two; echo bad >&2; exit 3",
        limits(1024, 5000),
    )
    .await;

    assert_eq!(seen, ["one", "two"]);
    assert_eq!(
        ended,
        Ended::Exited {
            success: false,
            code: Some(3),
            stderr: "bad".to_owned()
        }
    );
}

#[tokio::test]
async fn output_past_the_byte_cap_stops_the_process() {
    let started = std::time::Instant::now();
    let (ended, seen) = run("yes abcdefgh", limits(100, 5000)).await;

    assert_eq!(ended, Ended::ByteCap);
    assert!(seen.len() <= 11, "{}", seen.len());
    assert!(started.elapsed() < Duration::from_secs(3));
}

#[tokio::test]
async fn a_slow_process_times_out_and_keeps_what_it_printed() {
    let (ended, seen) = run("echo early; sleep 30", limits(1024, 300)).await;

    assert_eq!(ended, Ended::TimedOut);
    assert_eq!(seen, ["early"]);
}

#[tokio::test]
async fn the_sink_can_stop_the_process() {
    let mut sink = |_: &[u8]| Flow::Stop;
    let ended = run_child(script("echo a; sleep 30"), limits(1024, 5000), &mut sink)
        .await
        .unwrap();

    assert_eq!(ended, Ended::Stopped);
}

#[tokio::test]
async fn dropping_the_search_kills_the_process_and_its_children() {
    let dir = tempfile::tempdir().unwrap();
    let marker = dir.path().join("survived");
    let body = format!("(sleep 1; touch '{}') & wait", marker.display());
    let task = tokio::spawn(async move {
        let mut sink = |_: &[u8]| Flow::Continue;

        let _ = run_child(script(&body), limits(1024, 10_000), &mut sink).await;
    });

    tokio::time::sleep(Duration::from_millis(200)).await;
    task.abort();
    let _ = task.await;
    tokio::time::sleep(Duration::from_millis(1500)).await;

    assert!(!marker.exists(), "the child kept running after the drop");
}

#[tokio::test]
async fn a_credential_straddling_the_stderr_cap_is_redacted_whole() {
    let raw = format!(
        "{} https://user:supersecret@host/r.git",
        "x".repeat(STDERR_KEPT - 20)
    );
    let kept = drain(raw.as_bytes()).await;

    assert!(!kept.contains("user:"));
    assert!(!kept.contains("sec"));
    assert!(kept.ends_with("https://host/r.git"));
}
