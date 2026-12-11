//! The menu bar item, made and changed on the main thread as foon's updates run.
#![allow(unsafe_code)]

use std::sync::{Mutex, PoisonError};

use avb_media::EntityId;
use objc2::rc::{Allocated, Retained};
use objc2::runtime::{AnyObject, NSObject};
use objc2::{AllocAnyThread, MainThreadMarker, class, define_class, msg_send, sel};
use objc2_foundation::NSString;

use super::{Asked, Menu};
use crate::External;

/// The computers in the menu, each at its item's tag less one.
static COMPUTERS: Mutex<Vec<EntityId>> = Mutex::new(Vec::new());

const OPEN: isize = -1;
const QUIT: isize = -2;

/// NSVariableStatusItemLength: as wide as the item's picture.
const VARIABLE_LENGTH: f64 = -1.0;

define_class!(
    // SAFETY: NSObject has no subclassing requirements, and the class keeps nothing of its own.
    #[unsafe(super(NSObject))]
    #[name = "FoonMenuTarget"]
    struct Target;

    impl Target {
        #[unsafe(method(pick:))]
        fn pick(&self, item: &AnyObject) {
            // SAFETY: the sender is the NSMenuItem chosen.
            let tag: isize = unsafe { msg_send![item, tag] };
            let asked = match tag {
                OPEN => Asked::Open,
                QUIT => Asked::Quit,
                tag => {
                    let computers = COMPUTERS.lock().unwrap_or_else(PoisonError::into_inner);
                    let Some(entity) = usize::try_from(tag - 1)
                        .ok()
                        .and_then(|index| computers.get(index))
                    else {
                        return;
                    };
                    Asked::Call(*entity)
                }
            };
            crate::post(External::Tray(asked));
        }
    }
);

pub struct Shown {
    item: Retained<AnyObject>,
    target: Retained<Target>,
}

impl Shown {
    pub fn start(menu: &Menu) -> Option<Self> {
        MainThreadMarker::new()?;
        let target: Retained<Target> = {
            let this = Target::alloc().set_ivars(());
            // SAFETY: NSObject's init on the target just allocated.
            unsafe { msg_send![super(this), init] }
        };
        let picture = NSString::from_str("phone.fill");
        let name = NSString::from_str(&crate::fl!("app-name"));
        // SAFETY: on the main thread, as checked, with the item kept by the status bar until removed.
        let item = unsafe {
            let bar: Retained<AnyObject> = msg_send![class!(NSStatusBar), systemStatusBar];
            let item: Option<Retained<AnyObject>> =
                msg_send![&*bar, statusItemWithLength: VARIABLE_LENGTH];
            let item = item?;
            let button: Option<Retained<AnyObject>> = msg_send![&*item, button];
            if let Some(button) = button {
                let image: Option<Retained<AnyObject>> = msg_send![
                    class!(NSImage),
                    imageWithSystemSymbolName: &*picture,
                    accessibilityDescription: &*name
                ];
                match image {
                    Some(image) => {
                        let _: () = msg_send![&*image, setTemplate: true];
                        let _: () = msg_send![&*button, setImage: &*image];
                    }
                    None => {
                        let _: () = msg_send![&*button, setTitle: &*name];
                    }
                }
            }
            item
        };
        let shown = Self { item, target };
        shown.show(menu);
        Some(shown)
    }

    pub fn show(&self, menu: &Menu) {
        if MainThreadMarker::new().is_none() {
            return;
        }
        *COMPUTERS.lock().unwrap_or_else(PoisonError::into_inner) =
            menu.computers.iter().map(|(entity, _)| *entity).collect();
        // SAFETY: on the main thread, as checked; the item keeps the menu, and the menu its items.
        unsafe {
            let shown: Retained<AnyObject> = msg_send![class!(NSMenu), new];
            let _: () = msg_send![&*shown, setAutoenablesItems: false];
            self.add(&shown, &crate::fl!("tray-open"), OPEN, true);
            if !menu.computers.is_empty() {
                separator(&shown);
                for (tag, (_, name)) in (1..).zip(&menu.computers) {
                    let title = crate::fl!("tray-call", name = name.clone());
                    self.add(&shown, &title, tag, menu.free);
                }
            }
            separator(&shown);
            self.add(&shown, &crate::fl!("tray-quit"), QUIT, true);
            let _: () = msg_send![&*self.item, setMenu: &*shown];
        }
    }

    /// Adds an item to `menu` that tells `pick:` its `tag`.
    unsafe fn add(&self, menu: &AnyObject, title: &str, tag: isize, enabled: bool) {
        let title = NSString::from_str(title);
        let key = NSString::from_str("");
        // SAFETY: the caller is on the main thread, and `Shown` keeps the target the item holds weakly.
        unsafe {
            let item: Allocated<AnyObject> = msg_send![class!(NSMenuItem), alloc];
            let item: Retained<AnyObject> = msg_send![
                item,
                initWithTitle: &*title,
                action: sel!(pick:),
                keyEquivalent: &*key
            ];
            let _: () = msg_send![&*item, setTarget: &*self.target];
            let _: () = msg_send![&*item, setTag: tag];
            let _: () = msg_send![&*item, setEnabled: enabled];
            let _: () = msg_send![menu, addItem: &*item];
        }
    }
}

/// Adds a line between items to `menu`.
unsafe fn separator(menu: &AnyObject) {
    // SAFETY: the caller is on the main thread.
    unsafe {
        let line: Retained<AnyObject> = msg_send![class!(NSMenuItem), separatorItem];
        let _: () = msg_send![menu, addItem: &*line];
    }
}

impl Drop for Shown {
    fn drop(&mut self) {
        // SAFETY: the item came from the system status bar, and foon's updates run on the main thread.
        unsafe {
            let bar: Retained<AnyObject> = msg_send![class!(NSStatusBar), systemStatusBar];
            let _: () = msg_send![&*bar, removeStatusItem: &*self.item];
        }
    }
}
