use std::fmt;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::access::pair_url::parse_pair_host;
use crate::access::private_file::{lock_private, read_private_json, write_private_json};

const PEERS_FILE: &str = "peers.json";
const NAME_MAX: usize = 32;
const TOKEN_MAX: usize = 200;

/* token was minted by the peer for this hub */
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

/* lands in a URL path; lowercase letters, digits, dashes */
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

/* plain http: the tailnet already encrypts */
pub fn peer_url(text: &str) -> Result<String, String> {
    let host = text
        .trim()
        .strip_prefix("http://")
        .map(|rest| rest.strip_suffix('/').unwrap_or(rest))
        .ok_or_else(|| format!("peer url {text} must look like http://mac.tailnet.ts.net:7420"))?;

    parse_pair_host(host).map(|host| format!("http://{host}"))
}

fn peer_token(text: &str) -> Result<String, String> {
    let token = text.trim();
    let valid = !token.is_empty()
        && token.len() <= TOKEN_MAX
        && token.bytes().all(|byte| byte.is_ascii_graphic());

    if !valid {
        return Err("the peer token is empty or malformed".to_owned());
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

    #[test]
    fn peer_urls_are_plain_http_host_and_port_only() {
        assert_eq!(
            peer_url("http://mac.tail1.ts.net:7420/").unwrap(),
            "http://mac.tail1.ts.net:7420"
        );

        for bad in [
            "https://mac:7420",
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

        add_peer(dir.path(), "mac", "http://mac:7420", "old-token").unwrap();
        add_peer(dir.path(), "mac", "http://mac:7421", "new-token").unwrap();

        let peers = load_peers(dir.path()).unwrap();

        assert_eq!(peers.len(), 1);
        assert_eq!(peers[0].url, "http://mac:7421");
        assert!(!format!("{:?}", peers[0]).contains("new-token"));
        assert!(remove_peer(dir.path(), "mac").unwrap());
        assert!(find_peer(dir.path(), "mac").unwrap().is_none());
    }
}
