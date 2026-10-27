use super::*;

fn modes(current: &str, available: &[&str]) -> Modes {
    Modes {
        current: Some(current.to_owned()),
        available: available.iter().map(|id| (*id).to_owned()).collect(),
    }
}

fn plan(ceiling: PermissionMode, current: &str, available: &[&str]) -> ModePlan {
    mode_plan(ceiling, Some(&modes(current, available)))
}

#[test]
fn no_modes_or_full_access_changes_nothing() {
    assert_eq!(mode_plan(PermissionMode::Ask, None), ModePlan::Keep);
    assert_eq!(
        plan(
            PermissionMode::FullAccess,
            "bypassPermissions",
            &["default"]
        ),
        ModePlan::Keep
    );
}

#[test]
fn a_mode_inside_the_ceiling_is_kept() {
    assert_eq!(
        plan(PermissionMode::Ask, "default", &["default"]),
        ModePlan::Keep
    );
    assert_eq!(
        plan(PermissionMode::AutoAcceptEdits, "acceptEdits", &["default"]),
        ModePlan::Keep
    );
    assert_eq!(
        plan(PermissionMode::Auto, "auto", &["default"]),
        ModePlan::Keep
    );
}

#[test]
fn a_mode_above_the_ceiling_is_replaced_by_the_safest_asking_one() {
    assert_eq!(
        plan(
            PermissionMode::Ask,
            "bypassPermissions",
            &["plan", "default"]
        ),
        ModePlan::Switch("default".to_owned())
    );
    assert_eq!(
        plan(
            PermissionMode::Ask,
            "acceptEdits",
            &["acceptEdits", "default"]
        ),
        ModePlan::Switch("default".to_owned())
    );
}

#[test]
fn unknown_modes_are_never_trusted_below_full_access() {
    let unknown = Modes {
        current: None,
        available: Vec::new(),
    };

    assert!(matches!(
        plan(PermissionMode::Ask, "yolo", &["yolo", "build"]),
        ModePlan::Refuse(_)
    ));
    assert!(matches!(
        mode_plan(PermissionMode::Auto, Some(&unknown)),
        ModePlan::Refuse(_)
    ));
}
