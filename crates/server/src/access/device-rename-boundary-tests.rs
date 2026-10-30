use std::path::PathBuf;
use std::time::Duration;

use clap::{Parser, Subcommand};

use crate::access::device_admin::{Outcome, revoke_as};
use crate::access::device_cli::{DeviceCommand, run_device};
use crate::access::device_rename::rename_device;
use crate::access::device_store::{device_state, list_devices, mint_device};
use crate::access::private_file::lock_private;

#[derive(Parser)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    Device {
        #[command(subcommand)]
        command: DeviceCommand,
    },
}

#[test]
fn device_rename_parses_and_runs_with_an_explicit_data_directory() {
    let dir = tempfile::tempdir().unwrap();
    let minted = mint_device(dir.path(), "phone").unwrap();
    let cli = Cli::try_parse_from([
        "markhor",
        "device",
        "rename",
        &minted.device_id,
        "new phone",
        "--data-dir",
        dir.path().to_str().unwrap(),
    ])
    .unwrap();
    let Command::Device { command } = cli.command;
    let DeviceCommand::Rename(ref args) = command else {
        panic!("rename was not parsed");
    };

    assert_eq!(args.device_id, minted.device_id);
    assert_eq!(args.data_dir, Some(PathBuf::from(dir.path())));
    assert!(
        run_device(command)
            .unwrap()
            .contains("renamed to new phone")
    );
    assert_eq!(list_devices(dir.path()).unwrap()[0].name, "new phone");
}

#[test]
fn rename_and_revoke_share_the_lock_and_never_restore_a_revoked_device() {
    let dir = tempfile::tempdir().unwrap();
    let minted = mint_device(dir.path(), "phone").unwrap();
    let held = lock_private(&dir.path().join("devices.json")).unwrap();
    let (done, completed) = std::sync::mpsc::channel();
    let workers: Vec<_> = [false, true]
        .into_iter()
        .map(|revoke| {
            let path = dir.path().to_path_buf();
            let id = minted.device_id.clone();
            let done = done.clone();

            std::thread::spawn(move || {
                if revoke {
                    assert_eq!(revoke_as(&path, None, &id, true).unwrap(), Outcome::Done);
                } else {
                    rename_device(&path, &id, "renamed").unwrap();
                }

                done.send(()).unwrap();
            })
        })
        .collect();

    assert!(matches!(
        completed.recv_timeout(Duration::from_millis(100)),
        Err(std::sync::mpsc::RecvTimeoutError::Timeout)
    ));
    drop(held);

    for worker in workers {
        worker.join().unwrap();
    }

    assert!(list_devices(dir.path()).unwrap().is_empty());
    assert!(device_state(dir.path(), &minted.token).unwrap().is_none());
}
