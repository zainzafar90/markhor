/* v16; one row per browser push endpoint */
pub const PUSH_DDL: &str = "
CREATE TABLE push_subscriptions (
    subscription_id TEXT PRIMARY KEY,
    endpoint TEXT NOT NULL UNIQUE,
    p256dh TEXT NOT NULL,
    auth TEXT NOT NULL,
    created_at TEXT NOT NULL
);
";
