#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_contract::published_theme::{PublishedTheme, THEME_ROLE_NAMES};
use serde_json::{Value, json};
use support::devices::{as_device, guest_device, owner_device, start};

fn body(bg: &str) -> Value {
    let colors: serde_json::Map<String, Value> = THEME_ROLE_NAMES
        .iter()
        .map(|role| {
            (
                (*role).to_owned(),
                json!(if *role == "bg" { bg } else { "#123456" }),
            )
        })
        .collect();

    json!({ "theme": { "label": "Dusk", "scheme": "dark", "colors": colors } })
}

#[tokio::test]
async fn an_owner_publishes_and_any_device_reads_it() {
    let (_root, server) = start();
    let owner = as_device(&server, &owner_device(&server, "mac").await.token);
    let phone = guest_device(&server, &owner, "phone").await;
    let phone = as_device(&server, &phone.token);

    assert_eq!(phone.get("/v1/themes/published").await.status, 200);
    assert!(
        phone
            .get("/v1/themes/published")
            .await
            .json::<PublishedTheme>()
            .theme
            .is_none()
    );

    let set = server
        .client()
        .post("/v1/themes/published", &body("#101010"))
        .await;
    let seen = phone.get("/v1/themes/published").await;

    assert_eq!(set.status, 200, "{}", set.body);
    assert_eq!(seen.json::<PublishedTheme>().theme.unwrap().label, "Dusk");

    server
        .client()
        .post("/v1/themes/published", &json!({ "theme": null }))
        .await;

    assert!(
        phone
            .get("/v1/themes/published")
            .await
            .json::<PublishedTheme>()
            .theme
            .is_none()
    );
}

#[tokio::test]
async fn a_paired_device_cannot_publish_and_bad_colours_are_refused() {
    let (_root, server) = start();
    let owner = as_device(&server, &owner_device(&server, "mac").await.token);
    let phone = guest_device(&server, &owner, "phone").await;
    let phone = as_device(&server, &phone.token);
    let denied = phone.post("/v1/themes/published", &body("#101010")).await;
    let bad = server
        .client()
        .post("/v1/themes/published", &body("url(x)"))
        .await;

    assert_eq!(denied.status, 403, "{}", denied.body);
    assert_eq!(bad.status, 400, "{}", bad.body);
}
