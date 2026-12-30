//! PLURALS AND VARIANTS: a catalogue value in the syntax of Unicode
//! MessageFormat 2 — the part of it a catalogue needs. A `re:` entry whose
//! pattern caught a number can so have the word form the language asks for:
//!
//! ```text
//! .input {$_1 :number} .match $_1 one {{{$_1} dzień temu}} * {{{$_1} dni temu}}
//! ```
//!
//! - `$_1` … `$_9` are the groups of the key (`$1` … in a plain value; a name
//!   of MessageFormat does not begin with a digit);
//! - `:number` and `:integer` select by the exact number, then by the CLDR
//!   plural category ([`crate::format::plural_category`]), and write the number
//!   as the language does; `:string` selects by the text itself (a gender, a
//!   state);
//! - every `.match` has a variant of `*` alone; the best variant is found column
//!   by column, as the standard says;
//! - `\{ \} \| \\` write the character.
//!
//! Not built: `.local`, markup, options and attributes. The GUI's twin of this
//! file is guip `gui-svelte/src/lib/mf2.ts`; both hold the same test table.

use crate::format::{format_int, format_number, plural_category};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Func {
    Number,
    Text,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Part {
    Text(String),
    Var(String),
}

/// A value in this syntax, read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Message {
    inputs: Vec<(String, Func)>,
    selectors: Vec<String>,
    /// a key per selector (None: `*`) and its pattern
    variants: Vec<(Vec<Option<String>>, Vec<Part>)>,
}

/// Whether a catalogue value is written in this syntax (else it is plain).
pub fn is_message(value: &str) -> bool {
    let v = value.trim_start();
    v.starts_with(".input ") || v.starts_with(".input{") || v.starts_with(".match ")
}

struct Read<'a> {
    s: &'a str,
}

impl<'a> Read<'a> {
    fn ws(&mut self) {
        self.s = self.s.trim_start();
    }
    fn eat(&mut self, t: &str) -> bool {
        match self.s.strip_prefix(t) {
            Some(r) => {
                self.s = r;
                true
            }
            None => false,
        }
    }
    fn want(&mut self, t: &str) -> Result<(), String> {
        self.ws();
        if self.eat(t) { Ok(()) } else { Err(format!("{t:?} is expected before {:?}", self.near())) }
    }
    fn near(&self) -> String {
        self.s.chars().take(20).collect()
    }
    fn word(&mut self) -> &'a str {
        let n = self.s.find(|c: char| !(c.is_alphanumeric() || matches!(c, '_' | '-' | '.'))).unwrap_or(self.s.len());
        let (w, r) = self.s.split_at(n);
        self.s = r;
        w
    }
    fn var(&mut self) -> Result<String, String> {
        self.want("$")?;
        match self.word() {
            "" => Err(format!("a name is expected after $ before {:?}", self.near())),
            w if w.starts_with(|c: char| c.is_ascii_digit()) => Err(format!("${w}: a name does not begin with a digit — group {w} is $_{w}")),
            w => Ok(w.to_string()),
        }
    }
    fn func(&mut self) -> Result<Func, String> {
        self.want(":")?;
        match self.word() {
            "number" | "integer" => Ok(Func::Number),
            "string" => Ok(Func::Text),
            w => Err(format!(":{w} is not known here (:number, :integer, :string)")),
        }
    }
    /// `{{…}}`
    fn pattern(&mut self) -> Result<Vec<Part>, String> {
        self.want("{{")?;
        let (mut out, mut text) = (Vec::new(), String::new());
        loop {
            if self.eat("}}") {
                break;
            }
            let Some(c) = self.s.chars().next() else { return Err("a pattern is not closed with }}".into()) };
            match c {
                '\\' => {
                    let Some(e) = self.s[1..].chars().next().filter(|e| "\\{}|".contains(*e)) else { return Err(format!("nothing to escape at {:?}", self.near())) };
                    text.push(e);
                    self.s = &self.s[2..];
                }
                '{' => {
                    self.s = &self.s[1..];
                    if !text.is_empty() {
                        out.push(Part::Text(std::mem::take(&mut text)));
                    }
                    out.push(Part::Var(self.var()?));
                    self.want("}")?;
                }
                '}' => return Err(format!("a single }} is written \\}} at {:?}", self.near())),
                c => {
                    text.push(c);
                    self.s = &self.s[c.len_utf8()..];
                }
            }
        }
        if !text.is_empty() {
            out.push(Part::Text(text));
        }
        Ok(out)
    }
    fn key(&mut self) -> Result<Option<String>, String> {
        self.ws();
        if self.eat("*") {
            return Ok(None);
        }
        if self.eat("|") {
            let n = self.s.find('|').ok_or("a |key| is not closed")?;
            let k = self.s[..n].to_string();
            self.s = &self.s[n + 1..];
            return Ok(Some(k));
        }
        match self.word() {
            "" => Err(format!("a key is expected before {:?}", self.near())),
            w => Ok(Some(w.to_string())),
        }
    }
}

const CATEGORIES: [&str; 6] = ["zero", "one", "two", "few", "many", "other"];

/// A value read; the reason when it is none.
pub fn parse(value: &str) -> Result<Message, String> {
    let mut r = Read { s: value };
    let (mut inputs, mut selectors, mut variants) = (Vec::new(), Vec::new(), Vec::new());
    r.ws();
    while r.eat(".input") {
        r.want("{")?;
        let v = r.var()?;
        let f = r.func()?;
        r.want("}")?;
        if inputs.iter().any(|(n, _)| *n == v) {
            return Err(format!("${v} is declared twice"));
        }
        inputs.push((v, f));
        r.ws();
    }
    if r.eat(".match") {
        r.ws();
        while r.s.starts_with('$') {
            let v = r.var()?;
            if !inputs.iter().any(|(n, _)| *n == v) {
                return Err(format!("${v} is matched but has no .input"));
            }
            selectors.push(v);
            r.ws();
        }
        if selectors.is_empty() {
            return Err(".match names no $variable".into());
        }
        while !r.s.is_empty() {
            let mut keys = Vec::new();
            for sel in &selectors {
                let k = r.key()?;
                let number = inputs.iter().any(|(n, f)| n == sel && *f == Func::Number);
                if let Some(k) = k.as_deref().filter(|k| number && !CATEGORIES.contains(k) && k.parse::<f64>().is_err()) {
                    return Err(format!("{k} is no number and no plural category ({})", CATEGORIES.join(", ")));
                }
                keys.push(k);
            }
            if variants.iter().any(|(k, _)| *k == keys) {
                return Err("two variants have the same keys".into());
            }
            variants.push((keys, r.pattern()?));
            r.ws();
        }
        if !variants.iter().any(|(k, _)| k.iter().all(Option::is_none)) {
            return Err("the variant of * is missing: what is said when no other fits".into());
        }
    } else {
        variants.push((Vec::new(), r.pattern()?));
        r.ws();
        if !r.s.is_empty() {
            return Err(format!("nothing is expected before {:?}", r.near()));
        }
    }
    Ok(Message { inputs, selectors, variants })
}

/// The number in a text of the English surface: `12`, `-1.5`, `1,234`.
fn number(t: &str) -> Option<String> {
    let t = t.trim();
    let plain = t.replace(',', "");
    let (int, frac) = plain.strip_prefix('-').unwrap_or(&plain).split_once('.').map_or((plain.trim_start_matches('-'), None), |(i, f)| (i, Some(f)));
    let digits = |x: &str| !x.is_empty() && x.chars().all(|c| c.is_ascii_digit());
    let grouped = !t.contains(',') || {
        let mut g = t.trim_start_matches('-').split('.').next().unwrap_or("").split(',');
        g.next().is_some_and(|x| (1..=3).contains(&x.len())) && g.all(|x| x.len() == 3)
    };
    (digits(int) && frac.is_none_or(digits) && grouped).then_some(plain)
}

fn shown(lang: &str, n: &str) -> String {
    match n.split_once('.') {
        None => n.parse::<i64>().map(|i| format_int(lang, i)).unwrap_or_else(|_| n.to_string()),
        Some((_, f)) => n.parse::<f64>().map(|x| format_number(lang, x, f.len())).unwrap_or_else(|_| n.to_string()),
    }
}

impl Message {
    /// The text in `lang`; `get` gives a variable's text as the English
    /// surface has it (None: the name stays visible).
    pub fn format(&self, lang: &str, get: impl Fn(&str) -> Option<String>) -> String {
        let is_number = |v: &str| self.inputs.iter().any(|(n, f)| n == v && *f == Func::Number);
        // how well a key fits: 0 the value itself, 1 its category, 2 `*`
        let fit = |sel: &str, key: &Option<String>| -> Option<u8> {
            let Some(k) = key else { return Some(2) };
            let v = get(sel)?;
            if !is_number(sel) {
                return (v == *k).then_some(0);
            }
            let n = number(&v)?;
            if k.parse::<f64>().ok().is_some_and(|k| n.parse::<f64>() == Ok(k)) {
                return Some(0);
            }
            (plural_category(lang, &n) == k).then_some(1)
        };
        let best = self
            .variants
            .iter()
            .filter_map(|(keys, p)| self.selectors.iter().zip(keys).map(|(s, k)| fit(s, k)).collect::<Option<Vec<u8>>>().map(|f| (f, p)))
            .min_by(|a, b| a.0.cmp(&b.0));
        let Some((_, parts)) = best else { return String::new() };
        parts
            .iter()
            .map(|p| match p {
                Part::Text(t) => t.clone(),
                Part::Var(v) => match get(v) {
                    None => format!("{{${v}}}"),
                    Some(x) if is_number(v) => number(&x).map(|n| shown(lang, &n)).unwrap_or(x),
                    Some(x) => x,
                },
            })
            .collect()
    }

    /// Per variant the variables its text uses.
    fn used(&self) -> impl Iterator<Item = Vec<&str>> {
        self.variants.iter().map(|(_, p)| p.iter().filter_map(|x| if let Part::Var(v) = x { Some(v.as_str()) } else { None }).collect())
    }
}

/// THE CHECK OF A VALUE for a key with `groups` groups: it reads, names no
/// group the key does not have, and no variant loses one — a group it matches on
/// may be left out ("one day ago").
pub fn check(value: &str, groups: usize) -> Result<(), String> {
    let m = parse(value)?;
    let name = |k: usize| format!("_{k}");
    let known = |v: &str| (1..=groups).any(|k| name(k) == v);
    for v in m.inputs.iter().map(|(n, _)| n.as_str()).chain(m.used().flatten()) {
        if !known(v) {
            return Err(format!("the value uses ${v}, but its pattern has {groups} group(s): $_1 … $_{groups}"));
        }
    }
    for used in m.used() {
        if let Some(k) = (1..=groups).map(name).find(|k| !used.contains(&k.as_str()) && !m.selectors.contains(k)) {
            return Err(format!("a variant drops ${k} — every placeholder of the message survives in its translation"));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn say(lang: &str, value: &str, groups: &[&str]) -> String {
        parse(value).unwrap().format(lang, |v| v.strip_prefix('_').and_then(|n| n.parse::<usize>().ok()).and_then(|n| groups.get(n - 1)).map(|s| s.to_string()))
    }

    /// The table of both twins (guip mf2.test.ts has the same rows).
    #[test]
    fn the_word_form_is_the_languages() {
        let pl = ".input {$_1 :number} .match $_1 one {{{$_1} rekord}} few {{{$_1} rekordy}} * {{{$_1} rekordów}}";
        for (n, want) in [("1", "1 rekord"), ("2", "2 rekordy"), ("5", "5 rekordów"), ("12", "12 rekordów"), ("22", "22 rekordy"), ("0", "0 rekordów"), ("many", "many rekordów")] {
            assert_eq!(say("pl", pl, &[n]), want);
        }
        let de = ".input {$_1 :number} .match $_1 0 {{kein Lauf}} one {{ein Lauf}} * {{{$_1} Läufe}}";
        for (n, want) in [("0", "kein Lauf"), ("1", "ein Lauf"), ("1,234", "1.234 Läufe"), ("1.5", "1,5 Läufe")] {
            assert_eq!(say("de", de, &[n]), want);
        }
        let two = ".input {$_1 :number} .input {$_2 :string} .match $_1 $_2 one failed {{einer schlug fehl}} * failed {{{$_1} schlugen fehl}} one * {{einer: {$_2}}} * * {{{$_1}: {$_2}}}";
        for (a, b, want) in [("1", "failed", "einer schlug fehl"), ("3", "failed", "3 schlugen fehl"), ("1", "ok", "einer: ok"), ("3", "ok", "3: ok")] {
            assert_eq!(say("de", two, &[a, b]), want);
        }
        assert_eq!(say("de", ".input {$_1 :integer} {{\\{{$_1}\\} \\| x}}", &["7"]), "{7} | x");
    }

    #[test]
    fn what_does_not_read_says_why() {
        for (v, why) in [
            (".match $_1 * {{x}}", "no .input"),
            (".input {$1 :number} .match $1 * {{x}}", "$_1"),
            (".input {$_1 :number} .match $_1 one {{x}}", "* is missing"),
            (".input {$_1 :number} .match $_1 single {{x}} * {{y}}", "plural category"),
            (".input {$_1 :number} .match $_1 one {{x}} one {{y}} * {{z}}", "same keys"),
            (".input {$_1 :number} .match $_1 * {{x", "not closed"),
            (".input {$_1 :date} {{x}}", ":date"),
            (".input {$_1 :number} {{x}} y", "nothing is expected"),
        ] {
            let e = parse(v).unwrap_err();
            assert!(e.contains(why), "{v}: {e}");
        }
        assert!(is_message(" .input {$_1 :number} {{x}}") && !is_message("$1 Läufe") && !is_message(".inputs"));
    }

    #[test]
    fn a_variant_keeps_what_it_does_not_match_on() {
        let v = ".input {$_1 :number} .match $_1 one {{ein Lauf von {$_2}}} * {{{$_1} Läufe von {$_2}}}";
        assert_eq!(check(v, 2), Ok(()));
        assert!(check(v, 1).unwrap_err().contains("$_2"));
        assert!(check(".input {$_1 :number} .match $_1 one {{ein Lauf}} * {{{$_1} Läufe von {$_2}}}", 2).unwrap_err().contains("drops $_2"));
        assert!(check("{{x}}", 1).is_err());
    }
}
