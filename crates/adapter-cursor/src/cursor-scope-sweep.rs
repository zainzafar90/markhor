use std::ffi::OsString;

use crate::scope::{Scope, ScopeManager, unit_prefix};
use crate::scope_run::{BOUND, run};

fn list_argv(manager: ScopeManager, prefix: &str) -> Vec<OsString> {
    let mut argv = vec!["systemctl".into()];

    argv.extend(manager.flag());
    argv.extend([
        "list-units".into(),
        "--type=scope".into(),
        "--plain".into(),
        "--no-legend".into(),
        "--no-pager".into(),
        format!("{prefix}*").into(),
    ]);

    argv
}

/* unit names without ".scope", only this server's */
fn parse_units(listing: &str, prefix: &str) -> Vec<String> {
    listing
        .lines()
        .filter_map(|line| line.split_whitespace().next())
        .filter(|name| name.starts_with(prefix))
        .filter_map(|name| name.strip_suffix(".scope"))
        .map(str::to_owned)
        .collect()
}

/* boot: kill this data folder's scopes a dead server left */
pub async fn sweep_scopes() -> Result<usize, String> {
    let Some(manager) = Scope::detect_manager() else {
        return Ok(0);
    };
    let prefix = unit_prefix();
    let listed = run(&list_argv(manager, &prefix), BOUND).await?;

    if !listed.status.success() {
        return Err(format!("cannot list cursor scopes: {}", listed.status));
    }

    let mut killed = 0;
    let mut failure = None;

    for unit in parse_units(&String::from_utf8_lossy(&listed.stdout), &prefix) {
        match Scope::named(manager, unit).stop().await {
            Ok(()) => killed += 1,
            Err(error) => {
                tracing::error!(%error, "cursor scope left by a dead server survives");
                failure.get_or_insert(error);
            }
        }
    }

    failure.map_or(Ok(killed), Err)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_this_servers_scopes_are_picked_from_the_listing() {
        let listing = "markhor-cursor-aa-r1.scope loaded active running Scope\n\
                       markhor-cursor-bb-r2.scope loaded active running Scope\n\
                       markhor-cursor-aa-r3.service loaded active running Svc\n\
                       \n";

        assert_eq!(
            parse_units(listing, "markhor-cursor-aa-"),
            ["markhor-cursor-aa-r1"]
        );
    }

    #[test]
    fn the_listing_asks_the_runs_own_manager_for_the_prefix() {
        let argv = list_argv(ScopeManager::User, "markhor-cursor-aa-")
            .into_iter()
            .map(|arg| arg.to_string_lossy().into_owned())
            .collect::<Vec<_>>();

        assert_eq!(
            argv,
            [
                "systemctl",
                "--user",
                "list-units",
                "--type=scope",
                "--plain",
                "--no-legend",
                "--no-pager",
                "markhor-cursor-aa-*"
            ]
        );
    }

    #[tokio::test]
    async fn nothing_is_swept_off_linux() {
        if !cfg!(target_os = "linux") {
            assert_eq!(sweep_scopes().await, Ok(0));
        }
    }
}
