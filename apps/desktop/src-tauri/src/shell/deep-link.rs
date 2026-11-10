use markhor_contract::ids::ConversationId;
use serde::Deserialize;
use serde::de::IntoDeserializer;
use serde::de::value::Error;
use tauri::Url;

use crate::server::origin::{has_pair_token, origin_of};

/* the link holds a credential; Debug hides it */
#[derive(PartialEq, Eq)]
pub struct PairLink {
    pub origin: String,
    pub link: String,
}

impl std::fmt::Debug for PairLink {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "PairLink({})", self.origin)
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum DeepLink {
    Chat(ConversationId),
    NewChat(String),
    Pair(PairLink),
}

pub fn chat_id(text: &str) -> Result<ConversationId, String> {
    ConversationId::deserialize(IntoDeserializer::<Error>::into_deserializer(text))
        .map_err(|_| "the chat id is not valid".to_owned())
}

/* markhor://pair?link=<server link with a pairing code> */
fn pair_link(url: &Url) -> Result<PairLink, String> {
    let link = url
        .query_pairs()
        .find(|(key, _)| key == "link")
        .map(|(_, value)| value.into_owned())
        .filter(|link| has_pair_token(link))
        .ok_or_else(|| "the link has no pairing code".to_owned())?;
    let origin = origin_of(&link).map_err(|_| "the pairing link is not valid".to_owned())?;

    Ok(PairLink { origin, link })
}

const MAX_PROMPT_CHARS: usize = 4000;

/* markhor://new?prompt=<text>; plain text only, never sent */
fn new_chat_prompt(url: &Url) -> Result<String, String> {
    let prompt = url
        .query_pairs()
        .find(|(key, _)| key == "prompt")
        .map(|(_, value)| value.trim().to_owned())
        .filter(|prompt| !prompt.is_empty())
        .ok_or_else(|| "the link has no prompt".to_owned())?;

    if prompt.chars().count() > MAX_PROMPT_CHARS {
        return Err(format!("the prompt is over {MAX_PROMPT_CHARS} characters"));
    }
    if prompt
        .chars()
        .any(|c| c.is_control() && c != '\n' && c != '\t')
    {
        return Err("the prompt must be plain text".to_owned());
    }

    Ok(prompt)
}

/* markhor://chat/<uuid>, new?prompt=..., pair?link=...; else refused */
pub fn parse(link: &str) -> Result<DeepLink, String> {
    let url = Url::parse(link).map_err(|_| "not a link".to_owned())?;

    if url.scheme() != "markhor" {
        return Err(format!("{} links are not Markhor links", url.scheme()));
    }

    let id = url.path().trim_matches('/');

    match url.host_str() {
        Some("chat") => chat_id(id).map(DeepLink::Chat),
        Some("new") if id.is_empty() => new_chat_prompt(&url).map(DeepLink::NewChat),
        Some("pair") => pair_link(&url).map(DeepLink::Pair),
        _ => Err("only markhor chat, new and pair links are supported".to_owned()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opens_a_chat() {
        let opened =
            parse("markhor://chat/01A172D9-dc64-743a-a601-c37457ba2e8d").map(|link| match link {
                DeepLink::Chat(id) => id.to_string(),
                _ => String::new(),
            });

        assert_eq!(
            opened,
            Ok("01a172d9-dc64-743a-a601-c37457ba2e8d".to_owned())
        );
    }

    #[test]
    fn refuses_malformed_or_injected_links() {
        assert!(parse("markhor://chat/x');alert(1)//").is_err());
        assert!(parse("markhor://settings").is_err());
        assert!(parse("https://chat/01a172d9-dc64-743a-a601-c37457ba2e8d").is_err());
        assert!(parse("garbage").is_err());
    }

    #[test]
    fn a_pair_link_carries_its_server_link() {
        let wrapped = "markhor://pair?link=https%3A%2F%2Fmac.ts.net%2F%23pair%3Dab12";
        let parsed = parse(wrapped);

        assert!(matches!(
            parsed,
            Ok(DeepLink::Pair(PairLink { origin, link }))
                if origin == "https://mac.ts.net" && link == "https://mac.ts.net/#pair=ab12"
        ));
    }

    #[test]
    fn a_pair_link_without_a_code_or_server_is_refused() {
        for link in [
            "markhor://pair",
            "markhor://pair?link=https%3A%2F%2Fmac.ts.net%2F",
            "markhor://pair?link=file%3A%2F%2F%2Fetc%23pair%3Dx",
            "markhor://pair?link=BARE_SECRET",
        ] {
            let error = parse(link).unwrap_err();

            assert!(!error.contains("BARE_SECRET"), "{link}");
        }
    }

    fn prompt_of(link: &str) -> Result<String, String> {
        match parse(link)? {
            DeepLink::NewChat(prompt) => Ok(prompt),
            _ => Err("not a prompt link".to_owned()),
        }
    }

    #[test]
    fn a_new_chat_link_carries_its_prompt() {
        assert_eq!(
            prompt_of("markhor://new?prompt=fix%20the%20bug%0Aplease"),
            Ok("fix the bug\nplease".to_owned())
        );
    }

    #[test]
    fn a_bad_prompt_is_refused() {
        let long = format!("markhor://new?prompt={}", "a".repeat(4001));

        for link in [
            "markhor://new",
            "markhor://new?prompt=",
            "markhor://new?prompt=%20%20",
            "markhor://new?prompt=a%00b",
            "markhor://new?prompt=a%1B%5B31mb",
            "markhor://new/extra?prompt=hi",
            "https://new?prompt=hi",
            long.as_str(),
        ] {
            assert!(prompt_of(link).is_err(), "{link}");
        }
    }

    #[test]
    fn debug_never_shows_the_pairing_code() {
        let parsed = parse("markhor://pair?link=https%3A%2F%2Fmac.ts.net%2F%23pair%3Dab12");

        assert!(!format!("{parsed:?}").contains("ab12"));
    }
}
