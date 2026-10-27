use super::*;

fn opened(current: Option<&str>, offered: &[&str]) -> Opened {
    Opened {
        session_id: "s".to_owned(),
        current_model: current.map(str::to_owned),
        models: offered.iter().map(|model| (*model).to_owned()).collect(),
        modes: None,
        lost: None,
    }
}

#[test]
fn no_pick_or_the_current_model_changes_nothing() {
    assert_eq!(
        model_plan(None, &opened(Some("a"), &["a", "b"])),
        ModelPlan::Keep
    );
    assert_eq!(
        model_plan(Some("a"), &opened(Some("a"), &["a", "b"])),
        ModelPlan::Keep
    );
}

#[test]
fn an_offered_model_is_switched_to() {
    assert_eq!(
        model_plan(Some("b"), &opened(Some("a"), &["a", "b"])),
        ModelPlan::Switch
    );
}

#[test]
fn a_model_the_agent_never_offered_is_refused_not_silently_dropped() {
    assert_eq!(
        model_plan(Some("z"), &opened(Some("a"), &["a", "b"])),
        ModelPlan::Refuse
    );
    assert_eq!(model_plan(Some("z"), &opened(None, &[])), ModelPlan::Refuse);
}
