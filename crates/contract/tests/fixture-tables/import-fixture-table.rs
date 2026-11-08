use markhor_contract::session_import::{
    ImportSession, ImportStatusReply, SessionImportedReply, SessionList,
};
use markhor_contract::session_scan::ImportCandidates;
use markhor_contract::todo_list::TodoListReply;

use super::{FixtureCheck, assert_round_trip};

/* session import and the agent to-do list */
pub const IMPORT_TYPED: &[FixtureCheck] = &[
    ("session-list", assert_round_trip::<SessionList>),
    ("session-import", assert_round_trip::<ImportSession>),
    (
        "reply-session-imported",
        assert_round_trip::<SessionImportedReply>,
    ),
    (
        "reply-import-status",
        assert_round_trip::<ImportStatusReply>,
    ),
    (
        "reply-import-status-none",
        assert_round_trip::<ImportStatusReply>,
    ),
    (
        "reply-import-candidates",
        assert_round_trip::<ImportCandidates>,
    ),
    ("reply-todos", assert_round_trip::<TodoListReply>),
];
