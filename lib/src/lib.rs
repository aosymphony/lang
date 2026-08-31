//! # lang — the AO translation substrate
//!
//! Language catalogs keyed by the ENGLISH source strings (user-ruled:
//! a chosen non-English language translates everything displayed —
//! provided by ao-lang). The catalogs are the single source; every
//! surface consumes them:
//!
//! - the family GUI daemon serves a catalog as JSON and the GUI's
//!   live translator replaces the displayed components' text in place
//!   ("live translation" — translated strings replace the components
//!   of the previously chosen language);
//! - CLI/msgh producers can translate message texts the same way
//!   (follow-up);
//! - pre-translated component bundles are the second delivery mode
//!   the seam allows (follow-up).
//!
//! Embedded at build time — no runtime file dependency.

use std::collections::HashMap;

const DE: &str = include_str!("../../specs/catalogs/de.yaml");
const FR: &str = include_str!("../../specs/catalogs/fr.yaml");
const ES: &str = include_str!("../../specs/catalogs/es.yaml");
const PL: &str = include_str!("../../specs/catalogs/pl.yaml");
const PT: &str = include_str!("../../specs/catalogs/pt.yaml");
const ZH: &str = include_str!("../../specs/catalogs/zh.yaml");
const IT: &str = include_str!("../../specs/catalogs/it.yaml");

/// The available language codes (English is the source language).
pub fn languages() -> &'static [&'static str] {
    &["en", "de", "fr", "es", "it", "pl", "pt", "zh"]
}

/// The full catalog for a language — English→translated map.
/// `en` (the source language) and unknown codes yield an empty map.
pub fn catalog(lang: &str) -> HashMap<String, String> {
    let yaml = match lang {
        "de" => DE,
        "fr" => FR,
        "es" => ES,
        "pl" => PL,
        "pt" => PT,
        "zh" => ZH,
        "it" => IT,
        _ => return HashMap::new(),
    };
    serde_yaml::from_str(yaml).unwrap_or_default()
}

/// Translate one string — the English original when no entry exists.
pub fn translate(lang: &str, s: &str) -> String {
    catalog(lang).remove(s).unwrap_or_else(|| s.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn german_catalog_loads_and_translates() {
        let c = catalog("de");
        assert!(c.len() > 100, "de catalog has {} entries", c.len());
        assert_eq!(c.get("Commands").unwrap(), "Befehle");
        assert_eq!(translate("de", "Runs"), "Läufe");
    }

    #[test]
    fn unknown_language_falls_back_to_english() {
        assert!(catalog("xx").is_empty());
        assert_eq!(translate("xx", "Commands"), "Commands");
        assert_eq!(translate("en", "Commands"), "Commands");
    }

    #[test]
    fn all_catalogs_parse() {
        for l in ["de", "fr", "es", "it", "pl", "pt", "zh"] {
            assert!(!catalog(l).is_empty(), "{l} catalog empty");
        }
    }
}
