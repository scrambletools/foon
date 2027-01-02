//! foon's updates from its GitHub releases, through scramble-ui's updater, as plaa's.

use scramble_ui::update::{App, Kind, MacFormat};

/// The public half of foon's update key, which signs each release's manifest.
const KEY: &str = "993072a574df51c06ca7ee5f25d109eab5dcf6a37ba3d42115e68f1d6770ff01";

/// The installs foon updates itself, the packages its releases carry (docs/RELEASING.md); the rest get a notice.
const INSTALLS: &[Kind] = &[
    Kind::WindowsMsi,
    Kind::MacDiskImage,
    Kind::Deb,
    Kind::Rpm,
    Kind::Pacman,
];

/// foon's Arch package builds from its release's PKGBUILD, as plaa's does.
const ARCH: &str = "mkdir -p foon-update && cd foon-update && curl -fLO 'https://github.com/scrambletools/foon/releases/latest/download/PKGBUILD' && makepkg -si";

pub const APP: App = App {
    name: "foon",
    repo: "scrambletools/foon",
    version: env!("CARGO_PKG_VERSION"),
    production: updates_itself(
        crate::paths::PRODUCTION,
        crate::paths::APP_STORE || cfg!(any(target_os = "android", target_os = "ios")),
    ),
    key: KEY,
    mac: MacFormat::DiskImage,
    installs: INSTALLS,
    arch: Some(ARCH),
};

const fn updates_itself(production: bool, app_store: bool) -> bool {
    production && !app_store
}

pub fn app() -> App {
    for_copy(APP, packaged())
}

/// The Microsoft Store updates its own copy, so foon's updater is off there.
fn for_copy(app: App, packaged: bool) -> App {
    App {
        production: app.production && !packaged,
        ..app
    }
}

pub fn run_helper() -> Option<i32> {
    let app = app();
    if !app.production {
        return None;
    }
    scramble_ui::update::run_helper(&app)
}

#[allow(unsafe_code)]
fn packaged() -> bool {
    #[cfg(windows)]
    {
        use windows_sys::Win32::Foundation::APPMODEL_ERROR_NO_PACKAGE;
        use windows_sys::Win32::Storage::Packaging::Appx::GetCurrentPackageFullName;
        let mut length = 0;
        // SAFETY: with no buffer it only writes the name's length.
        let found = unsafe { GetCurrentPackageFullName(&mut length, std::ptr::null_mut()) };
        found != APPMODEL_ERROR_NO_PACKAGE
    }
    #[cfg(not(windows))]
    false
}

#[cfg(test)]
mod tests {
    use scramble_ui::update::{Error, Install, Updater, check};

    use super::*;

    const RELEASED: App = App {
        production: true,
        ..APP
    };

    #[test]
    fn only_a_release_from_outside_the_store_updates_itself() {
        assert!(updates_itself(true, false));
        assert!(!updates_itself(true, true));
        assert!(!updates_itself(false, false));
    }

    #[test]
    fn this_build_offers_updates_only_if_it_may() {
        let offered = Updater::new(APP).shown();
        assert_eq!(
            offered,
            crate::paths::PRODUCTION && !crate::paths::APP_STORE
        );
    }

    #[test]
    fn the_store_copy_never_updates_itself() {
        let app = for_copy(RELEASED, true);
        assert!(!Updater::new(app).shown());
        assert_eq!(check(&app, &Install::Unknown), Err(Error::DevBuild));
    }

    #[test]
    fn other_copies_keep_the_updater() {
        assert!(!packaged());
        assert!(for_copy(RELEASED, false).production);
    }
}
