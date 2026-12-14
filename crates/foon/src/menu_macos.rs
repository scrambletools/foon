//! The Mac's menu bar menus, foon's own, Edit and Window, put up as AppKit finishes launching, so winit puts up none of its own.
#![allow(unsafe_code)]

use objc2::rc::{Allocated, Retained};
use objc2::runtime::{AnyObject, NSObject, Sel};
use objc2::{AllocAnyThread, class, define_class, msg_send, sel};
use objc2_foundation::NSString;

use crate::External;

/// NSEventModifierFlagOption.
const OPTION: usize = 1 << 19;
/// NSEventModifierFlagCommand.
const COMMAND: usize = 1 << 20;

define_class!(
    // SAFETY: NSObject has no subclassing requirements, and the class keeps nothing of its own.
    #[unsafe(super(NSObject))]
    #[name = "FoonMainMenu"]
    struct Target;

    impl Target {
        #[unsafe(method(willFinishLaunching:))]
        fn will_finish_launching(&self, _notification: &AnyObject) {
            // SAFETY: AppKit sends the notification on the main thread, with the application made.
            unsafe { self.put_up() };
        }

        #[unsafe(method(showSettings:))]
        fn show_settings(&self, _item: &AnyObject) {
            crate::post(External::Settings);
        }

        #[unsafe(method(quit:))]
        fn quit(&self, _item: &AnyObject) {
            crate::post(External::Terminate);
        }
    }
);

impl Target {
    /// Puts up the menus: foon's own, which macOS titles with the app's name, Edit and Window.
    unsafe fn put_up(&self) {
        // SAFETY: the caller is on the main thread; the application keeps the menus, the menus their items.
        unsafe {
            let app: Retained<AnyObject> = msg_send![class!(NSApplication), sharedApplication];
            let bar = menu("");

            let own = menu("foon");
            item(
                &own,
                &crate::fl!("menu-about"),
                sel!(orderFrontStandardAboutPanel:),
                None,
                "",
            );
            separator(&own);
            let settings = item(
                &own,
                &crate::fl!("menu-settings"),
                sel!(showSettings:),
                Some(self),
                ",",
            );
            keys(&settings, COMMAND);
            separator(&own);
            let services = menu(&crate::fl!("menu-services"));
            holding(&own, &crate::fl!("menu-services"), &services);
            let _: () = msg_send![&*app, setServicesMenu: &*services];
            separator(&own);
            item(&own, &crate::fl!("menu-hide"), sel!(hide:), None, "h");
            let others = item(
                &own,
                &crate::fl!("menu-hide-others"),
                sel!(hideOtherApplications:),
                None,
                "h",
            );
            keys(&others, COMMAND | OPTION);
            item(
                &own,
                &crate::fl!("menu-show-all"),
                sel!(unhideAllApplications:),
                None,
                "",
            );
            separator(&own);
            item(&own, &crate::fl!("tray-quit"), sel!(quit:), Some(self), "q");
            holding(&bar, "foon", &own);

            // The view takes these as the keys they'd be without a menu, so the field with the focus acts on them.
            let edit = menu(&crate::fl!("menu-edit"));
            item(&edit, &crate::fl!("menu-cut"), sel!(cut:), None, "x");
            item(&edit, &crate::fl!("menu-copy"), sel!(copy:), None, "c");
            item(&edit, &crate::fl!("menu-paste"), sel!(paste:), None, "v");
            item(
                &edit,
                &crate::fl!("menu-select-all"),
                sel!(selectAll:),
                None,
                "a",
            );
            holding(&bar, &crate::fl!("menu-edit"), &edit);

            let window = menu(&crate::fl!("menu-window"));
            item(
                &window,
                &crate::fl!("common-close"),
                sel!(performClose:),
                None,
                "w",
            );
            item(
                &window,
                &crate::fl!("menu-minimize"),
                sel!(performMiniaturize:),
                None,
                "m",
            );
            item(
                &window,
                &crate::fl!("menu-zoom"),
                sel!(performZoom:),
                None,
                "",
            );
            separator(&window);
            item(
                &window,
                &crate::fl!("menu-front"),
                sel!(arrangeInFront:),
                None,
                "",
            );
            holding(&bar, &crate::fl!("menu-window"), &window);
            let _: () = msg_send![&*app, setWindowsMenu: &*window];

            let _: () = msg_send![&*app, setMainMenu: &*bar];
        }
    }
}

/// A menu titled `title`.
unsafe fn menu(title: &str) -> Retained<AnyObject> {
    let title = NSString::from_str(title);
    // SAFETY: the caller is on the main thread.
    unsafe {
        let menu: Allocated<AnyObject> = msg_send![class!(NSMenu), alloc];
        msg_send![menu, initWithTitle: &*title]
    }
}

/// Adds an item to `menu` that sends `action` to `target`, or to the window or view with the focus where it's none, as Command and `key` do.
unsafe fn item(
    menu: &AnyObject,
    title: &str,
    action: Sel,
    target: Option<&Target>,
    key: &str,
) -> Retained<AnyObject> {
    let title = NSString::from_str(title);
    let key = NSString::from_str(key);
    // SAFETY: the caller is on the main thread, and the target lives as long as the app.
    unsafe {
        let item: Allocated<AnyObject> = msg_send![class!(NSMenuItem), alloc];
        let item: Retained<AnyObject> = msg_send![
            item,
            initWithTitle: &*title,
            action: action,
            keyEquivalent: &*key
        ];
        if let Some(target) = target {
            let _: () = msg_send![&*item, setTarget: target];
        }
        let _: () = msg_send![menu, addItem: &*item];
        item
    }
}

/// Has `item`'s key take `modifiers` as well.
unsafe fn keys(item: &AnyObject, modifiers: usize) {
    // SAFETY: the caller is on the main thread.
    unsafe {
        let _: () = msg_send![item, setKeyEquivalentModifierMask: modifiers];
    }
}

/// Adds an item to `menu` that opens `submenu`.
unsafe fn holding(menu: &AnyObject, title: &str, submenu: &AnyObject) {
    let title = NSString::from_str(title);
    // SAFETY: the caller is on the main thread.
    unsafe {
        let item: Retained<AnyObject> = msg_send![class!(NSMenuItem), new];
        let _: () = msg_send![&*item, setTitle: &*title];
        let _: () = msg_send![&*item, setSubmenu: submenu];
        let _: () = msg_send![menu, addItem: &*item];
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

/// Puts the menus up as AppKit finishes launching; call it before the event loop starts.
pub fn install() {
    let target: Retained<Target> = {
        let this = Target::alloc().set_ivars(());
        // SAFETY: NSObject's init on the target just allocated.
        unsafe { msg_send![super(this), init] }
    };
    let name = NSString::from_str("NSApplicationWillFinishLaunchingNotification");
    // SAFETY: the center calls the selector, which takes the notification, on the target, kept for the app's life below.
    unsafe {
        let center: Retained<AnyObject> = msg_send![class!(NSNotificationCenter), defaultCenter];
        let _: () = msg_send![
            &*center,
            addObserver: &*target,
            selector: sel!(willFinishLaunching:),
            name: &*name,
            object: std::ptr::null::<AnyObject>()
        ];
    }
    // The menu items hold the target weakly, so it lives as long as the app.
    std::mem::forget(target);
}
