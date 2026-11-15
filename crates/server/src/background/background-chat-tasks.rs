use markhor_contract::background_task::{
    BackgroundTask, ShowBackgroundTasks, wakeup_pending, wakeup_task,
};
use markhor_contract::harness::Harness;

pub fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |since| {
            u64::try_from(since.as_millis()).unwrap_or(u64::MAX)
        })
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ChatTasks {
    pub harness: Option<Harness>,
    pub tasks: Vec<BackgroundTask>,
    pub awake: bool,
    /* epoch ms of the agent's own wake-up */
    pub wakeup_ms: Option<u64>,
}

impl ChatTasks {
    pub fn is_quiet(&self) -> bool {
        self.tasks.is_empty() && !self.awake && self.wakeup_ms.is_none()
    }

    /* shown while due and the switch is on */
    pub fn shown_wakeup(&self, shown: ShowBackgroundTasks, now_ms: u64) -> Option<u64> {
        let visible = self.harness.is_none_or(|harness| shown.shows(harness));

        self.wakeup_ms
            .filter(|due| visible && wakeup_pending(*due, now_ms))
    }

    /* the wake-up rides last */
    pub fn listed_tasks(&self, shown: ShowBackgroundTasks, now_ms: u64) -> Vec<BackgroundTask> {
        let mut tasks = self.tasks.clone();

        if self.shown_wakeup(shown, now_ms).is_some() {
            tasks.push(wakeup_task());
        }

        tasks
    }
}
