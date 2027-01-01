//! What AVB calls go through, which foon runs without: packages on Linux, a helper on a Mac for the App Store's version.

#[cfg(target_os = "linux")]
pub use linux::{changes, missing};

#[cfg(target_os = "linux")]
mod linux {
    use std::path::{Path, PathBuf};
    use std::time::Duration;

    use iced::futures::{Stream, channel::mpsc};

    const LOOK: Duration = Duration::from_secs(3);
    const SETTLE_LOOKS: usize = 10;

    /// The names of the packages that are not installed.
    pub fn missing() -> Vec<&'static str> {
        let program = std::env::current_exe().unwrap_or_default();
        let beside = program.ancestors().skip(1).take(2);
        let packaged = ["/usr/lib/avb-endpointd", "/usr/libexec/avb-endpointd"].map(Path::new);
        let clocks = ["/usr/local/sbin", "/usr/local/bin", "/usr/sbin", "/usr/bin"];
        missing_from(
            &beside
                .chain(packaged)
                .map(Path::to_owned)
                .collect::<Vec<_>>(),
            &clocks.map(PathBuf::from),
        )
    }

    fn missing_from(helpers: &[PathBuf], clocks: &[PathBuf]) -> Vec<&'static str> {
        let has = |folders: &[PathBuf], file| folders.iter().any(|at| at.join(file).exists());
        let mut missing = Vec::new();
        if !has(helpers, avb_media::HELPER) {
            missing.push("avb-endpointd");
        }
        if !has(clocks, "gptpd") {
            missing.push("gptpd");
        }
        missing
    }

    /// Says so each time a package comes or goes, until none is missing and the helper may open sockets.
    pub fn changes() -> impl Stream<Item = ()> {
        let (sender, receiver) = mpsc::unbounded();
        let _ = std::thread::Builder::new()
            .name("foon-avb-helpers".into())
            .spawn(move || {
                let mut last = missing();
                while !sender.is_closed() {
                    std::thread::sleep(LOOK);
                    let now = missing();
                    if now.is_empty() {
                        for _ in 0..SETTLE_LOOKS {
                            if avb_media::check_access().is_ok() {
                                break;
                            }
                            std::thread::sleep(LOOK);
                        }
                    }
                    if now != last && sender.unbounded_send(()).is_err() {
                        return;
                    }
                    last = now;
                }
            });
        receiver
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn names_what_is_not_installed() {
            let helpers = tempfile::tempdir().unwrap();
            let clocks = tempfile::tempdir().unwrap();
            let look = || missing_from(&[helpers.path().into()], &[clocks.path().into()]);
            assert_eq!(look(), ["avb-endpointd", "gptpd"]);
            std::fs::write(clocks.path().join("gptpd"), "").unwrap();
            assert_eq!(look(), ["avb-endpointd"]);
            std::fs::write(helpers.path().join(avb_media::HELPER), "").unwrap();
            assert!(look().is_empty());
            std::fs::remove_file(clocks.path().join("gptpd")).unwrap();
            assert_eq!(look(), ["gptpd"]);
        }
    }
}

#[cfg(all(target_os = "macos", feature = "app-store"))]
pub use mac::{about, changes, missing};

#[cfg(all(target_os = "macos", feature = "app-store"))]
#[allow(unsafe_code)]
mod mac {
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::Duration;

    use iced::futures::{Stream, channel::mpsc};
    use objc2::rc::Retained;
    use objc2::runtime::AnyObject;
    use objc2::{class, msg_send};
    use objc2_foundation::NSString;

    const LOOK: Duration = Duration::from_secs(3);
    const ABOUT: &str = "https://foon.run/support.html#avb-helper";

    static FOUND: AtomicBool = AtomicBool::new(false);

    pub fn missing() -> Vec<&'static str> {
        if FOUND.load(Ordering::Relaxed) {
            Vec::new()
        } else {
            vec!["AVB Helper"]
        }
    }

    /// Shows the helper's page in the browser.
    pub fn about() {
        // SAFETY: Both are AppKit's and Foundation's public methods, called with the types they take.
        unsafe {
            let page: Option<Retained<AnyObject>> =
                msg_send![class!(NSURL), URLWithString: &*NSString::from_str(ABOUT)];
            let workspace: Retained<AnyObject> = msg_send![class!(NSWorkspace), sharedWorkspace];
            if let Some(page) = page {
                let _: bool = msg_send![&*workspace, openURL: &*page];
            }
        }
    }

    /// Says so each time the helper comes or goes.
    pub fn changes() -> impl Stream<Item = ()> {
        let (sender, receiver) = mpsc::unbounded();
        let _ = std::thread::Builder::new()
            .name("foon-avb-helper".into())
            .spawn(move || {
                while !sender.is_closed() {
                    let found = avb_media::helper::find().is_ok();
                    if FOUND.swap(found, Ordering::Relaxed) != found
                        && sender.unbounded_send(()).is_err()
                    {
                        return;
                    }
                    std::thread::sleep(LOOK);
                }
            });
        receiver
    }
}

#[cfg(not(any(target_os = "linux", all(target_os = "macos", feature = "app-store"))))]
pub fn missing() -> Vec<&'static str> {
    Vec::new()
}

#[cfg(not(any(target_os = "linux", all(target_os = "macos", feature = "app-store"))))]
pub fn changes() -> impl iced::futures::Stream<Item = ()> {
    iced::futures::stream::pending()
}

#[cfg(not(all(target_os = "macos", feature = "app-store")))]
pub fn about() {}
