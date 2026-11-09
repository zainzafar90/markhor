use std::time::Duration;

use markhor_contract::ids::{ConversationId, RunId};
use markhor_contract::turn_diff::{TurnPatchReply, TurnUntil};

use crate::checkpoint::git::{Deadline, GitEnv};
use crate::checkpoint::name_bytes::from_hex;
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

#[derive(Debug)]
pub struct PatchAsk {
    pub tree: Option<String>,
    pub path: String,
    pub old_path: Option<String>,
    /* exact bytes of a name that is not utf-8 */
    pub path_hex: Option<String>,
    pub old_path_hex: Option<String>,
}

fn clean_path(path: &str) -> Result<(), OpError> {
    if path.is_empty() || path.len() > PATH_BYTES || path.contains('\0') {
        return Err(OpError::invalid("the file path is empty or too long"));
    }

    Ok(())
}

/* hex only, so never read as git option */
fn clean_tree(tree: &str) -> Result<(), OpError> {
    let sized = tree.len() == 40 || tree.len() == 64;

    if !sized || !tree.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(OpError::invalid("the snapshot id is not a tree id"));
    }

    Ok(())
}

fn clean_hex(hex: &str) -> Result<(), OpError> {
    match from_hex(hex) {
        Some(bytes) if !bytes.is_empty() && !bytes.contains(&0) => Ok(()),
        _ => Err(OpError::invalid("the file name bytes are not valid")),
    }
}

impl PatchAsk {
    fn check(&self) -> Result<(), OpError> {
        clean_path(&self.path)?;

        if let Some(old) = &self.old_path {
            clean_path(old)?;
        }

        for hex in [&self.path_hex, &self.old_path_hex].into_iter().flatten() {
            clean_hex(hex)?;
        }

        self.tree.as_deref().map_or(Ok(()), clean_tree)
    }

    /* literal pathspecs: names are never globs or magic */
    fn pathspecs(&self) -> Vec<Vec<u8>> {
        let literal = |hex: &Option<String>, text: &str| {
            let mut spec = b":(literal)".to_vec();

            /* check() already vetted the hex */
            spec.extend(
                hex.as_deref()
                    .and_then(from_hex)
                    .unwrap_or_else(|| text.as_bytes().to_vec()),
            );
            spec
        };
        let mut specs = vec![literal(&self.path_hex, &self.path)];

        if let Some(old) = &self.old_path {
            specs.push(literal(&self.old_path_hex, old));
        }

        specs
    }
}

/* now diff reads its list's snapshot, not folder */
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

pub(super) async fn file_section(
    env: &GitEnv,
    from: &str,
    to: &str,
    ask: &PatchAsk,
) -> Result<Option<Section>, ToolError> {
    let args = [
        "diff",
        "-M",
        "--no-color",
        "--no-ext-diff",
        PREFIXES[0],
        PREFIXES[1],
        from,
        to,
        "--",
    ];
    let child = env.spawn_with(&args, &ask.pathspecs(), false)?;
    let sections = collect_patches(child, 2).await?;

    Ok(sections.into_iter().find(|found| found.path == ask.path))
}

impl Checkpoints {
    /* from private store; the checkout is never touched */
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
