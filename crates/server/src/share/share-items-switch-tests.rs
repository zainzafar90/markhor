use markhor_contract::block::BlockKind;
use markhor_contract::handoff::{HandoffFacts, SwitchKind};
use markhor_contract::harness::Harness;
use markhor_contract::share::ShareItem;

use crate::share::item_fixtures::*;

fn switch_to(account: Option<&str>) -> Option<ShareItem> {
    let divider = block(
        2,
        BlockKind::AgentSwitch {
            facts: HandoffFacts {
                agent: Harness::Codex,
                acp_agent: None,
                model: "gpt-5.5".to_owned(),
                account: account.map(str::to_owned),
                switch_kind: SwitchKind::Switched,
                brief_tokens: Some(100),
                brief_blob_id: None,
                mode_note: None,
                moved_from: None,
            },
        },
    );

    items(&[user(1, "go"), divider], &request()).pop()
}

#[test]
fn an_agent_switch_reads_as_a_notice_naming_the_new_agent_and_model() {
    assert!(matches!(
        switch_to(None),
        Some(ShareItem::Notice { text }) if text == "Switched to Codex · gpt-5.5"
    ));
}

#[test]
fn an_account_switch_names_the_account_between_the_agent_and_the_model() {
    assert!(matches!(
        switch_to(Some("Personal")),
        Some(ShareItem::Notice { text }) if text == "Switched to Codex · Personal · gpt-5.5"
    ));
}
