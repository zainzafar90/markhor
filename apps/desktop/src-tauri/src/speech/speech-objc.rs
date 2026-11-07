use std::ffi::CStr;

use objc2::runtime::{AnyClass, AnyObject};
use objc2_foundation::{NSBundle, NSString};

use crate::speech::event::{Failure, Reason};

/* SAFETY: empty block only links a framework */
#[link(name = "Speech", kind = "framework")]
unsafe extern "C" {}
/* SAFETY: empty block only links a framework */
#[link(name = "AVFAudio", kind = "framework")]
unsafe extern "C" {}
/* SAFETY: empty block only links a framework */
#[link(name = "AVFoundation", kind = "framework")]
unsafe extern "C" {}

/* looked up by name; no framework crate */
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

/* unbundled runs prompt as the terminal; killed */
pub fn is_bundled() -> bool {
    NSBundle::mainBundle()
        .bundlePath()
        .to_string()
        .ends_with(".app")
}

/* the system kills a prompt without usage text */
pub fn has_usage_text(key: &str) -> bool {
    NSBundle::mainBundle()
        .objectForInfoDictionaryKey(&NSString::from_str(key))
        .is_some()
}
