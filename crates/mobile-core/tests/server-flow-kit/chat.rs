use std::sync::Arc;

use markhor_mobile::{ChatHandle, MarkhorClient};
use serde_json::json;

use super::{Calls, MemoryVault, Owner, until};

pub async fn pair(
    owner: &Owner,
    cache: &std::path::Path,
) -> (Arc<MarkhorClient>, Arc<MemoryVault>) {
    let link = owner
        .post("/v1/devices/pairing-links", json!({ "name": "phone" }))
        .await;
    let pair_link = format!("{}/#pair={}", owner.base, link["code"].as_str().unwrap());
    let vault = Arc::new(MemoryVault::default());
    let config = markhor_mobile::ClientConfig {
        user_agent: "Markhor/test (Android; Mobile)".into(),
        cache_dir: cache.to_str().unwrap().into(),
        allow_loopback_http: true,
    };
    let client = MarkhorClient::new(config, vault.clone(), Arc::new(Calls::default())).unwrap();

    client.pair_claim(pair_link).await.unwrap();

    (client, vault)
}

pub fn rows_of(chat: &markhor_mobile::ChatHandle) -> Vec<markhor_mobile::ChatRow> {
    chat.rows(chat.row_keys())
}

pub fn assistant_texts(chat: &markhor_mobile::ChatHandle) -> Vec<String> {
    rows_of(chat)
        .iter()
        .filter_map(|row| match &row.body {
            markhor_mobile::RowBody::Assistant { blocks, .. } => Some(
                blocks
                    .iter()
                    .filter_map(|block| match block {
                        markhor_mobile::RichBlock::Paragraph { spans } => Some(
                            spans
                                .iter()
                                .map(|span| span.text.as_str())
                                .collect::<String>(),
                        ),
                        _ => None,
                    })
                    .collect::<Vec<_>>()
                    .join(" "),
            ),
            _ => None,
        })
        .collect()
}

pub async fn open(client: &MarkhorClient, id: &str) -> Arc<ChatHandle> {
    until("the chat in the list", || {
        client.open_chat(id.to_owned()).ok().map(|_| ())
    })
    .await;

    client.open_chat(id.to_owned()).unwrap()
}
