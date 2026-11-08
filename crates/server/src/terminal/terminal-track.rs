use std::sync::Mutex;
use std::time::Duration;

use crate::process::marker::read_start_marker_async;
use crate::sync::poison_lock::lock;
use crate::terminal::end::attached_groups;

/* sample after output, never on a timer */
pub const SAMPLE_DELAY: Duration = Duration::from_millis(500);

/* group id plus its leader's start marker */
pub type TrackedGroup = (u32, String);

/* shell exit detaches jobs from the tty */
#[derive(Default)]
pub struct Tracked {
    groups: Mutex<Vec<TrackedGroup>>,
    #[cfg(test)]
    samples: std::sync::atomic::AtomicUsize,
}

impl Tracked {
    pub async fn sample(&self, tty: &str) {
        #[cfg(test)]
        self.samples
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);

        match attached_groups(tty).await {
            Ok(seen) => *lock(&self.groups) = with_markers(seen).await,
            Err(error) => tracing::warn!(%error, "terminal groups not sampled"),
        }
    }

    pub fn groups(&self) -> Vec<TrackedGroup> {
        lock(&self.groups).clone()
    }

    #[cfg(test)]
    pub fn samples(&self) -> usize {
        self.samples.load(std::sync::atomic::Ordering::Relaxed)
    }
}

/* a leaderless group cannot be proven ours */
async fn with_markers(groups: Vec<u32>) -> Vec<TrackedGroup> {
    let mut marked = Vec::new();

    for group in groups {
        if let Ok(Some(marker)) = read_start_marker_async(group).await {
            marked.push((group, marker));
        }
    }

    marked
}

/* a reused group id is someone else's */
pub async fn still_ours(tracked: &[TrackedGroup]) -> Vec<u32> {
    let mut alive = Vec::new();

    for (group, marker) in tracked {
        match read_start_marker_async(*group).await {
            Ok(Some(now)) if &now == marker => alive.push(*group),
            Ok(_) => {}
            Err(error) => tracing::warn!(group, %error, "tracked group not checked; left running"),
        }
    }

    alive
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;
    use crate::process::group_run::group_std;
    use crate::process::marker::read_start_marker;

    #[tokio::test]
    async fn only_a_group_whose_leader_still_matches_is_ended() {
        let mut job = group_std("sleep").arg("30").spawn().unwrap();
        let group = job.id();
        let marker = read_start_marker(group).unwrap().unwrap();

        assert_eq!(still_ours(&[(group, marker)]).await, vec![group]);
        assert!(
            still_ours(&[(group, "another start".to_owned())])
                .await
                .is_empty()
        );

        job.kill().unwrap();
        job.wait().unwrap();
    }
}
