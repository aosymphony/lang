---
translated_from: {source: ../README.md, sha256: b7c63d5c54ec854737594829d94b808ad1f99e7d5ed97ddc8d30ee9e56d58386, lang: de}
---

# lang — das Übersetzungssubstrat

lang enthält die Sprachkataloge der Flotte: YAML-Maps je Sprache,
deren Schlüssel die **englischen Quelltexte** sind (Englisch ist die
Quellsprache). Die Kataloge sind die einzige Quelle; jede Oberfläche nutzt
sie.

| Teil | was es ist |
|---|---|
| **specs/catalogs/** | sieben Sprachkataloge `de.yaml`, `es.yaml`, `fr.yaml`, `it.yaml`, `pl.yaml`, `pt.yaml`, `zh.yaml` — `"English string": "translation"`; daneben `translators.yaml`, der Katalog der Übersetzungsdienste |
| **lang-lib** | bettet die Kataloge ein (`include_str!`); `languages()`, `catalog(lang)`, `translate(lang, s)` |
| **Live-Übersetzung** | der GUI-Daemon der Familie liefert einen Katalog als JSON; der DOM-Übersetzer der GUI ersetzt den Text der angezeigten Komponenten an Ort und Stelle — ein Sprachwechsel ersetzt die Komponenten der vorher gewählten Sprache |
| **lokale Schichten** | `$AO_DATA/lang/<code>.yaml` (die maschinelle Anpassung der Installation — jede Sprache, zum Beispiel `tr`) und `$AO_DATA/lang/improve/<code>.yaml` (geprüft / freigegeben), von `catalog()` über dem eingebetteten Katalog gelesen — siehe [Sprachanpassung](docs/md/language-adaptation.md) |
| **vorübersetzte Komponenten** | die zweite Lieferart, die die Nahtstelle erlaubt (Folgeschritt): ausgelieferte Komponentenbündel je Sprache |

> **Substrat · eingebettet** · Oberflächen: eingebettet (`lang-lib`), ausgeliefert von den GUI-Daemons der Familien

## Nutzung

```rust
use lang_lib::{catalog, translate, languages};

let de = catalog("de");            // English→German map (empty for "en"/unknown)
translate("de", "Runs");           // "Läufe"; unknown strings stay English
```

Eine Sprache hinzufügen: `specs/catalogs/<code>.yaml` ablegen, in
`lib/src/lib.rs` registrieren, und sie erscheint im Sprachmenü jeder GUI.

## Abdeckung

`scripts/check-coverage.sh [--lang LIST] [--max-missing N]` ist das Gate:
je Sprache, wie viele GUI-Texte und Meldungsvorlagen ihrem Katalog
fehlen (der Übersetzungsstand, es wird nichts gesendet).

- Ein seit der letzten Übersetzung hinzugekommener Text bleibt englisch, bis ein Übersetzer ihn ergänzt.
- Vorerst nur Englisch: Der Flottentest `every_fleet_message_template_has_an_entry` meldet eine Meldung ohne Eintrag und besteht; `AO_LANG_COVERAGE=strict` lässt ihn für einen Übersetzungslauf fehlschlagen.
- Füllen Sie die Lücken vor einem Schnitt: `aoex translate --kind gui,messages --lang <lang>`.
- Es braucht `AO_DOCS_PYTHON` (ein Python mit PyYAML) und den Docs-Checkout neben diesem.

## Familiengraphen

- Rust-Abhängige: guip (liefert die Kataloge an jede GUI).
- msgh-lib (Feature `lang`, `AO_MSG_LANG`): die stderr-Zeile einer Katalogmeldung in der Sprache des Bedieners; das Journal bleibt englisch; Meldungstexte werden über die Überlagerung übersetzt, die `aoex translate --kind messages` schreibt.
- wf-Abhängigkeiten: keine.

## Diagramme

- Jedes Bild unten erzeugt `aoex diag` aus einer Quelle, die AO hält — nie von Hand gezeichnet; `aoex diag export --docs` auf dieser Seite zeichnet sie neu, und die Gate-Prüfung check-doc-diagrams der Flotte schlägt bei einem veralteten Bild fehl.
- Die Begriffe: Ein DAG (gerichteter azyklischer Graph) hat Pfeile in eine Richtung und keinen Pfad, der zurückführt — eine Karte, eine Build-Reihenfolge, eine Kette; ein DG (gerichteter Graph) darf einen haben — die Abhängigkeiten der Familien, ein Netzwerk, ein Zustandsautomat.

- Als UML-Komponente: was sie nutzt, wer sie nutzt, die Daemons, die sie mitbringt.

<!-- diag:view uml_component_lang -->
![UML: lang — Komponenten](docs/diagrams/types/uml_component_lang.svg)
