use objc2::msg_send;
use objc2::rc::Retained;
use objc2::runtime::AnyObject;

use crate::speech::event::Failure;
use crate::speech::locale::page_tag;
use crate::speech::objc::{class, text_of};
use crate::speech::recognition::on_device_recognizer;

/* on-device tags only; main thread */
pub fn on_device_languages() -> Result<Vec<String>, Failure> {
    let recognizers = class(c"SFSpeechRecognizer")?;
    /* SAFETY: class getter, then NSSet and NSArray reads */
    let all: Retained<AnyObject> = unsafe {
        let set: Retained<AnyObject> = msg_send![recognizers, supportedLocales];

        msg_send![&*set, allObjects]
    };
    /* SAFETY: all is a live NSArray */
    let count: usize = unsafe { msg_send![&*all, count] };
    let mut tags = Vec::new();

    for index in 0..count {
        /* SAFETY: index is below the count */
        let locale: Retained<AnyObject> = unsafe { msg_send![&*all, objectAtIndex: index] };
        let identifier: Retained<AnyObject> = unsafe { msg_send![&*locale, localeIdentifier] };
        let tag = page_tag(&text_of(&identifier));

        if on_device_recognizer(&locale, &tag).is_ok() {
            tags.push(tag);
        }
    }

    tags.sort();
    tags.dedup();
    Ok(tags)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::speech::locale::valid_tag;

    /* real Speech framework; no mic, no permission */
    #[test]
    fn this_mac_lists_its_on_device_languages_as_plain_tags() {
        let tags = on_device_languages();

        assert!(tags.is_ok(), "listing failed: {tags:?}");

        let tags = tags.unwrap_or_default();

        assert!(tags.iter().all(|tag| valid_tag(tag)), "{tags:?}");
        assert!(tags.windows(2).all(|pair| pair[0] < pair[1]));
        println!("on-device languages: {tags:?}");
    }
}
