use std::process::{Child, ExitStatus};
use std::time::{Duration, Instant};

use tauri::{AppHandle, Manager};

use crate::server::choice::Candidate;
use crate::server::spawn::{Spawned, server_log, start};
use crate::shell::attach::attach_or_fail;
use crate::shell::connect::{fail, load_settings, set_phase};
use crate::shell::settings_update::update;
use crate::shell::state::{Phase, Shell};
use crate::tracker::run::backoff;
use crate::tray::state::Link;
use crate::window::main::show_local;

const MAX_QUICK_EXITS: u32 = 5;
const STABLE_UPTIME: Duration = Duration::from_secs(60);

async fn spawn_server(app: &AppHandle) -> Result<Spawned, String> {
    let loaded = load_settings(app)?;

    if !loaded.local_server.allowed {
        return Err("starting a server here is off (local_server.allowed)".to_owned());
    }

    let local = loaded.local_server;

    tauri::async_runtime::spawn_blocking(move || start(&local))
        .await
        .map_err(|error| format!("server start task failed: {error}"))?
}

fn set_port(app: &AppHandle, port: u16) -> Result<(), String> {
    let path = app.state::<Shell>().settings_path.clone();

    update(&path, |loaded| {
        let host = loaded
            .local_server
            .bind
            .rsplit_once(':')
            .map(|(host, _)| host.to_owned())
            .unwrap_or_else(|| "127.0.0.1".to_owned());

        loaded.local_server.bind = format!("{host}:{port}");
        Ok(())
    })
}

/* opt-in; it keeps running after quit */
pub async fn start_own(app: AppHandle, port: Option<u16>) {
    let ticket = app.state::<Shell>().fence.begin();

    if let Some(port) = port
        && let Err(message) = set_port(&app, port)
    {
        return fail(&app, message);
    }

    set_phase(&app, Phase::Starting, Link::Searching);

    if let Err(error) = show_local(&app) {
        log::error!("{error}");
    }

    match spawn_server(&app).await {
        Ok(spawned) => {
            app.state::<Shell>().lock().own_failures = 0;
            adopt(&app, ticket, spawned);
        }
        Err(message) => {
            app.state::<Shell>()
                .fence
                .if_current(ticket, || fail(&app, message));
        }
    }
}

fn adopt(app: &AppHandle, ticket: u64, spawned: Spawned) {
    let candidate = Candidate {
        name: "Started by Markhor app".to_owned(),
        origin: spawned.origin.clone(),
    };

    watch(app, spawned.child, spawned.origin);
    attach_or_fail(app, ticket, candidate, Some(spawned.pair_url));
}

fn watch(app: &AppHandle, mut child: Child, origin: String) {
    let app = app.clone();

    app.state::<Shell>().lock().own_pid = Some(child.id());
    std::thread::spawn(move || {
        let started = Instant::now();
        let status = child.wait();

        on_exit(app, origin, started.elapsed(), status);
    });
}

/* restart only what this app started */
fn on_exit(app: AppHandle, origin: String, uptime: Duration, status: std::io::Result<ExitStatus>) {
    log::warn!("own Markhor server at {origin} exited: {status:?}");

    let failures = {
        let shell = app.state::<Shell>();
        let mut inner = shell.lock();

        inner.own_pid = None;

        if inner.quitting {
            return;
        }

        inner.own_failures = if uptime < STABLE_UPTIME {
            inner.own_failures + 1
        } else {
            1
        };
        inner.own_failures
    };

    tauri::async_runtime::spawn(restart(app, origin, failures));
}

fn selected(current: Option<&str>, origin: &str) -> bool {
    current == Some(origin)
}

fn is_selected(app: &AppHandle, origin: &str) -> bool {
    selected(app.state::<Shell>().server_origin().as_deref(), origin)
}

async fn restart(app: AppHandle, origin: String, mut failures: u32) {
    loop {
        if failures > MAX_QUICK_EXITS {
            if !is_selected(&app, &origin) {
                return log::warn!("unselected own server at {origin} keeps failing");
            }

            let see =
                server_log().map_or_else(|error| error, |log| format!("see {}", log.display()));

            return fail(
                &app,
                format!("Markhor stopped {failures} times in a row; {see}"),
            );
        }

        tokio::time::sleep(backoff(failures - 1)).await;

        match spawn_server(&app).await {
            Ok(spawned) if spawned.origin == origin => return watch(&app, spawned.child, origin),
            Ok(spawned) if is_selected(&app, &origin) => {
                let ticket = app.state::<Shell>().fence.begin();

                return adopt(&app, ticket, spawned);
            }
            Ok(spawned) => return watch(&app, spawned.child, spawned.origin),
            Err(message) => {
                log::warn!("restart of own server failed: {message}");
                failures += 1;
                app.state::<Shell>().lock().own_failures = failures;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_failure_shows_only_while_that_server_is_selected() {
        assert!(selected(
            Some("http://127.0.0.1:7420"),
            "http://127.0.0.1:7420"
        ));
        assert!(!selected(
            Some("https://box.ts.net"),
            "http://127.0.0.1:7420"
        ));
        assert!(!selected(None, "http://127.0.0.1:7420"));
    }
}
