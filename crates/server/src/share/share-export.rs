use markhor_contract::ids::{ConversationId, EnvironmentId};
use markhor_contract::share::{
    PREVIEW_TURNS, ShareBody, ShareExport, ShareFormat, ShareItem, ShareRequest,
};

use crate::op_error::OpError;
use crate::share::items::build_items;
use crate::share::markdown::render_markdown;
use crate::share::options::check_request;
use crate::share::read::{ChatSource, read_chat};
use crate::share::redact_items::{redact_items, redact_title};
use crate::store::handle::Store;

fn count_turns(items: &[ShareItem]) -> usize {
    items
        .iter()
        .filter(|item| matches!(item, ShareItem::User { .. }))
        .count()
}

pub fn first_turns(items: &[ShareItem], turns: usize) -> &[ShareItem] {
    let mut seen = 0;

    for (at, item) in items.iter().enumerate() {
        if matches!(item, ShareItem::User { .. }) {
            seen += 1;
        }

        if seen > turns {
            return &items[..at];
        }
    }

    items
}

/* pure: same input, same export */
pub fn compose(
    source: ChatSource,
    request: &ShareRequest,
    home: &str,
    environment_id: EnvironmentId,
) -> Result<ShareExport, OpError> {
    let items = build_items(&source.blocks, &source.facts, request)?;
    let (mut items, hidden_in_items) = redact_items(items, home);
    let (title, hidden_in_title) = redact_title(&source.title, home);
    let turns = count_turns(&items);
    let full = render_markdown(&title, &items);
    let bytes = full.len() as u64;

    let shown_len = match request.preview {
        true => first_turns(&items, PREVIEW_TURNS).len(),
        false => items.len(),
    };

    let shown_turns = count_turns(&items[..shown_len]);

    let body = match request.format {
        ShareFormat::Markdown if shown_len == items.len() => ShareBody::Markdown { text: full },
        ShareFormat::Markdown => ShareBody::Markdown {
            text: render_markdown(&title, &items[..shown_len]),
        },
        ShareFormat::Html => {
            items.truncate(shown_len);

            ShareBody::Items { items }
        }
    };

    Ok(ShareExport {
        environment_id,
        title,
        body,
        hidden: hidden_in_items + hidden_in_title,
        turns: turns as u64,
        shown_turns: shown_turns as u64,
        bytes,
    })
}

pub async fn export_chat(
    store: &Store,
    id: ConversationId,
    request: ShareRequest,
    home: String,
) -> Result<ShareExport, OpError> {
    check_request(&request)?;

    let environment_id = store.meta().environment_id;
    let source = read_chat(store, id).await?;

    tokio::task::spawn_blocking(move || compose(source, &request, &home, environment_id))
        .await
        .map_err(|error| OpError::Persistence(format!("share export task failed: {error}")))?
}

#[cfg(test)]
mod tests {
    use super::*;

    fn user(text: &str) -> ShareItem {
        ShareItem::User {
            time: None,
            text: text.to_owned(),
            starred: false,
            attachments: Vec::new(),
        }
    }

    fn reply(text: &str) -> ShareItem {
        ShareItem::Reply {
            text: text.to_owned(),
        }
    }

    #[test]
    fn the_cut_keeps_whole_turns_and_drops_the_rest() {
        let items = [
            user("a"),
            reply("1"),
            user("b"),
            reply("2"),
            user("c"),
            reply("3"),
        ];

        assert_eq!(first_turns(&items, 2), &items[..4]);
        assert_eq!(first_turns(&items, 3), &items[..]);
        assert_eq!(first_turns(&items, 9), &items[..]);
        assert!(first_turns(&items, 0).is_empty());
    }
}
