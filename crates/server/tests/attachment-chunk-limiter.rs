#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::ids::AttachmentId;

use support::attachment::put_chunk;
use support::server::TestServer;

/* the burst the pre-auth limiter allows */
const BURST: usize = 600;

#[tokio::test]
async fn chunk_puts_are_limited_before_the_auth_guard() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let anonymous = server.anonymous();
    let id = AttachmentId::new_v7();

    let mut allowed = 0;

    loop {
        let reply = put_chunk(&anonymous, id, 0, b"x").await;

        if reply.status == 429 {
            assert!(reply.header("retry-after").is_some());
            break;
        }

        assert_eq!(reply.status, 401, "{}", reply.body);

        allowed += 1;

        assert!(allowed < 2 * BURST, "never limited");
    }

    assert!(allowed >= BURST);
}
