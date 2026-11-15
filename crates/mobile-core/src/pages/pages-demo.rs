use markhor_contract::reply::ErrorCode;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::demo::demo_actions::Rejection;

pub const DEMO_PAGE_PATH: &str = "pages/pulse.html";
pub const DEMO_PAGE_TITLE: &str = "Pulse toy";
pub const DEMO_PAGE_SIZE: u64 = 2_900;
pub const DEMO_LINK_ID: &str = "demo-pulse";
const LIFETIME_SECS: u64 = 600;

#[derive(Deserialize)]
pub struct OpenBody {
    path: String,
}

pub fn open(body: &OpenBody) -> Result<Value, Rejection> {
    if body.path != DEMO_PAGE_PATH {
        return Err((ErrorCode::NotFound, "no such page"));
    }

    Ok(json!({
        "link_id": DEMO_LINK_ID,
        "url": format!("/page/{DEMO_LINK_ID}"),
        "title": DEMO_PAGE_TITLE,
        "size": DEMO_PAGE_SIZE,
        "expires_in_secs": LIFETIME_SECS,
    }))
}

pub fn renew(link_id: &str) -> Result<Value, Rejection> {
    if link_id != DEMO_LINK_ID {
        return Err((ErrorCode::NotFound, "no such page link"));
    }

    Ok(json!({ "expires_in_secs": LIFETIME_SECS }))
}
