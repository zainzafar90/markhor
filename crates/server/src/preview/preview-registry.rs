use std::net::IpAddr;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, OnceLock};

use tokio::sync::{Mutex, watch};
use zenro_contract::ids::ConversationId;
use zenro_contract::preview::{GatewayState, MAX_SLOTS, PreviewServer, PreviewSlot, SlotState};

use crate::preview::access::{AccessError, Grant};
use crate::preview::listener_check::{Reader, system_reader};
use crate::preview::registry_types::{Entry, Inner, Issued, TicketError};
use crate::preview::scan::{Located, Scanner};
use crate::preview::slot::Limits;

#[derive(Clone)]
pub struct Previews {
    pub(super) inner: Arc<Inner>,
}

impl Previews {
    pub fn new(
        host: Option<IpAddr>,
        data_dir: PathBuf,
        limits: Limits,
        shutdown: watch::Receiver<bool>,
    ) -> Self {
        Self::reading(host, data_dir, limits, shutdown, system_reader)
    }

    pub(super) fn reading(
        host: Option<IpAddr>,
        data_dir: PathBuf,
        limits: Limits,
        shutdown: watch::Receiver<bool>,
        reader: Reader,
    ) -> Self {
        let table = (0..MAX_SLOTS).map(|_| None).collect();
        let previews = Self {
            inner: Arc::new(Inner {
                host,
                data_dir,
                limits,
                scanner: Scanner::default(),
                reader,
                table: Mutex::new(table),
                server_port: OnceLock::new(),
                sweeping: AtomicBool::new(false),
            }),
        };
        let watcher = previews.clone();

        tokio::spawn(async move {
            let mut shutdown = shutdown;

            if shutdown.wait_for(|stop| *stop).await.is_ok() {
                watcher.close_all().await;
            }
        });

        previews
    }

    pub fn gateway(&self) -> GatewayState {
        match self.inner.host {
            Some(_) => GatewayState::Ready,
            None => GatewayState::PublicBind,
        }
    }

    /* zenro's own port is never an upstream */
    pub fn set_server_port(&self, port: u16) {
        if self.inner.server_port.set(port).is_err() {
            tracing::warn!("the preview server port was already set");
        }
    }

    pub async fn servers_for(&self, chat: ConversationId) -> Result<Vec<PreviewServer>, String> {
        let found = self.inner.scanner.servers_for(&chat.to_string()).await?;

        Ok(found
            .into_iter()
            .map(|server| PreviewServer {
                port: server.addr.port(),
                label: server.label.to_owned(),
            })
            .collect())
    }

    pub async fn locate(
        &self,
        chat: ConversationId,
        port: u16,
        confirmed: bool,
    ) -> Result<Located, String> {
        self.inner
            .scanner
            .locate(&chat.to_string(), port, confirmed)
            .await
    }

    pub async fn list(&self, chat: ConversationId) -> Vec<PreviewSlot> {
        let table = self.inner.table.lock().await;

        table
            .iter()
            .flatten()
            .filter(|entry| entry.chat == chat)
            .map(|entry| describe(chat, entry))
            .collect()
    }

    /* the slot outlives a close while another owner still holds access */
    pub async fn close(&self, chat: ConversationId, slot: u8, owner: Option<&str>) -> bool {
        let mut table = self.inner.table.lock().await;
        let Some(cell) = table.get_mut(usize::from(slot)) else {
            return false;
        };
        let Some(entry) = cell.as_ref().filter(|entry| entry.chat == chat) else {
            return false;
        };

        if entry.shared.access.release(owner) {
            retire(cell.take()).await;
        }

        true
    }

    pub async fn close_all(&self) {
        let mut table = self.inner.table.lock().await;

        for cell in table.iter_mut() {
            retire(cell.take()).await;
        }
    }

    pub async fn ticket(
        &self,
        chat: ConversationId,
        slot: u8,
        grant: Grant,
    ) -> Result<Issued, TicketError> {
        let table = self.inner.table.lock().await;
        let entry = table
            .get(usize::from(slot))
            .and_then(Option::as_ref)
            .filter(|entry| entry.chat == chat)
            .ok_or(TicketError::NoSuchSlot)?;
        let ticket = entry
            .shared
            .access
            .issue_ticket(grant, std::time::Instant::now())
            .map_err(|error| match error {
                AccessError::Full => TicketError::TooMany,
                AccessError::Unusable(reason) => TicketError::Failed(reason),
            })?;

        Ok(Issued {
            gateway_port: entry.shared.gateway_port,
            ticket,
        })
    }
}

pub(super) fn describe(chat: ConversationId, entry: &Entry) -> PreviewSlot {
    PreviewSlot {
        slot: entry.shared.index,
        conversation_id: chat,
        upstream_port: entry.shared.upstream.port(),
        gateway_port: entry.shared.gateway_port,
        label: entry.label.clone(),
        state: match entry.shared.is_stopped() {
            true => SlotState::Stopped,
            false => SlotState::Running,
        },
    }
}

pub(super) async fn retire(entry: Option<Entry>) {
    let Some(entry) = entry else {
        return;
    };

    entry.shared.close();

    entry.shared.access.clear();

    entry.serve.abort();
    if let Err(error) = entry.serve.await
        && !error.is_cancelled()
    {
        tracing::warn!(%error, "preview listener task failed");
    }
    tracing::info!(slot = entry.shared.index, "preview slot closed");
}

#[cfg(test)]
#[path = "preview-retire-tests.rs"]
mod tests;
