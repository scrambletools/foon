//! What this build of foon is, and the files of its own it keeps.

use std::path::PathBuf;

use scramble_system::App;

/// Set for packages; a development build keeps its own files and bus name.
pub const PRODUCTION: bool = option_env!("FOON_PRODUCTION").is_some();

/// Set for the Mac App Store's version, which runs in App Sandbox.
pub const APP_STORE: bool = option_env!("FOON_APP_STORE").is_some();

/// Windows has no AVB, and App Sandbox blocks the BPF devices it needs on a Mac.
pub const AVB: bool = !cfg!(windows) && !APP_STORE;

pub const APP: App = App::new("foon", PRODUCTION);
pub const PLAA: App = App::new("plaa", PRODUCTION);

/// The file a Mac keeps the latency each camera's call pictures were last timed at in.
#[cfg(target_os = "macos")]
pub fn picture_latencies() -> Option<PathBuf> {
    APP.local_data_dir()
        .map(|dir| dir.join("picture-latencies.toml"))
}

/// The file internet calls keep their mailbox's key and their links' secrets in, beside the settings.
pub fn internet_store() -> Option<PathBuf> {
    APP.config_file()
        .map(|file| file.with_file_name(format!("{}-links.json", APP.folder())))
}
