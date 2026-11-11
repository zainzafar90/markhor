use super::ClipStream;
use crate::secrets::mask_stream::SecretMask;

#[test]
fn a_ruled_out_mark_is_sent_unchanged_and_a_whole_one_cuts() {
    let mut stream = ClipStream::new(&SecretMask::new(&["s3cret".to_owned()], 1));

    assert_eq!(stream.push("a s3\n"), "a ");
    assert_eq!(stream.push("[out"), "");
    assert_eq!(stream.push("put cut] s3c\n[x"), "***\n[output cut] s3c\n[x");
    assert_eq!(stream.push("s3cret\n"), "***");
    assert_eq!(stream.finish(), "\n");
}
