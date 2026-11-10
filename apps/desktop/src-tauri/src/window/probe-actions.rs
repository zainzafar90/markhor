use std::time::{Duration, SystemTime, UNIX_EPOCH};

use tauri::{AppHandle, Manager};

use crate::desktop_setup::open_link;
use crate::shell::own::start_own;
use crate::shell::state::Shell;
use crate::window::actions::{new_window, wake_pages};
use crate::window::main::{focus_or_open, windows};
use crate::window::quit::request_quit;

/* S18 and checks: "close@3000,start:7497@5000" */
const ACTIONS_ENV: &str = "MARKHOR_DESKTOP_PROBE_ACTIONS";

pub fn epoch_ms() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|time| time.as_millis())
        .unwrap_or(0)
}

fn act(app: &AppHandle, action: &str) {
    match action {
        "close" => {
            for window in windows(app) {
                let _ = window.close();
            }
        }
        "open" => {
            if let Err(error) = focus_or_open(app) {
                log::warn!("{error}");
            }
        }
        "new" => new_window(app),
        "wake" => {
            app.state::<Shell>().tracker.wake();
            wake_pages(app);
        }
        "quit" => request_quit(app),
        "urls" => {
            for window in windows(app) {
                let url = window.url().map(|mut url| {
                    url.set_fragment(None);
                    url.to_string()
                });

                println!("probe_url={}", url.unwrap_or_default());
            }
        }
        other => match other.split_once(':') {
            Some(("start", port)) => {
                tauri::async_runtime::spawn(start_own(app.clone(), port.parse().ok()));
            }
            Some(("link", link)) => open_link(app, link),
            _ => log::warn!("unknown probe action {other}"),
        },
    }
}

pub fn run_probe_actions(app: &AppHandle) {
    let Ok(script) = markhor_contract::env_names::var(ACTIONS_ENV) else {
        return;
    };

    for step in script.split(',') {
        let Some((action, at)) = step.trim().split_once('@') else {
            log::warn!("probe step {step} needs action@ms");
            continue;
        };
        let Ok(at) = at.parse::<u64>() else {
            log::warn!("probe step {step} has a bad time");
            continue;
        };
        let app = app.clone();
        let action = action.to_owned();

        tauri::async_runtime::spawn(async move {
            tokio::time::sleep(Duration::from_millis(at)).await;
            println!("probe_action={action} epoch_ms={}", epoch_ms());

            let main = app.clone();

            if let Err(error) = app.run_on_main_thread(move || act(&main, &action)) {
                log::warn!("probe action failed: {error}");
            }
        });
    }
}
