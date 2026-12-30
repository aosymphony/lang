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
//! Embedded at build time — no runtime file dependency for the shipped
//! languages. THE LOCAL OVERLAY (user-ruled 2026-10-26: "deliver only the
//! english version … when a customer want to have the chinese or german
//! version he can run the language adaptation"): an installation adds or
//! corrects entries in `$AO_DATA/lang/<code>.yaml` (`AO_LANG_OVERLAY` names
//! another directory), read on top of the embedded catalogue — the overlay
//! wins — and a language the build does not ship (`tr`, …) is one whose
//! overlay file exists. See docs/md/language-adaptation.md.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

pub mod format;
pub mod mf2;
pub use format::{format_bytes, format_date, format_int, format_number, format_percent, format_time, plural_category, DateStyle};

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

/// THE LOCAL OVERLAY'S DIRECTORY: `$AO_LANG_OVERLAY`, else
/// `$AO_DATA/lang` (`/dat/ao/lang` without AO_DATA, the fleet's default).
pub fn overlay_dir() -> PathBuf {
    if let Some(d) = std::env::var_os("AO_LANG_OVERLAY").filter(|d| !d.is_empty()) {
        return PathBuf::from(d);
    }
    PathBuf::from(fndn_prim::place::Roots::now().data().to_path_buf()).join("lang")
}

/// Whether a code can name a language file: `tr`, `pt-br`, `zh-hant`.
pub fn valid_code(code: &str) -> bool {
    let mut parts = code.split('-');
    let head = parts.next().unwrap_or("");
    (2..=3).contains(&head.len())
        && head.chars().all(|c| c.is_ascii_lowercase())
        && parts.all(|p| (2..=4).contains(&p.len()) && p.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit()))
        && code.split('-').count() <= 2
}

/// A LAYER'S FILE: none is no entries. One that is there and does not read or
/// parse is said once on stderr with its reason and gives none — the shipped
/// catalogue stands; one entry that is no text costs itself, not the others.
fn layer_file(p: &Path) -> Result<Option<String>, String> {
    match std::fs::read_to_string(p) {
        Ok(t) => Ok(Some(t)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("{}: {e}", p.display())),
    }
}

/// Say a problem of a layer once per process.
fn say_once(problem: &str) {
    static SAID: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());
    let mut said = SAID.lock().unwrap_or_else(|e| e.into_inner());
    if !said.iter().any(|s| s == problem) {
        eprintln!("translations: {problem}");
        said.push(problem.to_string());
    }
}

/// An overlay file's text → its entries, and what in it is no translation.
pub fn overlay_entries(text: &str) -> Result<(HashMap<String, String>, Vec<String>), String> {
    if let Ok(m) = serde_yaml::from_str::<Option<HashMap<String, String>>>(text) {
        return Ok((m.unwrap_or_default(), Vec::new()));
    }
    let m = serde_yaml::from_str::<HashMap<String, serde_yaml::Value>>(text).map_err(|e| e.to_string())?;
    let (mut out, mut no) = (HashMap::new(), Vec::new());
    for (k, v) in m {
        match v {
            serde_yaml::Value::String(s) => drop(out.insert(k, s)),
            serde_yaml::Value::Number(n) => drop(out.insert(k, n.to_string())),
            serde_yaml::Value::Bool(b) => drop(out.insert(k, b.to_string())),
            _ => no.push(k),
        }
    }
    no.sort();
    Ok((out, no))
}

/// WHAT KEEPS A LOCAL LAYER FROM BEING USED: one line per file of the
/// overlay, its improvement layer and its fallback list that does not read
/// or parse, and per entry that is no text. Empty: all of it is in force.
pub fn problems_in(overlay: &Path) -> Vec<String> {
    let mut out = Vec::new();
    for l in overlay_languages_in(overlay) {
        let p = overlay.join(format!("{l}.yaml"));
        match layer_file(&p).and_then(|t| overlay_entries(&t.unwrap_or_default()).map_err(|e| format!("{}: {e}", p.display()))) {
            Ok((_, no)) => out.extend(no.iter().map(|k| format!("{}: {k:?} is no text", p.display()))),
            Err(e) => out.push(e),
        }
    }
    let improve = overlay.join("improve");
    out.extend(overlay_languages_in(&improve).iter().filter_map(|l| improvements(&improve.join(format!("{l}.yaml"))).err()));
    out.extend(fallbacks(overlay).err());
    out
}

/// The overlay's entries for a language (empty without a file).
pub fn overlay_in(dir: &Path, lang: &str) -> HashMap<String, String> {
    if !valid_code(lang) {
        return HashMap::new();
    }
    let p = dir.join(format!("{lang}.yaml"));
    match layer_file(&p).and_then(|t| overlay_entries(&t.unwrap_or_default()).map_err(|e| format!("{}: {e}", p.display()))) {
        Ok((m, no)) => {
            no.iter().for_each(|k| say_once(&format!("{}: {k:?} is no text", p.display())));
            m
        }
        Err(e) => {
            say_once(&e);
            HashMap::new()
        }
    }
}

/// The improvement file as it stands: None without one.
fn improvements(p: &Path) -> Result<Option<serde_yaml::Mapping>, String> {
    let Some(t) = layer_file(p)? else { return Ok(None) };
    serde_yaml::from_str::<Option<serde_yaml::Mapping>>(&t).map_err(|e| format!("{}: {e}", p.display()))
}

/// The operator's fallback list as it stands.
fn fallbacks(overlay: &Path) -> Result<HashMap<String, Vec<String>>, String> {
    let p = overlay.join("fallback.yaml");
    let Some(t) = layer_file(&p)? else { return Ok(HashMap::new()) };
    serde_yaml::from_str::<Option<HashMap<String, Vec<String>>>>(&t).map(Option::unwrap_or_default).map_err(|e| format!("{}: {e}", p.display()))
}

/// THE IMPROVEMENT LAYER (user-ruled 2026-10-26: "there also must be an
/// language improvement layer"): `<overlay>/improve/<code>.yaml`, one entry
/// per key with its `value`, `state` (suggested · reviewed · approved),
/// author and date. Only a REVIEWED or APPROVED entry is served — a
/// suggestion waits for its review — and it wins over the shipped and the
/// machine (overlay) layers; a re-run of the machine adaptation writes the
/// overlay, never this file.
pub fn improved_in(dir: &Path, lang: &str) -> HashMap<String, String> {
    if !valid_code(lang) {
        return HashMap::new();
    }
    let m = match improvements(&dir.join(format!("{lang}.yaml"))) {
        Ok(Some(m)) => m,
        Ok(None) => return HashMap::new(),
        Err(e) => {
            say_once(&e);
            return HashMap::new();
        }
    };
    m.into_iter()
        .filter_map(|(k, v)| {
            let state = v.get("state").and_then(|s| s.as_str()).unwrap_or("");
            if !matches!(state, "reviewed" | "approved") {
                return None;
            }
            Some((k.as_str()?.to_string(), v.get("value")?.as_str()?.to_string()))
        })
        .filter(|(_, v)| !v.trim().is_empty())
        .collect()
}

/// The languages the overlay adds: its `<code>.yaml` files.
pub fn overlay_languages_in(dir: &Path) -> Vec<String> {
    let mut out: Vec<String> = std::fs::read_dir(dir)
        .map(|rd| {
            rd.flatten()
                .filter_map(|e| e.file_name().to_str().and_then(|n| n.strip_suffix(".yaml")).filter(|c| valid_code(c)).map(str::to_string))
                .collect()
        })
        .unwrap_or_default();
    out.sort();
    out
}

/// Every language this installation has: the shipped ones, then the
/// overlay's own.
pub fn all_languages() -> Vec<String> {
    let mut out: Vec<String> = languages().iter().map(|s| s.to_string()).collect();
    let o = overlay_dir();
    for l in overlay_languages_in(&o).into_iter().chain(overlay_languages_in(&o.join("improve"))) {
        if !out.contains(&l) {
            out.push(l);
        }
    }
    out
}

/// The catalogue the build ships for a language (no overlay).
pub fn embedded(lang: &str) -> HashMap<String, String> {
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

/// The full catalog for a language — English→translated map: the embedded
/// catalogue with the local overlay over it (the overlay wins). `en` (the
/// source language) and codes with neither yield an empty map.
pub fn catalog(lang: &str) -> HashMap<String, String> {
    catalog_with(&overlay_dir(), lang)
}

/// `catalog` over a named overlay directory.
///
/// THE FALLBACK CHAIN ([`fallback_chain_in`]): a regional or script
/// variant reads its base language beneath it — `pt-br` → `pt` → English —
/// so a variant's file holds only what differs. Each language of the chain
/// brings its three layers (embedded, local overlay, improvement); the
/// language asked for wins over the one it falls back to.
pub fn catalog_with(overlay: &Path, lang: &str) -> HashMap<String, String> {
    if lang == "en" {
        return HashMap::new();
    }
    let mut c = HashMap::new();
    for l in fallback_chain_in(overlay, lang).iter().rev() {
        c.extend(layers_of(overlay, l));
    }
    c
}

/// One language's own three layers, without its fallbacks.
fn layers_of(overlay: &Path, lang: &str) -> HashMap<String, String> {
    let mut c = embedded(lang);
    c.extend(overlay_in(overlay, lang));
    c.extend(improved_in(&overlay.join("improve"), lang));
    c
}

/// THE FALLBACK CHAIN of a language, the language first and English left
/// out (English is the source every chain ends in): what
/// `<overlay>/fallback.yaml` names for the code (`gl: [es, pt]`, an
/// operator's choice), else the code's base language (`pt-br` → `pt`,
/// `zh-hant` → `zh`). A code in the chain twice, an invalid code and `en`
/// are dropped.
pub fn fallback_chain_in(overlay: &Path, lang: &str) -> Vec<String> {
    let mut out = vec![lang.to_string()];
    let named: Option<Vec<String>> = fallbacks(overlay).unwrap_or_else(|e| (say_once(&e), HashMap::new()).1).remove(lang);
    let next = match named {
        Some(list) => list,
        None => lang.split_once('-').map(|(base, _)| vec![base.to_string()]).unwrap_or_default(),
    };
    for l in next {
        if l != "en" && valid_code(&l) && !out.contains(&l) {
            out.push(l);
        }
    }
    out
}

/// [`fallback_chain_in`] over the installation's overlay directory.
pub fn fallback_chain(lang: &str) -> Vec<String> {
    fallback_chain_in(&overlay_dir(), lang)
}

/// Translate one string — the English original when no entry exists.
pub fn translate(lang: &str, s: &str) -> String {
    catalog(lang).remove(s).unwrap_or_else(|| s.to_string())
}

/// THE CONTEXT SEPARATOR of a catalogue key: `<context>|<English>` is the
/// entry of one meaning of an English string that has two ("Status" of a
/// run, "Status" of an account) — gettext's `msgctxt`. The GUI names the
/// context of an element in `data-i18n-ctx`.
pub const CTX_SEP: char = '|';

/// Whether `ctx` can name a context: lowercase letters, digits, `.`, `_`,
/// `-`, starting with a letter, at most 64 characters.
pub fn valid_ctx(ctx: &str) -> bool {
    (1..=64).contains(&ctx.len())
        && ctx.starts_with(|c: char| c.is_ascii_lowercase())
        && ctx.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '.' | '_' | '-'))
}

/// The catalogue key of `s` in context `ctx` (`run.status|Status`).
pub fn context_key(ctx: &str, s: &str) -> String {
    format!("{ctx}{CTX_SEP}{s}")
}

/// A context key's two parts, `None` for a plain key (an English text
/// with a bar in it is no context key: its head is no valid context).
pub fn split_context(key: &str) -> Option<(&str, &str)> {
    if key.starts_with("re:") {
        return None;
    }
    let (ctx, s) = key.split_once(CTX_SEP)?;
    (valid_ctx(ctx) && !s.is_empty()).then_some((ctx, s))
}

/// Translate `s` in context `ctx` from a catalogue: the context's entry,
/// else the plain entry, else the English original.
pub fn translate_in(cat: &HashMap<String, String>, ctx: Option<&str>, s: &str) -> String {
    ctx.filter(|c| valid_ctx(c))
        .and_then(|c| cat.get(&context_key(c, s)))
        .or_else(|| cat.get(s))
        .cloned()
        .unwrap_or_else(|| s.to_string())
}

/// [`translate`] in a context.
pub fn translate_ctx(lang: &str, ctx: &str, s: &str) -> String {
    translate_in(&catalog(lang), Some(ctx), s)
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

    fn own_dir(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("lang-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("improve")).unwrap();
        d
    }

    /// ONE BAD ENTRY COSTS ITSELF: a list where a text belongs switched off every other translation of the file
    #[test]
    fn one_entry_that_is_no_text_does_not_drop_the_others() {
        let d = own_dir("oneentry");
        std::fs::write(d.join("tr.yaml"), "Commands: Komutlar\nRuns: [a, b]\nHosts: 404\n").unwrap();
        let m = overlay_in(&d, "tr");
        assert_eq!(m.get("Commands").map(String::as_str), Some("Komutlar"));
        assert_eq!(m.get("Hosts").map(String::as_str), Some("404"));
        assert!(!m.contains_key("Runs"));
        let p = problems_in(&d);
        assert!(p.len() == 1 && p[0].contains("tr.yaml") && p[0].contains("Runs"), "{p:?}");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn a_layer_that_does_not_parse_is_named_and_one_that_is_empty_is_not() {
        let d = own_dir("noparse");
        std::fs::write(d.join("tr.yaml"), "").unwrap();
        std::fs::write(d.join("nl.yaml"), "# nothing yet\n").unwrap();
        assert_eq!(problems_in(&d), Vec::<String>::new());
        assert_eq!(problems_in(&d.join("absent")), Vec::<String>::new());
        std::fs::write(d.join("tr.yaml"), "Commands: \"Komutlar\n").unwrap();
        std::fs::write(d.join("improve/de.yaml"), b"Runs: {value: L\xe4ufe, state: approved}\n").unwrap();
        std::fs::write(d.join("fallback.yaml"), "gl: es\n").unwrap();
        let p = problems_in(&d);
        assert_eq!(p.len(), 3, "{p:?}");
        for f in ["tr.yaml", "de.yaml", "fallback.yaml"] {
            assert!(p.iter().any(|x| x.contains(f)), "{f}: {p:?}");
        }
        // the shipped catalogue stands
        assert_eq!(catalog_with(&d, "de").get("Commands").map(String::as_str), Some("Befehle"));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn german_catalog_loads_and_translates() {
        let c = embedded("de");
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

    /// a value with word forms reads, and none of its forms loses a placeholder
    #[test]
    fn the_word_forms_of_the_catalogues_read() {
        let groups = |k: &str| k.as_bytes().iter().enumerate().filter(|(i, b)| **b == b'(' && (*i == 0 || k.as_bytes()[i - 1] != b'\\') && k.as_bytes().get(i + 1) != Some(&b'?')).count();
        let mut n = 0;
        for l in languages() {
            for (k, v) in embedded(l).iter().filter(|(_, v)| mf2::is_message(v)) {
                assert!(k.starts_with("re:"), "{l}: {k}: word forms need a number the key's pattern caught");
                mf2::check(v, groups(k)).unwrap_or_else(|e| panic!("{l}: {k}: {e}"));
                n += 1;
            }
        }
        assert!(n > 0);
        let days = embedded("pl").remove("re:^(\\d+) days ago$").unwrap();
        let say = |n: &str| mf2::parse(&days).unwrap().format("pl", |_| Some(n.to_string()));
        assert_eq!((say("1"), say("3")), ("1 dzień temu".to_string(), "3 dni temu".to_string()));
    }

    #[test]
    fn all_catalogs_parse() {
        for l in ["de", "fr", "es", "it", "pl", "pt", "zh"] {
            assert!(!embedded(l).is_empty(), "{l} catalog empty");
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
        let mut de: Vec<String> = embedded("de").into_keys().collect();
        de.sort();
        // a catalog that does not parse reads as empty — never "the same keys"
        assert!(de.len() > 100, "de catalog has {} entries", de.len());
        for l in ["fr", "es", "it", "pl", "pt", "zh"] {
            let mut k: Vec<String> = embedded(l).into_keys().collect();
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
            for (k, v) in embedded(l) {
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
    ///
    /// ENGLISH ONLY FOR NOW (user 2026-11-15, the v1.0.74 cut: "use english
    /// only"): a gap is REPORTED, not a failure — the text shows in English,
    /// the fallback every surface has. AO_LANG_COVERAGE=strict makes a gap
    /// fail again (a translation run checks itself with it).
    #[test]
    fn every_fleet_message_template_has_an_entry() {
        // the fleet: above this checkout's side of the layout (op/, cl/,
        // internal/), else the directory above the checkout (a flat fleet)
        let up = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let real = std::fs::canonicalize(&up).unwrap_or_else(|_| up.clone());
        let sides = ["op", "cl", "internal", "in"];
        let fleet = match real.parent() {
            Some(p) if real.file_name().and_then(|n| n.to_str()).is_some_and(|n| sides.contains(&n)) && p.join("op").is_dir() => p.to_path_buf(),
            _ => up,
        };
        let de = embedded("de");
        let mut files = 0;
        let mut missing: Vec<String> = Vec::new();
        // the checkouts <fleet>/<side>/<family> (and <fleet>/<family>, a
        // flat fleet): real dirs (a compatibility link is no repo)
        let mut dirs: Vec<_> = sides
            .iter()
            .map(|s| fleet.join(s))
            .chain([fleet.clone()])
            .filter_map(|d| std::fs::read_dir(d).ok())
            .flat_map(|rd| rd.flatten())
            .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
            .map(|e| e.path())
            .collect();
        dirs.sort();
        for d in dirs {
            let p = d.join("specs/msgs/messages.yaml");
            let Ok(text) = std::fs::read_to_string(&p) else { continue };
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
        if missing.is_empty() {
            return;
        }
        let msg = format!("{} template(s) without a catalog entry (they show in English), e.g. {:?}", missing.len(), &missing[..missing.len().min(5)]);
        assert!(std::env::var("AO_LANG_COVERAGE").as_deref() != Ok("strict"), "{msg}");
        eprintln!("note: {msg}");
    }

    #[test]
    fn the_overlay_wins_and_adds_languages() {
        let d = std::env::temp_dir().join(format!("lang-overlay-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("de.yaml"), "\"Commands\": \"Kommandos\"\n\"only here\": \"nur hier\"\n").unwrap();
        std::fs::write(d.join("tr.yaml"), "# Türkçe — the local adaptation\n\"Commands\": \"Komutlar\"\n").unwrap();
        std::fs::write(d.join("language-sets.yaml"), "sets: {}").unwrap();
        let de = catalog_with(&d, "de");
        assert_eq!(de["Commands"], "Kommandos", "the overlay wins");
        assert_eq!(de["only here"], "nur hier");
        assert_eq!(de["Runs"], "Läufe", "the embedded entries stand beneath");
        assert_eq!(catalog_with(&d, "tr")["Commands"], "Komutlar", "a language the build does not ship");
        assert_eq!(overlay_languages_in(&d), ["de", "tr"]);
        assert!(catalog_with(&d, "en").is_empty());
        std::fs::write(d.join("fr.yaml"), "[not: a map").unwrap();
        assert_eq!(catalog_with(&d, "fr")["Commands"], embedded("fr")["Commands"], "a broken overlay leaves the embedded catalogue");
        // the improvement layer: reviewed and approved entries win, a suggestion does not
        std::fs::create_dir_all(d.join("improve")).unwrap();
        std::fs::write(
            d.join("improve/de.yaml"),
            "\"Commands\": {value: \"Befehle (geprüft)\", state: approved, author: bs29}\n\"Runs\": {value: \"Durchläufe\", state: suggested}\n\"only here\": {value: \"nur hier, geprüft\", state: reviewed}\n",
        )
        .unwrap();
        let de = catalog_with(&d, "de");
        assert_eq!(de["Commands"], "Befehle (geprüft)", "approved wins over the overlay");
        assert_eq!(de["only here"], "nur hier, geprüft");
        assert_eq!(de["Runs"], "Läufe", "a suggestion is not served");
        assert!(valid_code("tr") && valid_code("pt-br") && valid_code("zh-hant"));
        assert!(!valid_code("../x") && !valid_code("TR") && !valid_code("a") && !valid_code("de-ch-x"));
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn a_variant_falls_back_to_its_base_language_then_english() {
        let d = std::env::temp_dir().join(format!("lang-fallback-{}", std::process::id()));
        std::fs::create_dir_all(d.join("improve")).unwrap();
        // pt-br holds only what differs from pt
        std::fs::write(d.join("pt-br.yaml"), "\"Runs\": \"Execuções (BR)\"\n").unwrap();
        let br = catalog_with(&d, "pt-br");
        assert_eq!(br["Runs"], "Execuções (BR)", "the variant wins");
        assert_eq!(br["Commands"], embedded("pt")["Commands"], "the base language beneath it");
        assert_eq!(fallback_chain_in(&d, "pt-br"), ["pt-br", "pt"]);
        assert_eq!(fallback_chain_in(&d, "zh-hant"), ["zh-hant", "zh"]);
        assert_eq!(fallback_chain_in(&d, "de"), ["de"]);
        // a base improvement is served to the variant; the variant's own suggestion is not
        std::fs::write(d.join("improve/pt.yaml"), "\"Commands\": {value: \"Comandos (rev)\", state: reviewed}\n").unwrap();
        std::fs::write(d.join("improve/pt-br.yaml"), "\"Commands\": {value: \"x\", state: suggested}\n").unwrap();
        assert_eq!(catalog_with(&d, "pt-br")["Commands"], "Comandos (rev)");
        // the operator's chain: gl reads es, then pt; en and bad codes dropped
        std::fs::write(d.join("fallback.yaml"), "gl: [es, en, \"../x\", pt, es]\n").unwrap();
        assert_eq!(fallback_chain_in(&d, "gl"), ["gl", "es", "pt"]);
        assert_eq!(catalog_with(&d, "gl")["Commands"], embedded("es")["Commands"]);
        // an unknown language with no chain stays empty (English)
        assert!(catalog_with(&d, "xx").is_empty());
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn context_keys_tell_two_meanings_apart() {
        let mut cat: HashMap<String, String> = HashMap::new();
        cat.insert("Status".into(), "Status".into());
        cat.insert(context_key("run.status", "Status"), "Laufstatus".into());
        cat.insert(context_key("account.state", "Status"), "Kontostand".into());
        assert_eq!(translate_in(&cat, Some("run.status"), "Status"), "Laufstatus");
        assert_eq!(translate_in(&cat, Some("account.state"), "Status"), "Kontostand");
        assert_eq!(translate_in(&cat, None, "Status"), "Status", "no context: the plain entry");
        assert_eq!(translate_in(&cat, Some("other"), "Status"), "Status", "a context without an entry: the plain one");
        assert_eq!(translate_in(&cat, Some("run.status"), "Unknown"), "Unknown", "nothing: the English");
        assert_eq!(translate_in(&cat, Some("Bad Ctx"), "Status"), "Status", "an invalid context is no context");
        assert_eq!(split_context("run.status|Status"), Some(("run.status", "Status")));
        assert_eq!(split_context("A | B"), None, "an English text with a bar");
        assert_eq!(split_context("re:^a|b$"), None, "a pattern");
        assert!(valid_ctx("run.status") && valid_ctx("a-b_c9") && !valid_ctx("") && !valid_ctx("9a") && !valid_ctx(&"a".repeat(65)));
        // a context entry rides through the overlay like any other
        let d = std::env::temp_dir().join(format!("lang-ctx-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("de.yaml"), "\"run.status|Status\": \"Laufstatus\"\n").unwrap();
        assert_eq!(translate_in(&catalog_with(&d, "de"), Some("run.status"), "Status"), "Laufstatus");
        std::fs::remove_dir_all(&d).unwrap();
    }

    /// EVERY CONTEXT KEY OF A SHIPPED CATALOGUE is well formed: its context
    /// valid, its English the plain key of an entry too (the fallback a
    /// surface without the context shows).
    #[test]
    fn shipped_context_keys_are_well_formed() {
        for l in ["de", "fr", "es", "it", "pl", "pt", "zh"] {
            let c = embedded(l);
            for k in c.keys().filter(|k| !k.starts_with("re:")) {
                if let Some((ctx, s)) = k.split_once(CTX_SEP) {
                    if valid_ctx(ctx) {
                        assert!(c.contains_key(s), "{l}: {k:?} has no plain entry {s:?}");
                    }
                }
            }
        }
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

    /// MESSAGE 8001 IS IN EVERY CATALOG ONCE: the key of its text. A
    /// message's one-line rendering (msgh: `<ID> <time> <command> <sub>:
    /// <text>` — what a run's output shows) is translated by the GUI's
    /// matcher, which takes the lead off before it looks the text up
    /// (guip i18nmatch), so no catalog carries a second, lead-carrying
    /// entry for it.
    #[test]
    fn no_policy_stored_is_one_entry_per_catalog() {
        let template = "no policy stored for {family} (in {dir}) — `aoex {family} set policy --name <policy> --command <command> …` stores one";
        let key = message_key(template).unwrap();
        for l in ["de", "fr", "es", "it", "pl", "pt", "zh"] {
            let c = embedded(l);
            let text = c.get(&key).unwrap_or_else(|| panic!("{l}: no entry for {key}"));
            assert!(text.contains("`aoex $1 set policy --name <policy> --command <command> …`"), "{l}: {text}");
            let n = c.keys().filter(|k| k.contains("no policy stored for")).count();
            assert_eq!(n, 1, "{l}: message 8001 is held {n} times");
        }
    }
}

#[cfg(test)]
mod prim_roots_diff;
