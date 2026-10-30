use markhor_contract::ids::{ConversationId, TransferId};
use markhor_contract::reply::ErrorCode;
use markhor_contract::transfer_inbox::StageBlocks;
use markhor_contract::transfer_manifest::Locked;

use crate::transfer::copy_cancel::require_copy;
use crate::transfer::endpoint::Endpoint;
use crate::transfer::files::FileName;
use crate::transfer::step_error::StepError;

/* the next cursor, or none once the manifest count is met */
fn after_page(
    after: u64,
    next_after: Option<u64>,
    staged: u64,
    expected: u64,
) -> Result<Option<u64>, StepError> {
    if staged > expected {
        return Err(StepError::Broken(format!(
            "the source sent more than the {expected} messages it listed"
        )));
    }

    match next_after {
        Some(next) if next <= after => Err(StepError::Broken(
            "the source repeated a page of messages".to_owned(),
        )),
        Some(next) => Ok(Some(next)),
        None if staged == expected => Ok(None),
        None => Err(StepError::Broken(format!(
            "the source sent {staged} of the {expected} messages it listed"
        ))),
    }
}

/* one page at a time: the hub never holds a whole chat */
pub async fn copy_blocks(
    source: &Endpoint<'_>,
    target: &Endpoint<'_>,
    tid: TransferId,
    chat: ConversationId,
    expected: u64,
) -> Result<u64, StepError> {
    let mut after = 0;
    let mut staged = 0_u64;

    loop {
        require_copy(source, tid).await?;

        let page = source.blocks(tid, chat, after).await?;

        let count = page.blocks.len() as u64;
        let next = after_page(after, page.next_after, staged + count, expected)?;

        if count > 0 {
            require_copy(source, tid).await?;

            let stage = StageBlocks {
                first: staged + 1,
                blocks: page.blocks,
            };

            target.stage(tid, stage).await?;
            staged += count;
        }

        match next {
            Some(next) => after = next,
            None => return Ok(staged),
        }
    }
}

/* chunks go by offset, so a resend lands in the same place */
async fn copy_file(
    source: &Endpoint<'_>,
    target: &Endpoint<'_>,
    tid: TransferId,
    name: FileName,
    size: u64,
) -> Result<(), StepError> {
    let mut offset = 0;

    while offset < size {
        require_copy(source, tid).await?;

        let chunk = source.read_file(tid, name, offset).await?;

        if chunk.is_empty() {
            return Err(StepError::Refused {
                code: ErrorCode::MoveRefused,
                message: "a file on the source is shorter than it was when the move began"
                    .to_owned(),
            });
        }

        let length = chunk.len() as u64;

        require_copy(source, tid).await?;
        target.put_file(tid, name, offset, chunk).await?;
        offset += length;
    }

    Ok(())
}

pub async fn copy_files(
    source: &Endpoint<'_>,
    target: &Endpoint<'_>,
    tid: TransferId,
    locked: &Locked,
) -> Result<(), StepError> {
    if let Some(folder) = locked.facts.folder.as_ref().filter(|f| f.patch_bytes > 0) {
        copy_file(source, target, tid, FileName::Patch, folder.patch_bytes).await?;
    }

    for file in &locked.attachments {
        let name = FileName::Attachment(file.reference.attachment_id);

        copy_file(source, target, tid, name, file.reference.size).await?;
    }

    require_copy(source, tid).await?;

    Ok(())
}

#[cfg(test)]
#[path = "transfer-copy-tests.rs"]
mod tests;
