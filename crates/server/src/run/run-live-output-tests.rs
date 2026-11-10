use super::*;
use crate::run::live_text::{TAIL_BYTES, TAIL_LINES, capped};

fn run() -> RunId {
    RunId(uuid::Uuid::nil())
}

#[test]
fn tail_keeps_the_last_200_lines() {
    let text: String = (0..500).map(|n| format!("l{n}\n")).collect();
    let kept = capped(&text);

    assert_eq!(kept.lines().count(), TAIL_LINES);
    assert!(kept.ends_with("l499\n"));
}

#[test]
fn tail_keeps_the_last_64k_on_a_char_boundary() {
    let text = "é".repeat(TAIL_BYTES);
    let kept = capped(&text);

    assert!(kept.len() <= TAIL_BYTES);
    assert!(kept.len() > TAIL_BYTES - 2);
}

#[test]
fn pushes_cap_the_stored_tail_and_finish_drops_it() {
    let live = LiveOutputs::default();

    for n in 0..500 {
        live.push(run(), "t".to_owned(), format!("l{n}\n"));
    }

    let seen = live.snapshot();

    assert_eq!(seen.len(), 1);
    assert_eq!(seen[0].text.lines().count(), TAIL_LINES);

    live.finish(run(), "t");

    assert!(live.snapshot().is_empty());
}

#[test]
fn subscribers_get_each_delta_and_a_finished_run_clears() {
    let live = LiveOutputs::default();
    let mut frames = live.subscribe();

    live.push(run(), "a".to_owned(), "x\n".to_owned());
    live.push(run(), "b".to_owned(), "y\n".to_owned());

    assert_eq!(
        frames.try_recv().map(|frame| frame.text),
        Ok("x\n".to_owned())
    );

    live.finish_run(run());

    assert!(live.snapshot().is_empty());
}

#[test]
fn a_progress_line_is_replaced_and_a_half_line_is_never_shown() {
    let live = LiveOutputs::default();
    let mut frames = live.subscribe();

    live.push(run(), "t".to_owned(), "50%\r60%\r70%\ndone\n".to_owned());

    assert_eq!(live.snapshot().remove(0).text, "70%\ndone\n");
    assert_eq!(
        frames.try_recv().map(|f| f.text),
        Ok("70%\ndone\n".to_owned())
    );

    live.push(run(), "t".to_owned(), "80%\r90".to_owned());

    assert_eq!(live.snapshot().remove(0).text, "70%\ndone\n80%\r");

    live.push(run(), "t".to_owned(), "%\r".to_owned());

    assert_eq!(live.snapshot().remove(0).text, "70%\ndone\n90%\r");
}

#[test]
fn a_progress_line_hides_a_secret_split_from_its_key() {
    let live = LiveOutputs::default();

    live.push(run(), "t".to_owned(), "api_key=".to_owned());
    live.push(run(), "t".to_owned(), "SECRETVALUE\r".to_owned());

    assert_eq!(live.snapshot().remove(0).text, "api_key=[redacted]\r");
}

#[test]
fn a_snapshot_replaces_the_tail_and_is_sent_as_a_replacement() {
    let live = LiveOutputs::default();
    let mut frames = live.subscribe();

    live.replace(run(), "t".to_owned(), "a\nhalf".to_owned());
    live.replace(run(), "t".to_owned(), "a\nb\n".to_owned());

    let first = frames.try_recv().expect("first frame");
    let second = frames.try_recv().expect("second frame");

    assert_eq!((first.text.as_str(), first.replace), ("a\n", true));
    assert_eq!((second.text.as_str(), second.replace), ("a\nb\n", true));
    assert_eq!(live.snapshot().remove(0).text, "a\nb\n");
}

#[test]
fn a_huge_delta_is_cut_before_it_is_stored_or_sent() {
    let live = LiveOutputs::default();
    let mut frames = live.subscribe();
    let huge = format!("{}\nlast\n", "y".repeat(16 * 1024 * 1024));

    live.push(run(), "t".to_owned(), huge);

    assert_eq!(
        frames.try_recv().map(|frame| frame.text),
        Ok("last\n".to_owned())
    );

    let state = live.state.lock().expect("lock");
    let tail = state.tails.get(&(run(), "t".to_owned())).expect("tail");

    assert!(tail.size() <= 2 * TAIL_BYTES);
    assert!(tail.text.capacity() <= 2 * TAIL_BYTES);
}

#[test]
fn a_line_split_across_deltas_is_held_then_masked_whole() {
    let live = LiveOutputs::default();

    live.push(run(), "t".to_owned(), "using api_key=".to_owned());

    assert!(live.snapshot().is_empty());

    live.push(run(), "t".to_owned(), "SECRETVALUE now\n".to_owned());

    let text = live.snapshot().remove(0).text;

    assert_eq!(text, "using api_key=[redacted] now\n");
}

#[test]
fn a_cut_between_key_and_value_drops_the_line() {
    let live = LiveOutputs::default();
    let line = format!("{}api_key=SECRETVALUE\nnext\n", "p".repeat(TAIL_BYTES - 12));

    live.push(run(), "t".to_owned(), line);

    assert_eq!(live.snapshot().remove(0).text, "next\n");
}

#[test]
fn live_tails_share_one_budget_and_the_quietest_give_way() {
    let live = LiveOutputs::default();
    let block = format!("{}\n", "z".repeat(TAIL_BYTES - 1));

    for n in 0..200 {
        live.push(run(), format!("t{n}"), block.clone());
    }

    let seen = live.snapshot();
    let total: usize = seen.iter().map(|frame| frame.text.len()).sum();

    assert!(total <= TOTAL_BYTES);
    assert!(seen.iter().any(|frame| frame.tool_id == "t199"));
    assert!(seen.iter().all(|frame| frame.tool_id != "t0"));
}

#[test]
fn join_returns_a_receiver_that_misses_nothing_in_the_snapshot() {
    let live = LiveOutputs::default();

    live.push(run(), "t".to_owned(), "before\n".to_owned());

    let (mut frames, tails) = live.join();

    live.push(run(), "t".to_owned(), "after\n".to_owned());

    assert_eq!(tails[0].text, "before\n");
    assert_eq!(
        frames.try_recv().map(|frame| frame.text),
        Ok("after\n".to_owned())
    );
    assert!(frames.try_recv().is_err());
}
