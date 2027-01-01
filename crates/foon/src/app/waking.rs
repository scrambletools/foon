//! Rings a phone while foon is closed or behind other apps: Google's push service wakes it, and Android's own notification rings.

#[cfg(target_os = "android")]
#[path = "waking_android.rs"]
mod platform;
#[cfg(not(target_os = "android"))]
mod platform {
    use std::io;
    use std::sync::Arc;

    use internet_calling::{InternetCalling, Settings};

    pub const POSSIBLE: bool = false;

    pub fn adopt(settings: Settings) -> io::Result<Arc<InternetCalling>> {
        internet_calling::start(settings, || crate::post(crate::External::Internet)).map(Arc::new)
    }

    pub fn release() {}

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
}

pub(crate) use platform::*;
