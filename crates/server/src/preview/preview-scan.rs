use std::collections::HashSet;
use std::net::{IpAddr, SocketAddr};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use futures::future::join_all;

use crate::preview::exclude::{is_agent_server, is_authentication_command, label};
use crate::preview::probe::{PROBE_LIMIT, accepts_connection, answers_http};
use crate::preview::probe_cache::ProbeCache;
use crate::preview::scan_origin::Origins;
use crate::preview::scan_table::{Table, read_environment, read_table};
use crate::preview::target::FIRST_PORT;

/* one scan serves every pane that asked within this window */
const FRESH: Duration = Duration::from_secs(1);

/* a loopback listener of this user, with who started it */
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Listener {
    pub pid: u32,
    pub port: u16,
    pub hosts: Vec<IpAddr>,
    pub origin: Option<String>,
    pub label: &'static str,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Found {
    pub addr: SocketAddr,
    pub pid: u32,
    pub label: &'static str,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Located {
    Found(Found),
    NotListening,
    /* a listener Zenro did not start; a person must confirm */
    NeedsConfirm,
}

pub fn listeners_from(
    table: &Table,
    origins: &mut Origins,
    own_pid: u32,
    read: &mut impl FnMut(u32) -> Option<Vec<u8>>,
) -> Vec<Listener> {
    let mut seen = HashSet::new();
    let mut list = Vec::new();

    for row in &table.sockets {
        let Some(process) = table.processes.get(&row.pid) else {
            continue;
        };
        let excluded = row.pid == own_pid
            || row.port < FIRST_PORT
            || is_authentication_command(&process.args)
            || is_agent_server(&process.args);

        if excluded || !seen.insert((row.pid, row.port)) {
            continue;
        }

        list.push(Listener {
            pid: row.pid,
            port: row.port,
            hosts: row.hosts.clone(),
            origin: origins.resolve(row.pid, table, own_pid, read),
            label: label(&process.args),
        });
    }

    origins.retain_running(table);
    list.sort_by_key(|listener| (listener.port, listener.pid));
    list
}

#[derive(Default)]
pub struct Scanner {
    origins: Mutex<Origins>,
    probes: ProbeCache<Found>,
    recent: tokio::sync::Mutex<Option<(Instant, Arc<Vec<Listener>>)>>,
}

impl Scanner {
    async fn listeners(&self) -> Result<Arc<Vec<Listener>>, String> {
        let mut recent = self.recent.lock().await;

        if let Some((at, list)) = recent.as_ref()
            && at.elapsed() < FRESH
        {
            return Ok(list.clone());
        }

        let table = read_table().await?;
        let list = {
            let mut origins = self
                .origins
                .lock()
                .map_err(|_| "the process marker cache is unusable".to_owned())?;

            Arc::new(listeners_from(
                &table,
                &mut origins,
                std::process::id(),
                &mut read_environment,
            ))
        };

        *recent = Some((Instant::now(), list.clone()));

        Ok(list)
    }

    /* only listeners this chat started are ever probed */
    pub async fn servers_for(&self, chat: &str) -> Result<Vec<Found>, String> {
        let listeners = self.listeners().await?;
        let mine = listeners
            .iter()
            .filter(|listener| listener.origin.as_deref() == Some(chat));
        let probes = mine.map(|listener| self.answering(listener));

        Ok(join_all(probes).await.into_iter().flatten().collect())
    }

    pub async fn locate(&self, chat: &str, port: u16, confirmed: bool) -> Result<Located, String> {
        let listeners = self.listeners().await?;
        let Some(listener) = listeners.iter().find(|listener| listener.port == port) else {
            return Ok(Located::NotListening);
        };
        let ours = listener.origin.as_deref() == Some(chat);

        if !ours && !confirmed {
            return Ok(Located::NeedsConfirm);
        }

        let found = match ours {
            true => self.answering(listener).await,
            false => first_connecting(listener).await,
        };

        Ok(found.map_or(Located::NotListening, Located::Found))
    }

    async fn answering(&self, listener: &Listener) -> Option<Found> {
        let key = (listener.pid, listener.port);

        self.probes
            .get_or_probe(key, || first_answering(listener))
            .await
    }
}

async fn first_answering(listener: &Listener) -> Option<Found> {
    for host in &listener.hosts {
        let addr = SocketAddr::new(*host, listener.port);

        if answers_http(addr, PROBE_LIMIT).await {
            return Some(found(listener, addr));
        }
    }

    None
}

async fn first_connecting(listener: &Listener) -> Option<Found> {
    for host in &listener.hosts {
        let addr = SocketAddr::new(*host, listener.port);

        if accepts_connection(addr, PROBE_LIMIT).await {
            return Some(found(listener, addr));
        }
    }

    None
}

fn found(listener: &Listener, addr: SocketAddr) -> Found {
    Found {
        addr,
        pid: listener.pid,
        label: listener.label,
    }
}

#[cfg(test)]
#[path = "preview-scan-tests.rs"]
mod tests;
