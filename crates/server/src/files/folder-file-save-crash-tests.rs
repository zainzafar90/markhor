use crate::files::real_tempdir::real_tempdir;
use std::os::unix::fs::PermissionsExt;
use std::process::{Command, Stdio};
use std::time::Duration;

use super::*;

const DIR_VAR: &str = "MARKHOR_SAVE_CRASH_DIR";
const TRIES_VAR: &str = "MARKHOR_SAVE_CRASH_TRIES";
const DEFAULT_TRIES: u32 = 100;
const SIZE: usize = 100 * 1024;

fn version(tag: u8) -> Vec<u8> {
    vec![tag; SIZE]
}

/* the child: save the two versions in turn until it is killed */
#[test]
fn crash_loop_writer() {
    let Ok(dir) = std::env::var(DIR_VAR) else {
        return;
    };
    let root = Path::new(&dir);

    let mut round = 0_u32;

    loop {
        let next = version(if round.is_multiple_of(2) { b'B' } else { b'A' });
        let disk = std::fs::read(root.join("target.txt")).unwrap();
        let text = String::from_utf8(next).unwrap();
        let request = Save {
            path: "target.txt",
            text: &text,
            expected_hash: &hash_hex(&disk),
            overwrite: false,
        };

        save_file(root, &request).unwrap();
        round += 1;
    }
}

fn spawn_writer(dir: &Path) -> std::process::Child {
    Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "files::save::crash_tests::crash_loop_writer"])
        .env(DIR_VAR, dir)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap()
}

#[test]
fn kill_nine_mid_save_leaves_the_old_or_the_new_file_with_its_mode() {
    let tries = std::env::var(TRIES_VAR)
        .ok()
        .and_then(|text| text.parse().ok())
        .unwrap_or(DEFAULT_TRIES);
    let dir = real_tempdir();
    let target = dir.path().join("target.txt");
    let (old, new) = (version(b'A'), version(b'B'));
    let mut torn = 0;
    let mut writer_ran = false;

    std::fs::write(&target, &old).unwrap();
    std::fs::set_permissions(&target, std::fs::Permissions::from_mode(0o640)).unwrap();

    for attempt in 0..tries {
        let mut child = spawn_writer(dir.path());

        std::thread::sleep(Duration::from_millis(u64::from(20 + attempt % 17 * 3)));
        child.kill().unwrap();
        child.wait().unwrap();

        let bytes = std::fs::read(&target).unwrap();
        let mode = std::fs::metadata(&target).unwrap().permissions().mode() & 0o7777;

        writer_ran |= bytes == new;

        if (bytes != old && bytes != new) || mode != 0o640 {
            torn += 1;
        }
    }

    assert!(
        writer_ran,
        "the writer never completed a save, so no kill was mid-save"
    );
    assert_eq!(
        torn, 0,
        "{torn} of {tries} kills left a torn file or lost mode bits"
    );
}
