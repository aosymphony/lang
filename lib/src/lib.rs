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
            // the YAML parses as a whole (catalog() falls back to empty)
            let raw = match l { "de" => DE, "fr" => FR, "es" => ES, "it" => IT, "pl" => PL, "pt" => PT, _ => ZH };
            if let Err(e) = serde_yaml::from_str::<HashMap<String, String>>(raw) {
                panic!("{l} catalog does not parse: {e}");
            }
        }
    }

    /// EVERY LANGUAGE HAS EVERY KEY: a string added to one catalog and
    /// not the others stays English in those languages — the key sets
    /// are identical, the German one the reference.
    #[test]
    fn all_catalogs_have_the_same_keys() {
        let mut de: Vec<String> = catalog("de").into_keys().collect();
        de.sort();
        // a catalog that does not parse reads as empty — never "the same keys"
        assert!(de.len() > 100, "de catalog has {} entries", de.len());
        for l in ["fr", "es", "it", "pl", "pt", "zh"] {
            let mut k: Vec<String> = catalog(l).into_keys().collect();
            k.sort();
            let missing: Vec<&String> = de.iter().filter(|x| k.binary_search(x).is_err()).take(5).collect();
            let extra: Vec<&String> = k.iter().filter(|x| de.binary_search(x).is_err()).take(5).collect();
            assert!(missing.is_empty() && extra.is_empty(), "{l}: missing {missing:?}, extra {extra:?}");
        }
    }

    /// A PATTERN's replacement uses only the groups its pattern has, and
    /// every translation is non-empty.
    #[test]
    fn pattern_replacements_use_their_groups() {
        for l in ["de", "fr", "es", "it", "pl", "pt", "zh"] {
            for (k, v) in catalog(l) {
                assert!(!v.trim().is_empty(), "{l}: {k:?} has an empty translation");
                let Some(re) = k.strip_prefix("re:") else { continue };
                // capture groups: "(" not escaped and not "(?"
                let b = re.as_bytes();
                let groups = (0..b.len()).filter(|&i| b[i] == b'(' && (i == 0 || b[i - 1] != b'\\') && b.get(i + 1) != Some(&b'?')).count();
                for (i, _) in v.match_indices('$') {
                    let n: String = v[i + 1..].chars().take_while(|c| c.is_ascii_digit()).collect();
                    if let Ok(n) = n.parse::<usize>() {
                        assert!(n >= 1 && n <= groups, "{l}: {k:?} → {v:?} uses ${n} of {groups} group(s)");
                    }
                }
            }
        }
    }
}
