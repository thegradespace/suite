//! The one place upstream's names become Gradespace's on screen.
//!
//! Gradespace Suite is a fork of ArtCraft Launcher. Most interface text is a translation key: the
//! English sentence upstream wrote, looked up in the language catalogs (`i18n`). Rewriting those
//! sentences in the source would lose every translation and conflict with each upstream release,
//! so they stay as upstream wrote them and are renamed as they are shown: every lookup in
//! `i18n` passes its answer through [`shown`] or [`renamed`]. `scripts/gs-brand-check.sh` checks
//! that the text the interface shows names no upstream product.

use std::collections::HashMap;
use std::sync::Mutex;

use artcraft_launcher_core::gradespace::PRODUCT;

/// Upstream's names and ours, longest first so "ArtCraft Launcher" is not half-renamed.
const RENAMES: &[(&str, &str)] = &[
    ("ArtCraft Launcher", PRODUCT),
    // gs-allow: the upstream address is what gets replaced, never requested.
    ("getartcraft.com", "thegradespace.com"),
    ("Craft App Suite", "Gradespace apps"),
    ("ArtCraft", "Gradespace"),
];

/// Text that states where the program comes from or who holds a copyright stays as written.
fn kept_as_written(text: &str) -> bool {
    text.contains("based on ArtCraft Launcher") || text.contains("Copyright (c)")
}

/// Whether `text` names one of upstream's products or its website.
pub fn names_upstream(text: &str) -> bool {
    RENAMES.iter().any(|(theirs, _)| text.contains(theirs))
}

/// `text` with upstream's names replaced by ours.
pub fn renamed(text: &str) -> String {
    if !names_upstream(text) || kept_as_written(text) {
        return text.to_string();
    }
    RENAMES.iter().fold(text.to_string(), |text, (theirs, ours)| text.replace(theirs, ours))
}

/// `text` as the interface shows it: upstream's names replaced by ours. Text that names neither
/// comes back as it is. A renamed string is kept for the life of the program, once per distinct
/// string (the few dozen interface strings that name the product), so callers can go on holding a
/// plain `&str`.
pub fn shown(text: &str) -> &str {
    if !names_upstream(text) || kept_as_written(text) {
        return text;
    }
    static SHOWN: Mutex<Option<HashMap<String, &'static str>>> = Mutex::new(None);
    let mut shown = SHOWN.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let shown = shown.get_or_insert_with(HashMap::new);
    if let Some(ours) = shown.get(text) {
        return ours;
    }
    let ours: &'static str = Box::leak(renamed(text).into_boxed_str());
    shown.insert(text.to_string(), ours);
    ours
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::{LANGUAGES, Lang, message, tr, trn};

    #[test]
    fn upstream_names_become_ours() {
        assert_eq!(shown("Quit ArtCraft Launcher"), "Quit Gradespace Suite");
        assert_eq!(shown("Visit getartcraft.com"), "Visit thegradespace.com");
        assert_eq!(shown("Questions, ideas and news from the ArtCraft team"), "Questions, ideas and news from the Gradespace team");
        assert_eq!(shown("Craft App Suite"), "Gradespace apps");
        assert_eq!(shown("Settings"), "Settings");
    }

    #[test]
    fn a_renamed_string_is_kept_once() {
        let (a, b) = (shown("Show ArtCraft Launcher"), shown("Show ArtCraft Launcher"));
        assert!(std::ptr::eq(a, b));
    }

    #[test]
    fn origin_and_copyright_are_never_renamed() {
        let origin = "Gradespace Suite is based on ArtCraft Launcher by the ArtCraft team.";
        assert_eq!(shown(origin), origin);
        assert_eq!(renamed("Copyright (c) the ArtCraft Launcher authors."), "Copyright (c) the ArtCraft Launcher authors.");
    }

    /// Every catalog row, in every language, is shown without upstream's names.
    #[test]
    fn translated_text_is_renamed_as_it_is_shown() {
        let keys = [
            "Quit ArtCraft Launcher",
            "Visit getartcraft.com",
            "Join the ArtCraft community on Discord",
            "ArtCraft Launcher is still running",
            "Hide ArtCraft Launcher from the Dock while in the background",
            "Craft App Suite",
        ];
        for info in &LANGUAGES {
            let lang = Lang::from_pref(info.code);
            for key in keys {
                let text = tr(lang, key);
                assert!(!names_upstream(text), "{} shows {text:?} for {key:?}", info.code);
            }
            let tip = trn(lang, 2, "ArtCraft Launcher · {n} update available", "ArtCraft Launcher · {n} updates available");
            assert!(!names_upstream(&tip), "{} shows {tip:?}", info.code);
            let failed = message(lang, "{path} already exists and wasn't installed by ArtCraft Launcher");
            assert!(!names_upstream(&failed), "{} shows {failed:?}", info.code);
        }
    }
}
