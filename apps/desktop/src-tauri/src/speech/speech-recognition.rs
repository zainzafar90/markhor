use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use block2::RcBlock;
use objc2::msg_send;
use objc2::rc::{Allocated, Retained};
use objc2::runtime::{AnyObject, Bool};
use objc2_foundation::NSString;

use crate::speech::event::{Event, Failure, Reason};
use crate::speech::locale::system_tag;
use crate::speech::objc::{class, text_of};
use crate::speech::take::Sink;

/* Apple's code for "no speech detected" */
const NO_SPEECH_CODE: isize = 1110;

/* set from the main thread, read by the result handler */
#[derive(Default)]
pub struct Flags {
    pub stopped: AtomicBool,
    pub cancelled: AtomicBool,
}

/* the recognizer for a language, only if it works on the device */
pub fn on_device_recognizer(locale: &AnyObject, tag: &str) -> Result<Retained<AnyObject>, Failure> {
    let unsupported = || {
        Failure::new(
            Reason::UnsupportedLanguage,
            format!(
                "On-device recognition is not available for {tag}; audio is not sent anywhere else"
            ),
        )
    };
    let class = class(c"SFSpeechRecognizer")?;
    /* SAFETY: alloc then init with an NSLocale */
    let recognizer: Option<Retained<AnyObject>> = unsafe {
        let allocated: Allocated<AnyObject> = msg_send![class, alloc];
        msg_send![allocated, initWithLocale: locale]
    };
    let recognizer = recognizer.ok_or_else(unsupported)?;
    /* SAFETY: plain BOOL getters */
    let (on_device, available): (Bool, Bool) = unsafe {
        (
            msg_send![&*recognizer, supportsOnDeviceRecognition],
            msg_send![&*recognizer, isAvailable],
        )
    };

    if !on_device.as_bool() {
        return Err(unsupported());
    }

    if !available.as_bool() {
        return Err(Failure::new(
            Reason::Unavailable,
            "Speech recognition is not available right now",
        ));
    }

    Ok(recognizer)
}

pub fn locale_for(language: Option<&str>) -> Result<Retained<AnyObject>, Failure> {
    let locales = class(c"NSLocale")?;

    Ok(match language {
        Some(tag) => {
            let identifier = NSString::from_str(&system_tag(tag));

            /* SAFETY: class method taking an NSString */
            unsafe { msg_send![locales, localeWithLocaleIdentifier: &*identifier] }
        }
        /* SAFETY: class method, no arguments */
        None => unsafe { msg_send![locales, currentLocale] },
    })
}

/* partial results, on the device only */
pub fn new_request() -> Result<Retained<AnyObject>, Failure> {
    /* SAFETY: new on a framework class */
    let request: Retained<AnyObject> =
        unsafe { msg_send![class(c"SFSpeechAudioBufferRecognitionRequest")?, new] };

    /* SAFETY: BOOL setters */
    unsafe {
        let _: () = msg_send![&*request, setShouldReportPartialResults: Bool::YES];
        let _: () = msg_send![&*request, setRequiresOnDeviceRecognition: Bool::YES];
    }

    Ok(request)
}

fn failure_of(error: &AnyObject) -> Event {
    /* SAFETY: NSError getters */
    let code: isize = unsafe { msg_send![error, code] };
    let described: Retained<AnyObject> = unsafe { msg_send![error, localizedDescription] };

    if code == NO_SPEECH_CODE {
        return Event::failed(Failure::new(Reason::NoSpeech, "No speech heard"));
    }

    Event::failed(Failure::new(Reason::Unavailable, text_of(&described)))
}

/* results arrive on any thread; the sink drops late ones */
pub fn start_task(
    recognizer: &AnyObject,
    request: &AnyObject,
    sink: Sink,
    flags: Arc<Flags>,
) -> Retained<AnyObject> {
    let last = Mutex::new(String::new());
    let handler = RcBlock::new(move |result: *mut AnyObject, error: *mut AnyObject| {
        /* SAFETY: pointers are null or live for this call */
        let (result, error) = unsafe { (result.as_ref(), error.as_ref()) };

        if flags.cancelled.load(Ordering::SeqCst) {
            return;
        }

        let mut held = last.lock().unwrap_or_else(|poisoned| poisoned.into_inner());

        if let Some(result) = result {
            let transcription: Retained<AnyObject> =
                unsafe { msg_send![result, bestTranscription] };
            let formatted: Retained<AnyObject> =
                unsafe { msg_send![&*transcription, formattedString] };
            let is_final: Bool = unsafe { msg_send![result, isFinal] };
            let text = text_of(&formatted);

            held.clone_from(&text);
            sink(if is_final.as_bool() {
                Event::Final { text }
            } else {
                Event::Partial { text }
            });
        } else if let Some(error) = error {
            /* a stop that ends in an error still keeps the words */
            sink(if flags.stopped.load(Ordering::SeqCst) {
                Event::Final { text: held.clone() }
            } else {
                failure_of(error)
            });
        }
    });

    /* SAFETY: request and block types match the selector */
    unsafe { msg_send![recognizer, recognitionTaskWithRequest: request, resultHandler: &*handler] }
}

#[cfg(test)]
mod tests {
    use super::*;

    /* touches the real Speech framework, with no mic and no permission */
    #[test]
    fn an_unknown_language_is_refused_before_any_audio_starts() {
        let refused =
            locale_for(Some("xx-XX")).and_then(|locale| on_device_recognizer(&locale, "xx-XX"));

        assert_eq!(
            refused.err().map(|failure| failure.reason),
            Some(Reason::UnsupportedLanguage)
        );
    }

    #[test]
    fn the_system_language_builds_a_locale_and_a_request_that_stays_on_the_device() {
        assert!(locale_for(None).is_ok());
        assert!(new_request().is_ok());
    }
}
