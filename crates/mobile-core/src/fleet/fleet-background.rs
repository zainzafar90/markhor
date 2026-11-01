use std::sync::Arc;
use std::time::Duration;

use futures::future::join_all;
use tokio::time::timeout;

use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records_inbox::AttentionAlert;
use crate::fleet::fleet_core::{Fleet, Slot};

pub const CHECK_LIMIT: Duration = Duration::from_secs(20);
pub const REFRESH_LIMIT: Duration = Duration::from_secs(8);

fn too_slow() -> CoreError {
    CoreError::Offline {
        reason: "A server took too long to answer.".to_owned(),
    }
}

/* one slow or failing server never hides another */
pub async fn check_all(
    limit: Duration,
    slots: &[Arc<Slot>],
) -> Result<Vec<AttentionAlert>, CoreError> {
    let calls = slots.iter().map(|slot| {
        let session = slot.client.session.clone();

        timeout(
            limit,
            slot.client
                .run_abortable(async move { session.check_attention().await }),
        )
    });
    let results = join_all(calls).await;
    let answered = results.iter().any(|each| matches!(each, Ok(Ok(_))));
    let mut alerts = Vec::new();
    let mut first_error = None;

    for result in results {
        match result.unwrap_or_else(|_| Err(too_slow())) {
            Ok(mut found) => alerts.append(&mut found),
            Err(error) => {
                tracing::warn!(class = error.class(), "a server check failed");

                let replaces = matches!(first_error, None | Some(CoreError::Unpaired));

                if replaces {
                    first_error = Some(error);
                }
            }
        }
    }

    match (answered, first_error) {
        (false, Some(error)) => Err(error),
        (false, None) => Err(CoreError::Unpaired),
        (true, _) => Ok(alerts),
    }
}

/* fails only when no server answered in time */
pub async fn refresh_all(limit: Duration, slots: &[Arc<Slot>]) -> Result<(), CoreError> {
    let calls = slots.iter().map(|slot| {
        let session = slot.client.session.clone();

        timeout(
            limit,
            slot.client
                .run_abortable(async move { session.refresh().await }),
        )
    });
    let results = join_all(calls).await;

    if results.iter().any(|each| matches!(each, Ok(Ok(())))) {
        return Ok(());
    }

    results
        .into_iter()
        .next()
        .map_or(Ok(()), |first| first.unwrap_or_else(|_| Err(too_slow())))
}

impl Fleet {
    pub fn server_for_pairing(&self, pairing_id: &str) -> Option<Arc<Slot>> {
        self.paired().into_iter().find(|slot| {
            slot.client
                .session
                .saved_pairing()
                .is_some_and(|pairing| pairing.pairing_id == pairing_id)
        })
    }
}
