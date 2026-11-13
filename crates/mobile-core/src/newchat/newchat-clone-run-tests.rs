use markhor_contract::clone_progress::CloneProgress;
use markhor_contract::ids::ProjectId;

use crate::newchat::newchat_clone_run::CloneRun;

fn frame(id: ProjectId, phase: &str, percent: Option<u8>) -> CloneProgress {
    CloneProgress {
        project_id: id,
        phase: phase.to_owned(),
        percent,
    }
}

#[test]
fn only_the_running_clones_frames_show() {
    let mine = ProjectId::new_v7();
    let mut run = CloneRun::default();

    assert!(!run.accept(frame(mine, "Receiving objects", Some(1))));

    let stop = run.begin(mine);

    assert!(!run.accept(frame(ProjectId::new_v7(), "Other", Some(9))));
    assert_eq!(run.label(), "");
    assert!(run.accept(frame(mine, "Receiving objects", Some(42))));
    assert_eq!(run.label(), "Receiving objects 42%");

    run.end(&stop);

    assert_eq!(run.label(), "");
}

#[test]
fn labels_clamp_percent_and_cut_the_phase() {
    let id = ProjectId::new_v7();
    let mut run = CloneRun::default();

    run.begin(id);
    run.accept(frame(id, "Resolving deltas", None));
    assert_eq!(run.label(), "Resolving deltas");

    run.accept(frame(id, "a\nb", Some(250)));
    assert_eq!(run.label(), "ab 100%");

    run.accept(frame(id, &"x".repeat(60), None));
    assert_eq!(run.label().chars().count(), 40);
}

#[test]
fn an_older_same_id_clone_ending_keeps_the_newer_one() {
    let id = ProjectId::new_v7();
    let mut run = CloneRun::default();
    let older = run.begin(id);
    let newer = run.begin(id);

    run.end(&older);

    let (kept, stop) = run.stopper().expect("newer clone still active");
    assert_eq!(kept, id);
    assert!(std::sync::Arc::ptr_eq(&stop, &newer));
}
