#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_contract::pull_request_detail::PrDetail;
use markhor_contract::pull_request_facts::PrSection;

use support::pull_requests::PrWorld;

const TOO_LONG: &str = "could not find pull request diff: HTTP 406: Sorry, the diff exceeded the maximum number of lines (20000)";
const FILES: &str = concat!(
    r#"{"filename":"src/f0.ts","status":"modified","additions":1,"deletions":1,"patch":"@@ -1 +1 @@\n-a\n+b"}"#,
    "\n",
    r#"{"filename":"src/f1.ts","status":"added","additions":1,"deletions":0,"patch":"@@ -0,0 +1 @@\n+c"}"#,
    "\n",
);

#[tokio::test]
async fn a_diff_past_githubs_406_is_read_from_the_paged_files() {
    let world = PrWorld::start().await;

    world.seed(12);
    world.write("fail-diff", TOO_LONG);
    world.write("files-12.ndjson", FILES);

    let detail: PrDetail = world.get("/12").await.json();

    match detail.files {
        PrSection::Ready(files) => {
            let paths: Vec<_> = files.files.iter().map(|file| file.path.as_str()).collect();

            assert_eq!(paths, ["src/f0.ts", "src/f1.ts"]);
        }
        other => panic!("files did not read: {other:?}"),
    }
}

#[tokio::test]
async fn any_other_diff_failure_does_not_ask_for_the_paged_files() {
    let world = PrWorld::start().await;

    world.seed(12);
    world.write("fail-diff", "HTTP 500: server error");
    world.write("files-12.ndjson", FILES);

    let detail: PrDetail = world.get("/12").await.json();

    assert!(matches!(detail.files, PrSection::Failed(_)));
    assert_eq!(world.calls_of("--paginate"), 0);
}
