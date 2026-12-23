//! LOCALE-AWARE FORMATTING — numbers, percentages, byte sizes, dates and
//! times in the reader's language, and the CLDR plural category of a number.
//!
//! The data is CLDR's (release 47) for the languages lang ships — `en`,
//! `de`, `fr`, `es`, `it`, `pl`, `pt` (European Portuguese, as the
//! catalogue is), `zh` — embedded, no ICU at run time. A regional variant
//! takes its base language (`pt-br` → `pt`, `de-ch` → `de`); a language
//! without data formats as English.
//!
//! [`plural_category`] answers CLDR's category (`one`, `few`, `many`,
//! `other`) — what a plural-aware message syntax selects on. The syntax
//! itself (MessageFormat 2.0 or Fluent) is not chosen here.

/// One language's number and date conventions (CLDR).
struct Locale {
    decimal: char,
    group: char,
    /// CLDR minimumGroupingDigits: 2 = no separator in a four-digit number
    min_grouping: usize,
    /// the percent pattern: `{}` the number
    percent: &'static str,
    /// numeric date: `y`, `m`, `d` (two digits for d and m where the
    /// pattern says `dd` / `MM`)
    date_short: &'static str,
    /// long date: `{d}`, `{month}`, `{y}`
    date_long: &'static str,
    /// month names in the long date's form (Polish: the genitive)
    months: [&'static str; 12],
    /// 12-hour clock with AM/PM (English) or 24-hour
    h12: bool,
}

const NBSP: char = '\u{a0}';
const NNBSP: char = '\u{202f}';

fn locale(lang: &str) -> &'static Locale {
    let base = lang.split('-').next().unwrap_or(lang);
    match base {
        "de" => &DE,
        "fr" => &FR,
        "es" => &ES,
        "it" => &IT,
        "pl" => &PL,
        "pt" => &PT,
        "zh" => &ZH,
        _ => &EN,
    }
}

static EN: Locale = Locale {
    decimal: '.',
    group: ',',
    min_grouping: 1,
    percent: "{}%",
    date_short: "m/d/y",
    date_long: "{month} {d}, {y}",
    months: ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"],
    h12: true,
};
static DE: Locale = Locale {
    decimal: ',',
    group: '.',
    min_grouping: 1,
    percent: "{}\u{a0}%",
    date_short: "dd.MM.y",
    date_long: "{d}. {month} {y}",
    months: ["Januar", "Februar", "März", "April", "Mai", "Juni", "Juli", "August", "September", "Oktober", "November", "Dezember"],
    h12: false,
};
static FR: Locale = Locale {
    decimal: ',',
    group: NNBSP,
    min_grouping: 1,
    percent: "{}\u{202f}%",
    date_short: "dd/MM/y",
    date_long: "{d} {month} {y}",
    months: ["janvier", "février", "mars", "avril", "mai", "juin", "juillet", "août", "septembre", "octobre", "novembre", "décembre"],
    h12: false,
};
static ES: Locale = Locale {
    decimal: ',',
    group: '.',
    min_grouping: 2,
    percent: "{}\u{a0}%",
    date_short: "d/M/y",
    date_long: "{d} de {month} de {y}",
    months: ["enero", "febrero", "marzo", "abril", "mayo", "junio", "julio", "agosto", "septiembre", "octubre", "noviembre", "diciembre"],
    h12: false,
};
static IT: Locale = Locale {
    decimal: ',',
    group: '.',
    min_grouping: 1,
    percent: "{}%",
    date_short: "dd/MM/y",
    date_long: "{d} {month} {y}",
    months: ["gennaio", "febbraio", "marzo", "aprile", "maggio", "giugno", "luglio", "agosto", "settembre", "ottobre", "novembre", "dicembre"],
    h12: false,
};
static PL: Locale = Locale {
    decimal: ',',
    group: NBSP,
    min_grouping: 2,
    percent: "{}%",
    date_short: "dd.MM.y",
    date_long: "{d} {month} {y}",
    months: ["stycznia", "lutego", "marca", "kwietnia", "maja", "czerwca", "lipca", "sierpnia", "września", "października", "listopada", "grudnia"],
    h12: false,
};
static PT: Locale = Locale {
    decimal: ',',
    group: NBSP,
    min_grouping: 2,
    percent: "{}%",
    date_short: "dd/MM/y",
    date_long: "{d} de {month} de {y}",
    months: ["janeiro", "fevereiro", "março", "abril", "maio", "junho", "julho", "agosto", "setembro", "outubro", "novembro", "dezembro"],
    h12: false,
};
static ZH: Locale = Locale {
    decimal: '.',
    group: ',',
    min_grouping: 1,
    percent: "{}%",
    date_short: "y/M/d",
    date_long: "{y}年{m}月{d}日",
    months: ["1月", "2月", "3月", "4月", "5月", "6月", "7月", "8月", "9月", "10月", "11月", "12月"],
    h12: false,
};

/// An integer with the language's grouping: `1234567` → `1.234.567` (de).
pub fn format_int(lang: &str, n: i64) -> String {
    let l = locale(lang);
    let digits = n.unsigned_abs().to_string();
    let mut out = String::new();
    if n < 0 {
        out.push('-');
    }
    out.push_str(&group(&digits, l));
    out
}

fn group(digits: &str, l: &Locale) -> String {
    if digits.len() < 4 || (l.min_grouping == 2 && digits.len() < 5) {
        return digits.to_string();
    }
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(l.group);
        }
        out.push(c);
    }
    out
}

/// A number with at most `max_fraction` fraction digits (trailing zeros
/// dropped), grouped, with the language's decimal mark: `1234.5` →
/// `1.234,5` (de), `1 234,5` (fr, a narrow no-break space).
pub fn format_number(lang: &str, x: f64, max_fraction: usize) -> String {
    if !x.is_finite() {
        return x.to_string();
    }
    let l = locale(lang);
    let s = format!("{:.*}", max_fraction, x.abs());
    let (int, frac) = s.split_once('.').unwrap_or((&s, ""));
    let frac = frac.trim_end_matches('0');
    let mut out = String::new();
    if x < 0.0 && s.chars().any(|c| c.is_ascii_digit() && c != '0') {
        out.push('-');
    }
    out.push_str(&group(int, l));
    if !frac.is_empty() {
        out.push(l.decimal);
        out.push_str(frac);
    }
    out
}

/// A share as a percentage (`0.125` → `12,5 %` in de) with at most
/// `max_fraction` fraction digits.
pub fn format_percent(lang: &str, share: f64, max_fraction: usize) -> String {
    locale(lang).percent.replace("{}", &format_number(lang, share * 100.0, max_fraction))
}

/// A byte count in binary units (B, KiB, MiB, GiB, TiB, PiB), one fraction
/// digit at most, the number in the language's form and a no-break space
/// before the unit: `1610612736` → `1,5 GiB` (de).
pub fn format_bytes(lang: &str, bytes: u64) -> String {
    const UNITS: [&str; 6] = ["B", "KiB", "MiB", "GiB", "TiB", "PiB"];
    let mut v = bytes as f64;
    let mut u = 0;
    while v >= 1024.0 && u < UNITS.len() - 1 {
        v /= 1024.0;
        u += 1;
    }
    let n = if u == 0 { format_int(lang, bytes as i64) } else { format_number(lang, v, 1) };
    format!("{n}{NBSP}{}", UNITS[u])
}

/// Which form of the date.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DateStyle {
    /// numeric: `23.12.2026` (de), `12/23/2026` (en)
    Short,
    /// the month by name: `23. Dezember 2026` (de), `December 23, 2026` (en)
    Long,
}

/// A calendar date in the language's form; `None` for a month or day out
/// of range.
pub fn format_date(lang: &str, year: i32, month: u32, day: u32, style: DateStyle) -> Option<String> {
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    let l = locale(lang);
    Some(match style {
        DateStyle::Short => {
            let mut out = String::new();
            let p = l.date_short;
            let mut i = 0;
            let b = p.as_bytes();
            while i < b.len() {
                match b[i] {
                    b'y' => {
                        out.push_str(&year.to_string());
                        i += 1;
                    }
                    b'd' if b.get(i + 1) == Some(&b'd') => {
                        out.push_str(&format!("{day:02}"));
                        i += 2;
                    }
                    b'M' if b.get(i + 1) == Some(&b'M') => {
                        out.push_str(&format!("{month:02}"));
                        i += 2;
                    }
                    b'd' => {
                        out.push_str(&day.to_string());
                        i += 1;
                    }
                    b'm' | b'M' => {
                        out.push_str(&month.to_string());
                        i += 1;
                    }
                    c => {
                        out.push(c as char);
                        i += 1;
                    }
                }
            }
            out
        }
        DateStyle::Long => l
            .date_long
            .replace("{d}", &day.to_string())
            .replace("{month}", l.months[month as usize - 1])
            .replace("{m}", &month.to_string())
            .replace("{y}", &year.to_string()),
    })
}

/// A time of day: `15:04` (24-hour), `3:04 PM` (English); `None` out of range.
pub fn format_time(lang: &str, hour: u32, minute: u32) -> Option<String> {
    if hour > 23 || minute > 59 {
        return None;
    }
    if locale(lang).h12 {
        let h = match hour % 12 {
            0 => 12,
            h => h,
        };
        return Some(format!("{h}:{minute:02}{NBSP}{}", if hour < 12 { "AM" } else { "PM" }));
    }
    Some(format!("{hour:02}:{minute:02}"))
}

/// THE CLDR PLURAL CATEGORY of a number written as a decimal (`"1"`,
/// `"1.0"`, `"2.5"`, `"-3"`): `one`, `few`, `many` or `other`. The visible
/// fraction digits count (`"1.0"` is `other` in English), as in CLDR. A
/// language without rules (`zh`, one not shipped) answers `other`;
/// a regional variant takes its base language's rules.
pub fn plural_category(lang: &str, number: &str) -> &'static str {
    let t = number.trim().trim_start_matches('-');
    let (int, frac) = t.split_once('.').unwrap_or((t, ""));
    let Ok(i) = int.parse::<u64>() else { return "other" };
    if !frac.chars().all(|c| c.is_ascii_digit()) {
        return "other";
    }
    let v = frac.len();
    let f: u64 = frac.parse().unwrap_or(0);
    let base = lang.split('-').next().unwrap_or(lang);
    // the "many" of the Romance languages: a whole million (1 000 000, …)
    let million = v == 0 && i != 0 && i % 1_000_000 == 0;
    match base {
        "en" | "de" => {
            if i == 1 && v == 0 {
                "one"
            } else {
                "other"
            }
        }
        "it" | "pt" => {
            if i == 1 && v == 0 {
                "one"
            } else if million {
                "many"
            } else {
                "other"
            }
        }
        "es" => {
            // n = 1 (1, 1.0, 1.00 …)
            if i == 1 && f == 0 {
                "one"
            } else if million {
                "many"
            } else {
                "other"
            }
        }
        "fr" => {
            if i == 0 || i == 1 {
                "one"
            } else if million {
                "many"
            } else {
                "other"
            }
        }
        "pl" => {
            if v != 0 {
                "other"
            } else if i == 1 {
                "one"
            } else if (2..=4).contains(&(i % 10)) && !(12..=14).contains(&(i % 100)) {
                "few"
            } else {
                "many"
            }
        }
        _ => "other",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_group_and_mark_as_cldr_says() {
        assert_eq!(format_int("en", 1234567), "1,234,567");
        assert_eq!(format_int("de", 1234567), "1.234.567");
        assert_eq!(format_int("fr", 1234567), "1\u{202f}234\u{202f}567");
        assert_eq!(format_int("pl", 1234), "1234", "minimum grouping digits 2");
        assert_eq!(format_int("pl", 12345), "12\u{a0}345");
        assert_eq!(format_int("es", 1234), "1234");
        assert_eq!(format_int("es", 12345), "12.345");
        assert_eq!(format_int("de", -1234), "-1.234");
        assert_eq!(format_number("de", 1234.5, 2), "1.234,5");
        assert_eq!(format_number("en", 1234.567, 2), "1,234.57");
        assert_eq!(format_number("zh", 0.5, 1), "0.5");
        assert_eq!(format_number("it", 2.0, 2), "2", "trailing zeros dropped");
        assert_eq!(format_number("de", -0.001, 2), "0", "no minus on a zero");
        assert_eq!(format_number("pt-br", 1.5, 1), "1,5", "a variant takes its base");
        assert_eq!(format_number("tr", 1.5, 1), "1.5", "no data: English");
    }

    #[test]
    fn percent_and_bytes() {
        assert_eq!(format_percent("en", 0.125, 1), "12.5%");
        assert_eq!(format_percent("de", 0.125, 1), "12,5\u{a0}%");
        assert_eq!(format_percent("fr", 0.5, 0), "50\u{202f}%");
        assert_eq!(format_bytes("de", 1_610_612_736), "1,5\u{a0}GiB");
        assert_eq!(format_bytes("en", 512), "512\u{a0}B");
        assert_eq!(format_bytes("en", 1536), "1.5\u{a0}KiB");
    }

    #[test]
    fn dates_and_times() {
        use DateStyle::*;
        assert_eq!(format_date("en", 2026, 12, 3, Short).unwrap(), "12/3/2026");
        assert_eq!(format_date("de", 2026, 12, 3, Short).unwrap(), "03.12.2026");
        assert_eq!(format_date("zh", 2026, 12, 3, Short).unwrap(), "2026/12/3");
        assert_eq!(format_date("es", 2026, 1, 5, Short).unwrap(), "5/1/2026");
        assert_eq!(format_date("en", 2026, 12, 23, Long).unwrap(), "December 23, 2026");
        assert_eq!(format_date("de", 2026, 12, 23, Long).unwrap(), "23. Dezember 2026");
        assert_eq!(format_date("pl", 2026, 12, 23, Long).unwrap(), "23 grudnia 2026");
        assert_eq!(format_date("pt", 2026, 3, 1, Long).unwrap(), "1 de março de 2026");
        assert_eq!(format_date("zh", 2026, 12, 23, Long).unwrap(), "2026年12月23日");
        assert!(format_date("de", 2026, 13, 1, Short).is_none());
        assert_eq!(format_time("en", 15, 4).unwrap(), "3:04\u{a0}PM");
        assert_eq!(format_time("en", 0, 0).unwrap(), "12:00\u{a0}AM");
        assert_eq!(format_time("de", 15, 4).unwrap(), "15:04");
        assert!(format_time("de", 24, 0).is_none());
    }

    #[test]
    fn plural_categories_follow_cldr() {
        let cat = |l: &str, ns: &[&str]| ns.iter().map(|n| plural_category(l, n)).collect::<Vec<_>>();
        assert_eq!(cat("en", &["1", "1.0", "0", "2", "-1"]), ["one", "other", "other", "other", "one"]);
        assert_eq!(cat("de", &["1", "5"]), ["one", "other"]);
        assert_eq!(cat("fr", &["0", "1", "1.5", "2", "1000000"]), ["one", "one", "one", "other", "many"]);
        assert_eq!(cat("es", &["1", "1.0", "2", "2000000"]), ["one", "one", "other", "many"]);
        assert_eq!(cat("pl", &["1", "2", "4", "5", "12", "22", "25", "1.5"]), ["one", "few", "few", "many", "many", "few", "many", "other"]);
        assert_eq!(cat("pt-br", &["1", "2"]), ["one", "other"]);
        assert_eq!(cat("zh", &["1", "2"]), ["other", "other"]);
        assert_eq!(plural_category("en", "abc"), "other");
    }
}
