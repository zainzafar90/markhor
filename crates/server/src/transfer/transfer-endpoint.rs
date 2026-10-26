use std::time::Duration;

use axum::http::Method;
use serde::Serialize;
use zenro_contract::ids::{ConversationId, TransferId};
use zenro_contract::transfer_inbox::FinishMove;
use zenro_contract::transfer_manifest::{BlocksPage, LockRequest, Locked};
use zenro_contract::transfer_steps::{FILE_CHUNK_BYTES, SourceFacts, TRANSFER_JSON_BYTES};

use crate::peer::store::Peer;
use crate::server_app::App;
use crate::transfer::files::FileName;
use crate::transfer::peer_call::{Payload, PeerCall};
use crate::transfer::source_blocks::{read_page, window};
use crate::transfer::source_files::read_chunk;
use crate::transfer::source_lock::{finish_source, lock_source, preview_source, unlock_source};
use crate::transfer::step_error::StepError;

/* planning, locking and building a patch can take a while */
pub const LONG: Duration = Duration::from_secs(180);
pub const MID: Duration = Duration::from_secs(60);
pub const CHUNK_LIMIT: usize = FILE_CHUNK_BYTES as usize + 1024;

/* a machine the hub can drive: itself, or a peer over the tailnet */
pub enum Endpoint<'a> {
    Local { app: &'a App, name: String },
    Peer { app: &'a App, peer: Peer },
}

pub fn json_of<B: Serialize>(body: &B) -> Result<Payload, StepError> {
    serde_json::to_vec(body)
        .map(Payload::Json)
        .map_err(|error| StepError::Broken(format!("cannot encode the request: {error}")))
}

impl<'a> Endpoint<'a> {
    pub fn name(&self) -> &str {
        match self {
            Self::Local { name, .. } => name,
            Self::Peer { peer, .. } => &peer.name,
        }
    }

    pub fn app(&self) -> &'a App {
        match self {
            Self::Local { app, .. } | Self::Peer { app, .. } => app,
        }
    }

    pub fn call(&self) -> Option<PeerCall<'_>> {
        match self {
            Self::Local { .. } => None,
            Self::Peer { app, peer } => Some(PeerCall {
                client: &app.peer_client,
                peer,
            }),
        }
    }

    pub async fn source_plan(
        &self,
        tid: TransferId,
        chat: ConversationId,
    ) -> Result<SourceFacts, StepError> {
        match self.call() {
            None => Ok(preview_source(self.app(), tid, chat).await?),
            Some(call) => {
                let path = format!("transfers/{tid}/source/{chat}/plan");

                call.json(
                    Method::POST,
                    &path,
                    Payload::Nothing,
                    LONG,
                    TRANSFER_JSON_BYTES,
                )
                .await
            }
        }
    }

    pub async fn lock(
        &self,
        tid: TransferId,
        chat: ConversationId,
        target_name: &str,
    ) -> Result<Locked, StepError> {
        match self.call() {
            None => Ok(lock_source(self.app(), tid, chat, target_name).await?),
            Some(call) => {
                let path = format!("transfers/{tid}/source/{chat}/lock");
                let body = LockRequest {
                    target_name: target_name.to_owned(),
                };

                call.json(
                    Method::POST,
                    &path,
                    json_of(&body)?,
                    LONG,
                    TRANSFER_JSON_BYTES,
                )
                .await
            }
        }
    }

    pub async fn blocks(
        &self,
        tid: TransferId,
        chat: ConversationId,
        after: u64,
    ) -> Result<BlocksPage, StepError> {
        match self.call() {
            None => Ok(self
                .app()
                .store
                .read(move |conn| read_page(conn, &window(conn, chat)?, after))
                .await?),
            Some(call) => {
                let path = format!("transfers/{tid}/source/{chat}/blocks?after={after}");

                call.json(
                    Method::GET,
                    &path,
                    Payload::Nothing,
                    MID,
                    TRANSFER_JSON_BYTES,
                )
                .await
            }
        }
    }

    pub async fn read_file(
        &self,
        tid: TransferId,
        name: FileName,
        offset: u64,
    ) -> Result<Vec<u8>, StepError> {
        match self.call() {
            None => Ok(read_chunk(self.app(), tid, name, offset, FILE_CHUNK_BYTES).await?),
            Some(call) => {
                let path = format!(
                    "transfers/{tid}/source-file/{}?offset={offset}&len={FILE_CHUNK_BYTES}",
                    name.text()
                );

                call.bytes(&path, MID, CHUNK_LIMIT).await
            }
        }
    }

    /* the chat is exactly as it was; safe to resend */
    pub async fn unlock(&self, tid: TransferId, chat: ConversationId) -> Result<(), StepError> {
        match self.call() {
            None => Ok(unlock_source(self.app(), tid, chat).await?),
            Some(call) => {
                let path = format!("transfers/{tid}/source/{chat}/unlock");

                call.json::<serde_json::Value>(
                    Method::POST,
                    &path,
                    Payload::Nothing,
                    MID,
                    TRANSFER_JSON_BYTES,
                )
                .await
                .map(|_| ())
            }
        }
    }

    pub async fn finish(
        &self,
        tid: TransferId,
        chat: ConversationId,
        finish: FinishMove,
    ) -> Result<(), StepError> {
        match self.call() {
            None => Ok(finish_source(self.app(), tid, chat, finish).await?),
            Some(call) => {
                let path = format!("transfers/{tid}/source/{chat}/finish");

                call.json::<serde_json::Value>(
                    Method::POST,
                    &path,
                    json_of(&finish)?,
                    MID,
                    TRANSFER_JSON_BYTES,
                )
                .await
                .map(|_| ())
            }
        }
    }
}
