use markhor_contract::usage::Usage;
use markhor_contract::usage_summary::{SummaryRange, UsageSummaryReply};
use rusqlite::{Connection, params};

use crate::command::receipt::parse_harness;
use crate::op_error::OpError;
use crate::store::handle::Store;
use crate::usage::summary_fold::{RunFacts, summarize};

/* runs started in range, each with last usage */
const RUNS_SINCE: &str = "
SELECT c.harness, COALESCE(json_extract(s.envelope, '$.data.model'), ''),
    (SELECT json_extract(u.envelope, '$.data') FROM journal u
     WHERE u.type = 'run.usage' AND u.run_id = s.run_id ORDER BY u.seq DESC LIMIT 1)
FROM journal s JOIN conversations c ON c.conversation_id = s.conversation_id
WHERE s.type = 'run.started' AND json_extract(s.envelope, '$.at') >= ?1
ORDER BY s.seq
";

pub async fn usage_summary(
    store: &Store,
    range: SummaryRange,
) -> Result<UsageSummaryReply, OpError> {
    let environment_id = store.meta().environment_id;

    store
        .read(move |conn| {
            let since = since(conn, range)?;
            let agents = summarize(runs_since(conn, &since)?);

            Ok(UsageSummaryReply {
                environment_id,
                range,
                since,
                agents,
            })
        })
        .await
}

fn since(conn: &Connection, range: SummaryRange) -> Result<String, OpError> {
    let offset = format!("-{} days", range.days());

    Ok(conn.query_row(
        "SELECT strftime('%Y-%m-%dT%H:%M:%fZ', 'now', ?1)",
        params![offset],
        |row| row.get(0),
    )?)
}

fn runs_since(conn: &Connection, since: &str) -> Result<Vec<RunFacts>, OpError> {
    let mut statement = conn.prepare(RUNS_SINCE)?;
    let rows = statement.query_map(params![since], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, Option<String>>(2)?,
        ))
    })?;
    let mut runs = Vec::new();

    for row in rows {
        let (harness, started_model, usage) = row?;
        let usage: Option<Usage> = usage.map(|text| serde_json::from_str(&text)).transpose()?;

        runs.push(RunFacts {
            harness: parse_harness(&harness)?,
            started_model,
            usage,
        });
    }

    Ok(runs)
}
