#[path = "seed-history/seed-http.rs"]
mod seed_http;
#[path = "bench-sessions/sessions-fixture.rs"]
mod sessions_fixture;
#[path = "bench-sessions/sessions-probe.rs"]
mod sessions_probe;

use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;
use std::time::Instant;

use clap::Parser;
use markhor_adapter_claude::{ClaudeAdapter, Timeouts};
use markhor_adapter_codex::CodexAdapter;
use markhor_adapter_fake::Barriers;
use markhor_contract::adapter::Adapter;
use markhor_contract::harness::Harness;
use markhor_server::{
    Adapters, RECONCILE_TIMEOUT, ServerConfig, TerminalConfig, WorkspaceRoots, start_server,
};

use seed_http::post_json;
use sessions_fixture::{Fixture, write_fixture};
use sessions_probe::{RssSampler, get};

/// S15: list and import agent sessions through a real server (dev only).
#[derive(Debug, Parser)]
struct Args {
    #[arg(long)]
    dir: PathBuf,
    #[arg(long, default_value_t = 5_000)]
    sessions: usize,
    #[arg(long, default_value_t = 100)]
    big_mb: u64,
    #[arg(long, default_value_t = 5)]
    runs: usize,
}

fn adapters(fixture: &Fixture) -> Result<Adapters, String> {
    let claude =
        ClaudeAdapter::new(None, Timeouts::default()).with_config_root(fixture.claude_root.clone());

    let codex = CodexAdapter::from_env().with_codex_home(fixture.codex_root.clone());

    Adapters::new(vec![
        (Harness::Claude, Arc::new(claude) as Arc<dyn Adapter>),
        (Harness::Codex, Arc::new(codex) as Arc<dyn Adapter>),
    ])
}

async fn open(addr: std::net::SocketAddr, token: &str, path: &PathBuf) -> Result<String, String> {
    let id = uuid::Uuid::now_v7().to_string();
    let body = serde_json::json!({ "project_id": id, "path": path, "default_harness": "claude" });
    let (status, reply) = post_json(addr, token, "/v1/projects/open", &body.to_string()).await?;

    if status != 201 {
        return Err(format!("open project: HTTP {status}: {reply}"));
    }

    Ok(id)
}

async fn timed_list(
    addr: std::net::SocketAddr,
    token: &str,
    path: &str,
    runs: usize,
) -> Result<(Vec<f64>, usize), String> {
    let mut times = Vec::with_capacity(runs);
    let mut rows = 0;

    for _ in 0..runs {
        let (status, body, ms) = get(addr, token, path).await?;

        if status != 200 {
            return Err(format!("GET {path}: HTTP {status}: {body}"));
        }

        rows = body.matches("\"native_session_id\"").count();
        times.push(ms);
    }

    Ok((times, rows))
}

async fn run(args: Args) -> Result<serde_json::Value, String> {
    let dir = std::fs::canonicalize(&args.dir).map_err(|error| format!("--dir: {error}"))?;
    let seeded = Instant::now();
    let fixture = write_fixture(&dir, args.sessions, args.big_mb)?;
    let seed_ms = seeded.elapsed().as_millis();
    let barriers = Barriers::new();

    let config = ServerConfig {
        bind: "127.0.0.1:0"
            .parse()
            .map_err(|error| format!("bind: {error}"))?,
        data_dir: dir.join("data"),
        web_dir: None,
        dev_origins: Vec::new(),
        adapters: adapters(&fixture)?,
        barriers,
        reconcile_timeout: RECONCILE_TIMEOUT,
        roots: WorkspaceRoots::resolve(&dir.join("home"), None)?,
        terminal: TerminalConfig::from_process(false),
        agent_cli: markhor_server::AgentCliConfig::from_process(),
    };

    let server = start_server(config)
        .await
        .map_err(|error| format!("start: {error}"))?;

    let (addr, token) = (server.addr, server.token().to_owned());
    let project = open(addr, &token, &fixture.project).await?;
    let empty = open(addr, &token, &fixture.elsewhere).await?;
    let list = |id: &str, harness: &str| format!("/v1/projects/{id}/sessions?harness={harness}");

    let (claude, claude_rows) =
        timed_list(addr, &token, &list(&project, "claude"), args.runs).await?;

    let (codex, codex_rows) = timed_list(addr, &token, &list(&project, "codex"), args.runs).await?;
    let (codex_none, _) = timed_list(addr, &token, &list(&empty, "codex"), args.runs).await?;

    let body = serde_json::json!({ "conversation_id": uuid::Uuid::now_v7(), "harness": "claude",
                                   "native_session_id": fixture.big_id });

    let sampler = RssSampler::start();
    let started = Instant::now();
    let path = format!("/v1/projects/{project}/sessions/import");
    let (status, reply) = post_json(addr, &token, &path, &body.to_string()).await?;
    let import_ms = started.elapsed().as_secs_f64() * 1000.0;
    let before_kib = sampler.before_kib;
    let peak_kib = sampler.finish();

    server.shutdown().await;

    if status != 201 {
        return Err(format!("import: HTTP {status}: {reply}"));
    }

    Ok(serde_json::json!({
        "sessions": args.sessions, "big_mb": args.big_mb, "seed_ms": seed_ms,
        "claude_ms": claude, "claude_rows": claude_rows,
        "codex_ms": codex, "codex_rows": codex_rows, "codex_no_match_ms": codex_none,
        "import_ms": import_ms, "rss_before_kib": before_kib, "rss_peak_kib": peak_kib,
    }))
}

#[tokio::main]
async fn main() -> ExitCode {
    match run(Args::parse()).await {
        Ok(report) => {
            println!("{report}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("bench-sessions: {error}");
            ExitCode::FAILURE
        }
    }
}
