use super::show_command_id::reply_command_id;

const BLOCK: &str = "01920000-0000-7000-8000-00000000b001";
const OTHER: &str = "01920000-0000-7000-8000-00000000b002";

/* vectors come from the web implementation */
#[test]
fn ids_match_the_web_vectors() {
    assert_eq!(
        reply_command_id(BLOCK, 0),
        "3ec56f5e-59b7-8dc1-95d1-6cdd9d262413"
    );
    assert_eq!(
        reply_command_id(BLOCK, 1),
        "0c99b00b-d10f-8931-8e54-16a5c2e15502"
    );
    assert_eq!(
        reply_command_id(OTHER, 0),
        "982334b4-fde5-8ef0-91a0-30247aa86a1c"
    );
    assert_eq!(
        reply_command_id("tool:abc", 1),
        "2bd47f53-3b5e-8deb-a72a-6a77ca782fb6"
    );
}

#[test]
fn the_same_tap_gives_the_same_id_and_others_differ() {
    assert_eq!(reply_command_id(BLOCK, 0), reply_command_id(BLOCK, 0));
    assert_ne!(reply_command_id(BLOCK, 0), reply_command_id(BLOCK, 1));
    assert_ne!(reply_command_id(BLOCK, 0), reply_command_id(OTHER, 0));
}
