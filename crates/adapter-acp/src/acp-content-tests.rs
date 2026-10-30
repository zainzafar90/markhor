use markhor_contract::adapter::TurnImage;

use crate::acp_test_request::request;

use super::*;

fn with_image(dir: &std::path::Path) -> TurnRequest {
    let path = dir.join("a.png");

    std::fs::write(&path, b"\x89PNG").unwrap();

    TurnRequest {
        images: vec![TurnImage {
            path,
            mime: "image/png".to_owned(),
            name: "a.png".to_owned(),
        }],
        ..request("look")
    }
}

#[test]
fn text_alone_is_one_text_block() {
    let blocks = prompt_blocks(&request("hi"), &AgentCaps::default()).unwrap();

    assert_eq!(blocks, vec![json!({ "type": "text", "text": "hi" })]);
}

#[test]
fn an_agent_that_takes_images_gets_the_bytes() {
    let dir = tempfile::tempdir().unwrap();
    let caps = AgentCaps {
        image: true,
        ..AgentCaps::default()
    };
    let blocks = prompt_blocks(&with_image(dir.path()), &caps).unwrap();

    assert_eq!(
        blocks[1],
        json!({ "type": "image", "data": "iVBORw==", "mimeType": "image/png" })
    );
}

#[test]
fn an_agent_that_cannot_take_images_gets_the_saved_path_as_text() {
    let dir = tempfile::tempdir().unwrap();
    let blocks = prompt_blocks(&with_image(dir.path()), &AgentCaps::default()).unwrap();

    assert_eq!(blocks[1]["type"], "text");
    assert!(blocks[1]["text"].as_str().unwrap().contains("a.png"));
}

#[test]
fn an_unreadable_image_fails_the_turn_with_its_name_instead_of_dropping_it() {
    let dir = tempfile::tempdir().unwrap();
    let request = with_image(dir.path());

    std::fs::remove_file(dir.path().join("a.png")).unwrap();

    let caps = AgentCaps {
        image: true,
        ..AgentCaps::default()
    };
    let error = prompt_blocks(&request, &caps).unwrap_err();

    assert!(error.contains("a.png"), "{error}");
}
