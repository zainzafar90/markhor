use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

/* every share of Codex rollouts that belongs to the project */
const CODEX_OURS_EVERY: usize = 10;

pub struct Fixture {
    pub project: PathBuf,
    pub elsewhere: PathBuf,
    pub claude_root: PathBuf,
    pub codex_root: PathBuf,
    pub big_id: String,
}

pub fn session_id(kind: u32, index: usize) -> String {
    format!("0195d1c6-3b3a-7c12-{kind:04x}-{index:012x}")
}

/* Claude's own folder naming */
fn encode(folder: &Path) -> String {
    folder
        .to_string_lossy()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect()
}

fn claude_line(kind: &str, cwd: &Path, text: &str) -> String {
    let cwd = cwd.display();

    match kind {
        "user" => format!(
            r#"{{"type":"user","isSidechain":false,"cwd":"{cwd}","message":{{"role":"user","content":"{text}"}}}}"#
        ),
        _ => format!(
            r#"{{"type":"assistant","isSidechain":false,"cwd":"{cwd}","message":{{"role":"assistant","content":[{{"type":"text","text":"{text}"}}]}}}}"#
        ),
    }
}

fn age(path: &Path, seconds: u64) -> Result<(), String> {
    File::options()
        .write(true)
        .open(path)
        .and_then(|file| file.set_modified(SystemTime::now() - Duration::from_secs(seconds)))
        .map_err(|error| format!("set mtime {}: {error}", path.display()))
}

fn write_small_claude(dir: &Path, project: &Path, index: usize) -> Result<(), String> {
    let path = dir.join(format!("{}.jsonl", session_id(1, index)));
    let body = [
        claude_line(
            "user",
            project,
            &format!("Session {index}: fix the queue drain"),
        ),
        claude_line("assistant", project, "Looking at the drain loop now."),
        claude_line("user", project, "Add a test too"),
        claude_line("assistant", project, "Added the test."),
    ]
    .join("\n");

    fs::write(&path, body + "\n").map_err(|error| format!("write {}: {error}", path.display()))?;
    age(&path, 60 + index as u64)
}

/* 100 MB: one prompt, then thousands of turns */
fn write_big_claude(path: &Path, project: &Path, megabytes: u64) -> Result<(), String> {
    let file = File::create(path).map_err(|error| format!("create {}: {error}", path.display()))?;
    let mut out = BufWriter::new(file);
    let filler = "x".repeat(4_000);
    let mut written = 0u64;
    let mut turn = 0usize;
    let mut line = claude_line("user", project, "The very first prompt of a long session");

    while written < megabytes * 1024 * 1024 {
        writeln!(out, "{line}").map_err(|error| format!("write big session: {error}"))?;
        written += line.len() as u64 + 1;
        turn += 1;
        line = match turn % 3 {
            0 => claude_line("user", project, &format!("Prompt {turn}")),
            1 => claude_line("assistant", project, &format!("Reply {turn} {filler}")),
            _ => format!(
                r#"{{"type":"user","cwd":"{}","message":{{"role":"user","content":[{{"type":"tool_result","tool_use_id":"t{turn}","content":"{filler}"}}]}}}}"#,
                project.display()
            ),
        };
    }

    out.flush()
        .map_err(|error| format!("flush big session: {error}"))
}

fn write_rollout(dir: &Path, cwd: &Path, index: usize) -> Result<(), String> {
    let id = session_id(2, index);
    let path = dir.join(format!(
        "rollout-2026-10-{:02}T09-00-00-{id}.jsonl",
        1 + index % 28
    ));
    let meta = format!(
        r#"{{"type":"session_meta","payload":{{"id":"{id}","cwd":"{}","originator":"codex_cli_rs","cli_version":"0.50.0","instructions":null,"source":"cli"}}}}"#,
        cwd.display()
    );
    let user = format!(
        r#"{{"type":"event_msg","payload":{{"type":"user_message","message":"Rollout {index}: rename the loader"}}}}"#
    );
    let reply = r#"{"type":"event_msg","payload":{"type":"agent_message","message":"Done."}}"#;

    fs::write(&path, format!("{meta}\n{user}\n{reply}\n"))
        .map_err(|error| format!("write {}: {error}", path.display()))?;
    age(&path, 60 + index as u64)
}

pub fn write_fixture(dir: &Path, sessions: usize, megabytes: u64) -> Result<Fixture, String> {
    let home = dir.join("home");
    let project = home.join("app");
    let elsewhere = home.join("empty");
    let claude_root = dir.join("claude");
    let codex_root = dir.join("codex");
    let claude_dir = claude_root.join("projects").join(encode(&project));
    let codex_day = codex_root.join("sessions/2026/10/01");
    let make = |path: &Path| {
        fs::create_dir_all(path).map_err(|error| format!("mkdir {}: {error}", path.display()))
    };

    [&project, &elsewhere, &claude_dir, &codex_day]
        .into_iter()
        .try_for_each(|path| make(path))?;

    for index in 0..sessions {
        write_small_claude(&claude_dir, &project, index)?;

        let cwd = if index % CODEX_OURS_EVERY == 0 {
            project.as_path()
        } else {
            dir
        };

        write_rollout(&codex_day, cwd, index)?;
    }

    let big_id = session_id(3, 0);

    write_big_claude(
        &claude_dir.join(format!("{big_id}.jsonl")),
        &project,
        megabytes,
    )?;

    Ok(Fixture {
        project,
        elsewhere,
        claude_root,
        codex_root,
        big_id,
    })
}
