use std::sync::Arc;
use std::sync::atomic::Ordering;

use objc2::msg_send;
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2_foundation::NSError;

use crate::speech::capture::install_tap;
use crate::speech::event::{Event, Failure, Reason};
use crate::speech::objc::class;
use crate::speech::recognition::{
    Flags, locale_for, new_request, on_device_recognizer, start_task,
};

pub type Sink = Arc<dyn Fn(Event) + Send + Sync>;

/* the open mic and recognition task; used on the main thread only */
pub struct Take {
    engine: Retained<AnyObject>,
    request: Retained<AnyObject>,
    task: Retained<AnyObject>,
    flags: Arc<Flags>,
}

/* opens the mic and starts recognising; call on the main thread */
pub fn open(language: Option<&str>, sink: Sink) -> Result<Take, Failure> {
    let locale = locale_for(language)?;
    let recognizer = on_device_recognizer(&locale, language.unwrap_or("the system language"))?;
    let request = new_request()?;
    let flags = Arc::new(Flags::default());
    let task = start_task(&recognizer, &request, Arc::clone(&sink), Arc::clone(&flags));
    /* SAFETY: new and a getter on AVAudioEngine */
    let engine: Retained<AnyObject> = unsafe { msg_send![class(c"AVAudioEngine")?, new] };
    let input: Retained<AnyObject> = unsafe { msg_send![&*engine, inputNode] };
    let take = Take {
        engine,
        request,
        task,
        flags,
    };

    if let Err(failure) = install_tap(&input, &take.request, Arc::clone(&sink)) {
        take.cancel();
        return Err(failure);
    }

    /* SAFETY: out-error form returns a Result */
    let started: Result<(), Retained<NSError>> =
        unsafe { msg_send![&*take.engine, startAndReturnError: _] };

    if let Err(error) = started {
        log::warn!("microphone did not start: {}", error.localizedDescription());
        take.cancel();
        return Err(Failure::new(Reason::Busy, "Microphone is busy"));
    }

    sink(Event::Listening);
    Ok(take)
}

impl Take {
    fn close_input(&self) {
        /* SAFETY: stops the engine and removes the one tap */
        unsafe {
            let input: Retained<AnyObject> = msg_send![&*self.engine, inputNode];

            let _: () = msg_send![&*self.engine, stop];
            let _: () = msg_send![&*input, removeTapOnBus: 0usize];
        }
    }

    /* the final result still arrives */
    pub fn stop(&self) {
        self.flags.stopped.store(true, Ordering::SeqCst);
        self.close_input();
        /* SAFETY: ends the audio the request was fed */
        let _: () = unsafe { msg_send![&*self.request, endAudio] };
    }

    /* nothing more arrives */
    pub fn cancel(&self) {
        self.flags.cancelled.store(true, Ordering::SeqCst);
        self.close_input();
        /* SAFETY: cancels the running task */
        let _: () = unsafe { msg_send![&*self.task, cancel] };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /* builds the engine and taps without starting the mic */
    #[test]
    fn the_tap_and_request_selectors_fit_the_real_audio_classes() {
        let engines = class(c"AVAudioEngine");

        assert!(engines.is_ok(), "AVAudioEngine is missing");

        let Ok(engines) = engines else {
            return;
        };
        let engine: Retained<AnyObject> = unsafe { msg_send![engines, new] };
        let input: Retained<AnyObject> = unsafe { msg_send![&*engine, inputNode] };
        let request = new_request();
        let sink: Sink = Arc::new(|_| {});

        assert!(request.is_ok());

        let tapped = request.and_then(|request| install_tap(&input, &request, sink));

        /* a Mac with no input device refuses before tapping */
        assert!(
            tapped.is_ok()
                || tapped.as_ref().err().map(|failure| failure.reason) == Some(Reason::Busy),
            "{tapped:?}"
        );
        unsafe {
            let _: () = msg_send![&*input, removeTapOnBus: 0usize];
        }
    }
}
