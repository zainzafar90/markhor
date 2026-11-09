use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::{Duration, Instant};

use tokio::io::AsyncWriteExt;
use tokio::process::Child;

use crate::checkpoint::git_command::isolated;
use crate::git::command::ToolError;
use crate::git::wait::wait_bounded;

/* the private store, aimed at the user's files */
#[derive(Debug, Clone)]
pub struct GitEnv {
    pub git_dir: PathBuf,
    pub work_tree: PathBuf,
    pub index: PathBuf,
    /* where new objects go; none: the store's own */
    pub objects: Option<PathBuf>,
}

/* one budget shared across capture steps */
#[derive(Debug, Clone, Copy)]
pub struct Deadline(Instant);

impl Deadline {
    pub fn after(budget: Duration) -> Self {
        Self(Instant::now() + budget)
    }

    pub fn left(self, step: &str) -> Result<Duration, ToolError> {
        let left = self.0.saturating_duration_since(Instant::now());

        if left.is_zero() {
            return Err(ToolError::Timeout(step.to_owned()));
        }

        Ok(left)
    }
}

#[derive(Debug)]
pub struct GitOut {
    pub success: bool,
    pub stdout: Vec<u8>,
    pub stderr: String,
}

impl GitEnv {
    pub fn new(git_dir: &Path, work_tree: &Path, index: &Path) -> Self {
        Self {
            git_dir: git_dir.to_path_buf(),
            work_tree: work_tree.to_path_buf(),
            index: index.to_path_buf(),
            objects: None,
        }
    }

    /* new objects here; store's readable through alternates */
    pub fn with_objects(mut self, objects: PathBuf) -> Self {
        self.objects = Some(objects);

        self
    }

    /* reads only the store; no work tree involved */
    pub fn bare(store: &Path) -> Self {
        Self::new(store, store, &store.join("index/none"))
    }

    fn object_directory(&self) -> PathBuf {
        self.objects
            .clone()
            .unwrap_or_else(|| self.git_dir.join("objects"))
    }

    /* aimed at store and user's files; stdout piped */
    pub fn spawn(&self, args: &[&str], piped_stdin: bool) -> Result<Child, ToolError> {
        self.spawn_with(args, &[], piped_stdin)
    }

    /* raw names follow args as exact bytes */
    pub fn spawn_with(
        &self,
        args: &[&str],
        raw: &[Vec<u8>],
        piped_stdin: bool,
    ) -> Result<Child, ToolError> {
        let step = args.first().copied().unwrap_or("git");
        let mut git = isolated(&self.work_tree, args);

        git.args(raw.iter().map(|name| OsStr::from_bytes(name)));

        git.env("GIT_DIR", &self.git_dir)
            .env("GIT_WORK_TREE", &self.work_tree)
            .env("GIT_OBJECT_DIRECTORY", self.object_directory())
            .env("GIT_INDEX_FILE", &self.index);

        if piped_stdin {
            git.stdin(Stdio::piped());
        }

        git.spawn()
            .map_err(|error| ToolError::Failed(format!("cannot start git {step}: {error}")))
    }

    /* output even on nonzero exit; caller decides */
    pub async fn run(
        &self,
        args: &[&str],
        input: Option<Vec<u8>>,
        deadline: Deadline,
    ) -> Result<GitOut, ToolError> {
        self.run_raw(args, &[], input, deadline).await
    }

    /* raw names follow args as exact bytes */
    pub async fn run_raw(
        &self,
        args: &[&str],
        raw: &[Vec<u8>],
        input: Option<Vec<u8>>,
        deadline: Deadline,
    ) -> Result<GitOut, ToolError> {
        let step = args.first().copied().unwrap_or("git");
        let left = deadline.left(step)?;
        let mut child = self.spawn_with(args, raw, input.is_some())?;

        if let (Some(bytes), Some(mut stdin)) = (input, child.stdin.take()) {
            tokio::spawn(async move { stdin.write_all(&bytes).await });
        }

        let output = wait_bounded(child, left, &format!("git {step}")).await?;

        Ok(GitOut {
            success: output.status.success(),
            stdout: output.stdout,
            stderr: String::from_utf8_lossy(&output.stderr).trim().to_owned(),
        })
    }

    /* stdout, or Failed with git's own words */
    pub async fn ok(
        &self,
        args: &[&str],
        input: Option<Vec<u8>>,
        deadline: Deadline,
    ) -> Result<Vec<u8>, ToolError> {
        self.ok_raw(args, &[], input, deadline).await
    }

    pub async fn ok_raw(
        &self,
        args: &[&str],
        raw: &[Vec<u8>],
        input: Option<Vec<u8>>,
        deadline: Deadline,
    ) -> Result<Vec<u8>, ToolError> {
        let out = self.run_raw(args, raw, input, deadline).await?;

        if !out.success {
            let step = args.first().copied().unwrap_or("git");

            return Err(ToolError::Failed(format!("git {step}: {}", out.stderr)));
        }

        Ok(out.stdout)
    }
}
