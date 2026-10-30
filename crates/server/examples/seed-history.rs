#[path = "seed-history/seed-http.rs"]
mod seed_http;
#[path = "seed-history/seed-rows.rs"]
mod seed_rows;

use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Instant;

use clap::Parser;
use markhor_adapter_fake::Barriers;
use markhor_contract::harness::Harness;
use markhor_server::{
    RECONCILE_TIMEOUT, ServerConfig, WorkspaceRoots, select_adapters, start_server,
};

use seed_http::post_json;
use seed_rows::seed_conversation;

const DATABASE_FILE: &str = "markhor.sqlite3";

/// Seeds a fresh data folder with Markdown-heavy history (dev only).
#[derive(Debug, Parser)]
struct SeedArgs {
    #[arg(long)]
    data_dir: PathBuf,
    /// Messages per conversation (user and assistant alternate)
    #[arg(long, default_value_t = 50_000)]
    messages: usize,
    #[arg(long, default_value_t = 1)]
    conversations: usize,
    /// Give each turn a run and the chat an agent session, so it can be rewound or forked
    #[arg(long)]
    rewindable: bool,
}

/* the server's own write path creates each chat */
async fn create_conversations(data_dir: &Path, count: usize) -> Result<Vec<String>, String> {
    let barriers = Barriers::new();
    let config = ServerConfig {
        bind: "127.0.0.1:0"
            .parse()
            .map_err(|error| format!("bind address: {error}"))?,
        data_dir: data_dir.to_path_buf(),
        web_dir: None,
        dev_origins: Vec::new(),
        adapters: select_adapters(&[Harness::Fake], barriers.clone())?,
        barriers,
        reconcile_timeout: RECONCILE_TIMEOUT,
        roots: WorkspaceRoots::resolve(data_dir, None)?,
        terminal: markhor_server::TerminalConfig::from_process(false),
        agent_cli: markhor_server::AgentCliConfig::from_process(),
    };
    let server = start_server(config)
        .await
        .map_err(|error| format!("start server: {error}"))?;
    let mut ids = Vec::with_capacity(count);
    let mut failure = None;

    for index in 0..count {
        let id = uuid::Uuid::now_v7().to_string();
        let body = serde_json::json!({
            "conversation_id": id,
            "title": format!("Seed chat {}", index + 1),
            "harness": "fake",
        });

        match post_json(
            server.addr,
            server.token(),
            "/v1/conversations",
            &body.to_string(),
        )
        .await
        {
            Ok((201, _)) => ids.push(id),
            Ok((status, reply)) => {
                failure = Some(format!("create conversation: HTTP {status}: {reply}"));
                break;
            }
            Err(error) => {
                failure = Some(error);
                break;
            }
        }
    }

    server.shutdown().await;

    match failure {
        Some(error) => Err(error),
        None => Ok(ids),
    }
}

async fn seed(args: SeedArgs) -> Result<(), String> {
    let db = args.data_dir.join(DATABASE_FILE);

    if db.exists() {
        return Err(format!("{} exists; seed a fresh data folder", db.display()));
    }

    if args.messages == 0 || args.conversations == 0 {
        return Err("--messages and --conversations must be at least 1".to_owned());
    }

    std::fs::create_dir_all(&args.data_dir)
        .map_err(|error| format!("create {}: {error}", args.data_dir.display()))?;

    let started = Instant::now();
    let ids = create_conversations(&args.data_dir, args.conversations).await?;

    for id in &ids {
        seed_conversation(&db, id, args.messages, args.rewindable)?;
    }

    println!(
        "seeded {} conversations x {} messages in {:.1?}: {}",
        ids.len(),
        args.messages,
        started.elapsed(),
        ids.join(",")
    );

    Ok(())
}

#[tokio::main]
async fn main() -> ExitCode {
    match seed(SeedArgs::parse()).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("seed-history: {error}");

            ExitCode::FAILURE
        }
    }
}
