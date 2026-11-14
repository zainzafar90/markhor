use std::ffi::OsString;

use markhor_contract::adapter::TurnRequest;
use markhor_contract::agent_mcp::TurnSpawn;

use crate::mcp_connect_env::blocking_connect;
use crate::spawn_extras::tests::{attach, request};

fn tooled(resume: bool) -> TurnRequest {
    TurnRequest {
        resume,
        ..request(TurnSpawn {
            mcp: Some(attach()),
            ..TurnSpawn::default()
        })
    }
}

#[test]
fn a_resumed_turn_with_our_tools_waits_for_them_to_connect() {
    assert_eq!(blocking_connect(&tooled(true), None), Some("0"));
}

#[test]
fn a_fresh_session_leaves_the_variable_alone() {
    assert_eq!(blocking_connect(&tooled(false), None), None);
}

#[test]
fn a_resumed_turn_without_our_tools_leaves_the_variable_alone() {
    let plain = TurnRequest {
        resume: true,
        ..request(TurnSpawn::default())
    };

    assert_eq!(blocking_connect(&plain, None), None);
}

#[test]
fn an_explicit_value_wins() {
    let explicit = OsString::from("true");

    assert_eq!(blocking_connect(&tooled(true), Some(&explicit)), None);
}
