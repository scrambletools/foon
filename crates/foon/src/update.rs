//! foon's updates from its GitHub releases, through scramble-ui's updater, as plaa's.

use scramble_ui::update::{App, Kind, MacFormat};

/// The public half of foon's update key, which signs each release's manifest.
const KEY: &str = "993072a574df51c06ca7ee5f25d109eab5dcf6a37ba3d42115e68f1d6770ff01";

/// The installs foon updates itself, the packages its releases carry (docs/RELEASING.md); the rest get a notice.
const INSTALLS: &[Kind] = &[Kind::WindowsMsi, Kind::MacDiskImage, Kind::Deb, Kind::Rpm];

/// foon's Arch package builds from its release's PKGBUILD, as plaa's does.
const ARCH: &str = "mkdir -p foon-update && cd foon-update && curl -fLO 'https://github.com/scrambletools/foon/releases/latest/download/PKGBUILD' && makepkg -si";

pub const APP: App = App {
    name: "foon",
    repo: "scrambletools/foon",
    version: env!("CARGO_PKG_VERSION"),
    production: crate::paths::PRODUCTION && !crate::paths::APP_STORE,
    key: KEY,
    mac: MacFormat::DiskImage,
    installs: INSTALLS,
    arch: Some(ARCH),
};
