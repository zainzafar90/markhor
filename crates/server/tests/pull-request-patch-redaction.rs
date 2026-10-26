#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use support::pull_requests::{HEAD, PrWorld};

const LEAKY: &str = "diff --git a/ghp_pathSECRET99/key.ts b/ghp_pathSECRET99/key.ts\n--- a/ghp_pathSECRET99/key.ts\n+++ b/ghp_pathSECRET99/key.ts\n@@ -1,2 +1,3 @@\n keep\n-const old = 1;\n+const token = \"ghp_bodySECRET12345\";\n+const url = \"https://zain:urlSECRET@github.com/z/r.git\";\n";

fn leaks(text: &str) -> Vec<&'static str> {
    ["ghp_pathSECRET99", "ghp_bodySECRET12345", "urlSECRET"]
        .into_iter()
        .filter(|secret| text.contains(secret))
        .collect()
}

#[tokio::test]
async fn a_token_in_a_diff_never_reaches_the_file_list_or_a_patch() {
    let world = PrWorld::start().await;

    world.seed(12);
    world.write("diff-12.patch", LEAKY);

    let detail = world.get("/12?refresh=1").await;

    assert_eq!(detail.status, 200, "{}", detail.body);
    assert_eq!(leaks(&detail.body), Vec::<&str>::new(), "{}", detail.body);

    let files = detail.value()["files"]["data"]["files"].clone();
    let path = files[0]["path"].as_str().unwrap().replace('/', "%2F");
    let patch = world
        .get(&format!("/12/patch?path={path}&head={HEAD}"))
        .await;

    assert_eq!(patch.status, 200, "{}", patch.body);
    assert_eq!(leaks(&patch.body), Vec::<&str>::new(), "{}", patch.body);
    assert!(patch.body.contains("const token"), "{}", patch.body);
}
