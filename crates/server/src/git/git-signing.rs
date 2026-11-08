use std::path::Path;

use markhor_contract::reply::ErrorCode;

use crate::git::command::{PUBLISH_STEP, READ_STEP, Tool, run, run_command};
use crate::op_error::OpError;
use crate::process::group_run::group_command;

async fn config(dir: &Path, key: &str) -> Result<Option<String>, OpError> {
    let output = run(Tool::Git, dir, &["config", "--get", key], READ_STEP).await?;
    let value = output.stdout.trim();

    Ok((output.success && !value.is_empty()).then(|| value.to_owned()))
}

/* ssh and x509 signing not probed */
async fn signs_with_gpg(dir: &Path) -> Result<bool, OpError> {
    let on = config(dir, "commit.gpgsign").await?;

    if !on.is_some_and(|value| matches!(value.to_lowercase().as_str(), "true" | "yes" | "on" | "1"))
    {
        return Ok(false);
    }

    let format = config(dir, "gpg.format").await?;

    Ok(format.is_none_or(|format| format == "openpgp"))
}

/* a passphrase prompt would hang commit */
pub async fn require_signable(dir: &Path) -> Result<(), OpError> {
    if !signs_with_gpg(dir).await? {
        return Ok(());
    }

    let program = config(dir, "gpg.program")
        .await?
        .unwrap_or_else(|| "gpg".to_owned());
    let mut probe = group_command(&program);

    /* gui pinentry may ask; tty pinentry fails */
    probe.args(["--batch", "--no-tty"]);

    if let Some(key) = config(dir, "user.signingkey").await? {
        probe.args(["-u", &key]);
    }

    probe.arg("--clearsign").current_dir(dir);

    let signed = run_command(Tool::Git, probe, "commit signing check", PUBLISH_STEP).await;

    if signed.is_ok_and(|output| output.status.success()) {
        return Ok(());
    }

    Err(OpError::rejected(
        ErrorCode::GitFailed,
        "commit signing is on but the key could not sign here; unlock it, then retry",
    ))
}

#[cfg(test)]
#[path = "git-signing-tests.rs"]
mod tests;
