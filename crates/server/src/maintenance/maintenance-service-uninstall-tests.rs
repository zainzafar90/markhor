#![allow(clippy::unwrap_used)]

use std::cell::RefCell;

use crate::maintenance::service::{ServiceCommand, perform};
use crate::maintenance::service_plan::Manager;
use crate::maintenance::service_run::{Cmd, Out};
use crate::maintenance::service_uninstall::{ServiceUninstallArgs, uninstall};

fn ok(_: &Cmd) -> Result<Out, String> {
    Ok(Out {
        code: Some(0),
        stdout: String::new(),
        stderr: String::new(),
    })
}

#[test]
fn uninstall_needs_yes() {
    let home = tempfile::tempdir().unwrap();
    let manager = Manager::Systemd;
    let args = ServiceUninstallArgs { yes: false };
    let error = uninstall(&manager, home.path(), &args, &ok).err().unwrap();

    assert!(error.contains("--yes"));
    assert!(perform(&manager, ServiceCommand::Uninstall(args), &ok).is_err());
}

#[test]
fn launchd_uninstall_boots_out_and_removes_the_plist() {
    let home = tempfile::tempdir().unwrap();
    let dir = home.path().join("Library/LaunchAgents");
    let plist = dir.join("local.markhor.plist");

    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(&plist, "x").unwrap();

    let seen = RefCell::new(Vec::new());
    let run = |cmd: &Cmd| {
        seen.borrow_mut().push(cmd.args[0].clone());
        ok(cmd)
    };
    let manager = Manager::Launchd {
        uid: 501,
        home: home.path().to_path_buf(),
    };

    uninstall(
        &manager,
        home.path(),
        &ServiceUninstallArgs { yes: true },
        &run,
    )
    .unwrap();

    assert_eq!(*seen.borrow(), ["print", "bootout"]);
    assert!(!plist.exists());
}

#[test]
fn systemd_uninstall_disables_removes_the_unit_and_reloads() {
    let home = tempfile::tempdir().unwrap();
    let dir = home.path().join(".config/systemd/user");

    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("markhor.service"), "x").unwrap();

    let seen = RefCell::new(Vec::new());
    let run = |cmd: &Cmd| {
        seen.borrow_mut().push(cmd.args.join(" "));
        ok(cmd)
    };

    uninstall(
        &Manager::Systemd,
        home.path(),
        &ServiceUninstallArgs { yes: true },
        &run,
    )
    .unwrap();

    assert_eq!(
        *seen.borrow(),
        [
            "--user disable --now markhor.service",
            "--user daemon-reload"
        ]
    );
    assert!(!dir.join("markhor.service").exists());
}
