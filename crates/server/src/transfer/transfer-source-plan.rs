use std::path::{Path, PathBuf};
use std::time::Duration;

use rusqlite::{Connection, OptionalExtension, params};
use zenro_contract::acp_agent::AcpAgentId;
use zenro_contract::harness::Harness;
use zenro_contract::ids::{ConversationId, TransferId};
use zenro_contract::transfer::{MoveCounts, Refusal, RefusalReason};
use zenro_contract::transfer_steps::{ChatSettings, MAX_ATTACHMENT_BYTES, SourceFacts};

use crate::command::receipt::parse_harness;
use crate::conversation::acp::stored_acp_agent;
use crate::conversation::settings_stored::stored_settings;
use crate::journal::append::to_u64;
use crate::op_error::OpError;
use crate::rewind::fork_copy::shown_blocks;
use crate::server_app::App;
use crate::transfer::moves::{has_active_run, read_leaving};
use crate::transfer::patch::clear_scratch;
use crate::transfer::source_blocks::{Window, window};
use crate::transfer::source_folder::{Base, FolderRead, FolderRequest, read_folder};
use crate::transfer::source_manifest::{Manifest, read_manifest};
use crate::worktree::row::live_worktree_of;

const FOLDER_WAIT: Duration = Duration::from_secs(30);

struct ChatRead {
    title: String,
    cwd: String,
    harness: Harness,
    acp_agent: Option<AcpAgentId>,
    settings: ChatSettings,
    project_name: Option<String>,
    base: Option<Base>,
    turns: u64,
    window: Window,
    manifest: Manifest,
    running: bool,
    moving: bool,
}

/* `own`: the transfer that holds the lock, if any */
fn read_chat(
    conn: &Connection,
    chat: ConversationId,
    own: Option<TransferId>,
) -> Result<ChatRead, OpError> {
    let (title, cwd, harness, acp, project): (String, String, String, Option<String>, Option<String>) = conn
        .query_row(
            "SELECT c.title, c.cwd, c.harness, c.acp_agent, p.name FROM conversations c
             LEFT JOIN projects p ON p.project_id = c.project_id
             WHERE c.conversation_id = ?1",
            params![chat.to_string()],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?, row.get(4)?)),
        )
        .optional()?
        .ok_or_else(|| OpError::not_found("conversation not found"))?;
    let stored = stored_settings(conn, chat)?;
    let turns: i64 = conn.query_row(
        &format!("SELECT COUNT(*) FROM blocks WHERE {} AND kind = 'user_text'", shown_blocks()),
        params![chat.to_string(), i64::MAX],
        |row| row.get(0),
    )?;

    Ok(ChatRead {
        title,
        cwd,
        harness: parse_harness(&harness)?,
        acp_agent: stored_acp_agent(acp)?,
        settings: ChatSettings {
            model: stored.current.default_model,
            effort: stored.current.effort,
            permission_mode: stored.current.permission_mode,
            plan: stored.current.plan,
            subagents: stored.current.subagents,
        },
        project_name: project,
        base: live_worktree_of(conn, chat)?.map(|worktree| Base {
            branch: worktree.base_branch,
            commit: worktree.base_commit,
        }),
        turns: to_u64(turns)?,
        window: window(conn, chat)?,
        manifest: read_manifest(conn, chat)?,
        running: has_active_run(conn, chat)?,
        moving: read_leaving(conn, chat)?.is_some_and(|link| Some(link.transfer_id) != own),
    })
}

fn refusal(reason: RefusalReason, message: &str) -> Refusal {
    Refusal {
        reason,
        message: message.to_owned(),
    }
}

fn counts(read: &ChatRead) -> MoveCounts {
    MoveCounts {
        blocks: read.window.total,
        turns: read.turns,
        bookmarks: read.manifest.bookmarks.len() as u64,
        queued: read.manifest.queued.len() as u64,
        attachments: read.manifest.attachments.len() as u64,
        attachment_bytes: read
            .manifest
            .attachments
            .iter()
            .map(|file| file.reference.size)
            .sum(),
    }
}

fn chat_refusals(read: &ChatRead, moves: &MoveCounts) -> Vec<Refusal> {
    let mut found = Vec::new();

    if read.running {
        found.push(refusal(
            RefusalReason::RunActive,
            "A turn is running. Wait for it to end, or Stop it",
        ));
    }

    if read.moving {
        found.push(refusal(
            RefusalReason::AlreadyMoving,
            "This chat is already moving, or has moved",
        ));
    }

    if moves.attachment_bytes > MAX_ATTACHMENT_BYTES {
        found.push(refusal(
            RefusalReason::AttachmentsTooBig,
            "The attachments are over 200 MiB",
        ));
    }

    found
}

pub struct Planned {
    pub facts: SourceFacts,
    pub manifest: Manifest,
}

/* where the patch lands; the scratch dir holds git's throwaway files */
pub struct Paths {
    pub scratch: PathBuf,
    pub patch: PathBuf,
}

/* reads only; the folder lock keeps git actions out while the patch builds */
pub async fn plan_source(
    app: &App,
    chat: ConversationId,
    own: Option<TransferId>,
    paths: &Paths,
) -> Result<Planned, OpError> {
    let read = app
        .store
        .read(move |conn| read_chat(conn, chat, own))
        .await?;
    let moves = counts(&read);
    let mut refusals = chat_refusals(&read, &moves);
    let folder = match &read.project_name {
        None => None,
        Some(name) => {
            let _held = app
                .folder_locks
                .acquire_or_busy(&read.cwd, FOLDER_WAIT)
                .await?;
            let request = FolderRequest {
                cwd: Path::new(&read.cwd),
                project_name: name.clone(),
                base: read.base,
                scratch: &paths.scratch,
                patch_out: &paths.patch,
            };
            let outcome = read_folder(request).await;

            clear_scratch(&paths.scratch).await?;

            match outcome? {
                FolderRead::Folder(facts) => Some(facts),
                FolderRead::Refused(why) => {
                    refusals.push(why);

                    None
                }
            }
        }
    };

    Ok(Planned {
        facts: SourceFacts {
            environment_id: app.environment_id(),
            conversation_id: chat,
            title: read.title,
            harness: read.harness,
            acp_agent: read.acp_agent,
            settings: read.settings,
            moves,
            folder,
            refusals,
        },
        manifest: read.manifest,
    })
}
