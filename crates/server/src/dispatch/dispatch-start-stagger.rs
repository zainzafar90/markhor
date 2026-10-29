use std::collections::HashMap;
use std::time::Duration;

use tokio::time::Instant;

const START_GAP: Duration = Duration::from_millis(300);

#[derive(Default)]
pub struct StartStagger(HashMap<String, Instant>);

impl StartStagger {
    pub fn due(&self, group: Option<&str>, now: Instant) -> Instant {
        group
            .and_then(|group| self.0.get(group))
            .map_or(now, |at| now.max(*at + START_GAP))
    }

    pub fn started(&mut self, group: Option<&str>, now: Instant) {
        self.0
            .retain(|_, at| now.saturating_duration_since(*at) < START_GAP);

        if let Some(group) = group {
            self.0.insert(group.to_owned(), now);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compare_starts_wait_300_ms_while_other_chats_start_immediately() {
        let now = Instant::now();
        let mut starts = StartStagger::default();

        starts.started(Some("compare"), now);

        assert_eq!(starts.due(Some("compare"), now), now + START_GAP);
        assert_eq!(starts.due(Some("another"), now), now);
        assert_eq!(starts.due(None, now), now);
        assert_eq!(
            starts.due(Some("compare"), now + START_GAP),
            now + START_GAP
        );
    }
}
