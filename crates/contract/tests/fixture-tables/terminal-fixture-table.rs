use markhor_contract::terminal::{
    OpenSignInTerminal, OpenTerminal, OutputChunk, OutputSnapshot, ResizeTerminal, SetDeviceTerminal,
    SetTerminalSettings, TerminalAccess, TerminalEnd, TerminalInput, TerminalInputReply, TerminalList,
    TerminalReply, TerminalSettings,
};

use super::{FixtureCheck, assert_round_trip};

pub const TERMINAL_TYPED: &[FixtureCheck] = &[
    ("terminal-open", assert_round_trip::<OpenTerminal>),
    (
        "terminal-sign-in-open",
        assert_round_trip::<OpenSignInTerminal>,
    ),
    (
        "terminal-sign-in-open-first-method",
        assert_round_trip::<OpenSignInTerminal>,
    ),
    ("reply-terminal", assert_round_trip::<TerminalReply>),
    ("reply-terminal-viewers", assert_round_trip::<TerminalReply>),
    (
        "reply-terminal-settings",
        assert_round_trip::<TerminalSettings>,
    ),
    (
        "terminal-settings-set",
        assert_round_trip::<SetTerminalSettings>,
    ),
    ("reply-terminal-list", assert_round_trip::<TerminalList>),
    ("terminal-input", assert_round_trip::<TerminalInput>),
    (
        "reply-terminal-input",
        assert_round_trip::<TerminalInputReply>,
    ),
    ("terminal-resize", assert_round_trip::<ResizeTerminal>),
    ("reply-terminal-access", assert_round_trip::<TerminalAccess>),
    (
        "terminal-device-set",
        assert_round_trip::<SetDeviceTerminal>,
    ),
    ("terminal-stream-output", assert_round_trip::<OutputChunk>),
    (
        "terminal-stream-snapshot",
        assert_round_trip::<OutputSnapshot>,
    ),
    ("terminal-stream-ended", assert_round_trip::<TerminalEnd>),
];
