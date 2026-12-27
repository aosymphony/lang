---
kind: operations
translated_from: {source: md/language-adaptation.md, sha256: 2d3943b4ca8ce4b5df3697d29c65e3213dfd0da56cd3c4316a0c1d6e564d4a22, lang: de}
---

# Sprachanpassung

## Englisch ausliefern, vor Ort anpassen — was es kostet, wie man es ausführt, wie es besser wird

*Leser: Betreiber, Integratoren, Produktmanagement*

**aomation GmbH**

## Das Liefermodell

AO wird auf **Englisch** ausgeliefert. Jede andere Sprache ist eine **Anpassung**, die
eine Installation für sich selbst ausführt, mit ihrem eigenen Schlüssel für die
Übersetzungs-Engine: Ein Kunde, der die chinesische oder deutsche Version möchte,
führt die Sprachanpassung aus.

- **Jede Sprache**, keine feste Liste: Ein Kunde fügt `tr`, `nl`,
  `pt-br` … hinzu — eine Sprache ist ein Code (`tr`, `pt-br`, `zh-hant`) und eine
  lokale Katalogdatei.
- Die sieben Sprachen, die lang heute trägt (de es fr it pl pt zh), bleiben
  im Checkout als die **ausgelieferten Kataloge** für die Entwicklung; ein
  Build bettet sie ein.
- Die **Engine** ist `claude` oder `deepl` — die Engines des Dokumentübersetzers.
  Die Schlüssel bleiben im Konfigurationsordner von AO — `$AO_HOME/config/ai/keys.env`
  (Claude) und `$AO_HOME/config/docs/deepl.env` (DeepL) —, nie in
  `~/.config`, nie in einem Katalog.

## Die Ebenen

Jeder Text jeder Sprache kommt aus der höchsten Ebene, die ihn hat:

| Ebene | wo | geschrieben von | ausgeliefert |
|---|---|---|---|
| **shipped** | im Build eingebettet (`lang-lib`) oder `lang/specs/catalogs/<lang>.yaml` eines Checkouts | der Entwicklung | immer |
| **local** (maschinell) | `$AO_DATA/lang/<lang>.yaml` | dem Übersetzer vor Ort (die Anpassung) | immer |
| **improvement** | `$AO_DATA/lang/improve/<lang>.yaml` | Menschen: eine Bearbeitung, ein angenommener Vorschlag, eine Freigabe | wenn *reviewed* oder *approved* |

`lang_lib::catalog()` liest alle drei:

- die lokale Überlagerung über dem eingebetteten Katalog;
- die Verbesserungsebene über beiden;
- so sehen die Live-Übersetzung der GUI (`/api/v1/lang/<lang>`) und jeder andere Leser eine Anpassung ohne Neubau;
- `AO_LANG_OVERLAY` nennt ein anderes Überlagerungsverzeichnis als `$AO_DATA/lang`.

Die **Ausweichkette** (`lang_lib::fallback_chain`):

- eine regionale oder Schriftvariante liest ihre Grundsprache unter sich: `pt-br` → `pt` → Englisch, `zh-hant` → `zh` → Englisch;
- die Dateien einer Variante enthalten nur, was von ihrer Grundsprache abweicht;
- `$AO_DATA/lang/fallback.yaml` nennt eine andere Kette für einen Code: `gl: [es, pt]`;
- jede Sprache der Kette bringt ihre drei Ebenen mit; die verlangte Sprache gewinnt;
- Englisch, die Quellsprache, beendet jede Kette.

**Zahlen, Daten und Größen in der Sprache des Lesers** (`lang_lib::format`, Daten aus CLDR 47 eingebettet, kein ICU zur Laufzeit):

| Funktion | en | de | fr |
|---|---|---|---|
| `format_int` | 1,234,567 | 1.234.567 | 1 234 567 (schmales geschütztes Leerzeichen) |
| `format_number` (2 Nachkommastellen) | 1,234.5 | 1.234,5 | 1 234,5 |
| `format_percent` | 12.5% | 12,5 % | 12,5 % |
| `format_bytes` | 1.5 GiB | 1,5 GiB | 1,5 GiB |
| `format_date` kurz | 12/23/2026 | 23.12.2026 | 23/12/2026 |
| `format_date` lang | December 23, 2026 | 23. Dezember 2026 | 23 décembre 2026 |
| `format_time` | 3:04 PM | 15:04 | 15:04 |

- Die ausgelieferten Sprachen haben ihre Daten (`pt` ist europäisches Portugiesisch, wie sein Katalog); eine regionale Variante nimmt ihre Grundsprache; jede andere Sprache formatiert wie Englisch.
- Spanisch, Polnisch und Portugiesisch lassen eine vierstellige Zahl ungruppiert (die Mindestziffern der CLDR für die Gruppierung).
- `plural_category(lang, "2")` liefert die Pluralkategorie der CLDR — `one`, `few`, `many`, `other` (Polnisch `few` für 2–4, `many` für 5–21 …); danach wählt eine pluralfähige Meldungssyntax aus.
- Die Meldungssyntax, die das nutzt (MessageFormat 2.0 oder Fluent), ist noch offen; bis dahin hat ein Katalogwert keine Pluralvarianten.

**Kontextschlüssel** — ein englischer Text mit zwei Bedeutungen:

- „Status“ eines Laufs und „Status“ eines Kontos brauchen in einer Sprache womöglich zwei Wörter;
- der Katalog enthält je Bedeutung einen Eintrag mit dem Schlüssel `<context>|<English>`: `run.status|Status`, `account.state|Status`;
- ein Kontext besteht aus Kleinbuchstaben, Ziffern, `.`, `_`, `-` und beginnt mit einem Buchstaben;
- die GUI nennt den Kontext eines Elements (und alles darin) in `data-i18n-ctx="run.status"`; der DOM-Übersetzer nimmt zuerst den Eintrag des Kontexts, sonst den einfachen;
- `lang_lib::translate_ctx` und `translate_in` tun dasselbe für ein Programm;
- das Englisch jedes Kontextschlüssels behält einen einfachen Eintrag daneben (ein Unit-Test hält die ausgelieferten Kataloge daran);
- der Export nach PO schreibt den Kontext als `msgctxt`, der nach XLIFF als `name` der Einheit.

Ein **erneuter Lauf der maschinellen Anpassung berührt nie die Verbesserungsebene**:
Der Übersetzer schreibt die lokale Ebene, Menschen schreiben die
Verbesserungsebene. In einem Checkout kann ein verbesserter Eintrag in den
ausgelieferten Katalog **hochgestuft** werden.

Dokumente folgen derselben Regel: Ein Zwilling ist `docs/i18n/<lang>/…` in einem
Checkout oder `$AO_DATA/lang/docs/<family>/<lang>/…` auf einer Installation;
das Dokumentfenster liefert aus, was davon existiert.

## Jeder Eintrag kennt seinen Zustand

| Zustand | Bedeutung |
|---|---|
| shipped | der Katalog, den der Build trägt |
| machine | die maschinelle Übersetzung der Installation |
| suggested | ein Vorschlag (das „das liest sich falsch“ eines Lesers, ein KI-Review) — nicht ausgeliefert, bis er geprüft ist |
| reviewed | eine Person hat ihn geschrieben oder angenommen |
| approved | eine zweite Person hat ihn freigegeben (die Berechtigung `approve` — die Rolle `approver`; nie der eigene Text des Autors, wenn der Bestand Konten hat) |

Jeder Verbesserungseintrag hält seinen Autor, sein Datum, den Text, den er
verbessert hat (das Fenster zeigt den Unterschied), und wer ihn freigegeben hat, fest.

## Die Qualitätsprüfungen

Günstig und automatisch, bei jeder Übersetzung, im Fenster gezeigt:

- **Platzhalter** — die Platzhalter `{name}` einer Meldung bleiben erhalten (`$1`,
  `$2` … im Wert eines Musters); ein Wert, der einen verliert, wird abgelehnt,
  bevor er geschrieben wird;
- **Markup** — Code-Markierungen, Fettmarkierungen und Tags so viele wie im Englischen;
- **Terminologie** — die Begriffe der Flotte (run, chain, package, policy …)
  so, wie das Glossar sagt: die kuratierten `terms.<lang>` des Dokumentübersetzers und
  jeder freigegebene Begriff der Verbesserungsebene;
- **Konsistenz** — dasselbe Englisch auf dieselbe Weise übersetzt;
- **Länge / Nutzbarkeit** — ein GUI-Text, der über den Platz hinauswächst, an dem er
  gezeigt wird (eine Schaltfläche, ein Spaltenkopf), eine Meldung, die nicht eine Zeile ist;
- **nicht übersetzt und falsche Schrift** — stehen gelassenes Englisch, ein chinesischer
  Text ohne chinesische Zeichen, CJK, wo es nicht hingehört.

Die **Punktzahl** einer Sprache und Art ist *Abdeckung × sauber*: der Anteil der
vorhandenen Texte mal der Anteil davon ohne Befund. Das Fenster
zeigt sie neben den Anteilen shipped · machine · suggested · reviewed ·
approved.

## Was es kostet

Das Panel **$** des Fensters und `GET /api/v1/translations/costs?lang=<code>`
zählen, was fehlt, und bepreisen es mit der Preistabelle des Dokumentübersetzers
(`docs/site/docs.yaml` `translate.prices`; prüfen Sie die Preisseiten,
bevor Sie entscheiden). Für eine Sprache, die **noch nicht da ist**, ist das die ganze
Flotte:

Ein Beispiel, was das Hinzufügen einer Sprache (`tr`) zur ganzen Flotte kostet, wie
das Fenster es zählt (USD, Claude = claude-sonnet-5-5 über Message Batches; Mengen
und Preise sind die der Zählung — das Fenster zeigt die aktuellen):

| Teil | Einträge / Seiten | Zeichen | claude | deepl |
|---|---|---|---|---|
| Meldungen (eindeutige Vorlagen) | 572 | 35.945 | $0.16 | $0.90 |
| GUI-Texte | 2.363 | 147.552 | $0.67 | $3.69 |
| **Meldungen + GUI-Texte** | **2.935** | **183.497** | **$0.83** | **$4.59** |
| Dokumente (README + docs/md jeder Familie) | 429 Seiten | 8.137.353 | $27.14 | $203.43 |
| **alles** | | **8.320.850** | **$27.98** | **$208.02** |

Die Zahlen lesen:

- Die Zahl der Dokumente zählt die ganzen Bytes der Seiten; der Übersetzer sendet nie Codeblöcke, Links, Pfade oder Front Matter, daher ist das, was er sendet, weniger.
- Die Zahl von DeepL ist nur sein Nutzungspreis (plus die Grundgebühr des Plans).
- Die **Sprache des Produkts** — Meldungen und GUI-Texte — kostet mit Claude etwa einen US-Dollar je Sprache.
- Die Kosten liegen bei den Dokumenten; sie können je Familie angepasst werden (`--only`), so wie ein Kunde sie braucht.
- Das Übersetzungsgedächtnis sendet nichts, was es schon übersetzt hat, daher kostet ein erneuter Lauf nach einem Release nur das, was sich geändert hat.
- Die tatsächlichen Zeichen und Kosten jedes angewendeten Laufs werden in `$AO_DATA/lang/costs.jsonl` aufbewahrt und im Fenster gelistet.

## Wie man es ausführt

**Im Fenster** (Configuration → message catalogue, `/chains?go=msgcat`):

1. **$** → den Code tippen (`tr`) → *≈ cost*, dann *＋ add the language*.
2. **⚖** → eine Menge (`all` ist eine; definieren Sie andere, zum Beispiel `eu: [de, fr, it, pl, pt, es]`)
   und eine Regel `english → tr` (oder eine Menge), Art messages · GUI texts ·
   documents · all, Familie all oder eine, Engine claude oder deepl → *save*.
3. **≈** an der Regel: die Schätzung — die eigene des Fensters und das
   `--estimate` des Übersetzers —, dann *confirm and run*: ein aufgezeichneter Lauf im
   Lauf-Fenster; die Tabelle aktualisiert sich, wenn er endet.
4. Prüfen: die Sprache im Kopf **language** wählen, *state:
   suggested / unreviewed / findings*, ▸ eine Zeile — bearbeiten, annehmen, ablehnen,
   freigeben; Sammelaktionen wirken auf alles Gezeigte.

**Auf der Kommandozeile** — DAS Übersetzungskommando der Familie ao, `aoex
translate` (alle Arten, beliebige Sprachen, die Mengen und Regeln, der Status, die
Kosten; siehe Familie ao [Translation — `aoex translate`](../../../ao/docs/md/translation.md)):

```
aoex translate --lang tr --estimate true                       # messages, GUI texts, documents
aoex translate --lang tr --kind messages,gui --yes true        # a recorded run, its cost kept
aoex translate --lang tr --kind docs --family wfen --yes true  # documents, into $AO_DATA/lang/docs
aoex translate --rules true --rule <name> --estimate true           # a stored rule, as the window applies it
aoex translate --status true --set all
```

Die Regeln und Mengen, die das Fenster schreibt, liegen neben den Katalogen —
`specs/catalogs/translation-rules.yaml` und `language-sets.yaml` des
lang-Checkouts oder `$AO_DATA/lang/` auf einer Installation —, und das
Kommando liest dieselben.

## Der KI-Review-Durchgang

Mit `aoex translate --review true --lang <lang>` liest ein zweites Modell jeden
Katalogeintrag neben seinem Englisch:

- es bewertet Genauigkeit, Flüssigkeit und Passung; unter `--review-threshold` schlägt es einen besseren Text vor, mit Begründung und Rückübersetzung;
- ein Vorschlag landet in der Verbesserungsebene als *suggestion* — eine Person nimmt ihn an oder lehnt ihn ab, vorher wird nichts ausgeliefert;
- `--review-scope machine` (der Standard) lässt aus, was eine Person geprüft oder freigegeben hat, `all` nimmt auch das;
- ein Vorschlag, der einen Platzhalter verliert, wird abgelehnt; die Engine ist claude, DeepL hat keinen Review-Modus;
- `--estimate true` zählt und sendet nichts, `--yes true` führt aus.

## Was nicht gebaut ist

- das „das liest sich falsch“ eines Lesers von überall in der GUI: Die API
  (`POST /api/v1/translations/suggest`) und das 💬 des Fensters gibt es, die
  Aktion beim Darüberfahren an Ort und Stelle ist nicht gebaut;
- Hilfe und Man-Pages, Kartenbeschreibungen, das Parametervokabular,
  Einstellungen, Katalog- und Szenariotexte werden nur lesend gelistet — sie haben
  keinen Lokalisierungsweg (Katalogschlüssel + gen-man je Sprache + das
  `--help` des Routers je `AO_LANG` würden einen daraus machen).
