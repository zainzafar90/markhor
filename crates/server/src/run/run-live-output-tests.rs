use super::*;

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

    live.push(run(), "a".to_owned(), "x".to_owned());
    live.push(run(), "b".to_owned(), "y".to_owned());

    assert_eq!(
        frames.try_recv().map(|frame| frame.text),
        Ok("x".to_owned())
    );

    live.finish_run(run());

    assert!(live.snapshot().is_empty());
}
