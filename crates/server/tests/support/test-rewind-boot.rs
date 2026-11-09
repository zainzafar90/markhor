use markhor_adapter_fake::{Barriers, FakeAdapter, Point};
use markhor_contract::ids::CommandId;
use serde_json::Value;

use crate::support::checkpoint::{Rig, rig, two_turns};
use crate::support::control::reached;
use crate::support::flow::{journal, page};
use crate::support::rewind::{rewind, shown};
use crate::support::server::TestServer;

/* journal of a boot that repaired a rewind cut off mid-restore */
pub async fn interrupted_rewind_journal() -> Vec<Value> {
    let dir = tempfile::tempdir().unwrap();
    let rig = rig(dir.path()).await;

    two_turns(&rig).await;

    let target = page(&rig.client, rig.chat)
        .await
        .blocks
        .into_iter()
        .filter(|block| block.command_id.is_some())
        .min_by_key(|block| block.ordinal)
        .unwrap()
        .block_id
        .0;
    let expected = shown(&rig.client, rig.chat).await;

    rig.barriers.arm(Point::MidRestore);

    let mut pending = Box::pin(rewind(
        &rig.client,
        rig.chat,
        CommandId::new_v7(),
        &target,
        expected,
        Some(vec!["README.md", "new.txt"]),
    ));

    tokio::select! {
        reply = &mut pending => panic!("rewind missed the crash barrier: {}", reply.body),
        () = reached(&rig.barriers, Point::MidRestore) => {}
    }
    drop(pending);

    let Rig { server, .. } = rig;

    server.crash();

    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let events = journal(&server.client()).await;

    server.stop();

    events
        .iter()
        .map(|event| serde_json::to_value(event).unwrap())
        .collect()
}
