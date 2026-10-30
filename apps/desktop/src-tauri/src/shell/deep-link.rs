use markhor_contract::ids::ConversationId;
use serde::Deserialize;
use serde::de::IntoDeserializer;
use serde::de::value::Error;
use tauri::Url;

#[derive(Debug, PartialEq, Eq)]
pub enum DeepLink {
    Chat(ConversationId),
}

pub fn chat_id(text: &str) -> Result<ConversationId, String> {
    ConversationId::deserialize(IntoDeserializer::<Error>::into_deserializer(text))
        .map_err(|_| "the chat id is not valid".to_owned())
}

/* markhor://chat/<uuid>; anything else is refused */
pub fn parse(link: &str) -> Result<DeepLink, String> {
    let url = Url::parse(link).map_err(|_| "not a link".to_owned())?;

    if !matches!(url.scheme(), "markhor" | "zenro") {
        return Err(format!("{} links are not Markhor links", url.scheme()));
    }

    let id = url.path().trim_matches('/');

    match url.host_str() {
        Some("chat") => chat_id(id).map(DeepLink::Chat),
        _ => Err("only markhor://chat/<id> links are supported".to_owned()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opens_a_chat() {
        let opened = parse("markhor://chat/01A172D9-dc64-743a-a601-c37457ba2e8d")
            .map(|DeepLink::Chat(id)| id.to_string());

        assert_eq!(
            opened,
            Ok("01a172d9-dc64-743a-a601-c37457ba2e8d".to_owned())
        );
    }

    #[test]
    fn the_old_zenro_scheme_still_opens_a_chat() {
        let opened = parse("zenro://chat/01A172D9-dc64-743a-a601-c37457ba2e8d").is_ok();

        assert!(opened);
    }

    #[test]
    fn refuses_malformed_or_injected_links() {
        assert!(parse("markhor://chat/x');alert(1)//").is_err());
        assert!(parse("markhor://settings").is_err());
        assert!(parse("https://chat/01a172d9-dc64-743a-a601-c37457ba2e8d").is_err());
        assert!(parse("garbage").is_err());
    }
}
