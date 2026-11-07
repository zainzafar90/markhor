use markhor_contract::block::{Block, BlockKind};
use markhor_contract::harness::Harness;
use markhor_contract::ids::CommandId;
use markhor_contract::model_list::ModelsReply;

use crate::support::client::Client;

pub fn temp_repo(root: &std::path::Path) -> String {
    let repo = root.join("repo");

    std::fs::create_dir_all(&repo).unwrap();

    let made = std::process::Command::new("git")
        .args(["init", "-q"])
        .current_dir(&repo)
        .status()
        .unwrap();

    assert!(made.success());

    std::fs::canonicalize(repo)
        .unwrap()
        .to_string_lossy()
        .into_owned()
}

/* the cheapest default the harness lists */
pub async fn cheap_model(client: &Client, harness: Harness) -> Option<String> {
    let path = format!("/v1/models?harness={}", harness.as_str());
    let reply: ModelsReply = client.get_patient(&path).await.json();
    let models = reply.agents.into_iter().next()?.models?;

    println!(
        "{harness:?} models: {:?}",
        models.iter().map(|m| &m.id).collect::<Vec<_>>()
    );

    ["haiku", "mini"].iter().find_map(|hint| {
        models
            .iter()
            .find(|m| m.id.to_lowercase().contains(hint))
            .map(|m| m.id.clone())
    })
}

pub fn reply_text(blocks: &[Block]) -> String {
    blocks
        .iter()
        .filter_map(|b| match &b.kind {
            BlockKind::AssistantText { text } => Some(text.clone()),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn tool_calls(blocks: &[Block]) -> Vec<String> {
    blocks
        .iter()
        .filter_map(|b| match &b.kind {
            BlockKind::Tool {
                name,
                input_preview,
                ..
            } => Some(format!("{name}: {input_preview}")),
            _ => None,
        })
        .collect()
}

pub fn finished(blocks: &[Block], command: CommandId) -> bool {
    blocks.iter().any(|b| {
        b.command_id == Some(command)
            && matches!(&b.kind, BlockKind::UserText { status, .. } if status.is_terminal())
    })
}
