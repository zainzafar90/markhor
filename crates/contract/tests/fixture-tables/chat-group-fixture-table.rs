use markhor_contract::chat_group::{
    ChatGroupList, ChatGroupReply, CreateChatGroup, KeepGroupChat, KeepGroupReply,
};

use super::{FixtureCheck, assert_round_trip};

pub const CHAT_GROUP_TYPED: &[FixtureCheck] = &[
    ("chat-group-create", assert_round_trip::<CreateChatGroup>),
    (
        "chat-group-create-acp",
        assert_round_trip::<CreateChatGroup>,
    ),
    (
        "chat-group-create-minimal",
        assert_round_trip::<CreateChatGroup>,
    ),
    ("chat-group-keep", assert_round_trip::<KeepGroupChat>),
    ("reply-chat-group", assert_round_trip::<ChatGroupReply>),
    ("reply-chat-groups", assert_round_trip::<ChatGroupList>),
    ("reply-chat-group-keep", assert_round_trip::<KeepGroupReply>),
];
