/* what the create saw fetching the base; replays repeat it */
pub const V_CREATE_FETCH: i64 = 55;

pub const CREATE_FETCH_DDL: &str = "
ALTER TABLE conversations ADD COLUMN base_fetch TEXT;
";
