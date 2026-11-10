use std::ffi::OsStr;
use std::process::Stdio;
use std::time::Duration;

use tokio::process::Command;

use super::error::SecretError;
use super::reference::{is_reference, is_valid};

pub const READ_TIMEOUT: Duration = Duration::from_secs(45);

/* no shell; the reference is one argv entry */
pub async fn read_reference(
    program: &OsStr,
    name: &str,
    reference: &str,
    timeout: Duration,
) -> Result<String, SecretError> {
    let name = name.to_owned();

    if !is_valid(reference) {
        return Err(SecretError::BadReference { name });
    }

    /* --cache=false skips the daemon, which hangs headless */
    let child = Command::new(program)
        .args(["--cache=false", "read", "--no-newline", reference])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .spawn()
        .map_err(|error| match error.kind() {
            std::io::ErrorKind::NotFound => SecretError::NotInstalled { name: name.clone() },
            kind => SecretError::Spawn {
                name: name.clone(),
                kind: kind.to_string(),
            },
        })?;
    let output = tokio::time::timeout(timeout, child.wait_with_output())
        .await
        .map_err(|_| SecretError::TimedOut {
            name: name.clone(),
            waited: timeout,
        })?
        .map_err(|error| SecretError::Spawn {
            name: name.clone(),
            kind: error.kind().to_string(),
        })?;

    if !output.status.success() {
        let code = output
            .status
            .code()
            .map_or("a signal".to_owned(), |c| c.to_string());

        return Err(SecretError::Refused { name, code });
    }

    match String::from_utf8(output.stdout) {
        Ok(value) if !value.trim().is_empty() => Ok(value),
        _ => Err(SecretError::Unusable { name }),
    }
}

/* only op:// values change; the first failure stops the run */
pub async fn resolve_env(
    program: &OsStr,
    env: Vec<(String, String)>,
    timeout: Duration,
) -> Result<Vec<(String, String)>, SecretError> {
    let mut resolved = Vec::with_capacity(env.len());

    for (name, value) in env {
        let value = if is_reference(&value) {
            read_reference(program, &name, &value, timeout).await?
        } else {
            value
        };

        resolved.push((name, value));
    }

    Ok(resolved)
}
