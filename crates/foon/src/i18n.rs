//! The interface's text in the user's language, from `i18n/<language>/foon.ftl`.

use std::sync::LazyLock;

use rust_embed::RustEmbed;
use scramble_system::words::{self, Words};

#[derive(RustEmbed)]
#[folder = "../../i18n/"]
struct Localizations;

pub static LOADER: LazyLock<Words> = LazyLock::new(|| {
    let words = Words::new(&Localizations, "foon", "en");
    // Tests read English.
    let wanted = if cfg!(test) {
        Vec::new()
    } else {
        words::wanted("FOON_LANG", None)
    };
    let language = words.show(&wanted);
    scramble_ui::dir::set_right_to_left(language.right_to_left);
    scramble_ui::update::set_language(&language.tag);
    words
});

/// Names scramble-ui's own buttons in the interface's language.
pub fn label_components() {
    scramble_ui::labels::set(scramble_ui::labels::Labels {
        close: crate::fl!("common-close"),
        more: crate::fl!("common-more"),
        keep_toolbar_shown: crate::fl!("overlay-keep-shown"),
        auto_hide_toolbar: crate::fl!("overlay-auto-hide"),
    });
}

/// `fl!("key")` or `fl!("key", name = value)`, checked against the English file at compile time.
#[macro_export]
macro_rules! fl {
    ($key:literal) => {{
        i18n_embed_fl::fl!($crate::i18n::LOADER, $key)
    }};
    ($key:literal, $($args:tt)*) => {{
        i18n_embed_fl::fl!($crate::i18n::LOADER, $key, $($args)*)
    }};
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_translations_fit() {
        assert_eq!(crate::fl!("app-name"), "foon");
        assert_eq!(LOADER.problems(), Vec::<String>::new());
    }

    #[test]
    fn every_language_says_its_own_name() {
        let english = LOADER.get("language-name");
        let languages = LOADER.languages();
        assert_eq!(languages.len(), 38);
        for (tag, name) in languages {
            assert_eq!(name == english, tag == "en", "{tag}: `language-name`");
        }
    }
}
