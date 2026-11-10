/* shapes from T3 Code (MIT): source-control-gitlab/src/server/GitLabPullRequestCli.ts */
use markhor_contract::pull_request_conversation::{PrComment, PrConversation, PrSide, PrThread};
use markhor_contract::pull_request_facts::{PrCut, PrFailure};
use serde::Deserialize;

use crate::pull_request::gitlab_sections::encoded;
use crate::pull_request::json::unreadable;
use crate::pull_request::text::clean;

/* GitLab caps a page at 100 */
pub const DISCUSSION_CAP: usize = 100;
const BODY_CAP: usize = 16 * 1024;

pub fn discussions_path(project: &str, number: u64) -> String {
    format!(
        "projects/{}/merge_requests/{number}/discussions?per_page={DISCUSSION_CAP}",
        encoded(project)
    )
}

/* one row past a full page */
pub fn discussions_probe_path(project: &str, number: u64) -> String {
    format!(
        "projects/{}/merge_requests/{number}/discussions?per_page=1&page={}",
        encoded(project),
        DISCUSSION_CAP + 1
    )
}

pub fn is_full_page(text: &str) -> bool {
    serde_json::from_str::<Vec<serde::de::IgnoredAny>>(text)
        .is_ok_and(|rows| rows.len() >= DISCUSSION_CAP)
}

pub fn has_rows(text: &str) -> bool {
    serde_json::from_str::<Vec<serde::de::IgnoredAny>>(text).is_ok_and(|rows| !rows.is_empty())
}

#[derive(Deserialize)]
struct Author {
    username: String,
    #[serde(default)]
    bot: bool,
}

#[derive(Deserialize)]
struct Position {
    #[serde(default)]
    new_path: Option<String>,
    #[serde(default)]
    old_path: Option<String>,
    #[serde(default)]
    new_line: Option<u32>,
    #[serde(default)]
    old_line: Option<u32>,
    #[serde(default)]
    head_sha: Option<String>,
}

#[derive(Deserialize)]
struct Note {
    id: u64,
    body: String,
    author: Option<Author>,
    created_at: String,
    #[serde(default)]
    system: bool,
    #[serde(default)]
    position: Option<Position>,
    #[serde(default)]
    resolved: Option<bool>,
}

#[derive(Deserialize)]
struct Discussion {
    id: String,
    notes: Vec<Note>,
}

fn comment_of(note: &Note, url: &str) -> PrComment {
    let (body, body_cut) = clean(&note.body, BODY_CAP);

    PrComment {
        id: note.id.to_string(),
        author: note
            .author
            .as_ref()
            .map_or_else(|| "ghost".to_owned(), |user| user.username.clone()),
        bot: note.author.as_ref().is_some_and(|user| user.bot),
        body,
        body_cut,
        created_at: note.created_at.clone(),
        url: Some(format!("{url}#note_{}", note.id)),
        can_edit: false,
        reactions: Vec::new(),
    }
}

fn thread_of(discussion: &Discussion, url: &str, head: &str) -> Option<PrThread> {
    let position = discussion.notes.first()?.position.as_ref()?;
    let path = position
        .new_path
        .as_deref()
        .or(position.old_path.as_deref())?;
    let comments: Vec<PrComment> = discussion
        .notes
        .iter()
        .filter(|note| !note.system)
        .map(|note| comment_of(note, url))
        .collect();
    let shown = u32::try_from(comments.len()).unwrap_or(u32::MAX);

    Some(PrThread {
        id: discussion.id.clone(),
        path: clean(path, 4096).0,
        line: position.new_line.or(position.old_line),
        start_line: None,
        side: if position.new_line.is_some() {
            PrSide::Right
        } else {
            PrSide::Left
        },
        outdated: position.head_sha.as_deref().is_some_and(|sha| sha != head),
        resolved: discussion.notes[0].resolved.unwrap_or(false),
        can_resolve: false,
        comments,
        comments_cut: PrCut {
            shown,
            total: shown,
        },
    })
}

/* system notes skipped; more = rows past the page */
pub fn conversation_of(
    text: &str,
    url: &str,
    head: &str,
    more: bool,
) -> Result<PrConversation, PrFailure> {
    let all: Vec<Discussion> =
        serde_json::from_str(text).map_err(|error| unreadable("mr discussions", error))?;
    let mut comments = Vec::new();
    let mut threads = Vec::new();

    for discussion in all.iter().take(DISCUSSION_CAP) {
        if let Some(thread) = thread_of(discussion, url, head) {
            threads.push(thread);
        } else {
            comments.extend(
                discussion
                    .notes
                    .iter()
                    .filter(|note| !note.system)
                    .map(|note| comment_of(note, url)),
            );
        }
    }

    let cut = |len: usize| {
        let shown = u32::try_from(len).unwrap_or(u32::MAX);

        PrCut {
            shown,
            total: shown + u32::from(more),
        }
    };

    Ok(PrConversation {
        body_reactions: Vec::new(),
        comments_cut: cut(comments.len()),
        comments,
        reviews: Vec::new(),
        reviews_cut: PrCut { shown: 0, total: 0 },
        threads_cut: cut(threads.len()),
        threads,
    })
}
