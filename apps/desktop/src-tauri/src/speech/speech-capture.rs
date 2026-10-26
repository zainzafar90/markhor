use std::sync::Mutex;
use std::time::{Duration, Instant};

use block2::RcBlock;
use objc2::msg_send;
use objc2::rc::Retained;
use objc2::runtime::AnyObject;

use crate::speech::event::{Event, Failure, Reason};
use crate::speech::level::level_of;
use crate::speech::take::Sink;

const LEVEL_EVERY: Duration = Duration::from_millis(100);

/* mono samples of the first channel, if the buffer has float data */
fn first_channel(buffer: &AnyObject) -> Option<&[f32]> {
    let frames: u32 = unsafe { msg_send![buffer, frameLength] };
    let channels: *const *const f32 = unsafe { msg_send![buffer, floatChannelData] };

    if channels.is_null() {
        return None;
    }

    /* SAFETY: float data holds frameLength samples per channel */
    let first = unsafe { *channels };

    (!first.is_null()).then(|| unsafe { std::slice::from_raw_parts(first, frames as usize) })
}

/* feeds the request and reports a level about ten times a second */
pub fn install_tap(
    input: &AnyObject,
    request: &Retained<AnyObject>,
    sink: Sink,
) -> Result<(), Failure> {
    /* SAFETY: format getters on the input node */
    let format: Retained<AnyObject> = unsafe { msg_send![input, outputFormatForBus: 0usize] };
    let rate: f64 = unsafe { msg_send![&*format, sampleRate] };
    let channels: u32 = unsafe { msg_send![&*format, channelCount] };

    /* a tap on a dead input raises an Objective-C exception */
    if rate <= 0.0 || channels == 0 {
        return Err(Failure::new(
            Reason::Busy,
            "No microphone input is available",
        ));
    }

    let request = request.clone();
    let started = Instant::now();
    let last_level = Mutex::new(None::<Duration>);
    let tap = RcBlock::new(move |buffer: *mut AnyObject, _when: *mut AnyObject| {
        /* SAFETY: the buffer is live for this call */
        let Some(buffer) = (unsafe { buffer.as_ref() }) else {
            return;
        };
        let _: () = unsafe { msg_send![&*request, appendAudioPCMBuffer: buffer] };
        let now = started.elapsed();
        let mut last = last_level
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());

        if last.is_some_and(|at| now.saturating_sub(at) < LEVEL_EVERY) {
            return;
        }

        *last = Some(now);

        if let Some(samples) = first_channel(buffer) {
            sink(Event::Level {
                level: level_of(samples),
            });
        }
    });

    /* SAFETY: bus, buffer size, format and tap block */
    let _: () = unsafe {
        msg_send![input, installTapOnBus: 0usize, bufferSize: 1024u32, format: &*format, block: &*tap]
    };
    Ok(())
}
