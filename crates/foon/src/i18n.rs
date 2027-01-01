//! The interface's text in the user's language, from `i18n/<language>/foon.ftl`.

use std::collections::BTreeSet;
use std::sync::{LazyLock, Mutex, PoisonError};

use i18n_embed::fluent::{FluentLanguageLoader, fluent_language_loader};
use i18n_embed::unic_langid::LanguageIdentifier;
use i18n_embed::{DesktopLanguageRequester, LanguageLoader};
use rust_embed::RustEmbed;

#[derive(RustEmbed)]
#[folder = "../../i18n/"]
struct Localizations;

pub static LOADER: LazyLock<FluentLanguageLoader> = LazyLock::new(|| {
    let loader = fluent_language_loader!();
    let _ = i18n_embed::select(&loader, &Localizations, &requested_languages());
    // Direction marks keep a Latin name's order inside right to left text.
    let right_to_left = reads_right_to_left(&loader.current_language());
    loader.set_use_isolating(right_to_left);
    scramble_ui::dir::set_right_to_left(right_to_left);
    scramble_ui::update::set_language(&loader.current_language().to_string());
    loader
});

/// `character_direction` takes Malay for its Arabic script.
fn reads_right_to_left(language: &LanguageIdentifier) -> bool {
    matches!(language.language.as_str(), "ar" | "fa" | "he" | "ur")
}

/// `FOON_LANG` first, for trying translations, then the system's languages.
fn requested_languages() -> Vec<LanguageIdentifier> {
    if cfg!(test) {
        return vec!["en".parse().expect("a language tag")];
    }
    let mut languages: Vec<LanguageIdentifier> = std::env::var("FOON_LANG")
        .ok()
        .and_then(|tag| tag.parse().ok())
        .into_iter()
        .collect();
    languages.extend(DesktopLanguageRequester::requested_languages());
    with_aliases(languages)
}

/// Each language followed by the one foon's text is under, where they differ, as Norwegian (`no`) by Bokmål (`nb`).
fn with_aliases(languages: Vec<LanguageIdentifier>) -> Vec<LanguageIdentifier> {
    let mut out = Vec::with_capacity(languages.len());
    for language in languages {
        let alias = (language.language.as_str() == "no").then(|| {
            let mut bokmal = language.clone();
            bokmal.language = "nb".parse().expect("a language subtag");
            bokmal
        });
        out.push(language);
        out.extend(alias);
    }
    out
}

/// Names scramble-ui's own buttons in the interface's language.
pub fn label_components() {
    scramble_ui::labels::set(scramble_ui::labels::Labels {
        close: crate::fl!("common-close"),
        more: crate::fl!("common-more"),
        keep_toolbar_shown: crate::fl!("overlay-keep-shown"),
        auto_hide_toolbar: crate::fl!("overlay-auto-hide"),
    });
}

/// Text that must outlive the view showing it, such as a tab's name iced borrows; each distinct text is kept once while foon runs.
pub fn lasting(text: String) -> &'static str {
    static KEPT: Mutex<BTreeSet<&'static str>> = Mutex::new(BTreeSet::new());
    let mut kept = KEPT.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(found) = kept.get(text.as_str()) {
        return found;
    }
    let text: &'static str = Box::leak(text.into_boxed_str());
    kept.insert(text);
    text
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
    use std::collections::{BTreeMap, BTreeSet};
    use std::path::{Path, PathBuf};

    use super::*;

    #[test]
    fn english_loads() {
        assert_eq!(crate::fl!("app-name"), "foon");
    }

    #[test]
    fn norwegian_asks_for_bokmal() {
        let asked: Vec<LanguageIdentifier> = vec!["no-NO".parse().unwrap(), "en".parse().unwrap()];
        let tags: Vec<String> = with_aliases(asked)
            .iter()
            .map(ToString::to_string)
            .collect();
        assert_eq!(tags, ["no-NO", "nb-NO", "en"]);
    }

    #[test]
    fn only_languages_in_arabic_or_hebrew_letters_read_right_to_left() {
        let right_to_left: Vec<String> = folders()
            .into_iter()
            .filter(|language| reads_right_to_left(&language.parse().unwrap()))
            .collect();
        assert_eq!(right_to_left, ["ar", "fa", "he", "ur"]);
    }

    fn root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../i18n")
    }

    fn folders() -> Vec<String> {
        let mut languages: Vec<String> = std::fs::read_dir(root())
            .unwrap()
            .filter_map(Result::ok)
            .filter(|entry| entry.path().join("foon.ftl").is_file())
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .collect();
        languages.sort();
        languages
    }

    /// Each message's key and the `{ $variables }` its text uses.
    fn messages(language: &str) -> BTreeMap<String, BTreeSet<String>> {
        let path = root().join(language).join("foon.ftl");
        let text = std::fs::read_to_string(&path).unwrap_or_else(|_| panic!("reading {path:?}"));
        let mut messages: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        let mut current: Option<String> = None;
        for line in text.lines() {
            let starts_message =
                line.split_once('=')
                    .map(|(key, _)| key.trim_end())
                    .filter(|key| {
                        !line.starts_with([' ', '\t', '#', '.'])
                            && key.chars().next().is_some_and(|c| c.is_ascii_lowercase())
                            && key.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
                    });
            if let Some(key) = starts_message {
                assert!(
                    !messages.contains_key(key),
                    "{language}: `{key}` is defined twice"
                );
                messages.insert(key.to_owned(), BTreeSet::new());
                current = Some(key.to_owned());
            } else if line.is_empty() || line.starts_with('#') {
                current = None;
            }
            if let Some(key) = &current {
                let variables = messages.get_mut(key).unwrap();
                for piece in line.split('$').skip(1) {
                    let name: String = piece
                        .chars()
                        .take_while(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
                        .collect();
                    if !name.is_empty() {
                        variables.insert(name);
                    }
                }
            }
        }
        messages
    }

    #[test]
    fn every_language_loads() {
        let languages = folders();
        assert_eq!(languages.len(), 38);
        for language in languages {
            let id: LanguageIdentifier = language.parse().expect("folder names are language tags");
            let loader = fluent_language_loader!();
            loader
                .load_languages(&Localizations, &[id])
                .unwrap_or_else(|error| panic!("{language}: {error}"));
        }
    }

    #[test]
    fn every_language_parses() {
        let mut problems = Vec::new();
        for language in folders() {
            let path = root().join(&language).join("foon.ftl");
            let text =
                std::fs::read_to_string(&path).unwrap_or_else(|_| panic!("reading {path:?}"));
            let (resource, errors) = match fluent_syntax::parser::parse(text.as_str()) {
                Ok(resource) => (resource, Vec::new()),
                Err(parsed_with_errors) => parsed_with_errors,
            };
            for error in errors {
                let line = text[..error.pos.start].matches('\n').count() + 1;
                problems.push(format!("{language}, line {line}: {error}"));
            }
            for entry in resource.body {
                if let fluent_syntax::ast::Entry::Junk { content } = entry {
                    let first_line = content.lines().next().unwrap_or_default();
                    problems.push(format!("{language}: unreadable entry `{first_line}`"));
                }
            }
        }
        assert!(
            problems.is_empty(),
            "Fluent syntax errors:\n{}",
            problems.join("\n")
        );
    }

    #[test]
    fn translations_match_english() {
        let english = messages("en");
        assert!(!english.is_empty());
        for language in folders().into_iter().filter(|language| language != "en") {
            let translated = messages(&language);
            assert!(
                translated.contains_key("language-name"),
                "{language}: `language-name` names the language"
            );
            for (key, variables) in &translated {
                let Some(expected) = english.get(key) else {
                    panic!("{language}: `{key}` is not in the English file");
                };
                let unknown: Vec<_> = variables.difference(expected).collect();
                assert!(
                    unknown.is_empty(),
                    "{language}: `{key}` uses {unknown:?}, which English does not provide"
                );
            }
        }
    }
}
