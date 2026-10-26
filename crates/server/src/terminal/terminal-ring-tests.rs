use super::*;

#[test]
fn a_viewer_at_the_end_has_nothing_to_read() {
    let mut ring = OutputRing::new(8);

    ring.push(b"abc");

    assert_eq!(ring.read(3, 100), Read::Idle);
}

#[test]
fn a_viewer_resumes_from_its_own_offset() {
    let mut ring = OutputRing::new(16);

    ring.push(b"hello world");

    assert_eq!(
        ring.read(6, 100),
        Read::Bytes {
            offset: 6,
            data: b"world".to_vec()
        }
    );
}

#[test]
fn one_read_never_passes_the_chunk_cap() {
    let mut ring = OutputRing::new(16);

    ring.push(b"0123456789");

    assert_eq!(
        ring.read(0, 4),
        Read::Bytes {
            offset: 0,
            data: b"0123".to_vec()
        }
    );
}

#[test]
fn a_viewer_behind_the_kept_output_is_told_it_was_dropped() {
    let mut ring = OutputRing::new(4);

    ring.push(b"abcdefgh");

    assert_eq!(ring.read(2, 100), Read::Dropped);
    assert_eq!(
        ring.read(4, 100),
        Read::Bytes {
            offset: 4,
            data: b"efgh".to_vec()
        }
    );
}

#[test]
fn memory_stays_at_the_cap_however_much_is_written() {
    let mut ring = OutputRing::new(1024);

    for _ in 0..1000 {
        ring.push(&[b'x'; 700]);
    }

    assert_eq!(ring.snapshot(usize::MAX).data.len(), 1024);
    assert_eq!(ring.end(), 700_000);
}

#[test]
fn a_cursor_past_the_end_is_not_a_valid_resume_point() {
    let mut ring = OutputRing::new(8);

    ring.push(b"abc");

    assert_eq!(ring.read(4, 100), Read::Ahead);
}

#[test]
fn a_snapshot_after_a_drop_never_starts_inside_a_character() {
    let mut ring = OutputRing::new(4);

    ring.push("aé€".as_bytes());

    let snapshot = ring.snapshot(usize::MAX);

    assert!(snapshot.dropped);
    assert!(std::str::from_utf8(&snapshot.data).is_ok());
    assert_eq!(snapshot.end, 6);
}

#[test]
fn a_snapshot_of_everything_kept_is_not_marked_dropped() {
    let mut ring = OutputRing::new(16);

    ring.push(b"abc");

    let snapshot = ring.snapshot(usize::MAX);

    assert!(!snapshot.dropped);
    assert_eq!(snapshot.data, b"abc".to_vec());
}

#[test]
fn a_limited_snapshot_keeps_the_newest_bytes_and_says_older_output_exists() {
    let mut ring = OutputRing::new(64);

    ring.push(b"0123456789");

    let snapshot = ring.snapshot(4);

    assert_eq!(snapshot.data, b"6789".to_vec());
    assert!(snapshot.dropped);
    assert_eq!(snapshot.end, 10);
}

#[test]
fn a_quiet_terminal_does_not_reserve_its_whole_ring() {
    let mut ring = OutputRing::new(1 << 20);

    ring.push(b"$ ");

    assert!(ring.bytes.capacity() < 1 << 16);
}
