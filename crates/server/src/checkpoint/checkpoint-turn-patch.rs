use std::time::Duration;

use markhor_contract::ids::{ConversationId, RunId};
use markhor_contract::turn_diff::{TurnPatchReply, TurnUntil};

use crate::checkpoint::git::{Deadline, GitEnv};
use crate::checkpoint::scratch::{Pin, kept_objects};
use crate::checkpoint::service::Checkpoints;
use crate::checkpoint::store::ProjectStore;
use crate::checkpoint::turn_span::{SpanEnd, load_span};
use crate::git::command::ToolError;
use crate::git::diff_parse::PatchBudget;
use crate::git::diff_stream::{PREFIXES, Section, collect_patches};
use crate::op_error::OpError;

const PATCH_BUDGET: Duration = Duration::from_secs(10);
const PATH_BYTES: usize = 4096;

/* which file, and for a now diff the tree its list named */
#[derive(Debug)]
pub struct PatchAsk {
    pub tree: Option<String>,
    pub path: String,
    pub old_path: Option<String>,
}

fn clean_path(path: &str) -> Result<(), OpError> {
    if path.is_empty() || path.len() > PATH_BYTES || path.contains('\0') {
        return Err(OpError::invalid("the file path is empty or too long"));
    }

    Ok(())
}

/* hex only, so it can never read as a git option */
fn clean_tree(tree: &str) -> Result<(), OpError> {
    let sized = tree.len() == 40 || tree.len() == 64;

    if !sized || !tree.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(OpError::invalid("the snapshot id is not a tree id"));
    }

    Ok(())
}

impl PatchAsk {
    fn check(&self) -> Result<(), OpError> {
        clean_path(&self.path)?;

        if let Some(old) = &self.old_path {
            clean_path(old)?;
        }

        self.tree.as_deref().map_or(Ok(()), clean_tree)
    }
}

/* a now diff reads the snapshot its list was made from, never the folder again */
async fn end_tree(
    store: &ProjectStore,
    chat: ConversationId,
    end: &SpanEnd,
    tree: Option<String>,
    deadline: Deadline,
) -> Result<(String, GitEnv, Option<Pin>), OpError> {
    match (end, tree) {
        (SpanEnd::Tree { tree, .. }, None) => Ok((tree.clone(), GitEnv::bare(store.dir()), None)),
        (SpanEnd::Now, Some(tree)) => {
            for objects in kept_objects(store, chat) {
                /* the snapshot stays while this patch reads it */
                let pin = objects.parent().map(Pin::of);
                let env = GitEnv::bare(store.dir()).with_objects(objects);
                let out = env.run(&["cat-file", "-t", &tree], None, deadline).await?;

                if out.success && out.stdout.trim_ascii() == b"tree" {
                    return Ok((tree, env, pin));
                }
            }

            Err(OpError::not_found(
                "that snapshot is gone; reload the file list",
            ))
        }
        (SpanEnd::Now, None) => Err(OpError::invalid("a now diff needs the tree its list named")),
        (SpanEnd::Tree { .. }, Some(_)) => Err(OpError::invalid("only a now diff takes a tree")),
    }
}

/* literal pathspecs: a name is never a glob or a magic prefix */
async fn file_section(
    env: &GitEnv,
    from: &str,
    to: &str,
    ask: &PatchAsk,
) -> Result<Option<Section>, ToolError> {
    let new = format!(":(literal){}", ask.path);
    let old = ask
        .old_path
        .as_ref()
        .map(|path| format!(":(literal){path}"));
    let mut args = vec![
        "diff",
        "-M",
        "--no-color",
        "--no-ext-diff",
        PREFIXES[0],
        PREFIXES[1],
        from,
        to,
        "--",
        &new,
    ];

    if let Some(old) = &old {
        args.push(old);
    }

    let sections = collect_patches(env.spawn(&args, false)?, 2).await?;

    Ok(sections.into_iter().find(|found| found.path == ask.path))
}

impl Checkpoints {
    /* one file of a turn diff, from the private store; the checkout is never touched */
    pub async fn turn_patch(
        &self,
        chat: ConversationId,
        from: RunId,
        until: TurnUntil,
        ask: PatchAsk,
    ) -> Result<TurnPatchReply, OpError> {
        ask.check()?;

        let running = self.running();
        let span = self
            .inner
            .store
            .read(move |conn| load_span(conn, chat, from, until, &running))
            .await?;
        let store = ProjectStore::new(&self.inner.root, span.project);
        let _store = self.store_lock(&store).read_owned().await;
        let deadline = Deadline::after(PATCH_BUDGET);
        let (to, env, _pin) = end_tree(&store, chat, &span.end, ask.tree.clone(), deadline).await?;
        let section = file_section(&env, &span.from_tree, &to, &ask)
            .await?
            .ok_or_else(|| OpError::not_found("that file is not in this diff"))?;
        let patch = PatchBudget::default().settle(section.text, section.bytes, section.binary);

        Ok(TurnPatchReply {
            environment_id: self.inner.store.meta().environment_id,
            conversation_id: chat,
            path: ask.path,
            patch,
        })
    }
}
