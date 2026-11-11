pub const V_PROOF_KEYS: i64 = 67;

/* insert only; a key leaves with its device */
pub const PROOF_KEYS_DDL: &str = "
CREATE TABLE IF NOT EXISTS device_proof_keys (
    device_id TEXT PRIMARY KEY NOT NULL,
    public_key BLOB NOT NULL CHECK (length(public_key) = 65),
    bound_at_unix INTEGER NOT NULL
) WITHOUT ROWID;
";
