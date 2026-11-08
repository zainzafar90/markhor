use std::fmt;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::access::device_token::device_id_of;
use crate::access::pair_url::parse_pair_host;
use crate::access::private_file::{lock_private, read_private_json, write_private_json};

const PEERS_FILE: &str = "peers.json";
const NAME_MAX: usize = 32;

/* peer minted this token for this hub */
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Peer {
    pub name: String,
    pub url: String,
    pub token: String,
}

impl fmt::Debug for Peer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Peer({} at {}, token redacted)", self.name, self.url)
    }
}

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct PeerFile {
    peers: Vec<Peer>,
}

/* no file means no peers */
pub fn load_peers(data_dir: &Path) -> Result<Vec<Peer>, String> {
    Ok(read_private_json::<PeerFile>(&peers_path(data_dir))?
        .unwrap_or_default()
        .peers)
}

pub fn find_peer(data_dir: &Path, name: &str) -> Result<Option<Peer>, String> {
    Ok(load_peers(data_dir)?
        .into_iter()
        .find(|peer| peer.name == name))
}

/* same name replaces the old entry */
pub fn add_peer(data_dir: &Path, name: &str, url: &str, token: &str) -> Result<Peer, String> {
    let peer = Peer {
        name: peer_name(name)?,
        url: peer_url(url)?,
        token: peer_token(token)?,
    };

    change(data_dir, |file| {
        file.peers.retain(|existing| existing.name != peer.name);
        file.peers.push(peer.clone());
    })?;

    Ok(peer)
}

pub fn remove_peer(data_dir: &Path, name: &str) -> Result<bool, String> {
    change(data_dir, |file| {
        let before = file.peers.len();

        file.peers.retain(|peer| peer.name != name);

        file.peers.len() < before
    })
}

/* lands in a URL path: lowercase, digits, dashes */
pub fn peer_name(text: &str) -> Result<String, String> {
    let allowed = |byte: u8| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-';
    let valid = !text.is_empty()
        && text.len() <= NAME_MAX
        && !text.starts_with('-')
        && text.bytes().all(allowed);

    if !valid {
        return Err(format!(
            "peer name {text:?} must be 1 to {NAME_MAX} of a-z, 0-9 and -"
        ));
    }

    Ok(text.to_owned())
}

/* http rides the tailnet; https for HTTPS-only peers */
pub fn peer_url(text: &str) -> Result<String, String> {
    let text = text.trim();
    let (scheme, rest) = ["http", "https"]
        .iter()
        .find_map(|scheme| {
            let rest = text.strip_prefix(&format!("{scheme}://"))?;

            Some((*scheme, rest.strip_suffix('/').unwrap_or(rest)))
        })
        .ok_or_else(|| format!("peer url {text} must look like http://mac.tailnet.ts.net:7420"))?;

    parse_pair_host(rest).map(|host| format!("{scheme}://{host}"))
}

/* shape `markhor device add` prints; else stray output */
fn peer_token(text: &str) -> Result<String, String> {
    let token = text.trim();

    if device_id_of(token).is_none() {
        return Err("the peer token is not a token from `markhor device add`".to_owned());
    }

    Ok(token.to_owned())
}

fn change<T>(data_dir: &Path, edit: impl FnOnce(&mut PeerFile) -> T) -> Result<T, String> {
    if !data_dir.is_dir() {
        return Err(format!("{} does not exist", data_dir.display()));
    }

    let path = peers_path(data_dir);
    let _lock = lock_private(&path)?;
    let mut file = read_private_json(&path)?.unwrap_or_default();
    let value = edit(&mut file);

    write_private_json(&path, &file)?;

    Ok(value)
}

fn peers_path(data_dir: &Path) -> PathBuf {
    data_dir.join(PEERS_FILE)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::access::device_token::new_device_token;

    #[test]
    fn peer_urls_are_http_or_https_host_and_port_only() {
        assert_eq!(
            peer_url("https://mac.tail1.ts.net:443/").unwrap(),
            "https://mac.tail1.ts.net:443"
        );

        assert_eq!(
            peer_url("http://mac.tail1.ts.net:7420/").unwrap(),
            "http://mac.tail1.ts.net:7420"
        );

        for bad in [
            "ftp://mac:7420",
            "https://mac",
            "https://mac:7420/v1",
            "http://mac",
            "http://mac:7420/v1",
            "http://user@mac:7420",
            "mac:7420",
        ] {
            assert!(peer_url(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn peer_names_are_safe_path_segments() {
        assert!(peer_name("mac-studio").is_ok());

        for bad in ["", "Mac", "../x", "a/b", "-x", "a%2f"] {
            assert!(peer_name(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn adding_a_peer_twice_replaces_it_and_debug_hides_the_token() {
        let dir = tempfile::tempdir().unwrap();

        let old = new_device_token().unwrap().token;
        let new = new_device_token().unwrap().token;

        add_peer(dir.path(), "mac", "http://mac:7420", &old).unwrap();
        add_peer(dir.path(), "mac", "http://mac:7421", &new).unwrap();

        let peers = load_peers(dir.path()).unwrap();

        assert_eq!(peers.len(), 1);
        assert_eq!(peers[0].url, "http://mac:7421");
        assert!(!format!("{:?}", peers[0]).contains(&new));
        assert!(remove_peer(dir.path(), "mac").unwrap());
        assert!(find_peer(dir.path(), "mac").unwrap().is_none());
    }
}
