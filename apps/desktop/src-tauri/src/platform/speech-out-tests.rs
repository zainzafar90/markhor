use std::process::Command;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Duration;

use super::*;

const WAIT: Duration = Duration::from_secs(5);

const QUIET: Duration = Duration::from_millis(400);

fn reporter() -> (impl FnOnce(Ended) + Send + 'static, Receiver<Ended>) {
    let (send, receive): (Sender<Ended>, Receiver<Ended>) = channel();

    (
        move |ended| {
            let _ = send.send(ended);
        },
        receive,
    )
}

fn long_voice() -> Command {
    let mut command = Command::new("/bin/sleep");

    command.arg("30");
    command
}

fn process_state(pid: u32) -> String {
    let output = Command::new("/bin/ps")
        .args(["-o", "state=", "-p", &pid.to_string()])
        .output()
        .map(|output| String::from_utf8_lossy(&output.stdout).trim().to_owned());

    output.unwrap_or_default()
}

fn is_gone(pid: u32) -> bool {
    /* signal 0 only checks that the process exists */
    unsafe { libc::kill(pid as i32, 0) != 0 }
}

#[test]
fn refused_text_starts_no_process() {
    let speech = SpeechOut::default();
    let (done, _) = reporter();

    assert_eq!(
        speech.speak(long_voice(), "  ", done),
        Err(SpeechError::Empty)
    );
    assert_eq!(speech.pid(), None);
}

#[test]
fn a_voice_that_cannot_start_is_reported_to_the_caller() {
    let speech = SpeechOut::default();
    let (done, _) = reporter();
    let result = speech.speak(Command::new("/nonexistent/voice"), "hello", done);

    assert!(matches!(result, Err(SpeechError::Spawn(_))));
    assert_eq!(speech.pid(), None);
}

#[test]
fn a_voice_that_finishes_tells_the_page_once() {
    let speech = SpeechOut::default();
    let (done, receive) = reporter();

    assert_eq!(
        speech.speak(Command::new("/bin/cat"), "hello there", done),
        Ok(())
    );
    assert_eq!(receive.recv_timeout(WAIT), Ok(Ended::Finished));
    assert_eq!(speech.pid(), None);
}

#[test]
fn a_voice_that_exits_with_an_error_is_a_failure_not_a_finish() {
    let speech = SpeechOut::default();
    let (done, receive) = reporter();

    assert_eq!(
        speech.speak(Command::new("/usr/bin/false"), "hello", done),
        Ok(())
    );
    assert!(matches!(receive.recv_timeout(WAIT), Ok(Ended::Failed(_))));
}

#[test]
fn stop_ends_the_process_and_the_page_hears_nothing_more() {
    let speech = SpeechOut::default();
    let (done, receive) = reporter();

    speech.speak(long_voice(), "hello", done).expect("starts");

    let pid = speech.pid().expect("running");

    speech.stop();
    assert!(is_gone(pid), "the voice process is still alive");
    assert!(receive.recv_timeout(QUIET).is_err());
    assert_eq!(speech.pid(), None);
}

#[test]
fn a_new_reading_replaces_the_old_one_and_only_the_new_one_reports() {
    let speech = SpeechOut::default();
    let (first_done, first) = reporter();
    let (second_done, second) = reporter();

    speech
        .speak(long_voice(), "one", first_done)
        .expect("starts");

    let old = speech.pid().expect("running");

    speech
        .speak(Command::new("/bin/cat"), "two", second_done)
        .expect("starts");
    assert!(is_gone(old), "the first voice should be gone");
    assert_eq!(second.recv_timeout(WAIT), Ok(Ended::Finished));
    assert!(first.recv_timeout(QUIET).is_err());
}

#[test]
fn pause_freezes_the_voice_and_resume_lets_it_go() {
    let speech = SpeechOut::default();
    let (done, _receive) = reporter();

    speech.speak(long_voice(), "hello", done).expect("starts");

    let pid = speech.pid().expect("running");

    assert_eq!(speech.pause(), Ok(()));
    assert!(
        process_state(pid).starts_with('T'),
        "{}",
        process_state(pid)
    );
    assert_eq!(speech.resume(), Ok(()));
    assert!(
        !process_state(pid).starts_with('T'),
        "{}",
        process_state(pid)
    );
    speech.stop();
}

#[test]
fn stopping_a_paused_voice_still_ends_it() {
    let speech = SpeechOut::default();
    let (done, receive) = reporter();

    speech.speak(long_voice(), "hello", done).expect("starts");

    let pid = speech.pid().expect("running");

    speech.pause().expect("pauses");
    speech.stop();
    assert!(is_gone(pid));
    assert!(receive.recv_timeout(QUIET).is_err());
}

#[test]
fn pause_with_nothing_playing_says_so_and_stop_is_harmless() {
    let speech = SpeechOut::default();

    assert_eq!(speech.pause(), Err(SpeechError::NothingPlaying));
    assert_eq!(speech.resume(), Err(SpeechError::NothingPlaying));
    speech.stop();
}
