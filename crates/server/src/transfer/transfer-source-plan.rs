use std::path::{Path, PathBuf};

use markhor_contract::ids::{ConversationId, TransferId};
use markhor_contract::transfer::{MoveCounts, Refusal, RefusalReason};
use markhor_contract::transfer_steps::{MAX_ATTACHMENT_BYTES, MAX_MOVED_BLOCKS, SourceFacts};

use crate::op_error::OpError;
use crate::server_app::App;
use crate::transfer::file_hash::seal_attachments;
use crate::transfer::patch::clear_scratch;
use crate::transfer::refusal::FOLDER_WAIT;
use crate::transfer::source_folder::{FolderRead, FolderRequest, read_folder};
use crate::transfer::source_manifest::Manifest;
use crate::transfer::source_read::{ChatRead, read_chat};

fn refusal(reason: RefusalReason, message: &str) -> Refusal {
    Refusal {
        reason,
        message: message.to_owned(),
    }
}

pub fn counts(read: &ChatRead) -> MoveCounts {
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

pub fn chat_refusals(read: &ChatRead, moves: &MoveCounts) -> Vec<Refusal> {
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

    if read.window.counted > MAX_MOVED_BLOCKS {
        found.push(refusal(
            RefusalReason::ChatTooLong,
            "This chat has over 10,000 blocks, which a move does not carry",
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

/* where patch lands; scratch holds git's throwaway files */
pub struct Paths {
    pub scratch: PathBuf,
    pub patch: PathBuf,
}

/* read-only; folder lock excludes git actions and undo */
pub async fn plan_source(
    app: &App,
    chat: ConversationId,
    own: Option<TransferId>,
    paths: &Paths,
) -> Result<Planned, OpError> {
    let first = app
        .store
        .read(move |conn| read_chat(conn, chat, own))
        .await?;

    let held = match &first.project_name {
        Some(_) => Some(
            app.folder_locks
                .acquire_or_busy(&first.cwd, FOLDER_WAIT)
                .await?,
        ),
        None => None,
    };

    /* reread under lock: an earlier undo has finished */
    let mut read = match held {
        Some(_) => {
            app.store
                .read(move |conn| read_chat(conn, chat, own))
                .await?
        }
        None => first,
    };

    if own.is_some() {
        seal_attachments(app, &mut read.manifest.attachments).await?;
    }

    let moves = counts(&read);
    let mut refusals = chat_refusals(&read, &moves);

    let folder = match &read.project_name {
        None => None,
        Some(name) => {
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
