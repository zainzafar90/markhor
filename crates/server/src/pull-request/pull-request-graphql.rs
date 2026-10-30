use markhor_contract::pull_request_conversation::PrConversation;
use markhor_contract::pull_request_facts::PrFailure;

use crate::pull_request::checks::{self, ChecksRead, parse_checks};
use crate::pull_request::gh::{JSON_CAP, read_text};
use crate::pull_request::json::unreadable;
use crate::pull_request::repo::Scope;
use crate::pull_request::threads::{self, parse_conversation};

/* owner and name are raw strings (-f), never typed by gh */
async fn graphql(scope: Scope<'_>, query: &str, number: u64) -> Result<String, PrFailure> {
    let (owner, name) = scope
        .repo
        .split_once('/')
        .ok_or_else(|| unreadable("graphql", "repository is not owner/name"))?;
    let owner_field = format!("owner={owner}");
    let name_field = format!("name={name}");
    let number_field = format!("number={number}");
    let query_field = format!("query={query}");
    let args = [
        "api",
        "graphql",
        "-f",
        &owner_field,
        "-f",
        &name_field,
        "-F",
        &number_field,
        "-f",
        &query_field,
    ];

    read_text(scope.dir, &args, JSON_CAP).await
}

pub async fn read_checks(scope: Scope<'_>, number: u64) -> Result<ChecksRead, PrFailure> {
    parse_checks(&graphql(scope, checks::QUERY, number).await?)
}

pub async fn read_conversation(scope: Scope<'_>, number: u64) -> Result<PrConversation, PrFailure> {
    parse_conversation(&graphql(scope, threads::QUERY, number).await?)
}
