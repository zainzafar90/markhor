use std::ffi::OsStr;
use std::io;
use std::os::unix::ffi::OsStrExt;

use crate::checkpoint::restore_tree::Entry;
use crate::files::write_path::Located;
use crate::files::write_safe::{Access, Purpose, Staged};

/* the shared safe write: scratch beside the target, then one rename */
pub fn place(target: &Located, content: &[u8], entry: &Entry) -> io::Result<()> {
    let staged = if entry.mode == "120000" {
        Staged::symlink(target, OsStr::from_bytes(content), Purpose::Restore)?
    } else {
        let access = Access {
            exact: entry.access_mode,
            created: created_mode(entry),
        };

        Staged::file(target, content, Purpose::Restore, access)?
    };

    staged.commit()
}

fn created_mode(entry: &Entry) -> u32 {
    if entry.mode == "100755" { 0o777 } else { 0o666 }
}
