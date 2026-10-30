use std::os::unix::net::UnixDatagram;
use std::path::Path;

use tempfile::TempDir;

pub struct FakeGroups {
    directory: TempDir,
}

impl FakeGroups {
    pub fn new() -> Self {
        /* unix socket paths cap at 104 bytes */
        let directory = tempfile::Builder::new()
            .prefix("markhor-fakes-")
            .tempdir_in("/tmp")
            .expect("fake group control directory exists");

        Self { directory }
    }

    pub fn path(&self) -> &Path {
        self.directory.path()
    }
}

impl Drop for FakeGroups {
    fn drop(&mut self) {
        let control = UnixDatagram::unbound().expect("fake group control socket opens");

        for entry in std::fs::read_dir(self.path()).expect("fake controls can be read") {
            let path = entry.expect("fake control entry is readable").path();

            match control.send_to(b"stop", path) {
                Ok(sent) => assert_eq!(sent, 4, "fake stop is delivered completely"),
                Err(error)
                    if matches!(
                        error.kind(),
                        std::io::ErrorKind::NotFound | std::io::ErrorKind::ConnectionRefused
                    ) => {}
                Err(error) => panic!("cannot stop fake process group: {error}"),
            }
        }
    }
}
