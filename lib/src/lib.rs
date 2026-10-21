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

/// THE CATALOG KEY OF A RUNTIME MESSAGE TEMPLATE (a family's
/// specs/msgs/messages.yaml `text`, `{name}` placeholders): the text
/// itself when it has none, else a `re:` pattern — the literal text
/// escaped, each placeholder a lazy group `(.*?)`, a repeated name a
/// backreference. `None` for a template with nothing to translate (only
/// placeholders and punctuation) or two placeholders side by side. The
/// generator of the catalog entries (the i18n scripts) follows the same
/// rule; the test below asserts every template of the fleet has its key.
pub fn message_key(text: &str) -> Option<String> {
    let t = text.trim();
    // the placeholders: (start, end, name)
    let mut ph: Vec<(usize, usize, &str)> = Vec::new();
    let b = t.as_bytes();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'{' {
            if let Some(j) = t[i + 1..].find('}') {
                let name = &t[i + 1..i + 1 + j];
                let ok = !name.is_empty()
                    && name.chars().next().is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
                    && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
                if ok {
                    ph.push((i, i + 2 + j, name));
                    i += 2 + j;
                    continue;
                }
            }
        }
        i += 1;
    }
    let mut lit = String::new();
    let mut pos = 0;
    for (s, e, _) in &ph {
        lit.push_str(&t[pos..*s]);
        pos = *e;
    }
    lit.push_str(&t[pos..]);
    let letters2 = lit.split(|c: char| !c.is_alphabetic()).any(|w| w.chars().count() >= 2);
    if !letters2 || t.contains("}{") {
        return None;
    }
    if ph.is_empty() {
        return Some(t.to_string());
    }
    let esc = |s: &str, out: &mut String| {
        for c in s.chars() {
            if "\\.^$|?*+()[]{}".contains(c) {
                out.push('\\');
            }
            out.push(c);
        }
    };
    let mut out = String::from("re:^");
    let mut seen: Vec<&str> = Vec::new();
    let mut pos = 0;
    for (s, e, name) in &ph {
        esc(&t[pos..*s], &mut out);
        match seen.iter().position(|n| n == name) {
            Some(k) => out.push_str(&format!("\\{}", k + 1)),
            None => {
                seen.push(name);
                out.push_str("(.*?)");
            }
        }
        pos = *e;
    }
    esc(&t[pos..], &mut out);
    out.push('$');
    Some(out)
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

    /// EVERY RUNTIME MESSAGE OF THE FLEET HAS ITS ENTRY: each template of
    /// every family's specs/msgs/messages.yaml (the fleet checkout beside
    /// this repo) has its key in the catalogs — a new template shows up
    /// here as a gap until the i18n scripts have added it. Skipped where
    /// the repo stands alone.
    #[test]
    fn every_fleet_message_template_has_an_entry() {
        let fleet = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let Ok(rd) = std::fs::read_dir(&fleet) else { return };
        let de = catalog("de");
        let mut files = 0;
        let mut missing: Vec<String> = Vec::new();
        let mut dirs: Vec<_> = rd.flatten().map(|e| e.path()).collect();
        dirs.sort();
        for d in dirs {
            let p = d.join("specs/msgs/messages.yaml");
            let Ok(text) = std::fs::read_to_string(&p) else { continue };
            if !d.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.starts_with("ao-")) {
                continue;
            }
            files += 1;
            let v: serde_yaml::Value = serde_yaml::from_str(&text).unwrap_or(serde_yaml::Value::Null);
            let Some(msgs) = v.get("messages").and_then(|m| m.as_mapping()) else { continue };
            for (num, m) in msgs {
                let Some(t) = m.get("text").and_then(|t| t.as_str()) else { continue };
                if let Some(k) = message_key(t) {
                    if !de.contains_key(&k) {
                        missing.push(format!("{}#{}: {t}", d.display(), serde_yaml::to_string(num).unwrap_or_default().trim()));
                    }
                }
            }
        }
        if files == 0 {
            return;
        }
        assert!(missing.is_empty(), "{} template(s) without a catalog entry, e.g. {:?}", missing.len(), &missing[..missing.len().min(5)]);
    }

    #[test]
    fn message_keys() {
        assert_eq!(message_key("ran without a login").as_deref(), Some("ran without a login"));
        assert_eq!(message_key("started for {source}").as_deref(), Some("re:^started for (.*?)$"));
        assert_eq!(
            message_key("{kind} {code} has a {link} (one {link} per {kind})").as_deref(),
            Some("re:^(.*?) (.*?) has a (.*?) \\(one \\3 per \\1\\)$")
        );
        assert_eq!(message_key("{line}"), None);
        assert_eq!(message_key("{a}{b} waits"), None);
    }
}
