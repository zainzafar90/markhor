/* base fetch outcome at create; replays repeat it */
pub const V_CREATE_FETCH: i64 = 56;

pub const CREATE_FETCH_DDL: &str = "
ALTER TABLE conversations ADD COLUMN base_fetch TEXT;
";
