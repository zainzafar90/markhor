use std::net::SocketAddr;
use std::path::Path;

const LISTEN_FILE: &str = "markhor.listen";

/* address only; status trusts it while locked */
pub fn write_listen(data_dir: &Path, addr: SocketAddr) -> Result<(), String> {
    let path = data_dir.join(LISTEN_FILE);

    std::fs::write(&path, addr.to_string())
        .map_err(|error| format!("cannot write {}: {error}", path.display()))
}

pub fn read_listen(data_dir: &Path) -> Option<String> {
    let text = std::fs::read_to_string(data_dir.join(LISTEN_FILE)).ok()?;
    let addr: SocketAddr = text.trim().parse().ok()?;

    Some(addr.to_string())
}

/* a new lock owner drops the last owner's address */
pub fn clear_listen(data_dir: &Path) -> Result<(), String> {
    let path = data_dir.join(LISTEN_FILE);

    match std::fs::remove_file(&path) {
        Err(error) if error.kind() != std::io::ErrorKind::NotFound => {
            Err(format!("cannot clear {}: {error}", path.display()))
        }
        _ => Ok(()),
    }
}
