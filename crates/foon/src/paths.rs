//! Where foon keeps its settings and instance socket, and where plaa keeps its settings.

use std::env;
use std::path::PathBuf;

/// Set for packages; a development build keeps its own files and bus name.
pub const PRODUCTION: bool = option_env!("FOON_PRODUCTION").is_some();

/// Set for the Mac App Store's version, which runs in App Sandbox.
pub const APP_STORE: bool = option_env!("FOON_APP_STORE").is_some();

/// Windows has no AVB, App Sandbox blocks the BPF devices it needs on a Mac, and a phone has no port for it.
pub const AVB: bool = !cfg!(any(windows, target_os = "android", target_os = "ios")) && !APP_STORE;

const APP_DIR: &str = if PRODUCTION { "foon" } else { "foon-dev" };
const PLAA_DIR: &str = if PRODUCTION { "plaa" } else { "plaa-dev" };

#[cfg(not(windows))]
fn home() -> Option<PathBuf> {
    env::var_os("HOME").map(PathBuf::from)
}

#[cfg(not(any(windows, target_vendor = "apple")))]
fn config_home() -> Option<PathBuf> {
    env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .or_else(|| home().map(|home| home.join(".config")))
}

fn settings_of(app: &str) -> Option<PathBuf> {
    #[cfg(not(any(windows, target_vendor = "apple")))]
    {
        config_home().map(|dir| dir.join(format!("{app}.toml")))
    }
    #[cfg(target_vendor = "apple")]
    {
        home().map(|home| {
            home.join("Library/Application Support")
                .join(app)
                .join(format!("{app}.toml"))
        })
    }
    #[cfg(windows)]
    {
        env::var_os("APPDATA")
            .map(PathBuf::from)
            .filter(|path| path.is_absolute())
            .map(|dir| dir.join(app).join(format!("{app}.toml")))
    }
}

pub fn config_file() -> Option<PathBuf> {
    settings_of(APP_DIR)
}

pub fn plaa_config_file() -> Option<PathBuf> {
    settings_of(PLAA_DIR)
}

/// Where foon keeps what it downloads, as Cisco's OpenH264: under `$XDG_DATA_HOME`, Application Support on Apple's systems, or `%LOCALAPPDATA%` on Windows.
pub fn data_dir() -> Option<PathBuf> {
    #[cfg(not(any(windows, target_vendor = "apple")))]
    {
        env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .filter(|path| path.is_absolute())
            .or_else(|| home().map(|home| home.join(".local/share")))
            .map(|dir| dir.join(APP_DIR))
    }
    #[cfg(target_vendor = "apple")]
    {
        home().map(|home| home.join("Library/Application Support").join(APP_DIR))
    }
    #[cfg(windows)]
    {
        env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .filter(|path| path.is_absolute())
            .map(|dir| dir.join(APP_DIR))
    }
}

/// The file a Mac keeps the latency each camera's call pictures were last timed at in.
#[cfg(target_os = "macos")]
pub fn picture_latencies() -> Option<PathBuf> {
    data_dir().map(|dir| dir.join("picture-latencies.toml"))
}

/// The file internet calls keep their mailbox's key and their links' secrets in, beside the settings.
pub fn internet_store() -> Option<PathBuf> {
    config_file().map(|file| file.with_file_name(format!("{APP_DIR}-links.json")))
}

/// `$XDG_RUNTIME_DIR/foon`, or under `$TMPDIR` on a Mac, which has no runtime folder.
#[cfg(unix)]
pub fn runtime_dir() -> Option<PathBuf> {
    env::var_os("XDG_RUNTIME_DIR")
        .or_else(|| {
            cfg!(target_os = "macos")
                .then(|| env::var_os("TMPDIR"))
                .flatten()
        })
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .map(|dir| dir.join(APP_DIR))
}
