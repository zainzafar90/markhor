use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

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

pub fn install_fake_gh(root: &Path) -> FakeGh {
    let bin = root.join("fakebin");
    let state = root.join("fakegh");

    std::fs::create_dir_all(&bin).unwrap();
    std::fs::create_dir_all(&state).unwrap();

    for (name, source) in [
        ("gh", include_str!("fake-gh.sh")),
        ("gh-write", include_str!("fake-gh-write.sh")),
        ("git", include_str!("fake-git.sh")),
    ] {
        let script = bin.join(name);

        std::fs::write(&script, source).unwrap();
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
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
