use std::ffi::OsString;
use std::path::PathBuf;
use std::time::Duration;

use super::*;

fn launch(dir: &std::path::Path) -> Launch {
    Launch {
        shell: PathBuf::from("/bin/sh"),
        args: vec!["-l".into()],
        folder: dir.to_path_buf(),
        env: vec![(OsString::from("PATH"), OsString::from("/usr/bin:/bin"))],
        hidden: Vec::new(),
        cols: 80,
        rows: 24,
    }
}

async fn read_until(pty: &Pty, needle: &str) -> String {
    let mut seen = Vec::new();
    let mut buffer = vec![0; 4096];
    let find = async {
        loop {
            match pty.read(&mut buffer).await {
                Ok(0) | Err(_) => return,
                Ok(count) => seen.extend_from_slice(&buffer[..count]),
            }

            if String::from_utf8_lossy(&seen).contains(needle) {
                return;
            }
        }
    };

    let _ = tokio::time::timeout(Duration::from_secs(10), find).await;

    String::from_utf8_lossy(&seen).into_owned()
}

#[tokio::test]
async fn a_shell_starts_in_the_given_folder_and_runs_what_is_typed() {
    let dir = tempfile::tempdir().unwrap();
    let (pty, _child) = open_pty(launch(dir.path())).unwrap();

    pty.write_all(b"echo ready-$((6*7)); pwd -P\n")
        .await
        .unwrap();

    let want = dir.path().canonicalize().unwrap();
    let seen = read_until(&pty, want.to_str().unwrap()).await;

    pty.kill_group_now();
    assert!(seen.contains("ready-42"), "{seen}");
    assert!(seen.contains(want.to_str().unwrap()), "{seen}");
}

#[tokio::test]
async fn the_shell_leads_its_own_session_and_group_so_one_signal_reaches_its_jobs() {
    let dir = tempfile::tempdir().unwrap();
    let (pty, _child) = open_pty(launch(dir.path())).unwrap();
    let pid = pty.group as libc::pid_t;

    /* SAFETY: read-only queries about our own child */
    let (session, group) = unsafe { (libc::getsid(pid), libc::getpgid(pid)) };

    pty.kill_group_now();
    assert_eq!((session, group), (pid, pid));
}

#[tokio::test]
async fn a_resize_reaches_the_shell() {
    let dir = tempfile::tempdir().unwrap();
    let (pty, _child) = open_pty(launch(dir.path())).unwrap();

    pty.resize(100, 30).unwrap();
    pty.write_all(b"stty size\n").await.unwrap();

    let seen = read_until(&pty, "30 100").await;

    pty.kill_group_now();
    assert!(seen.contains("30 100"), "{seen}");
}

#[tokio::test]
async fn reading_ends_when_the_shell_exits() {
    let dir = tempfile::tempdir().unwrap();
    let (pty, mut child) = open_pty(launch(dir.path())).unwrap();

    pty.write_all(b"exit 3\n").await.unwrap();

    let mut buffer = vec![0; 4096];
    let ended = tokio::time::timeout(Duration::from_secs(10), async {
        loop {
            match pty.read(&mut buffer).await {
                Ok(0) | Err(_) => return,
                Ok(_) => {}
            }
        }
    })
    .await;
    let status = child.wait().await.unwrap();

    assert!(ended.is_ok(), "read never ended");
    assert_eq!(status.code(), Some(3));
}

#[tokio::test]
async fn an_idle_shell_is_not_busy_and_a_running_command_is() {
    let dir = tempfile::tempdir().unwrap();
    let (pty, _child) = open_pty(launch(dir.path())).unwrap();

    pty.write_all(b"echo up\n").await.unwrap();
    read_until(&pty, "up\r\n").await;

    assert!(!pty.is_busy().unwrap());

    pty.write_all(b"sleep 30\n").await.unwrap();

    let mut busy = false;

    for _ in 0..200 {
        busy = pty.is_busy().unwrap();

        if busy {
            break;
        }

        tokio::time::sleep(Duration::from_millis(50)).await;
    }

    pty.kill_group_now();
    assert!(busy);
}

#[tokio::test]
async fn a_folder_that_is_gone_is_refused_before_anything_starts() {
    let dir = tempfile::tempdir().unwrap();
    let gone = dir.path().join("gone");
    let refused = open_pty(launch(&gone));

    assert!(refused.is_err());
}
