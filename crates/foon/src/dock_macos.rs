//! Takes foon out of the Dock and the app switcher while only its menu bar item shows, and puts it back for a window.
#![allow(unsafe_code)]

use objc2::rc::Retained;
use objc2::runtime::{AnyObject, Bool};
use objc2::{MainThreadMarker, class, msg_send};

/// NSApplicationActivationPolicyRegular.
const REGULAR: isize = 0;
/// NSApplicationActivationPolicyAccessory.
const ACCESSORY: isize = 1;

/// Shows foon in the Dock, or hides it and hands the focus to the app used before it.
pub fn show(shown: bool) {
    if MainThreadMarker::new().is_none() {
        return;
    }
    let none = std::ptr::null::<AnyObject>();
    // SAFETY: on the main thread, as checked, with the application made by the event loop.
    unsafe {
        let app: Retained<AnyObject> = msg_send![class!(NSApplication), sharedApplication];
        if shown {
            let _: Bool = msg_send![&*app, setActivationPolicy: REGULAR];
            // Should macOS refuse the focus, a ringing call's window still shows.
            let _: () = msg_send![&*app, unhideWithoutActivation];
            let _: () = msg_send![&*app, activateIgnoringOtherApps: true];
        } else {
            let active: bool = msg_send![&*app, isActive];
            if active {
                let _: () = msg_send![&*app, hide: none];
            }
            let _: Bool = msg_send![&*app, setActivationPolicy: ACCESSORY];
        }
    }
}
