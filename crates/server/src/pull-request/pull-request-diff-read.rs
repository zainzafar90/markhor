use markhor_contract::pull_request_facts::PrFailure;

use crate::git::capped::{Flow, Limits};
use crate::pull_request::diff::{Collector, DiffRead};
use crate::pull_request::diff_paged::read_paged;
use crate::pull_request::gh::{GH_DEADLINE, refused, stream_refusal};
use crate::pull_request::repo::Scope;

const DIFF_STDOUT_CAP: usize = 8 * 1024 * 1024;
const DIFF_LINE_CAP: usize = 512 * 1024;

/* github answers 406 past 20,000 diff lines */
fn too_long(stderr: &str) -> bool {
    let text = stderr.to_lowercase();

    text.contains("http 406") || text.contains("exceeded the maximum number of lines")
}

/* head stays empty; caller verifies it around read */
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
    let streamed = stream_refusal(scope.dir, &args, limits, &mut |line| {
        collector.push_line(line);

        Flow::Continue
    })
    .await?;

    match streamed {
        Ok(capped) => Ok(collector.finish(capped)),
        Err(stderr) if too_long(&stderr) => read_paged(scope, number).await,
        Err(stderr) => Err(refused(scope.dir, &stderr).await),
    }
}

#[cfg(test)]
mod tests {
    use super::too_long;

    #[test]
    fn only_the_406_line_limit_reply_asks_for_the_paged_files() {
        assert!(too_long(
            "could not find pull request diff: HTTP 406: Sorry, the diff exceeded the maximum number of lines (20000)"
        ));
        assert!(!too_long("HTTP 404: Not Found"));
    }
}
