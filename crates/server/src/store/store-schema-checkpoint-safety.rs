pub const CHECKPOINT_SAFETY_DDL: &str = "
ALTER TABLE checkpoints ADD COLUMN scope_cwd TEXT;
ALTER TABLE checkpoint_restores ADD COLUMN root_cwd TEXT;
ALTER TABLE checkpoint_restores ADD COLUMN safety_modes TEXT NOT NULL DEFAULT '{}'
    CHECK (json_valid(safety_modes) AND json_type(safety_modes) = 'object');
";
