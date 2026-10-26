use zenro_contract::agent_controls::PermissionMode;
use zenro_contract::chat_group::{CreateChatGroup, GroupPlacement, GroupTarget};
use zenro_contract::harness::Harness;
use zenro_contract::ids::{CommandId, ConversationId, GroupId, ProjectId};

use super::plan_group;

fn target(harness: Harness, model: Option<&str>) -> GroupTarget {
    GroupTarget {
        conversation_id: ConversationId::new_v7(),
        command_id: CommandId::new_v7(),
        harness,
        model: model.map(str::to_owned),
        effort: None,
        permission_mode: None,
    }
}

fn group(placement: GroupPlacement, targets: Vec<GroupTarget>) -> CreateChatGroup {
    CreateChatGroup {
        group_id: GroupId::new_v7(),
        text: "Fix the flaky login test\nit fails on CI".to_owned(),
        project_id: Some(ProjectId::new_v7()),
        placement,
        targets,
        attachments: Vec::new(),
        images_as_files: false,
    }
}

fn pair() -> Vec<GroupTarget> {
    vec![
        target(Harness::Claude, None),
        target(Harness::Codex, Some("gpt-5")),
    ]
}

#[test]
fn one_target_is_not_a_group() {
    let body = group(
        GroupPlacement::Worktree,
        vec![target(Harness::Claude, None)],
    );

    assert!(
        plan_group(&body)
            .unwrap_err()
            .to_string()
            .contains("2 to 4")
    );
}

#[test]
fn a_fifth_target_is_refused_never_cut() {
    let five = (0..5).map(|_| target(Harness::Claude, None)).collect();

    assert!(
        plan_group(&group(GroupPlacement::Worktree, five))
            .unwrap_err()
            .to_string()
            .contains("2 to 4")
    );
}

#[test]
fn the_same_chat_or_command_twice_would_replay_into_one_so_it_is_refused() {
    let mut same_chat = pair();

    same_chat[1].conversation_id = same_chat[0].conversation_id;

    let mut same_command = pair();

    same_command[1].command_id = same_command[0].command_id;

    for targets in [same_chat, same_command] {
        let refused = plan_group(&group(GroupPlacement::Worktree, targets)).unwrap_err();

        assert!(refused.to_string().contains("twice"), "{refused}");
    }
}

#[test]
fn the_same_model_twice_is_allowed_and_numbered() {
    let targets = vec![
        target(Harness::Claude, Some("opus")),
        target(Harness::Claude, Some("opus")),
        target(Harness::Codex, None),
    ];
    let plan = plan_group(&group(GroupPlacement::Worktree, targets)).unwrap();
    let labels: Vec<&str> = plan.targets.iter().map(|t| t.label.as_str()).collect();

    assert_eq!(
        labels,
        ["Claude Code opus #1", "Claude Code opus #2", "Codex"]
    );
}

#[test]
fn titles_are_the_prompt_title_plus_the_target() {
    let plan = plan_group(&group(GroupPlacement::Worktree, pair())).unwrap();

    assert_eq!(plan.group_title, "Fix the flaky login test");
    assert_eq!(
        plan.targets[1].title,
        "Fix the flaky login test · Codex gpt-5"
    );
}

#[test]
fn a_shared_folder_refuses_an_agent_that_starts_able_to_write() {
    let body = group(GroupPlacement::InFolder, pair());
    let refused = plan_group(&body).unwrap_err();

    assert!(
        refused
            .to_string()
            .contains("Several agents can't write one folder at once"),
        "{refused}"
    );
}

#[test]
fn a_shared_folder_takes_agents_forced_down_to_ask() {
    let mut targets = pair();

    targets[1].permission_mode = Some(PermissionMode::Ask);

    let plan = plan_group(&group(GroupPlacement::InFolder, targets)).unwrap();
    let codex = plan.targets[1].settings.as_ref().unwrap();

    assert_eq!(codex.permission_mode, Some(PermissionMode::Ask));
}

#[test]
fn an_agent_with_no_ask_mode_cannot_share_a_folder() {
    let mut targets = pair();

    targets[1] = target(Harness::Pi, None);
    targets[1].permission_mode = Some(PermissionMode::Ask);

    assert!(plan_group(&group(GroupPlacement::InFolder, targets)).is_err());
}

#[test]
fn a_group_never_raises_a_mode_above_the_agents_start() {
    let mut targets = pair();

    targets[0].permission_mode = Some(PermissionMode::FullAccess);

    let refused = plan_group(&group(GroupPlacement::Worktree, targets)).unwrap_err();

    assert!(refused.to_string().contains("never raises"), "{refused}");
}

#[test]
fn worktrees_need_a_project() {
    let mut body = group(GroupPlacement::Worktree, pair());

    body.project_id = None;

    assert!(
        plan_group(&body)
            .unwrap_err()
            .to_string()
            .contains("project")
    );
}

#[test]
fn a_model_that_could_be_a_flag_is_refused() {
    let mut targets = pair();

    targets[1].model = Some("--yolo".to_owned());

    assert!(plan_group(&group(GroupPlacement::Worktree, targets)).is_err());
}

#[test]
fn an_empty_prompt_without_files_is_refused() {
    let mut body = group(GroupPlacement::Worktree, pair());

    body.text = "  ".to_owned();

    assert!(plan_group(&body).is_err());
}

#[test]
fn the_fingerprint_follows_the_request() {
    let body = group(GroupPlacement::Worktree, pair());
    let mut changed = body.clone();

    changed.text.push('!');

    assert_eq!(
        plan_group(&body).unwrap().fingerprint,
        plan_group(&body).unwrap().fingerprint
    );
    assert_ne!(
        plan_group(&body).unwrap().fingerprint,
        plan_group(&changed).unwrap().fingerprint
    );
}
