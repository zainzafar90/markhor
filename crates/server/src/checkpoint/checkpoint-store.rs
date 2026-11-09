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

/* info/attributes outranks every user attribute file */
const RAW_ATTRIBUTES: &str = "* -text -filter -ident -working-tree-encoding\n";

/* marks indexes built with raw-byte hashing */
const RAW_INDEX_MARK: &str = "info/raw-index";

/* always last, so a user's un-ignore cannot win */
const WORKTREES_EXCLUDE: &str = ".markhor-worktrees/\n";

/* bare store per project; checkout objects as alternate */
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

    /* no process: bare repo is a few files */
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

        let user = read_user_exclude(user_exclude)?;
        let exclude = format!("{user}\n{WORKTREES_EXCLUDE}");

        write_if_changed(&self.dir.join("info/attributes"), RAW_ATTRIBUTES)?;
        self.drop_unmarked_indexes()?;
        write_if_changed(&self.dir.join("info/exclude"), &exclude)
    }

    pub fn has_raw_mark(&self) -> bool {
        self.dir.join(RAW_INDEX_MARK).exists()
    }

    /* older indexes keep normalized blobs for unchanged files */
    pub fn drop_unmarked_indexes(&self) -> io::Result<()> {
        let mark = self.dir.join(RAW_INDEX_MARK);

        if mark.exists() {
            return Ok(());
        }

        fs::create_dir_all(self.dir.join("index"))?;
        fs::create_dir_all(self.dir.join("info"))?;

        for entry in fs::read_dir(self.dir.join("index"))? {
            fs::remove_file(entry?.path())?;
        }

        fs::write(mark, "1\n")
    }

    pub fn size(&self) -> u64 {
        tree_size(&self.dir)
    }
}

fn read_user_exclude(path: &Path) -> io::Result<String> {
    match fs::read_to_string(path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(String::new()),
        other => other,
    }
}

/* crash mid-write leaves old file, never half */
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

/* boot: crash-left scratch files and stale index locks */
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
