use std::collections::HashMap;

use markhor_contract::block::{Block, BlockKind};
use markhor_contract::command::CommandStatus;
use markhor_contract::ids::{BlockId, CommandId};
use markhor_contract::share::{ShareFormat, ShareInclude, ShareItem, ShareRequest};
use uuid::Uuid;

use crate::share::items::{Facts, Meta, build_items};

pub fn command(ordinal: u64) -> CommandId {
    CommandId(Uuid::from_u128(u128::from(ordinal)))
}

pub fn block(ordinal: u64, kind: BlockKind) -> Block {
    Block {
        block_id: BlockId(format!("b:{ordinal}")),
        ordinal,
        command_id: Some(command(ordinal)),
        run_id: None,
        rewound: None,
        kind,
    }
}

pub fn user_with(ordinal: u64, text: &str, status: CommandStatus) -> Block {
    block(
        ordinal,
        BlockKind::UserText {
            text: text.to_owned(),
            status,
            recovery: None,
            attachments: Vec::new(),
            sent_at: Some("2026-10-26T09:14:00Z".to_owned()),
            bookmarked: false,
            ran_by: None,
        },
    )
}

pub fn user(ordinal: u64, text: &str) -> Block {
    user_with(ordinal, text, CommandStatus::Completed)
}

pub fn reply(ordinal: u64, text: &str) -> Block {
    block(
        ordinal,
        BlockKind::AssistantText {
            text: text.to_owned(),
        },
    )
}

pub fn tool(ordinal: u64) -> Block {
    block(
        ordinal,
        BlockKind::Tool {
            tool_id: format!("t{ordinal}"),
            name: "Bash".to_owned(),
            input_preview: r#"{"command":"pnpm test"}"#.to_owned(),
            input_blob_id: None,
            is_error: Some(true),
            output_preview: Some("FAIL\nExit code 1".to_owned()),
            blob_id: None,
            facts: Default::default(),
            images: Vec::new(),
        },
    )
}

pub fn facts() -> Facts {
    let meta = |agent: &str, model: &str| Meta {
        agent: agent.to_owned(),
        model: model.to_owned(),
    };

    Facts {
        cwd: "/work/app".to_owned(),
        fallback: meta("Claude Code", "default"),
        metas: HashMap::from([(command(1).to_string(), meta("Codex", "gpt-6"))]),
    }
}

pub fn request() -> ShareRequest {
    ShareRequest {
        format: ShareFormat::Markdown,
        from_ordinal: None,
        to_ordinal: None,
        include: ShareInclude {
            tools: true,
            tool_output: false,
            thinking: false,
            images: false,
            bookmarks: false,
        },
        utc_offset_minutes: 0,
        preview: false,
    }
}

pub fn items(blocks: &[Block], request: &ShareRequest) -> Vec<ShareItem> {
    build_items(blocks, &facts(), request).unwrap()
}

pub fn kinds(items: &[ShareItem]) -> Vec<&'static str> {
    items
        .iter()
        .map(|item| match item {
            ShareItem::User { .. } => "user",
            ShareItem::Agent { .. } => "agent",
            ShareItem::Reply { .. } => "reply",
            ShareItem::Tool { .. } => "tool",
            ShareItem::Thinking { .. } => "thinking",
            ShareItem::Notice { .. } => "notice",
        })
        .collect()
}
