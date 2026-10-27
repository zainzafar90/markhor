use tokio::net::TcpListener;
use zenro_contract::ids::ConversationId;

use crate::preview::listener_check::ListenerCheck;
use crate::preview::registry::{Previews, describe, retire};
use crate::preview::registry_types::{Entry, OpenError, Opened};
use crate::preview::scan::Found;
use crate::preview::slot::SlotShared;
use crate::preview::target::check_upstream;
use crate::process::marker::read_start_marker;

impl Previews {
    fn reserved(&self, table: &[Option<Entry>]) -> Vec<u16> {
        let own = self.inner.server_port.get().copied();

        table
            .iter()
            .flatten()
            .map(|entry| entry.shared.gateway_port)
            .chain(own)
            .collect()
    }

    pub async fn open(&self, chat: ConversationId, found: Found) -> Result<Opened, OpenError> {
        let host = self.inner.host.ok_or(OpenError::Off)?;
        let mut table = self.inner.table.lock().await;
        let reserved = self.reserved(&table);

        check_upstream(found.addr, &reserved).map_err(OpenError::Refused)?;

        if let Some(index) = position(&table, chat, found.addr.port()) {
            if let Some(entry) = table[index].as_ref()
                && !entry.shared.is_stopped()
                && entry.pid == found.pid
            {
                return Ok(Opened {
                    slot: describe(chat, entry),
                    replayed: true,
                });
            }

            retire(table[index].take());
        }

        let Some(index) = table.iter().position(Option::is_none) else {
            return Err(OpenError::Limit);
        };
        let started = start_marker(found.pid).await?;
        let listener = TcpListener::bind((host, 0))
            .await
            .map_err(|error| OpenError::Failed(format!("cannot bind the gateway: {error}")))?;
        let gateway_port = listener
            .local_addr()
            .map_err(|error| OpenError::Failed(format!("cannot read the gateway port: {error}")))?
            .port();
        let index_u8 = u8::try_from(index).map_err(|_| OpenError::Limit)?;
        let check = ListenerCheck::new(found.pid, self.inner.reader);
        let shared = SlotShared::new(index_u8, gateway_port, found.addr, self.inner.limits, check);
        let serve = tokio::spawn(crate::preview::gateway::serve(listener, shared.clone()));
        let entry = Entry {
            chat,
            label: found.label.to_owned(),
            pid: found.pid,
            started,
            shared,
            serve,
        };
        let slot = describe(chat, &entry);

        table[index] = Some(entry);
        self.ensure_sweeper();
        tracing::info!(slot = index, port = gateway_port, "preview slot opened");

        Ok(Opened {
            slot,
            replayed: false,
        })
    }
}

fn position(table: &[Option<Entry>], chat: ConversationId, port: u16) -> Option<usize> {
    table.iter().position(|cell| {
        cell.as_ref()
            .is_some_and(|entry| entry.chat == chat && entry.shared.upstream.port() == port)
    })
}

async fn start_marker(pid: u32) -> Result<String, OpenError> {
    let read = tokio::task::spawn_blocking(move || read_start_marker(pid))
        .await
        .map_err(|error| OpenError::Failed(format!("the process check stopped: {error}")))?;

    match read {
        Ok(Some(marker)) => Ok(marker),
        Ok(None) => Err(OpenError::Gone),
        Err(error) => Err(OpenError::Failed(error)),
    }
}
