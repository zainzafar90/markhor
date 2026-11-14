use std::sync::Arc;

use markhor_contract::block::{Block, BlockKind};
use markhor_contract::ids::BlobId;

use crate::chat::chat_ctx::ChatCtx;
use crate::chat::chat_project_parked::parked_call;
use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records_step::ToolDetail;
use crate::session::session_core::Pinned;
use crate::wire::wire_api_chat as api;
use crate::wire::wire_scrub::clean;

const BLOB_CAP: usize = 256 * 1024;

impl ChatCtx {
    /* full output comes from its blob */
    pub async fn tool_detail_real(self: &Arc<Self>, key: &str) -> Result<ToolDetail, CoreError> {
        let (transport, token) = self.identity()?;
        let found = self.lock().live.blocks.get(key).cloned();

        if let Some(detail) = found.as_ref().and_then(parked_detail) {
            return Ok(detail);
        }

        if let Some(Block {
            kind: BlockKind::Reasoning { text },
            ..
        }) = &found
        {
            return Ok(ToolDetail {
                name: "Thinking".to_owned(),
                input: String::new(),
                output: Some(hide(text.clone(), &token)),
                failed: false,
                truncated: false,
            });
        }

        let Some(Block {
            kind:
                BlockKind::Tool {
                    name,
                    input_preview,
                    input_blob_id,
                    is_error,
                    output_preview,
                    blob_id,
                    ..
                },
            ..
        }) = found
        else {
            return Err(CoreError::invalid("no such tool call"));
        };

        let input = self
            .read_blob(&transport, &token, input_blob_id.as_ref(), input_preview)
            .await;

        let (output, truncated) = match &blob_id {
            Some(blob) => {
                let text = self
                    .read_blob(
                        &transport,
                        &token,
                        Some(blob),
                        output_preview.unwrap_or_default(),
                    )
                    .await;

                clip(text)
            }
            None => (output_preview.map(|text| hide(text, &token)), false),
        };

        self.fence()?;

        Ok(ToolDetail {
            name,
            input,
            output,
            failed: is_error == Some(true),
            truncated,
        })
    }

    async fn read_blob(
        &self,
        transport: &Pinned,
        token: &str,
        blob: Option<&BlobId>,
        preview: String,
    ) -> String {
        let Some(blob) = blob else {
            return hide(preview, token);
        };

        match self
            .session
            .guard(transport, api::blob_text(transport, blob).await)
        {
            Ok(text) => hide(text, token),
            Err(error) => {
                tracing::debug!(class = error.class(), "blob read failed");

                hide(preview, token)
            }
        }
    }
}

/* folded parked line: text only, no blob */
fn parked_detail(block: &Block) -> Option<ToolDetail> {
    let (name, input) = parked_call(block)?;

    Some(ToolDetail {
        name: name.to_owned(),
        input: input.to_owned(),
        output: None,
        failed: false,
        truncated: false,
    })
}

/* token and secret-looking values never reach native */
fn hide(text: String, token: &str) -> String {
    clean(text, &[token])
}

fn clip(text: String) -> (Option<String>, bool) {
    if text.len() <= BLOB_CAP {
        return (Some(text), false);
    }

    let mut end = BLOB_CAP;

    while !text.is_char_boundary(end) {
        end -= 1;
    }

    (Some(text[..end].to_owned()), true)
}
