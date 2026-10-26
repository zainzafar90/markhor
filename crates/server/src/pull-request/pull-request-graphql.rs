use std::path::Path;

use zenro_contract::pull_request_conversation::PrConversation;
use zenro_contract::pull_request_facts::PrFailure;

use crate::pull_request::checks::{self, ChecksRead, parse_checks};
use crate::pull_request::gh::{JSON_CAP, read_text};
use crate::pull_request::threads::{self, parse_conversation};

/* owner and repo come from the remote */
async fn graphql(dir: &Path, query: &str, number: u64) -> Result<String, PrFailure> {
    let number_field = format!("number={number}");
    let query_field = format!("query={query}");
    let args = [
        "api",
        "graphql",
        "-F",
        "owner={owner}",
        "-F",
        "name={repo}",
        "-F",
        &number_field,
        "-f",
        &query_field,
    ];

    read_text(dir, &args, JSON_CAP).await
}

pub async fn read_checks(dir: &Path, number: u64) -> Result<ChecksRead, PrFailure> {
    parse_checks(&graphql(dir, checks::QUERY, number).await?)
}

pub async fn read_conversation(dir: &Path, number: u64) -> Result<PrConversation, PrFailure> {
    parse_conversation(&graphql(dir, threads::QUERY, number).await?)
}
