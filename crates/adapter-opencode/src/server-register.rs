use std::time::Duration;

use markhor_contract::adapter::{AdapterNote, AdapterNotes, Recorded, RecordedResult};
use tokio::sync::oneshot;
use tokio::time::timeout;

const RECORD_LIMIT: Duration = Duration::from_secs(10);

pub type Receipt = oneshot::Receiver<RecordedResult>;

/* boot stops it if Markhor crashes, once the note is recorded */
pub fn announce(notes: &AdapterNotes, process_group: u32) -> Result<Receipt, String> {
    let (recorded, receipt) = Recorded::pair();
    let note = AdapterNote::SharedProcess {
        process_group,
        recorded,
    };

    notes
        .try_send(note)
        .map_err(|error| format!("could not report the OpenCode server: {error}"))?;

    Ok(receipt)
}

/* no receipt: nobody records shared servers here */
pub async fn recorded(receipt: Option<Receipt>) -> Result<(), String> {
    let Some(receipt) = receipt else {
        return Ok(());
    };

    match timeout(RECORD_LIMIT, receipt).await {
        Ok(Ok(Ok(()))) => Ok(()),
        Ok(Ok(Err(reason))) => Err(format!("could not record the OpenCode server: {reason}")),
        Ok(Err(_)) => Err("the OpenCode server's record was dropped".to_owned()),
        Err(_) => Err(format!(
            "recording the OpenCode server took over {RECORD_LIMIT:?}"
        )),
    }
}

#[cfg(test)]
mod tests {
    use tokio::sync::mpsc;

    use super::*;

    #[tokio::test]
    async fn a_receipt_settles_only_when_the_note_is_recorded() {
        let (notes, mut noted) = mpsc::channel(2);
        let receipt = announce(&notes, 7).unwrap();

        match noted.recv().await {
            Some(AdapterNote::SharedProcess {
                process_group,
                recorded,
            }) => {
                assert_eq!(process_group, 7);
                recorded.settle(Ok(()));
            }
            other => panic!("unexpected note: {other:?}"),
        }

        assert_eq!(recorded(Some(receipt)).await, Ok(()));
    }

    #[tokio::test]
    async fn a_refused_or_dropped_note_is_a_failure() {
        let (notes, noted) = mpsc::channel(1);
        let receipt = announce(&notes, 7).unwrap();

        assert!(announce(&notes, 8).is_err(), "a full channel is refused");
        drop(noted);

        assert!(recorded(Some(receipt)).await.is_err());
    }

    #[tokio::test]
    async fn no_receipt_means_nothing_to_wait_for() {
        assert_eq!(recorded(None).await, Ok(()));
    }
}
