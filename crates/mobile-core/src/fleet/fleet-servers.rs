use std::sync::Arc;

use crate::ffi::ffi_records::{ConnectionState, ServerSummary};
use crate::ffi::ffi_records_inbox::InboxSnapshot;
use crate::ffi::ffi_records_usage::UsageIsland;
use crate::fleet::fleet_core::{Fleet, Slot};
use crate::fleet::fleet_merge::{ServerView, merge_connection, merge_inbox};
use crate::fleet::fleet_merge_usage::merge_usage;
use crate::fleet::fleet_names::display_names;
use crate::fleet::fleet_slot::PRIMARY;

fn host_of(origin: &str) -> String {
    let Some(url) = url::Url::parse(origin).ok() else {
        return origin.to_owned();
    };
    let host = url.host_str().unwrap_or(origin);

    url.port()
        .map_or_else(|| host.to_owned(), |port| format!("{host}:{port}"))
}

impl Fleet {
    pub fn servers(&self) -> Vec<ServerSummary> {
        let paired = self.paired();
        let rows: Vec<(String, Option<String>, String)> = paired
            .iter()
            .map(|slot| {
                let record = slot.record();
                let origin = record.origin.or_else(|| Self::origin_of(slot));

                (
                    slot.id.clone(),
                    record.name,
                    origin.as_deref().map(host_of).unwrap_or_default(),
                )
            })
            .collect();
        let names = display_names(&rows);

        paired
            .iter()
            .zip(rows.iter().zip(names))
            .map(|(slot, (row, (_, name)))| ServerSummary {
                id: slot.id.clone(),
                name,
                host: row.2.clone(),
                connection: slot.connection(),
            })
            .collect()
    }

    pub fn name_of(&self, id: &str) -> Option<String> {
        self.servers()
            .into_iter()
            .find(|each| each.id == id)
            .map(|each| each.name)
    }

    /* slots to show; names only with several */
    fn labelled(&self) -> Vec<(Arc<Slot>, Option<String>)> {
        let names = self.servers();
        let several = names.len() > 1;

        self.paired()
            .into_iter()
            .map(|slot| {
                let name = names
                    .iter()
                    .find(|each| each.id == slot.id && several)
                    .map(|each| each.name.clone());

                (slot, name)
            })
            .collect()
    }

    fn primary(&self) -> Option<Arc<Slot>> {
        self.slot(PRIMARY)
    }

    pub fn inbox(&self) -> InboxSnapshot {
        let views: Vec<ServerView> = self
            .labelled()
            .into_iter()
            .map(|(slot, name)| ServerView {
                id: slot.id.clone(),
                name,
                connection: slot.connection(),
                snapshot: slot.client.inbox_snapshot(),
            })
            .collect();

        match (views.is_empty(), self.primary()) {
            (true, Some(slot)) => slot.client.inbox_snapshot(),
            _ => merge_inbox(&views),
        }
    }

    pub fn usage(&self) -> Option<UsageIsland> {
        let islands: Vec<(String, Option<String>, UsageIsland)> = self
            .labelled()
            .into_iter()
            .filter_map(|(slot, name)| {
                slot.client
                    .usage_island()
                    .map(|island| (slot.id.clone(), name, island))
            })
            .collect();

        merge_usage(&islands)
    }

    pub fn connection(&self) -> ConnectionState {
        let states: Vec<ConnectionState> =
            self.paired().iter().map(|slot| slot.connection()).collect();

        match (states.is_empty(), self.primary()) {
            (true, Some(slot)) => slot.connection(),
            _ => merge_connection(&states),
        }
    }
}
