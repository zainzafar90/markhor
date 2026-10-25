use super::*;

#[test]
fn frames_split_on_blank_lines_and_keep_only_json_data() {
    let mut text = b"id: 1\ndata: {\"type\":\"a\"}\n\n: ping\n\ndata: nope\n\ndata: {\"ty".to_vec();

    let first = take_frame(&mut text).unwrap();
    let comment = take_frame(&mut text).unwrap();
    let junk = take_frame(&mut text).unwrap();

    assert_eq!(frame_event(&first).unwrap()["type"], "a");
    assert_eq!(frame_event(&comment), None);
    assert_eq!(frame_event(&junk), None);
    assert_eq!(take_frame(&mut text), None);
    assert_eq!(text, b"data: {\"ty");
}
