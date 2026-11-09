use std::ffi::CString;
use std::io;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};

#[path = "run-cgroup-namespace.rs"]
mod namespace_id;

pub use namespace_id::{namespace, namespace_of, use_data_dir};

const PREFIX: &str = "markhor-run-";
const CGROUP_ROOT: &str = "/sys/fs/cgroup";

/* a delegated cgroup that holds one run's processes */
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunCgroup {
    dir: PathBuf,
}

/* the service's own cgroup; none off Linux or without v2 */
pub fn own_base() -> Option<PathBuf> {
    if !cfg!(target_os = "linux") {
        return None;
    }

    let table = std::fs::read_to_string("/proc/self/cgroup").ok()?;

    base_from_table(&table, Path::new(CGROUP_ROOT))
}

/* v2 only: the single "0::" line */
fn base_from_table(table: &str, root: &Path) -> Option<PathBuf> {
    let path = table.lines().find_map(|line| line.strip_prefix("0::"))?;

    Some(root.join(path.trim_start_matches('/')))
}

fn writable(path: &Path) -> bool {
    CString::new(path.as_os_str().as_bytes())
        /* SAFETY: a live NUL-terminated path */
        .is_ok_and(|path| unsafe { libc::access(path.as_ptr(), libc::W_OK) } == 0)
}

impl RunCgroup {
    /* no mkdir: the path only */
    pub fn named(base: &Path, run_id: &str) -> Self {
        Self {
            dir: base.join(format!("{}{run_id}", lease_prefix())),
        }
    }

    /* none unless this process may move a child in */
    pub fn create_in(base: &Path, run_id: &str) -> Option<Self> {
        let lease = Self::named(base, run_id);

        if !writable(&base.join("cgroup.procs")) || !writable(base) {
            return None;
        }

        match std::fs::create_dir(&lease.dir) {
            Ok(()) => Some(lease),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => Some(lease),
            Err(error) => {
                tracing::debug!(%error, "run cgroup not created");

                None
            }
        }
    }

    pub fn create(run_id: &str) -> Option<Self> {
        Self::create_in(&own_base()?, run_id)
    }

    /* for pre_exec: only async-signal-safe calls */
    pub fn joiner(&self) -> io::Result<impl Fn() -> io::Result<()> + Send + Sync + use<>> {
        let procs = CString::new(self.dir.join("cgroup.procs").as_os_str().as_bytes())
            .map_err(|_| io::Error::from(io::ErrorKind::InvalidInput))?;

        Ok(move || join_self(&procs))
    }

    pub fn populated(&self) -> io::Result<bool> {
        let events = match std::fs::read_to_string(self.dir.join("cgroup.events")) {
            Ok(events) => events,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(false),
            Err(error) => return Err(error),
        };

        Ok(events.lines().any(|line| line == "populated 1"))
    }

    /* the kernel kills every member, descendants included */
    pub fn kill(&self) -> io::Result<()> {
        std::fs::write(self.dir.join("cgroup.kill"), "1")
    }

    /* fails while members remain; boot's sweep retries */
    pub fn remove(&self) -> io::Result<()> {
        std::fs::remove_dir(&self.dir)
    }
}

fn join_self(procs: &CString) -> io::Result<()> {
    /* SAFETY: open, write and close are async-signal-safe */
    unsafe {
        let fd = libc::open(procs.as_ptr(), libc::O_WRONLY | libc::O_CLOEXEC);

        if fd < 0 {
            return Err(io::Error::last_os_error());
        }

        let written = libc::write(fd, c"0".as_ptr().cast(), 1);
        let error = io::Error::last_os_error();

        libc::close(fd);

        match written == 1 {
            true => Ok(()),
            false => Err(error),
        }
    }
}

fn lease_prefix() -> String {
    format!("{PREFIX}{}-", namespace())
}

/* boot: this data folder's leases left by a dead server */
pub fn sweep_leases(base: &Path) -> io::Result<usize> {
    let prefix = lease_prefix();
    let mut killed = 0;

    for entry in std::fs::read_dir(base)? {
        let entry = entry?;

        if !entry.file_name().to_string_lossy().starts_with(&prefix) {
            continue;
        }

        let lease = RunCgroup { dir: entry.path() };

        if lease.populated()? {
            lease.kill()?;

            killed += 1;
        }

        /* may fail until the kernel finishes killing */
        if let Err(error) = lease.remove() {
            tracing::debug!(%error, "run cgroup kept for the next sweep");
        }
    }

    Ok(killed)
}

#[cfg(test)]
#[path = "run-cgroup-tests.rs"]
mod tests;
