//! Rings a phone while foon is closed or behind other apps: Google's push service wakes it, and Android's own notification rings, or Apple's does, and the iPhone's call screen rings.

#[cfg(target_os = "android")]
#[path = "waking_android.rs"]
mod platform;
#[cfg(target_os = "ios")]
#[path = "waking_ios.rs"]
mod platform;
#[cfg(not(any(target_os = "android", target_os = "ios")))]
mod platform {
    use std::io;
    use std::sync::Arc;

    use internet_calling::{InternetCalling, Settings, Snapshot};

    pub const POSSIBLE: bool = false;

    pub fn adopt(settings: Settings) -> io::Result<Arc<InternetCalling>> {
        internet_calling::start(settings, || crate::post(crate::External::Internet)).map(Arc::new)
    }

    pub fn release() {}

    pub fn waker(_snapshot: &Snapshot) -> Option<String> {
        None
    }

    pub fn register(_key: &str) {}

    pub fn forget() {}

    pub fn rings_here() -> bool {
        true
    }

    pub fn accepted() -> bool {
        false
    }

    pub fn rang_for_nothing() -> bool {
        false
    }

    pub fn behind_lock() {}

    pub fn muted(_muted: bool) {}
}

pub(crate) use platform::*;
