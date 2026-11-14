use std::path::{Path, PathBuf};

use serde::Deserialize;
use serde_json::{Value, json};

use crate::conversation::folder::settled_folder;
use crate::mcp::failure::{McpFailure, McpResult};
use crate::mcp::sessions::McpScope;
use crate::mcp::show_file_check::{ShownFile, inspect};
use crate::mcp::tool_args::{parse_args, trimmed_within};
use crate::mcp::tool_output::ToolOutput;
use crate::server_app::App;

const MAX_FILES: usize = 4;
const MAX_CAPTION: usize = 200;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    files: Vec<String>,
    #[serde(default)]
    caption: Option<String>,
}

fn checked_files(files: &[String]) -> McpResult<()> {
    if files.is_empty() || files.len() > MAX_FILES {
        return Err(McpFailure::refused("files is 1 to 4 paths"));
    }

    Ok(())
}

fn caption_of(raw: Option<String>) -> McpResult<Option<String>> {
    let Some(text) = raw else {
        return Ok(None);
    };
    let clean = trimmed_within("caption", &text, MAX_CAPTION)?;

    Ok((!clean.is_empty()).then_some(clean))
}

fn card(shown: &[ShownFile], caption: Option<String>) -> Value {
    let mut value = json!({ "files": shown });

    if let Some(caption) = caption {
        value["caption"] = json!(caption);
    }

    value
}

fn inspect_all(root: &Path, files: &[String]) -> McpResult<Vec<ShownFile>> {
    files.iter().map(|given| inspect(root, given)).collect()
}

pub async fn show_file(app: &App, scope: McpScope, args: Value) -> McpResult<ToolOutput> {
    let args: Args = parse_args(args)?;

    checked_files(&args.files)?;

    let caption = caption_of(args.caption)?;
    let chat = scope.conversation_id;
    let folder = app
        .store
        .read(move |conn| settled_folder(conn, chat))
        .await?;
    let root = PathBuf::from(folder.cwd);
    let files = args.files;
    let shown = tokio::task::spawn_blocking(move || inspect_all(&root, &files))
        .await
        .map_err(|error| {
            tracing::error!(%error, "show_file worker failed");

            McpFailure::Failed("Markhor could not read the files; try again".to_owned())
        })??;

    Ok(ToolOutput::plain(card(&shown, caption)))
}
