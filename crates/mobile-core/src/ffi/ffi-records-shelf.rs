const DAY_MS: i64 = 24 * 60 * 60 * 1000;

/* the phone keeps the choices; the core applies them */
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct ShelfRule {
    /* none: never shelve for being idle */
    pub after_days: Option<u32>,
    pub keep_open_prs: bool,
    /* chats marked keep on deck, by id */
    pub kept_chats: Vec<String>,
}

impl Default for ShelfRule {
    fn default() -> Self {
        Self {
            after_days: Some(3),
            keep_open_prs: true,
            kept_chats: Vec::new(),
        }
    }
}

impl ShelfRule {
    pub fn after_ms(&self) -> Option<i64> {
        self.after_days.map(|days| i64::from(days) * DAY_MS)
    }

    pub fn keeps(&self, id: &str) -> bool {
        self.kept_chats.iter().any(|kept| kept == id)
    }
}
