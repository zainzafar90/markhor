//! Loopback-only browser QA fixture for the M1-04 intake client. It runs the
//! real Store, Auth and router with synthetic data. It is not a provider
//! harness and never executes anything; queued commands stay queued.
//!
//! - `127.0.0.1:7410`: real intake API, direct.
//! - `127.0.0.1:7411`: fault proxy in front of the same router.
//! - `127.0.0.1:7412`: control page for one-shot fault modes and the request
//!   log.
//!
//! State is a fresh directory under `crates/intake/target/test-results/`; an
//! existing store is never reused. Ctrl-C stops all three listeners.

mod control;
mod faults;
mod proxy;
mod wire;

use std::path::PathBuf;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use zenro_intake::http::{AppState, Auth, bind_loopback, router};
use zenro_intake::{Defaults, Store};

pub const CONVERSATION: &str = "conv-browser";
/// The only browser origin allowed by CORS: the Vite dev server.
pub const UI_ORIGIN: &str = "http://127.0.0.1:4173";
pub const CONTROL_ORIGIN: &str = "http://127.0.0.1:7412";
// Public test-only principals, identical to crates/intake/tests/support/http.rs.
// They are not credentials for any real service.
pub const MAC_TOKEN: &str = "test-mac-token-0123456789abcdef0123456789";
pub const PHONE_TOKEN: &str = "test-phone-token-0123456789abcdef012345678";

const API_ADDR: &str = "127.0.0.1:7410";
const PROXY_ADDR: &str = "127.0.0.1:7411";
const CONTROL_ADDR: &str = "127.0.0.1:7412";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let (data_dir, environment) = fresh_run()?;
    let store = Store::open(&data_dir.join("intake.sqlite3"), &environment)?;
    store.create_conversation(
        CONVERSATION,
        &Defaults {
            harness: "none (fixture)".into(),
            model: "synthetic-fixture-model".into(),
            permission_policy_ref: "policy:fixture".into(),
            workspace: "/fixture/scratch".into(),
        },
    )?;
    let auth = Auth::new([("mac", MAC_TOKEN), ("phone", PHONE_TOKEN)])?;
    let app = router(AppState::new(store, auth, vec![UI_ORIGIN.to_owned()]));
    let faults = Arc::new(faults::Faults::default());

    // bind_loopback refuses any non-loopback address.
    let api = bind_loopback(API_ADDR.parse()?).await?;
    let proxy_listener = bind_loopback(PROXY_ADDR.parse()?).await?;
    let control_listener = bind_loopback(CONTROL_ADDR.parse()?).await?;

    let direct = app.clone();
    tokio::spawn(async move { axum::serve(api, direct).await });
    tokio::spawn(proxy::run(proxy_listener, app.clone(), faults.clone()));
    let control_app = control::router(
        faults,
        app,
        data_dir.display().to_string(),
        environment.clone(),
    );
    tokio::spawn(async move { axum::serve(control_listener, control_app).await });

    println!("zenro browser fixture (synthetic data, loopback only)");
    println!("  environment  {environment}   (new for every run)");
    println!("  data dir     {}", data_dir.display());
    println!("  API direct   http://{API_ADDR}");
    println!("  fault proxy  http://{PROXY_ADDR}   (point the web UI here)");
    println!("  control page {CONTROL_ORIGIN}");
    println!("  UI origin    {UI_ORIGIN}   conversation {CONVERSATION}");
    println!("  tokens       mac / phone public test tokens (see source)");
    println!("Ctrl-C to stop. The data dir is kept for inspection; delete it to clean up.");

    tokio::signal::ctrl_c().await?;
    println!("stopped; data kept at {}", data_dir.display());
    Ok(())
}

/// A new directory and a new public environment ID per run. A restarted
/// fixture at the same origin is therefore a different environment, as a
/// replaced backend would be. `create_dir` fails rather than reuse a store.
fn fresh_run() -> std::io::Result<(PathBuf, String)> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/test-results");
    std::fs::create_dir_all(&root)?;
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let run = format!("{stamp}-{}", std::process::id());
    let dir = root.join(format!("browser-fixture-{run}"));
    std::fs::create_dir(&dir)?;
    Ok((dir, format!("env-browser-fixture-{run}")))
}
