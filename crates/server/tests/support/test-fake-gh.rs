use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock, PoisonError};

pub struct FakeGh {
    pub state: PathBuf,
    pub path: PathBuf,
}

impl FakeGh {
    pub fn calls(&self) -> String {
        std::fs::read_to_string(self.state.join("calls.log")).unwrap_or_default()
    }

    pub fn body(&self) -> String {
        std::fs::read_to_string(self.state.join("last-body.txt")).unwrap_or_default()
    }

    pub fn set_pr(&self, json: &str) {
        std::fs::write(self.state.join("pr.json"), json).unwrap();
    }
}

const SCRIPTS: [(&str, &str); 3] = [
    ("gh", include_str!("fake-gh.sh")),
    ("gh-write", include_str!("fake-gh-write.sh")),
    ("git", include_str!("fake-git.sh")),
];

/* macOS vets each new executable once, one at a time */
fn shared_scripts() -> std::io::Result<&'static Path> {
    static DIR: OnceLock<PathBuf> = OnceLock::new();
    static BUSY: Mutex<()> = Mutex::new(());

    let _turn = BUSY.lock().unwrap_or_else(PoisonError::into_inner);

    if let Some(dir) = DIR.get() {
        return Ok(dir);
    }

    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("fake-gh-bin");

    std::fs::create_dir_all(&dir)?;

    for (name, source) in SCRIPTS {
        publish(&dir.join(name), source)?;
    }

    Ok(DIR.get_or_init(|| dir))
}

/* rewritten only on change, so the vetting is kept */
fn publish(script: &Path, source: &str) -> std::io::Result<()> {
    if std::fs::read_to_string(script).is_ok_and(|have| have == source) {
        return Ok(());
    }

    let staged = script.with_extension(format!("{}.new", std::process::id()));

    std::fs::write(&staged, source)?;
    std::fs::set_permissions(&staged, std::fs::Permissions::from_mode(0o755))?;
    std::fs::rename(&staged, script)
}

/* per-world links keep one world's bin removable */
pub fn install_fake_gh(root: &Path) -> FakeGh {
    let bin = root.join("fakebin");
    let state = root.join("fakegh");
    let shared = shared_scripts().unwrap();

    std::fs::create_dir_all(&bin).unwrap();
    std::fs::create_dir_all(&state).unwrap();

    for (name, _) in SCRIPTS {
        std::os::unix::fs::symlink(shared.join(name), bin.join(name)).unwrap();
    }
    std::fs::write(
        state.join("fetch-remote"),
        root.join("remote.git").to_str().unwrap(),
    )
    .unwrap();

    FakeGh {
        state,
        path: PathBuf::from(format!("{}:/usr/bin:/bin", bin.display())),
    }
}
