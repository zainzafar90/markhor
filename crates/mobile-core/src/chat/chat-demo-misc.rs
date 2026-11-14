use markhor_contract::attachment::{MAX_FILE_BYTES, MAX_IMAGE_BYTES, MAX_NAME_CHARS};
use markhor_contract::ids::AttachmentId;

use std::sync::Arc;

use crate::cache::cache_outbox::StoredFile;
use crate::chat::chat_ctx::ChatCtx;
use crate::chat::chat_state::ChatState;
use crate::chat::chat_upload_phase::UploadPhase;
use crate::chat::chat_upload_track::phase_in;
use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records_chat::{ChatRow, RowBody};
use crate::ffi::ffi_records_step::ToolDetail;

pub fn demo_tool_detail(key: &str) -> Result<ToolDetail, CoreError> {
    if !key.starts_with("demo-tool-") {
        return Err(CoreError::invalid("no such tool call"));
    }

    let failed = key.ends_with('4');

    Ok(ToolDetail {
        name: "Bash".to_owned(),
        input: "cargo test -p markhor-ui".to_owned(),
        output: Some(
            if failed {
                "test theme::toggle ... FAILED"
            } else {
                "ok"
            }
            .to_owned(),
        ),
        failed,
        truncated: false,
    })
}

/* slow- and fail- names script progress for screenshots */
pub async fn demo_upload(
    ctx: &Arc<ChatCtx>,
    size: u64,
    name: &str,
    mime: &str,
    wanted: Option<AttachmentId>,
) -> Result<String, CoreError> {
    let limit = if mime.starts_with("image/") {
        MAX_IMAGE_BYTES
    } else {
        MAX_FILE_BYTES
    };

    if name.trim().is_empty() || name.chars().count() > MAX_NAME_CHARS {
        return Err(CoreError::invalid("the file name is not valid"));
    }

    if size == 0 || size > limit {
        return Err(CoreError::invalid("the file is empty or too large"));
    }

    let key = wanted.unwrap_or_else(AttachmentId::new_v7).to_string();
    let held = StoredFile {
        attachment_id: key.clone(),
        name: name.to_owned(),
        mime: mime.to_owned(),
        is_image: mime.starts_with("image/"),
        size,
    };

    ctx.lock().live.staged.insert(key.clone(), held);
    script(ctx, &key, size, name).await?;
    ctx.set_phase(&key, UploadPhase::Ready);

    Ok(key)
}

async fn script(ctx: &Arc<ChatCtx>, key: &str, size: u64, name: &str) -> Result<(), CoreError> {
    if !(name.starts_with("slow-") || name.starts_with("fail-")) {
        return Ok(());
    }

    for step in 1..=10_u64 {
        ctx.set_phase(
            key,
            UploadPhase::Uploading {
                sent: size * step / 10,
                total: size,
            },
        );
        tokio::time::sleep(std::time::Duration::from_millis(600)).await;

        if name.starts_with("fail-") && step == 4 {
            let reason = "offline".to_owned();

            ctx.set_phase(key, UploadPhase::Failed { reason });

            return Err(CoreError::invalid("the upload failed"));
        }
    }

    Ok(())
}

/* demo rows carry their images' live phase */
pub fn refresh_demo_rows(state: &mut ChatState) {
    for key in state.rows.keys() {
        let Some(ChatRow {
            body:
                RowBody::User {
                    text,
                    attachments,
                    state: sent,
                    command_id,
                    sent_at,
                    recovery,
                    agent,
                },
            ..
        }) = state.rows.get(&key).cloned()
        else {
            continue;
        };

        let mut next = attachments.clone();

        next.iter_mut().for_each(|file| {
            file.upload = phase_in(state, &file.attachment_id);
        });

        if next != attachments {
            let body = RowBody::User {
                text,
                attachments: next,
                state: sent,
                command_id,
                sent_at,
                recovery,
                agent,
            };

            state.rows.update(&key, body);
        }
    }
}
