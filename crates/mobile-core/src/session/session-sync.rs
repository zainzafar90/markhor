use std::collections::HashMap;
use std::sync::Arc;

use futures::future::join_all;
use markhor_contract::block::{ConversationStatus, ConversationSummary};
use markhor_contract::ids::ConversationId;

use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records::ChangeScope;
use crate::ffi::ffi_records_inbox::CardChanges;
use crate::inbox::inbox_marks::is_unread;
use crate::inbox::inbox_steps::{Steps, latest_turn_totals, steps_of};
use crate::inbox::inbox_waits::observe_waits;
use crate::session::session_clock::now_ms;
use crate::session::session_core::{Pinned, Session, stale_pairing};
use crate::wire::wire_api_reads as api;
use crate::wire::wire_result::{ApiResult, Failure};

const MAX_PLANS: usize = 20;
const MAX_DIFFS: usize = 12;
const MAX_PROJECT_PAGES: usize = 4;

fn side<T>(result: ApiResult<T>) -> Result<Option<T>, Failure> {
    match result {
        Ok(value) => Ok(Some(value)),
        Err(failure) if failure.is_unauthorized() => Err(failure),
        Err(failure) => {
            tracing::debug!(
                class = failure.class(),
                "side read failed; keeping the last value"
            );
            Ok(None)
        }
    }
}

impl Session {
    pub async fn refresh_all(self: &Arc<Self>) -> Result<(), CoreError> {
        self.refresh_list().await?;
        self.refresh_usage().await
    }

    pub async fn refresh_usage(self: &Arc<Self>) -> Result<(), CoreError> {
        let transport = self.transport()?;
        let limits = self.guard(&transport, api::usage_limits(&transport).await)?;

        {
            let mut state = self.lock();

            if state.epoch != transport.epoch {
                return Err(stale_pairing());
            }

            state.agents = limits.agents;
        }

        self.notifier.notify(ChangeScope::Usage);

        Ok(())
    }

    pub async fn refresh_list(self: &Arc<Self>) -> Result<(), CoreError> {
        let transport = self.transport()?;
        let list = self.guard(&transport, api::conversations(&transport).await)?;
        let chats = list.conversations;
        let projects = self.read_projects(&transport, &chats).await?;
        let plans = self.read_plans(&transport, &chats).await?;
        let diffs = self.read_diffs(&transport, &chats).await?;
        let now = now_ms();

        {
            let mut state = self.lock();

            if state.epoch != transport.epoch {
                return Err(stale_pairing());
            }

            observe_waits(&chats, &mut state.facts.waits, now);
            state.facts.projects.extend(projects);
            state.facts.steps.extend(plans);
            for (id, seq, totals) in diffs {
                state.changes_at.insert(id.clone(), seq);
                state.facts.changes.remove(&id);
                state.facts.changes.extend(totals.map(|each| (id, each)));
            }
            state.facts.tasks.clear();
            state.chats = chats;
            state.list_loaded = true;
            state.updating = false;
        }
        self.touch();
        self.save_cache();

        Ok(())
    }

    async fn read_projects(
        self: &Arc<Self>,
        transport: &Pinned,
        chats: &[ConversationSummary],
    ) -> Result<HashMap<String, String>, CoreError> {
        let known = self.lock().facts.projects.clone();
        let missing = chats
            .iter()
            .filter_map(|chat| chat.project_id)
            .any(|id| !known.contains_key(&id.to_string()));
        let pages = if missing { MAX_PROJECT_PAGES } else { 0 };
        let mut names = HashMap::new();
        let mut cursor = None;

        for _ in 0..pages {
            let Some(page) =
                self.guard_side(transport, api::projects(transport, cursor.take()).await)?
            else {
                break;
            };

            names.extend(
                page.projects
                    .iter()
                    .map(|p| (p.project_id.to_string(), p.name.clone())),
            );
            cursor = page.next_cursor;

            if cursor.is_none() {
                break;
            }
        }

        Ok(names)
    }

    async fn read_plans(
        self: &Arc<Self>,
        transport: &Pinned,
        chats: &[ConversationSummary],
    ) -> Result<HashMap<String, Steps>, CoreError> {
        let working = chats
            .iter()
            .filter(|chat| chat.status == ConversationStatus::Running)
            .take(MAX_PLANS)
            .map(|chat| chat.conversation_id);
        let reads =
            join_all(working.map(|id| async move { (id, api::todos(transport, id).await) })).await;
        let mut plans = HashMap::new();

        for (id, result) in reads {
            if let Some(reply) = self.guard_side(transport, result)? {
                plans.insert(id.to_string(), steps_of(&reply.items));
            }
        }

        Ok(plans)
    }

    async fn read_diffs(
        self: &Arc<Self>,
        transport: &Pinned,
        chats: &[ConversationSummary],
    ) -> Result<Vec<(String, u64, Option<CardChanges>)>, CoreError> {
        let read_at = self.lock().changes_at.clone();
        let stale: Vec<(ConversationId, u64)> = chats
            .iter()
            .filter(|chat| is_unread(chat) && chat.status == ConversationStatus::Idle)
            .filter(|chat| read_at.get(&chat.conversation_id.to_string()) != Some(&chat.output_seq))
            .take(MAX_DIFFS)
            .map(|chat| (chat.conversation_id, chat.output_seq))
            .collect();
        let reads = join_all(
            stale
                .into_iter()
                .map(|(id, seq)| async move { (id, seq, api::turns(transport, id).await) }),
        )
        .await;
        let mut diffs = Vec::new();

        for (id, seq, result) in reads {
            if let Some(reply) = self.guard_side(transport, result)? {
                diffs.push((id.to_string(), seq, latest_turn_totals(&reply.turns)));
            }
        }

        Ok(diffs)
    }

    fn guard_side<T>(
        self: &Arc<Self>,
        pinned: &Pinned,
        result: ApiResult<T>,
    ) -> Result<Option<T>, CoreError> {
        side(result).map_err(|_| {
            self.unpaired_if(pinned.epoch);

            CoreError::Unpaired
        })
    }
}
