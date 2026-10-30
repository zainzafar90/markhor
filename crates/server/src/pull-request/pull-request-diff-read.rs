use markhor_contract::pull_request_facts::PrFailure;

use crate::git::capped::{Flow, Limits};
use crate::pull_request::diff::{Collector, DiffRead};
use crate::pull_request::gh::{GH_DEADLINE, stream};
use crate::pull_request::repo::Scope;

const DIFF_STDOUT_CAP: usize = 8 * 1024 * 1024;
const DIFF_LINE_CAP: usize = 512 * 1024;

/* head stays empty: the caller verifies it around the read */
pub async fn read_diff(scope: Scope<'_>, number: u64) -> Result<DiffRead, PrFailure> {
    let number_text = number.to_string();
    let args = [
        "pr",
        "diff",
        &number_text,
        "--color",
        "never",
        "--repo",
        scope.repo,
    ];
    let limits = Limits {
        max_bytes: DIFF_STDOUT_CAP,
        max_line: DIFF_LINE_CAP,
        timeout: GH_DEADLINE,
    };
    let mut collector = Collector::default();
    let capped = stream(scope.dir, &args, limits, &mut |line| {
        collector.push_line(line);

        Flow::Continue
    })
    .await?;

    Ok(collector.finish(capped))
}
