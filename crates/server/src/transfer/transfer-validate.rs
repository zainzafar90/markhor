use zenro_contract::event::RunEndStatus;
use zenro_contract::reply::ErrorCode;
use zenro_contract::run_end::EndReason;
use zenro_contract::transfer_manifest::MovedBlock;
use zenro_contract::transfer_steps::{
    FolderFacts, MAX_MOVED_BLOCKS, MAX_PATCH_BYTES, MAX_PATCH_FILES,
};

use crate::op_error::OpError;

const BRANCH_MAX: usize = 200;

/* the sender's numbers are claims; the receiver holds its own limits */
pub fn validate_patch(folder: &FolderFacts) -> Result<(), OpError> {
    if folder.patch_bytes > MAX_PATCH_BYTES || folder.uncommitted_files > MAX_PATCH_FILES {
        return Err(OpError::rejected(
            ErrorCode::MoveRefused,
            "The uncommitted changes are over 50 MiB or 5,000 files",
        ));
    }

    Ok(())
}

fn bad(what: &str) -> OpError {
    OpError::invalid(format!("moved chat is not valid: {what}"))
}

fn enum_text<T: serde::de::DeserializeOwned>(text: &str, what: &str) -> Result<(), OpError> {
    serde_json::from_value::<T>(serde_json::Value::String(text.to_owned()))
        .map(|_| ())
        .map_err(|_| bad(what))
}

/* a block the history reader would later refuse never gets stored */
pub fn validate_block(block: &MovedBlock) -> Result<(), OpError> {
    match block.kind.as_str() {
        "user_text" | "assistant_text" | "reasoning" | "notice" if block.text.is_some() => {}
        "tool"
            if block.tool_id.is_some() && block.name.is_some() && block.input_preview.is_some() => {
        }
        "run_status" => match &block.run_status {
            Some(status) => enum_text::<RunEndStatus>(status, "run status")?,
            None => return Err(bad("run status is missing")),
        },
        _ => return Err(bad("block kind or fields")),
    }

    match &block.end_reason {
        Some(reason) => enum_text::<EndReason>(reason, "end reason"),
        None => Ok(()),
    }
}

pub fn validate_page(first: u64, blocks: &[MovedBlock]) -> Result<(), OpError> {
    let end = first.saturating_add(blocks.len() as u64);

    if first == 0 || end > MAX_MOVED_BLOCKS + 1 {
        return Err(bad("block positions"));
    }

    blocks.iter().try_for_each(validate_block)
}

/* lands in a git argument and a ref name, so only plain ref characters pass */
pub fn validate_branch(name: &str) -> Result<(), OpError> {
    let plain = |byte: u8| byte.is_ascii_alphanumeric() || b"._/-".contains(&byte);
    let valid = !name.is_empty()
        && name.len() <= BRANCH_MAX
        && name.bytes().all(plain)
        && !name.starts_with(['-', '/', '.'])
        && !name.ends_with(['/', '.'])
        && !name.contains("..")
        && !name.contains("//")
        && !name.contains("/.")
        && !name.ends_with(".lock");

    match valid {
        true => Ok(()),
        false => Err(OpError::invalid("the branch name is not a plain ref name")),
    }
}

pub fn validate_commit(commit: &str) -> Result<(), OpError> {
    let valid =
        matches!(commit.len(), 40 | 64) && commit.bytes().all(|byte| byte.is_ascii_hexdigit());

    match valid {
        true => Ok(()),
        false => Err(OpError::invalid("the commit id is not a hash")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn block(kind: &str) -> MovedBlock {
        MovedBlock {
            source_block_id: "b".to_owned(),
            kind: kind.to_owned(),
            text: Some("hi".to_owned()),
            tool_id: None,
            name: None,
            input_preview: None,
            is_error: None,
            output_preview: None,
            run_status: None,
            error: None,
            end_reason: None,
            attachments: None,
        }
    }

    #[test]
    fn only_the_kinds_a_fork_copies_are_accepted() {
        assert!(validate_block(&block("user_text")).is_ok());

        for kind in ["approval", "question", "agent_switch", "fork_seam", "x"] {
            assert!(validate_block(&block(kind)).is_err(), "{kind}");
        }
    }

    #[test]
    fn a_tool_or_status_block_missing_its_fields_is_refused_before_it_is_stored() {
        assert!(validate_block(&block("tool")).is_err());
        assert!(validate_block(&block("run_status")).is_err());

        let mut status = block("run_status");

        status.run_status = Some("completed".to_owned());
        assert!(validate_block(&status).is_ok());

        status.end_reason = Some("made_up".to_owned());
        assert!(validate_block(&status).is_err());
    }

    #[test]
    fn a_hostile_branch_or_commit_never_reaches_a_git_argument() {
        for branch in ["feat/parser", "zenro/0123456789ab", "release-1.2"] {
            assert!(validate_branch(branch).is_ok(), "{branch}");
        }

        for branch in [
            "",
            "-D",
            "--upload-pack=x",
            "a..b",
            "/abs",
            "a b",
            "a;b",
            "x.lock",
            "a/.b",
        ] {
            assert!(validate_branch(branch).is_err(), "{branch}");
        }

        assert!(validate_commit(&"a".repeat(40)).is_ok());
        assert!(validate_commit("HEAD").is_err());
        assert!(validate_commit("--help").is_err());
    }

    #[test]
    fn positions_start_at_one_and_stop_at_the_cap() {
        let page = vec![block("user_text")];

        assert!(validate_page(1, &page).is_ok());
        assert!(validate_page(0, &page).is_err());
        assert!(validate_page(MAX_MOVED_BLOCKS + 1, &page).is_err());
    }
}
