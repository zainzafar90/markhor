use std::time::Duration;

use markhor_contract::harness::Harness;
use tokio::sync::watch;

use crate::dispatch::run::run_claimed;
use crate::process::record::{current_process, unfinished_processes};
use crate::warm::store::warm_processes;

#[path = "process-replacement-fixture.rs"]
mod fixture;

async fn prompt_owned(log: &std::path::Path) {
    tokio::time::timeout(Duration::from_secs(10), async {
        while !std::fs::read_to_string(log.join("owned-before-prompt"))
            .is_ok_and(|text| !text.is_empty())
        {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .unwrap();

    assert_eq!(
        std::fs::read_to_string(log.join("owned-before-prompt")).unwrap(),
        "yes"
    );
}

#[tokio::test]
async fn ownership_waits_for_the_record_after_the_file_is_created() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("owned-before-prompt");

    std::fs::write(&path, "").unwrap();

    let owned = prompt_owned(root.path());

    tokio::pin!(owned);
    tokio::select! {
        biased;
        () = &mut owned => panic!("an empty file is not an ownership record"),
        () = tokio::task::yield_now() => {}
    }

    std::fs::write(path, "yes").unwrap();
    owned.await;
}

#[tokio::test]
async fn recovery_reads_the_replacement_that_owned_the_prompt() {
    let fixture = fixture::fixture("hang").await;
    let run_id = fixture.claim.run_id;
    let (interrupt, signal) = watch::channel(false);
    let run = tokio::spawn(run_claimed(fixture.context.clone(), fixture.claim, signal));

    prompt_owned(&fixture.log).await;

    let pid: u32 = std::fs::read_to_string(fixture.log.join("pid"))
        .unwrap()
        .trim()
        .parse()
        .unwrap();
    let owned = fixture
        .context
        .store
        .read(move |conn| current_process(conn, run_id))
        .await
        .unwrap()
        .unwrap();

    assert_eq!(owned.process_group, pid);
    let recoverable = fixture
        .context
        .store
        .read(|conn| unfinished_processes(conn))
        .await
        .unwrap();

    assert_eq!(recoverable, [owned]);
    interrupt.send(true).unwrap();
    tokio::time::timeout(Duration::from_secs(5), run)
        .await
        .unwrap()
        .unwrap();
}

#[tokio::test]
async fn warm_parking_keeps_the_replacements_identity_instead_of_the_retired_leader() {
    let fixture = fixture::fixture("warm").await;
    let conversation = fixture.claim.conversation_id;
    let (_interrupt, signal) = watch::channel(false);

    run_claimed(fixture.context.clone(), fixture.claim, signal).await;
    prompt_owned(&fixture.log).await;

    let pid: u32 = std::fs::read_to_string(fixture.log.join("pid"))
        .unwrap()
        .trim()
        .parse()
        .unwrap();
    let parked = fixture
        .context
        .store
        .read(|conn| warm_processes(conn))
        .await
        .unwrap();

    assert_eq!(parked.len(), 1);
    assert_eq!(parked[0].process_group, pid);
    assert_eq!(fixture.context.warm.warm_ids(), [conversation]);
    assert!(fixture.context.adapters.get(Harness::Claude).is_some());

    fixture.context.warm.drain().await;
}
