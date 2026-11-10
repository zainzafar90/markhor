use markhor_contract::terminal::{EndReason, TerminalEnd};

use super::Shared;

const SECRET: &str = "sk-live-0123456789";

fn shown(shared: &Shared) -> String {
    String::from_utf8(shared.snapshot(usize::MAX).data).unwrap()
}

#[test]
fn a_secret_split_across_pty_reads_is_masked_for_viewers() {
    let shared = Shared::new(&[SECRET.to_owned()]);

    shared.publish(b"$ echo $TOKEN\r\nsk-live-01");
    assert_eq!(shown(&shared), "$ echo $TOKEN\r\n");

    shared.publish(b"23456789\r\n$ s");
    assert_eq!(shown(&shared), "$ echo $TOKEN\r\n***\r\n$ s");

    shared.publish(b"k-live");
    shared.finish(TerminalEnd {
        reason: EndReason::Exited,
        exit_code: Some(0),
    });
    assert_eq!(shown(&shared), "$ echo $TOKEN\r\n***\r\n$ sk-live");
}
