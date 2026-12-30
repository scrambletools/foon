//! The packages AVB calls go through on Linux, which foon runs without.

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

#[cfg(not(target_os = "linux"))]
pub fn missing() -> Vec<&'static str> {
    Vec::new()
}

#[cfg(not(target_os = "linux"))]
pub fn changes() -> impl iced::futures::Stream<Item = ()> {
    iced::futures::stream::pending()
}
