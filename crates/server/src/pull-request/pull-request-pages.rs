use markhor_contract::pull_request_facts::PrFailure;

use crate::pull_request::checks_shape::Pull as ChecksPull;
use crate::pull_request::json::PageInfo;
use crate::pull_request::threads_shape::{Connection, Pull as ConversationPull};

/* extra pages; bounded by gh deadline */
pub const EXTRA_PAGES: usize = 3;

pub trait Paged: Sized {
    type Cursor;

    /* None when nothing more can be fetched */
    fn next_cursor(&self) -> Option<Self::Cursor>;

    fn absorb(&mut self, next: Self);
}

pub async fn read_pages<P, F, Fut>(first: P, fetch: F) -> Result<P, PrFailure>
where
    P: Paged,
    F: Fn(P::Cursor) -> Fut,
    Fut: Future<Output = Result<P, PrFailure>>,
{
    let mut all = first;

    for _ in 0..EXTRA_PAGES {
        let Some(cursor) = all.next_cursor() else {
            break;
        };

        all.absorb(fetch(cursor).await?);
    }

    Ok(all)
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Cursors {
    pub comments: Option<String>,
    pub reviews: Option<String>,
    pub threads: Option<String>,
}

/* finished connection resumes at end, empty */
fn resume<T>(connection: &Connection<T>) -> Option<String> {
    connection.page.end.clone()
}

fn append<T>(into: &mut Connection<T>, next: Connection<T>) {
    into.nodes.extend(next.nodes);
    into.page = next.page;
}

impl Paged for ConversationPull {
    type Cursor = Cursors;

    fn next_cursor(&self) -> Option<Cursors> {
        let more = [&self.comments.page, &self.reviews.page, &self.threads.page]
            .iter()
            .any(|page| page.cursor().is_some());

        more.then(|| Cursors {
            comments: resume(&self.comments),
            reviews: resume(&self.reviews),
            threads: resume(&self.threads),
        })
    }

    fn absorb(&mut self, next: Self) {
        append(&mut self.comments, next.comments);
        append(&mut self.reviews, next.reviews);
        append(&mut self.threads, next.threads);
    }
}

impl Paged for ChecksPull {
    type Cursor = String;

    fn next_cursor(&self) -> Option<String> {
        self.commits
            .nodes
            .first()
            .and_then(|node| node.commit.rollup.as_ref())
            .and_then(|rollup| rollup.contexts.page.cursor())
    }

    /* head moved: stop, keep the cut */
    fn absorb(&mut self, next: Self) {
        let moved = self.head != next.head;
        let Some(into) = self
            .commits
            .nodes
            .first_mut()
            .and_then(|node| node.commit.rollup.as_mut())
            .map(|rollup| &mut rollup.contexts)
        else {
            return;
        };
        let from = next
            .commits
            .nodes
            .into_iter()
            .next()
            .and_then(|node| node.commit.rollup)
            .map(|rollup| rollup.contexts);

        match from {
            Some(from) if !moved => {
                into.nodes.extend(from.nodes);
                into.page = from.page;
            }
            _ => into.page = PageInfo::default(),
        }
    }
}

#[cfg(test)]
#[path = "pull-request-pages-tests.rs"]
mod tests;
