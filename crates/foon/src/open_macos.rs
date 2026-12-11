//! The "reopen" Apple event, as foon running is opened again from the Dock or Finder, installed before AppKit's first event.
#![allow(unsafe_code)]

use std::sync::{Mutex, PoisonError};

use objc2::rc::Retained;
use objc2::runtime::{AnyObject, NSObject};
use objc2::{AllocAnyThread, class, define_class, msg_send, sel};
use objc2_foundation::NSString;

/// A four character code, as Apple events name their classes.
const fn code(text: &[u8; 4]) -> u32 {
    u32::from_be_bytes(*text)
}

const CORE_EVENT_CLASS: u32 = code(b"aevt");
const REOPEN: u32 = code(b"rapp");

type ReopenHandler = Box<dyn Fn() + Send>;
static REOPEN_HANDLER: Mutex<Option<ReopenHandler>> = Mutex::new(None);

define_class!(
    // SAFETY: NSObject has no subclassing requirements, and the class
    // keeps nothing of its own.
    #[unsafe(super(NSObject))]
    #[name = "FoonReopen"]
    struct Receiver;

    impl Receiver {
        #[unsafe(method(willFinishLaunching:))]
        fn will_finish_launching(&self, _notification: &AnyObject) {
            // SAFETY: the manager keeps the receiver, which lives as long
            // as the app, and calls the selector it names, which takes
            // the event and its reply.
            unsafe {
                let manager: Retained<AnyObject> =
                    msg_send![class!(NSAppleEventManager), sharedAppleEventManager];
                let _: () = msg_send![
                    &*manager,
                    setEventHandler: self,
                    andSelector: sel!(reopen:withReply:),
                    forEventClass: CORE_EVENT_CLASS,
                    andEventID: REOPEN
                ];
            }
        }

        #[unsafe(method(reopen:withReply:))]
        fn reopen(&self, _event: &AnyObject, _reply: &AnyObject) {
            if let Some(handler) = &*REOPEN_HANDLER.lock().unwrap_or_else(PoisonError::into_inner) {
                handler();
            }
        }
    }
);

/// Tells `reopen` as foon running is opened again; call it before the event loop starts.
pub fn install(reopen: impl Fn() + Send + 'static) {
    *REOPEN_HANDLER
        .lock()
        .unwrap_or_else(PoisonError::into_inner) = Some(Box::new(reopen));
    let receiver: Retained<Receiver> = {
        let this = Receiver::alloc().set_ivars(());
        // SAFETY: NSObject's init on the receiver just allocated.
        unsafe { msg_send![super(this), init] }
    };
    let name = NSString::from_str("NSApplicationWillFinishLaunchingNotification");
    // SAFETY: the center calls the selector, which takes the
    // notification, on the receiver, kept for the app's life below.
    unsafe {
        let center: Retained<AnyObject> = msg_send![class!(NSNotificationCenter), defaultCenter];
        let _: () = msg_send![
            &*center,
            addObserver: &*receiver,
            selector: sel!(willFinishLaunching:),
            name: &*name,
            object: std::ptr::null::<AnyObject>()
        ];
    }
    std::mem::forget(receiver);
}
