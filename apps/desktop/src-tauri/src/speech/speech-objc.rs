use std::ffi::CStr;

use objc2::runtime::{AnyClass, AnyObject};
use objc2_foundation::{NSBundle, NSString};

use crate::speech::event::{Failure, Reason};

#[link(name = "Speech", kind = "framework")]
unsafe extern "C" {}
#[link(name = "AVFAudio", kind = "framework")]
unsafe extern "C" {}
#[link(name = "AVFoundation", kind = "framework")]
unsafe extern "C" {}

/* looked up by name so no framework crate is needed */
pub fn class(name: &'static CStr) -> Result<&'static AnyClass, Failure> {
    AnyClass::get(name).ok_or_else(|| {
        Failure::new(
            Reason::Unavailable,
            format!("{} is missing on this Mac", name.to_string_lossy()),
        )
    })
}

/* empty when the object is not a string */
pub fn text_of(object: &AnyObject) -> String {
    object
        .downcast_ref::<NSString>()
        .map(ToString::to_string)
        .unwrap_or_default()
}

/* an unbundled binary is asked for as its terminal, and killed */
pub fn is_bundled() -> bool {
    NSBundle::mainBundle()
        .bundlePath()
        .to_string()
        .ends_with(".app")
}

/* the system kills the app on a prompt without its usage text */
pub fn has_usage_text(key: &str) -> bool {
    NSBundle::mainBundle()
        .objectForInfoDictionaryKey(&NSString::from_str(key))
        .is_some()
}
