use tokio::io::AsyncReadExt;

use crate::checkpoint::git::{Deadline, GitEnv};
use crate::checkpoint::untracked::{MAX_FILES, Unit};
use crate::git::command::{ToolError, kill_group};

/* the folder-level listing; past this, no untracked file is saved */
const TOP_LISTING_CAP: usize = 50_000;
/* every folder together; past this, the rest are skipped whole */
const FOLDER_LISTING_CAP: usize = 3 * MAX_FILES;
const CHUNK: usize = 64 * 1024;
const UNTRACKED: [&str; 4] = ["ls-files", "-o", "--exclude-standard", "-z"];

pub enum Listed {
    Entries(Vec<Vec<u8>>),
    TooMany,
}

/* git's output as it arrives; git is stopped once past the cap */
pub async fn list_capped(
    env: &GitEnv,
    args: &[&str],
    cap: usize,
    deadline: Deadline,
) -> Result<Listed, ToolError> {
    let step = args
        .iter()
        .find(|arg| !arg.starts_with('-'))
        .copied()
        .unwrap_or("git");
    let left = deadline.left(step)?;
    let mut child = env.spawn(args, false)?;
    let group = child.id();
    let Some(mut stdout) = child.stdout.take() else {
        return Err(ToolError::Failed(format!("git {step} has no output pipe")));
    };
    let read = tokio::time::timeout(left, async {
        let mut bytes = Vec::new();
        let mut chunk = vec![0_u8; CHUNK];

        loop {
            let got = stdout.read(&mut chunk).await?;

            if got == 0 {
                return Ok::<_, std::io::Error>(Some(bytes));
            }

            bytes.extend_from_slice(&chunk[..got]);

            if bytes.iter().filter(|byte| **byte == 0).count() > cap {
                return Ok(None);
            }
        }
    })
    .await;

    /* a finished git needs no kill; a cut-off or late one does */
    if !matches!(read, Ok(Ok(Some(_)))) {
        kill_group(group);
    }

    let waited = child.wait().await;

    match read {
        Err(_) => Err(ToolError::Timeout(format!("git {step}"))),
        Ok(Err(error)) => Err(ToolError::Failed(format!("git {step}: {error}"))),
        Ok(Ok(None)) => Ok(Listed::TooMany),
        Ok(Ok(Some(bytes))) if waited.is_ok_and(|status| status.success()) => {
            Ok(Listed::Entries(split(&bytes)))
        }
        Ok(Ok(Some(_))) => Err(ToolError::Failed(format!("git {step} failed"))),
    }
}

fn split(bytes: &[u8]) -> Vec<Vec<u8>> {
    bytes
        .split(|byte| *byte == 0)
        .filter(|path| !path.is_empty())
        .map(<[u8]>::to_vec)
        .collect()
}

/* untracked units: loose files, and each wholly untracked folder listed */
pub async fn gather(env: &GitEnv, deadline: Deadline) -> Result<Vec<Unit>, ToolError> {
    let mut top_args = UNTRACKED.to_vec();

    top_args.extend(["--directory", "--no-empty-directory"]);

    let Listed::Entries(entries) = list_capped(env, &top_args, TOP_LISTING_CAP, deadline).await?
    else {
        return Ok(vec![everything_skipped()]);
    };
    let mut units = Vec::new();
    let mut listed = 0;

    for entry in entries {
        if !entry.ends_with(b"/") {
            units.push(Unit::File(entry));
            continue;
        }

        let files = match folder_files(env, &entry, MAX_FILES, deadline).await? {
            Listed::Entries(files) if listed + files.len() <= FOLDER_LISTING_CAP => {
                listed += files.len();
                Some(files)
            }
            _ => None,
        };

        units.push(Unit::Dir { path: entry, files });
    }

    Ok(units)
}

async fn folder_files(
    env: &GitEnv,
    folder: &[u8],
    cap: usize,
    deadline: Deadline,
) -> Result<Listed, ToolError> {
    let name = String::from_utf8_lossy(folder).into_owned();
    let mut args = vec!["--literal-pathspecs"];

    args.extend(UNTRACKED);
    args.extend(["--", &name]);

    list_capped(env, &args, cap, deadline).await
}

/* the listing itself was too big to read */
fn everything_skipped() -> Unit {
    Unit::Dir {
        path: b"(all untracked files)/".to_vec(),
        files: None,
    }
}
