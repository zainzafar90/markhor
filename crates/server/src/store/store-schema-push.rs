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

/* legacy subscriptions cannot prove device consent */
pub const PUSH_OWNERS_DDL: &str = "
CREATE TABLE IF NOT EXISTS push_subscription_owners (
    subscription_id TEXT PRIMARY KEY REFERENCES push_subscriptions (subscription_id) ON DELETE CASCADE,
    device_id TEXT
);
DELETE FROM push_subscriptions
WHERE subscription_id NOT IN (SELECT subscription_id FROM push_subscription_owners);
";
