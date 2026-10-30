use axum::http::Method;
use markhor_contract::ids::TransferId;
use markhor_contract::transfer_inbox::{BeginInbox, CommitInbox, InboxStatus, StageBlocks};
use markhor_contract::transfer_steps::{TRANSFER_JSON_BYTES, TargetFacts, TargetQuery};

use crate::transfer::commit::commit_inbox;
use crate::transfer::endpoint::{Endpoint, LONG, MID, json_of};
use crate::transfer::files::FileName;
use crate::transfer::inbox::status_of;
use crate::transfer::peer_call::Payload;
use crate::transfer::step_error::StepError;
use crate::transfer::target_abort::abort_inbox;
use crate::transfer::target_begin::begin_inbox;
use crate::transfer::target_plan::plan_target;
use crate::transfer::target_stage::{apply_inbox, put_file, stage_blocks};

impl Endpoint<'_> {
    pub async fn target_plan(&self, query: &TargetQuery) -> Result<TargetFacts, StepError> {
        match self.call() {
            None => Ok(plan_target(self.app(), query).await?.0),
            Some(call) => {
                call.json(
                    Method::POST,
                    "transfers/target-plan",
                    json_of(query)?,
                    LONG,
                    TRANSFER_JSON_BYTES,
                )
                .await
            }
        }
    }

    pub async fn begin(
        &self,
        tid: TransferId,
        begin: BeginInbox,
    ) -> Result<InboxStatus, StepError> {
        match self.call() {
            None => Ok(begin_inbox(self.app(), tid, begin).await?),
            Some(call) => {
                let path = format!("transfers/{tid}/target/begin");

                call.json(
                    Method::POST,
                    &path,
                    json_of(&begin)?,
                    LONG,
                    TRANSFER_JSON_BYTES,
                )
                .await
            }
        }
    }

    pub async fn stage(
        &self,
        tid: TransferId,
        page: StageBlocks,
    ) -> Result<InboxStatus, StepError> {
        match self.call() {
            None => Ok(stage_blocks(self.app(), tid, page).await?),
            Some(call) => {
                let path = format!("transfers/{tid}/target/blocks");

                call.json(
                    Method::POST,
                    &path,
                    json_of(&page)?,
                    MID,
                    TRANSFER_JSON_BYTES,
                )
                .await
            }
        }
    }

    pub async fn put_file(
        &self,
        tid: TransferId,
        name: FileName,
        offset: u64,
        bytes: Vec<u8>,
    ) -> Result<(), StepError> {
        match self.call() {
            None => Ok(put_file(self.app(), tid, name, offset, bytes).await?),
            Some(call) => {
                let path = format!(
                    "transfers/{tid}/target-file/{}?offset={offset}",
                    name.text()
                );

                call.ack(Method::PUT, &path, Payload::Bytes(bytes), MID)
                    .await
            }
        }
    }

    pub async fn apply(&self, tid: TransferId) -> Result<InboxStatus, StepError> {
        match self.call() {
            None => Ok(apply_inbox(self.app(), tid).await?),
            Some(call) => {
                let path = format!("transfers/{tid}/target/apply");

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

    pub async fn commit(
        &self,
        tid: TransferId,
        commit: CommitInbox,
    ) -> Result<InboxStatus, StepError> {
        match self.call() {
            None => Ok(commit_inbox(self.app(), tid, commit).await?),
            Some(call) => {
                let path = format!("transfers/{tid}/target/commit");

                call.json(
                    Method::POST,
                    &path,
                    json_of(&commit)?,
                    LONG,
                    TRANSFER_JSON_BYTES,
                )
                .await
            }
        }
    }

    pub async fn abort(&self, tid: TransferId) -> Result<InboxStatus, StepError> {
        match self.call() {
            None => Ok(abort_inbox(self.app(), tid).await?),
            Some(call) => {
                let path = format!("transfers/{tid}/target/abort");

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

    /* what the target holds for this id; the answer that settles an unknown */
    pub async fn inbox(&self, tid: TransferId) -> Result<InboxStatus, StepError> {
        match self.call() {
            None => {
                let env = self.app().environment_id();

                Ok(self
                    .app()
                    .store
                    .read(move |conn| status_of(conn, env, tid))
                    .await?)
            }
            Some(call) => {
                let path = format!("transfers/{tid}/target/status");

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
}
