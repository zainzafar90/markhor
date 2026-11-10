#![allow(clippy::unwrap_used)]

use std::cell::RefCell;

use crate::maintenance::service::{ServiceCommand, ServiceStatusArgs, perform};
use crate::maintenance::service_plan::{Manager, launchd_state};
use crate::maintenance::service_run::{Cmd, Out};

fn out(code: i32, stdout: &str) -> Result<Out, String> {
    Ok(Out {
        code: Some(code),
        stdout: stdout.to_owned(),
        stderr: String::new(),
    })
}

fn launchd(home: &std::path::Path) -> Manager {
    Manager::Launchd {
        uid: 501,
        home: home.to_path_buf(),
    }
}

fn lines(seen: &RefCell<Vec<Cmd>>) -> Vec<String> {
    seen.borrow()
        .iter()
        .map(|c| format!("{} {}", c.program, c.args.join(" ")))
        .collect()
}

#[test]
fn launchd_state_reads_only_the_state_line() {
    let text = "local.markhor = {\n\tstate = running\n\tpid = 7\n}";

    assert_eq!(launchd_state(text), "running");
    assert_eq!(launchd_state("nothing"), "unknown");
}

#[test]
fn start_bootstraps_a_stopped_agent_and_kickstarts_a_loaded_one() {
    let home = tempfile::tempdir().unwrap();
    let plist = home.path().join("Library/LaunchAgents");

    std::fs::create_dir_all(&plist).unwrap();
    std::fs::write(plist.join("local.markhor.plist"), "x").unwrap();

    let seen = RefCell::new(Vec::new());
    let unloaded = |cmd: &Cmd| {
        seen.borrow_mut().push(cmd.clone());
        out(if cmd.args[0] == "print" { 113 } else { 0 }, "")
    };

    perform(&launchd(home.path()), ServiceCommand::Start, &unloaded).unwrap();

    assert_eq!(lines(&seen)[1].split(' ').nth(1), Some("bootstrap"));

    let seen = RefCell::new(Vec::new());
    let loaded = |cmd: &Cmd| {
        seen.borrow_mut().push(cmd.clone());
        out(0, "state = running")
    };

    perform(&launchd(home.path()), ServiceCommand::Restart, &loaded).unwrap();

    assert_eq!(
        lines(&seen)[1],
        "launchctl kickstart -k gui/501/local.markhor"
    );
}

#[test]
fn start_without_an_installed_unit_says_how_to_install() {
    let home = tempfile::tempdir().unwrap();
    let run = |_: &Cmd| out(113, "");
    let error = perform(&launchd(home.path()), ServiceCommand::Start, &run)
        .err()
        .unwrap();

    assert!(error.contains("deploy/macos/install.sh"));
}

#[test]
fn stop_of_a_stopped_agent_is_a_no_op_and_a_failure_is_reported() {
    let home = tempfile::tempdir().unwrap();
    let run = |_: &Cmd| out(113, "");
    let done = perform(&launchd(home.path()), ServiceCommand::Stop, &run).unwrap();

    assert_eq!(done.code, 0);

    let failing = |cmd: &Cmd| match cmd.args[0].as_str() {
        "print" => out(0, "state = running"),
        _ => Ok(Out {
            code: Some(5),
            stdout: String::new(),
            stderr: "Boot-out failed\nmore".to_owned(),
        }),
    };
    let error = perform(&launchd(home.path()), ServiceCommand::Stop, &failing)
        .err()
        .unwrap();

    assert_eq!(error, "launchctl bootout failed: Boot-out failed");
}

#[test]
fn systemd_status_and_actions_use_the_user_unit() {
    let seen = RefCell::new(Vec::new());
    let run = |cmd: &Cmd| {
        seen.borrow_mut().push(cmd.clone());
        out(0, "active\n")
    };
    let status = perform(
        &Manager::Systemd,
        ServiceCommand::Status(ServiceStatusArgs { json: true }),
        &run,
    )
    .unwrap();
    let value: serde_json::Value = serde_json::from_str(&status.text).unwrap();

    assert_eq!(status.code, 0);
    assert_eq!(value["running"], true);

    perform(&Manager::Systemd, ServiceCommand::Restart, &run).unwrap();

    assert_eq!(
        lines(&seen).last().unwrap(),
        "systemctl --user restart markhor.service"
    );
}

#[test]
fn a_stopped_service_reads_exit_three() {
    let run = |_: &Cmd| out(3, "inactive\n");
    let status = perform(
        &Manager::Systemd,
        ServiceCommand::Status(ServiceStatusArgs { json: false }),
        &run,
    )
    .unwrap();

    assert_eq!(status.code, 3);
    assert!(status.text.starts_with("markhor service is not running"));
}
