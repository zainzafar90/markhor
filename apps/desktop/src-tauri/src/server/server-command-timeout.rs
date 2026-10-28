use std::io::Read;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

const POLL: Duration = Duration::from_millis(20);

/* a stuck child must not hold the caller */
pub fn stdout_within(command: &mut Command, limit: Duration) -> Result<Vec<u8>, String> {
    let mut child = command
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|error| format!("cannot run the command: {error}"))?;
    let started = Instant::now();

    loop {
        match child.try_wait() {
            Ok(Some(status)) if status.success() => break,
            Ok(Some(status)) => return Err(format!("the command failed: {status}")),
            Ok(None) if started.elapsed() < limit => std::thread::sleep(POLL),
            Ok(None) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(format!("the command took longer than {limit:?}"));
            }
            Err(error) => return Err(format!("cannot wait for the command: {error}")),
        }
    }

    let mut out = Vec::new();

    if let Some(mut pipe) = child.stdout.take() {
        pipe.read_to_end(&mut out)
            .map_err(|error| format!("cannot read the command output: {error}"))?;
    }

    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stuck_command_is_killed_at_the_limit() {
        let started = Instant::now();
        let result = stdout_within(
            Command::new("/bin/sleep").arg("5"),
            Duration::from_millis(100),
        );

        assert!(result.is_err());
        assert!(started.elapsed() < Duration::from_secs(2));
    }

    #[test]
    fn a_quick_command_returns_its_output() {
        let out = stdout_within(Command::new("/bin/echo").arg("hi"), Duration::from_secs(5));

        assert_eq!(out, Ok(b"hi\n".to_vec()));
    }
}
