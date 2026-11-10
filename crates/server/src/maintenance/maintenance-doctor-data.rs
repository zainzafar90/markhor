use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use crate::access::token::TOKEN_FILE;
use crate::maintenance::disk::free_bytes;
use crate::maintenance::doctor_check::Check;
use crate::maintenance::doctor_reclaim::reclaim_check;
use crate::maintenance::status::{StatusReport, read_status};
use crate::maintenance::status_text::format_bytes;
use crate::store::schema::SCHEMA_VERSION;

const GIB: u64 = 1024 * 1024 * 1024;
const OTHERS: u32 = 0o077;

pub fn data_checks(dir: &Path) -> Vec<Check> {
    let folder = folder_check(dir);

    if !dir.is_dir() {
        return vec![folder];
    }

    let mut checks = vec![folder, token_check(dir)];

    match read_status(dir) {
        Ok(report) => {
            checks.push(schema_check(report.schema_version));
            checks.push(server_check(&report));
        }
        Err(error) => checks.push(Check::fail(
            "store",
            error,
            "restore a backup with markhor restore",
        )),
    }

    checks.extend(reclaim_check(dir));
    checks.push(disk_check(dir));

    checks
}

fn mode_of(path: &Path) -> Result<u32, String> {
    fs::metadata(path)
        .map(|meta| meta.permissions().mode())
        .map_err(|error| format!("cannot read {}: {error}", path.display()))
}

fn folder_check(dir: &Path) -> Check {
    match fs::metadata(dir) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Check::warn(
            "data folder",
            format!("{} does not exist yet", dir.display()),
            "it is created the first time markhor serve runs",
        ),
        Err(error) => Check::fail(
            "data folder",
            format!("cannot read {}: {error}", dir.display()),
            "check the folder owner and permissions",
        ),
        Ok(meta) if !meta.is_dir() => Check::fail(
            "data folder",
            format!("{} is not a folder", dir.display()),
            "pass --data-dir with a folder",
        ),
        Ok(meta) if meta.permissions().mode() & OTHERS != 0 => Check::warn(
            "data folder",
            format!("{} can be opened by other users", dir.display()),
            format!("chmod 700 {}", dir.display()),
        ),
        Ok(_) => Check::pass("data folder", dir.display().to_string()),
    }
}

/* the file itself is never opened */
fn token_check(dir: &Path) -> Check {
    let path = dir.join(TOKEN_FILE);

    match mode_of(&path) {
        Err(_) if !path.exists() => Check::warn(
            "token file",
            "not created yet",
            "it is created the first time markhor serve runs",
        ),
        Err(error) => Check::fail("token file", error, "check the folder permissions"),
        Ok(mode) if mode & OTHERS != 0 => Check::fail(
            "token file",
            format!("readable by other users (mode {:o})", mode & 0o777),
            format!("chmod 600 {}", path.display()),
        ),
        Ok(mode) => Check::pass(
            "token file",
            format!("owner only (mode {:o})", mode & 0o777),
        ),
    }
}

pub fn schema_check(found: Option<i64>) -> Check {
    match found {
        None => Check::warn(
            "schema",
            "no database yet",
            "it is created the first time markhor serve runs",
        ),
        Some(found) if found == SCHEMA_VERSION => {
            Check::pass("schema", format!("v{found} matches this binary"))
        }
        Some(found) if found < SCHEMA_VERSION => Check::warn(
            "schema",
            format!("v{found}, this binary is v{SCHEMA_VERSION}"),
            "it upgrades itself the next time the server starts",
        ),
        Some(found) => Check::fail(
            "schema",
            format!("v{found} is newer than this binary (v{SCHEMA_VERSION})"),
            "update markhor before starting the server",
        ),
    }
}

fn server_check(report: &StatusReport) -> Check {
    match (&report.running, &report.listening) {
        (true, Some(addr)) => Check::pass("server", format!("running on {addr}")),
        (true, None) => Check::pass("server", "running"),
        (false, _) => Check::warn(
            "server",
            "not running",
            "markhor service start, or markhor serve",
        ),
    }
}

pub fn disk_level(free: u64) -> Check {
    let message = format!("{} free", format_bytes(free));

    match free {
        f if f < GIB => Check::fail("free disk", message, "free some space before running"),
        f if f < 5 * GIB => Check::warn("free disk", message, "free some space soon"),
        _ => Check::pass("free disk", message),
    }
}

fn disk_check(dir: &Path) -> Check {
    match free_bytes(dir) {
        Ok(free) => disk_level(free),
        Err(error) => Check::warn("free disk", error, "check the disk is mounted"),
    }
}
