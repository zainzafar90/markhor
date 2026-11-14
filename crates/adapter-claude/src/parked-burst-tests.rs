use markhor_contract::parked_step::{INTERRUPTED_STEP_TEXT, ParkedStep};

use crate::agent_process::Carry;
use crate::parked_observe::{Observed, observe_parked};

const ROOT: &str = include_str!("../tests/fixtures/t3/background-after-root.jsonl");

const PNG: &str = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR4nGNgYGBgAAAABQABpfZFQAAAAABJRU5ErkJggg==";

fn replay(carry: &mut Carry, lines: &[&str]) -> Vec<Observed> {
    lines
        .iter()
        .map(|line| observe_parked(carry, line))
        .collect()
}

fn steps(seen: &[Observed]) -> Vec<&ParkedStep> {
    seen.iter().flat_map(|observed| &observed.steps).collect()
}

fn call(id: &str, name: &str) -> String {
    format!(
        r#"{{"type":"assistant","message":{{"content":[{{"type":"tool_use","id":"{id}","name":"{name}","input":{{"file_path":"/tmp/shot.png"}}}}]}}}}"#
    )
}

fn image_result(id: &str) -> String {
    let image = format!(
        r#"{{"type":"image","source":{{"type":"base64","media_type":"image/png","data":"{PNG}"}}}}"#
    );

    format!(
        r#"{{"type":"user","message":{{"content":[{{"type":"tool_result","tool_use_id":"{id}","content":[{{"type":"text","text":"seen"}},{image},{image},{image},{image},{image}]}}]}}}}"#
    )
}

#[test]
fn a_captured_wake_yields_its_call_and_result_under_one_burst() {
    let mut carry = Carry::default();
    let lines: Vec<&str> = ROOT.lines().collect();
    let seen = replay(&mut carry, &lines);
    let found = steps(&seen);
    let burst = seen[0].burst.expect("a burst id at init");

    assert!(matches!(found[0], ParkedStep::Call { tool_id, name, input }
        if tool_id == "toolu_01DAnwwvVvLM1cTfzrm6kkor" && name == "Bash"
            && input.contains("L2_BG_DONE")));
    assert!(
        matches!(found[1], ParkedStep::Result { tool_id, is_error: false, output, images }
        if tool_id == "toolu_01DAnwwvVvLM1cTfzrm6kkor"
            && output.starts_with("Command running in background") && images.is_empty())
    );
    assert_eq!(found.len(), 2);
    assert!(seen.iter().all(|observed| observed.burst == Some(burst)));
    assert_eq!(
        seen.iter()
            .filter_map(|observed| observed.reply.as_deref())
            .collect::<Vec<_>>(),
        ["L2_STARTED"]
    );
}

#[test]
fn a_result_keeps_at_most_four_images_and_its_text() {
    let mut carry = Carry::default();
    let lines = [call("read-1", "Read"), image_result("read-1")];
    let seen = replay(&mut carry, &lines.each_ref().map(String::as_str));
    let found = steps(&seen);

    assert!(matches!(found[1], ParkedStep::Result { output, images, .. }
        if output == "seen" && images.len() == 4 && images[0].media_type == "image/png"));
}

#[test]
fn a_failed_tool_is_a_failed_step() {
    let mut carry = Carry::default();
    let failed = r#"{"type":"user","message":{"content":[{"type":"tool_result","tool_use_id":"bash-1","is_error":true,"content":"exit 1"}]}}"#;
    let bash = call("bash-1", "Bash");
    let seen = replay(&mut carry, &[bash.as_str(), failed]);

    assert!(
        matches!(steps(&seen)[1], ParkedStep::Result { is_error: true, output, .. }
        if output == "exit 1")
    );
}

#[test]
fn an_exit_mid_burst_closes_the_open_call_as_interrupted() {
    let mut carry = Carry::default();
    let lines: Vec<&str> = ROOT.lines().take(2).collect();
    let seen = replay(&mut carry, &lines);
    let burst = carry.burst.id;
    let closed = carry.burst.interrupt();

    assert_eq!(seen[1].burst, burst);
    assert_eq!(
        closed,
        [ParkedStep::Result {
            tool_id: "toolu_01DAnwwvVvLM1cTfzrm6kkor".to_owned(),
            is_error: true,
            output: INTERRUPTED_STEP_TEXT.to_owned(),
            images: Vec::new(),
        }]
    );
    assert!(carry.burst.interrupt().is_empty());
}

#[test]
fn a_result_frame_with_an_open_call_closes_it_and_the_next_wake_is_new() {
    let mut carry = Carry::default();
    let first = replay(
        &mut carry,
        &[call("read-1", "Read").as_str(), r#"{"type":"result"}"#],
    );
    let second = replay(&mut carry, &[call("read-2", "Read").as_str()]);

    assert!(matches!(
        first[1].steps.as_slice(),
        [ParkedStep::Result { is_error: true, .. }]
    ));
    assert_ne!(first[0].burst, second[0].burst);
    assert!(second[0].burst.is_some());
}

#[test]
fn a_result_for_a_call_this_burst_did_not_open_is_not_a_step() {
    let mut carry = Carry::default();
    let stray = r#"{"type":"user","message":{"content":[{"type":"tool_result","tool_use_id":"old","content":"x"}]}}"#;
    let child = r#"{"type":"assistant","parent_tool_use_id":"task-1","message":{"content":[{"type":"tool_use","id":"c1","name":"Read","input":{}}]}}"#;

    assert!(steps(&replay(&mut carry, &[stray, child])).is_empty());
}
