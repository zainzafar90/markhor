use super::*;

#[test]
fn replies_complete_by_length_chunks_or_close() {
    let sized = b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\n{}extra";
    let chunked = b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n2\r\n{}\r\n0\r\n\r\n";
    let open = b"HTTP/1.0 204 No Content\r\n\r\n";

    assert_eq!(complete_reply(sized, false).unwrap().unwrap().body, "{}");
    assert_eq!(complete_reply(chunked, false).unwrap().unwrap().body, "{}");
    assert_eq!(complete_reply(&chunked[..55], false).unwrap(), None);
    assert_eq!(complete_reply(open, false).unwrap(), None);
    assert_eq!(complete_reply(open, true).unwrap().unwrap().status, 204);
}

#[test]
fn directories_are_percent_encoded() {
    assert_eq!(encode_directory("/a b/ü\r\n"), "/a%20b/%C3%BC%0D%0A");
}
