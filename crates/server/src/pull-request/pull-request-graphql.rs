use markhor_contract::pull_request_conversation::PrConversation;
use markhor_contract::pull_request_facts::PrFailure;

use crate::git::command::Tool;
use crate::git::gh_host::checks_query;
use crate::git::gh_host_config::ensure_host;
use crate::pull_request::checks::{self, ChecksRead, build_checks};
use crate::pull_request::gh::{JSON_CAP, read_text, tool_failure};
use crate::pull_request::json::unreadable;
use crate::pull_request::pages::{Cursors, read_pages};
use crate::pull_request::repo::Scope;
use crate::pull_request::threads::{self, build_conversation};

/* owner and name are raw (-f), never typed */
async fn graphql(
    scope: Scope<'_>,
    query: &str,
    number: u64,
    cursors: &[(&str, &Option<String>)],
) -> Result<String, PrFailure> {
    let (owner, name) = scope
        .repo
        .split_once('/')
        .ok_or_else(|| unreadable("graphql", "repository is not owner/name"))?;
    let mut fields = vec![
        format!("owner={owner}"),
        format!("name={name}"),
        format!("query={query}"),
    ];

    for (key, cursor) in cursors {
        if let Some(cursor) = cursor {
            fields.push(format!("{key}={cursor}"));
        }
    }

    let number_field = format!("number={number}");
    let mut args = vec!["api", "graphql", "-F", &number_field];

    for field in &fields {
        args.extend(["-f", field]);
    }

    read_text(scope.dir, &args, JSON_CAP).await
}

pub async fn read_checks(scope: Scope<'_>, number: u64) -> Result<ChecksRead, PrFailure> {
    ensure_host(Tool::Gh, scope.dir)
        .await
        .map_err(tool_failure)?;

    let page = move |after: Option<String>| async move {
        let text = graphql(
            scope,
            &checks_query(scope.dir, checks::QUERY),
            number,
            &[("after", &after)],
        )
        .await?;

        checks::parse_pull(&text)
    };
    let first = page(None).await?;

    build_checks(read_pages(first, |after| page(Some(after))).await?)
}

pub async fn read_conversation(scope: Scope<'_>, number: u64) -> Result<PrConversation, PrFailure> {
    let page = move |at: Cursors| async move {
        let fields = [
            ("commentsAfter", &at.comments),
            ("reviewsAfter", &at.reviews),
            ("threadsAfter", &at.threads),
        ];
        let text = graphql(scope, threads::QUERY, number, &fields).await?;

        threads::parse_pull(&text)
    };
    let first = page(Cursors::default()).await?;

    build_conversation(read_pages(first, page).await?)
}
