use std::io;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use crate::files::write_fd::Dir;
use crate::files::write_path::locate_in;
use crate::op_error::OpError;

pub fn copy_files(from: &Path, to: &Path, files: &[String]) -> Result<(), OpError> {
    let source = Dir::open_pinned(from).map_err(copy_error)?;
    let target = Dir::open_pinned(to).map_err(copy_error)?;

    for name in files {
        copy_file(&source, &target, name).map_err(copy_error)?;
    }

    Ok(())
}

fn copy_file(source: &Dir, target: &Dir, name: &str) -> io::Result<()> {
    let source = locate_in(source, name, false)?;
    let mut input = source.dir.open_read(&source.name)?;
    let metadata = input.metadata()?;

    if !metadata.is_file() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "not a plain file",
        ));
    }

    let target = locate_in(target, name, true)?;
    let mut output = target
        .dir
        .create_new(&target.name, metadata.permissions().mode() & 0o777)?;
    let copied = io::copy(&mut input, &mut output)
        .and_then(|_| output.set_permissions(metadata.permissions()))
        .and_then(|_| output.sync_all())
        .and_then(|_| target.dir.sync());

    if copied.is_err() {
        let _ = target.dir.unlink(&target.name, false);
    }

    copied
}

fn copy_error(error: io::Error) -> OpError {
    OpError::Persistence(format!("worktree file transfer failed: {error}"))
}
