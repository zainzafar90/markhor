use crate::ffi::ffi_records::AgentKind;
use crate::ffi::ffi_records_newchat::NewChatChoices;
use crate::newchat::newchat_create::NewChat;
use crate::wire::wire_request::Reply;

pub fn input(model: Option<&str>, base: Option<&str>) -> NewChat {
    NewChat::parse(None, AgentKind::Claude, "first words".into(), Vec::new())
        .unwrap()
        .with_choices(NewChatChoices {
            model: model.map(str::to_owned),
            base_branch: base.map(str::to_owned),
            ticket: None,
        })
        .unwrap()
}

pub fn refused(status: u16, code: &str) -> Result<Reply, String> {
    Ok(Reply {
        status,
        body: format!(r#"{{"error":"{code}","message":"no"}}"#),
        retry_after_ms: None,
    })
}
