# ao-lang — the translation substrate

`ao-lang` holds the fleet's language catalogs: per-language YAML maps
keyed by the **English source strings** (English is the source
language). The catalogs are the single source; every surface consumes
them.

| piece | what it is |
|---|---|
| **specs/catalogs/** | seven language catalogs `de.yaml`, `es.yaml`, `fr.yaml`, `it.yaml`, `pl.yaml`, `pt.yaml`, `zh.yaml` — `"English string": "translation"`; beside them `translators.yaml`, the catalogue of the translation services |
| **lang-lib** | embeds the catalogs (`include_str!`); `languages()`, `catalog(lang)`, `translate(lang, s)` |
| **live translation** | the family GUI daemon serves a catalog as JSON; the GUI's DOM translator replaces the displayed components' text in place — switching languages replaces the components of the previously chosen language |
| **local layers** | `$AO_DATA/lang/<code>.yaml` (the installation's machine adaptation — any language, e.g. `tr`) and `$AO_DATA/lang/improve/<code>.yaml` (reviewed / approved), read by `catalog()` over the embedded catalogue — see [Language adaptation](docs/md/language-adaptation.md) |
| **pre-translated components** | the second delivery mode the seam allows (follow-up): shipped component bundles per language |

> **substrate · embedded** · surfaces: embedded (`lang-lib`), served by the family GUI daemons

## Usage

```rust
use lang_lib::{catalog, translate, languages};

let de = catalog("de");            // English→German map (empty for "en"/unknown)
translate("de", "Runs");           // "Läufe"; unknown strings stay English
```

Adding a language: drop `specs/catalogs/<code>.yaml`, register it in
`lib/src/lib.rs`, and it appears in every GUI's language menu.

## Coverage

`scripts/check-coverage.sh [--lang LIST] [--max-missing N]` is the gate:
per language, how many GUI texts and message templates its catalogue
lacks (the translation status, nothing sent).

- A string added since the last translation stays English until a translator adds it.
- English only for now (user 2026-11-15): the fleet test `every_fleet_message_template_has_an_entry` reports a message without an entry and passes; `AO_LANG_COVERAGE=strict` makes it fail, for a translation run.
- Fill the gaps before a cut: `aoex translate --kind gui,messages --lang <lang>`.
- It needs `AO_DOCS_PYTHON` (a Python with PyYAML) and the ao-docs checkout beside this one.

## Family graphs

- Rust-dependents: ao-fgui (serves the catalogues to every GUI).
- msgh is not a dependent: message texts are translated through the overlay that `aoex translate --kind messages` writes.
- wf-dependencies: none.
