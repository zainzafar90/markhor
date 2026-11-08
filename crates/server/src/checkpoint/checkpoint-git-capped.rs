/* ported from T3 Code (MIT): apps/server/src/vcs/GitVcsDriverCore.ts */
use tokio::io::AsyncReadExt;

use crate::checkpoint::git::{Deadline, GitEnv};
use crate::git::command::{ToolError, kill_group};

fn step_of<'a>(args: &[&'a str]) -> &'a str {
    let mut rest = args.iter();

    while let Some(arg) = rest.next() {
        if *arg == "-c" {
            rest.next();

            continue;
        }

        if !arg.starts_with('-') {
            return arg;
        }
    }

    "git"
}

impl GitEnv {
    /* stops git past the cap; never holds more */
    pub async fn ok_capped(
        &self,
        args: &[&str],
        cap: usize,
        deadline: Deadline,
    ) -> Result<Vec<u8>, ToolError> {
        let step = step_of(args);
        let left = deadline.left(step)?;
        let mut child = self.spawn(args, false)?;
        let group = child.id();
        let (Some(stdout), Some(mut stderr)) = (child.stdout.take(), child.stderr.take()) else {
            return Err(ToolError::Failed(format!(
                "git {step}: output pipe missing"
            )));
        };
        let errors = tokio::spawn(async move {
            let mut text = String::new();

            stderr.read_to_string(&mut text).await.map(|_| text)
        });
        let mut out = Vec::new();
        let mut limited = stdout.take(cap as u64 + 1);
        let read = tokio::time::timeout(left, limited.read_to_end(&mut out)).await;

        if read.is_err() || out.len() > cap {
            kill_group(group);
        }

        let waited = child.wait().await;

        match read {
            Err(_) => Err(ToolError::Timeout(format!("git {step}"))),
            Ok(Err(error)) => Err(ToolError::Failed(format!("git {step}: {error}"))),
            Ok(Ok(_)) if out.len() > cap => Err(ToolError::Failed(format!(
                "git {step}: output is over {cap} bytes"
            ))),
            Ok(Ok(_)) => {
                let status =
                    waited.map_err(|error| ToolError::Failed(format!("git {step}: {error}")))?;

                if status.success() {
                    return Ok(out);
                }

                let text = match errors.await {
                    Ok(Ok(text)) => text,
                    Ok(Err(error)) => format!("stderr unreadable: {error}"),
                    Err(error) => format!("stderr task failed: {error}"),
                };

                Err(ToolError::Failed(format!("git {step}: {}", text.trim())))
            }
        }
    }
}

#[cfg(test)]
#[path = "checkpoint-git-capped-tests.rs"]
mod tests;
