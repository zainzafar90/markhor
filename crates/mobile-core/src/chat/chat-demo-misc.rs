use markhor_contract::attachment::{MAX_FILE_BYTES, MAX_IMAGE_BYTES, MAX_NAME_CHARS};
use markhor_contract::ids::AttachmentId;

use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records_chat::ToolDetail;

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

pub fn demo_upload(size: u64, name: &str, mime: &str) -> Result<String, CoreError> {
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

    Ok(AttachmentId::new_v7().to_string())
}
