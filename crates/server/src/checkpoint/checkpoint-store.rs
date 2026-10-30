use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use markhor_contract::ids::{ConversationId, ProjectId};

const CONFIG: &str = "[core]
\trepositoryformatversion = 0
\tbare = true
\tautocrlf = false
\tfsmonitor = false
\tsplitIndex = false
\tlogAllRefUpdates = false
[index]
\tversion = 4
\tskipHash = true
[gc]
\tauto = 0
";

/* always last, so a user's un-ignore cannot win */
const WORKTREES_EXCLUDE: &str = ".markhor-worktrees/\n";

/* one bare store per project; reads the checkout's objects as an alternate */
#[derive(Debug, Clone)]
pub struct ProjectStore {
    dir: PathBuf,
}

impl ProjectStore {
    pub fn new(root: &Path, project_id: ProjectId) -> Self {
        Self {
            dir: root.join(project_id.to_string()),
        }
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    pub fn index_of(&self, chat: ConversationId) -> PathBuf {
        self.dir.join("index").join(chat.to_string())
    }

    pub fn live_root(&self) -> PathBuf {
        self.dir.join("live")
    }

    pub fn live_dir(&self, chat: ConversationId) -> PathBuf {
        self.live_root().join(chat.to_string())
    }

    /* no process: a bare repo is a few files */
    pub fn prepare(&self, objects: &Path, user_exclude: &Path) -> io::Result<()> {
        for sub in [
            "objects/info",
            "objects/pack",
            "refs/heads",
            "info",
            "index",
            "tmp",
        ] {
            fs::create_dir_all(self.dir.join(sub))?;
        }

        write_if_changed(&self.dir.join("HEAD"), "ref: refs/heads/main\n")?;
        write_if_changed(&self.dir.join("config"), CONFIG)?;
        write_if_changed(
            &self.dir.join("objects/info/alternates"),
            &format!("{}\n", objects.display()),
        )?;

        let user = fs::read_to_string(user_exclude).unwrap_or_default();
        let exclude = format!("{user}\n{WORKTREES_EXCLUDE}");

        write_if_changed(&self.dir.join("info/exclude"), &exclude)
    }

    /* the store's bytes on disk, objects and indexes alike */
    pub fn size(&self) -> u64 {
        tree_size(&self.dir)
    }
}

/* a crash mid-write leaves the old file, never half of one */
fn write_if_changed(path: &Path, content: &str) -> io::Result<()> {
    if fs::read_to_string(path).is_ok_and(|current| current == content) {
        return Ok(());
    }

    let temp = path.with_extension("part");

    fs::write(&temp, content)?;
    fs::rename(&temp, path)
}

pub fn tree_size(dir: &Path) -> u64 {
    let Ok(entries) = fs::read_dir(dir) else {
        return 0;
    };

    entries
        .flatten()
        .map(|entry| match entry.metadata() {
            Ok(meta) if meta.is_dir() => tree_size(&entry.path()),
            Ok(meta) => meta.len(),
            Err(_) => 0,
        })
        .sum()
}

/* boot: scratch files and stale index locks from a crash */
pub fn sweep_leftovers(root: &Path) {
    let Ok(projects) = fs::read_dir(root) else {
        return;
    };

    for project in projects.flatten() {
        let dir = project.path();

        if let Err(error) = fs::remove_dir_all(dir.join("live"))
            && error.kind() != io::ErrorKind::NotFound
        {
            tracing::warn!(path = %dir.display(), %error, "scratch snapshots not removed");
        }

        remove_children(&dir.join("tmp"), |_| true);
        remove_children(&dir.join("objects"), |name| name.starts_with("tmp_obj_"));
        remove_children(&dir.join("index"), |name| name.ends_with(".lock"));
    }
}

fn remove_children(dir: &Path, doomed: impl Fn(&str) -> bool) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };

    for entry in entries.flatten() {
        let name = entry.file_name();

        if !doomed(&name.to_string_lossy()) {
            continue;
        }

        if let Err(error) = fs::remove_file(entry.path()) {
            tracing::warn!(path = %entry.path().display(), %error, "checkpoint leftover not removed");
        }
    }
}
