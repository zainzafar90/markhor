use crate::terminal::test_rig::{output_has, start, type_line};

#[tokio::test]
async fn a_nudge_makes_a_full_screen_foreground_program_redraw() {
    let rig = start();
    let program = "sh -c 'trap \"echo redrew-$((20+1))\" WINCH; echo up-$((1+1)); while :; do sleep 0.1; done'\n";

    type_line(&rig.session, "c", 0, &format!("set -m; {program}")).await;
    output_has(&rig.session, "up-2\r\n").await;

    assert!(rig.session.nudge_redraw().unwrap());
    output_has(&rig.session, "redrew-21\r\n").await;
}

#[tokio::test]
async fn a_nudge_leaves_a_shell_at_its_prompt_alone() {
    let rig = start();

    type_line(&rig.session, "c", 0, "echo ready-$((1+1))\n").await;
    output_has(&rig.session, "ready-2\r\n").await;

    assert!(!rig.session.nudge_redraw().unwrap());
}
