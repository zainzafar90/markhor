use std::sync::{Arc, Mutex};

use block2::RcBlock;
use objc2::msg_send;
use objc2::runtime::Bool;
use objc2_foundation::NSString;

use crate::speech::event::{Failure, Reason};
use crate::speech::objc::{class, has_usage_text, is_bundled};

type Done = Box<dyn FnOnce(Result<(), Failure>) + Send>;

const MIC_TEXT: &str = "NSMicrophoneUsageDescription";
const SPEECH_TEXT: &str = "NSSpeechRecognitionUsageDescription";
/* AVMediaTypeAudio */
const AUDIO: &str = "soun";

fn denied() -> Failure {
    Failure::new(
        Reason::Denied,
        "Allow Microphone and Speech Recognition for Zenro in System Settings",
    )
}

/* a block can run once only, so it holds the callback in a slot */
fn once(done: Done) -> Arc<Mutex<Option<Done>>> {
    Arc::new(Mutex::new(Some(done)))
}

fn call(slot: &Mutex<Option<Done>>, result: Result<(), Failure>) {
    let taken = slot
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .take();

    if let Some(done) = taken {
        done(result);
    }
}

fn ask_mic(slot: Arc<Mutex<Option<Done>>>) {
    let Ok(device) = class(c"AVCaptureDevice") else {
        return call(&slot, Err(denied()));
    };
    let audio = NSString::from_str(AUDIO);
    /* SAFETY: class method; NSInteger result */
    let status: isize = unsafe { msg_send![device, authorizationStatusForMediaType: &*audio] };

    match status {
        3 => call(&slot, Ok(())),
        0 => {
            let answer = Arc::clone(&slot);
            let block = RcBlock::new(move |granted: Bool| {
                call(
                    &answer,
                    if granted.as_bool() {
                        Ok(())
                    } else {
                        Err(denied())
                    },
                );
            });

            /* SAFETY: media type string and a BOOL block */
            let _: () = unsafe {
                msg_send![device, requestAccessForMediaType: &*audio, completionHandler: &*block]
            };
        }
        _ => call(&slot, Err(denied())),
    }
}

fn ask_speech(slot: Arc<Mutex<Option<Done>>>) {
    let Ok(recognizer) = class(c"SFSpeechRecognizer") else {
        return call(&slot, Err(denied()));
    };
    /* SAFETY: class method; NSInteger result */
    let status: isize = unsafe { msg_send![recognizer, authorizationStatus] };

    match status {
        3 => ask_mic(slot),
        0 => {
            let next = Arc::clone(&slot);
            let block = RcBlock::new(move |status: isize| {
                if status == 3 {
                    ask_mic(Arc::clone(&next));
                } else {
                    call(&next, Err(denied()));
                }
            });

            /* SAFETY: the block takes one NSInteger */
            let _: () = unsafe { msg_send![recognizer, requestAuthorization: &*block] };
        }
        _ => call(&slot, Err(denied())),
    }
}

/* asks once; macOS remembers the answer */
pub fn ensure(done: impl FnOnce(Result<(), Failure>) + Send + 'static) {
    let slot = once(Box::new(done));

    if !is_bundled() || !has_usage_text(MIC_TEXT) || !has_usage_text(SPEECH_TEXT) {
        return call(
            &slot,
            Err(Failure::new(
                Reason::Unavailable,
                "Dictation needs the bundled Zenro app with its permission text",
            )),
        );
    }

    ask_speech(slot);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_app_plist_carries_both_usage_strings_the_prompts_need() {
        let plist = include_str!("../../Info.plist");

        for key in [MIC_TEXT, SPEECH_TEXT] {
            let at = plist.find(&format!("<key>{key}</key>"));

            assert!(at.is_some(), "{key} is missing from Info.plist");
            assert!(
                plist[at.unwrap_or_default()..].contains("<string>"),
                "{key} has no text"
            );
        }
    }

    #[test]
    fn a_binary_outside_an_app_bundle_is_refused_because_the_system_prompt_would_kill_it() {
        let (send, receive) = std::sync::mpsc::channel();

        ensure(move |result| {
            let _ = send.send(result.map_err(|failure| failure.reason));
        });

        assert_eq!(receive.recv().ok(), Some(Err(Reason::Unavailable)));
    }
}
