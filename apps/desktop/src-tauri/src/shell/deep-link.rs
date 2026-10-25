use tauri::Url;

#[derive(Debug, PartialEq, Eq)]
pub enum DeepLink {
    Chat(String),
}

fn is_uuid(text: &str) -> bool {
    let groups: Vec<&str> = text.split('-').collect();
    let lengths = [8, 4, 4, 4, 12];

    groups.len() == lengths.len()
        && groups.iter().zip(lengths).all(|(group, length)| {
            group.len() == length && group.chars().all(|c| c.is_ascii_hexdigit())
        })
}

/* zenro://chat/<uuid>; anything else is refused */
pub fn parse(link: &str) -> Result<DeepLink, String> {
    let url = Url::parse(link).map_err(|_| "not a link".to_owned())?;

    if url.scheme() != "zenro" {
        return Err(format!("{} links are not Zenro links", url.scheme()));
    }

    let id = url.path().trim_matches('/');

    match url.host_str() {
        Some("chat") if is_uuid(id) => Ok(DeepLink::Chat(id.to_ascii_lowercase())),
        Some("chat") => Err("the chat id is not valid".to_owned()),
        _ => Err("only zenro://chat/<id> links are supported".to_owned()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opens_a_chat() {
        assert_eq!(
            parse("zenro://chat/01A172D9-dc64-743a-a601-c37457ba2e8d"),
            Ok(DeepLink::Chat(
                "01a172d9-dc64-743a-a601-c37457ba2e8d".to_owned()
            ))
        );
    }

    #[test]
    fn refuses_malformed_or_injected_links() {
        assert!(parse("zenro://chat/x');alert(1)//").is_err());
        assert!(parse("zenro://settings").is_err());
        assert!(parse("https://chat/01a172d9-dc64-743a-a601-c37457ba2e8d").is_err());
        assert!(parse("garbage").is_err());
    }
}
