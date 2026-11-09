use markhor_contract::chat_group::{CreateChatGroup, GroupPlacement, GroupTarget};
use markhor_contract::harness::Harness;
use markhor_contract::ids::{CommandId, ConversationId, GroupId, ProjectId};

pub fn target(harness: Harness, model: Option<&str>) -> GroupTarget {
    GroupTarget {
        conversation_id: ConversationId::new_v7(),
        command_id: CommandId::new_v7(),
        harness,
        acp_agent: None,
        model: model.map(str::to_owned),
        effort: None,
        permission_mode: None,
    }
}

pub fn group(placement: GroupPlacement, targets: Vec<GroupTarget>) -> CreateChatGroup {
    CreateChatGroup {
        group_id: GroupId::new_v7(),
        text: "Fix the flaky login test\nit fails on CI".to_owned(),
        project_id: Some(ProjectId::new_v7()),
        placement,
        targets,
        attachments: Vec::new(),
        images_as_files: false,
        base: None,
    }
}

pub fn pair() -> Vec<GroupTarget> {
    vec![
        target(Harness::Claude, None),
        target(Harness::Codex, Some("gpt-5")),
    ]
}
