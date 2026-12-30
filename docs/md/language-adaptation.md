---
kind: operations
---

# Language adaptation

## Ship English, adapt on site — what it costs, how to run it, how it gets better

*Consumers: operators, integrators, product management*

**aomation GmbH**

## The delivery model

AO ships **English**. Every other language is an **adaptation** an
installation runs for itself, with its own translation-engine key: a
customer who wants the Chinese or German version runs the language
adaptation.

- **Any language**, not a fixed list: a customer adds `tr`, `nl`,
  `pt-br` … — a language is a code (`tr`, `pt-br`, `zh-hant`) and a
  local catalogue file.
- The seven languages lang carries today (de es fr it pl pt zh) stay
  in the checkout as the **shipped catalogues** for development; a
  build embeds them.
- The **engine** is `claude` or `deepl` — the docs translator's engines.
  The keys stay in AO's config folder — `$AO_HOME/config/ai/keys.env`
  (Claude) and `$AO_HOME/config/docu/deepl.env` (DeepL) — never in
  `~/.config`, never in a catalogue.

## The layers

Every text of every language comes from the highest layer that has it:

| layer | where | written by | served |
|---|---|---|---|
| **shipped** | embedded in the build (`lang-lib`), or `lang/specs/catalogs/<lang>.yaml` of a checkout | development | always |
| **local** (machine) | `$AO_DATA/lang/<lang>.yaml` | the translator on site (the adaptation) | always |
| **improvement** | `$AO_DATA/lang/improve/<lang>.yaml` | people: an edit, an accepted suggestion, an approval | when *reviewed* or *approved* |

`lang_lib::catalog()` reads all three:

- the local overlay over the embedded catalogue;
- the improvement layer over both;
- so the GUI's live translation (`/api/v1/lang/<lang>`) and every other reader see an adaptation without a rebuild;
- `AO_LANG_OVERLAY` names another overlay directory than `$AO_DATA/lang`.

A local file that does not read or parse is said once on stderr with its reason, and
the shipped catalogue stands; one entry that is no text costs only itself.

The **fallback chain** (`lang_lib::fallback_chain`):

- a regional or script variant reads its base language beneath it: `pt-br` → `pt` → English, `zh-hant` → `zh` → English;
- a variant's files hold only what differs from its base language;
- `$AO_DATA/lang/fallback.yaml` names another chain for a code: `gl: [es, pt]`;
- each language of the chain brings its three layers; the language asked for wins;
- English, the source language, ends every chain.

**Numbers, dates and sizes in the reader's language** (`lang_lib::format`, CLDR 47 data embedded, no ICU at run time):

| function | en | de | fr |
|---|---|---|---|
| `format_int` | 1,234,567 | 1.234.567 | 1 234 567 (narrow no-break space) |
| `format_number` (2 fraction digits) | 1,234.5 | 1.234,5 | 1 234,5 |
| `format_percent` | 12.5% | 12,5 % | 12,5 % |
| `format_bytes` | 1.5 GiB | 1,5 GiB | 1,5 GiB |
| `format_date` short | 12/23/2026 | 23.12.2026 | 23/12/2026 |
| `format_date` long | December 23, 2026 | 23. Dezember 2026 | 23 décembre 2026 |
| `format_time` | 3:04 PM | 15:04 | 15:04 |

- The shipped languages have their data (`pt` is European Portuguese, as its catalogue); a regional variant takes its base language; any other language formats as English.
- Spanish, Polish and Portuguese leave a four-digit number ungrouped (CLDR's minimum grouping digits).
- `plural_category(lang, "2")` answers CLDR's plural category — `one`, `few`, `many`, `other` (Polish `few` for 2–4, `many` for 5–21 …); what a plural-aware message syntax selects on.

**Word forms of a number** — a value of a `re:` key may be written in Unicode MessageFormat 2:

```text
.input {$_1 :number} .match $_1 one {{{$_1} dzień temu}} * {{{$_1} dni temu}}
```

- `$_1` … are the groups of the key (`$1` … in a plain value);
- `.input {$_1 :number}` declares a number, `.input {$_1 :string}` a text (a gender, a state);
- `.match` names what is selected on; a key is the value itself (`0`), a plural category (`one`, `few`, `many`) or `*`, which every `.match` needs;
- a number is written as the language writes it (`1.234`);
- `\{ \} \| \\` write the character itself;
- a form may leave out only the group it matches on; the message catalogue window refuses a value that does not read;
- not built: `.local`, markup, options, attributes.

**Context keys** — one English string with two meanings:

- "Status" of a run and "Status" of an account may need two words in a language;
- the catalogue holds one entry per meaning, keyed `<context>|<English>`: `run.status|Status`, `account.state|Status`;
- a context is lowercase letters, digits, `.`, `_`, `-`, starting with a letter;
- the GUI names the context of an element (and everything inside it) in `data-i18n-ctx="run.status"`; the DOM translator takes the context's entry first, else the plain one;
- `lang_lib::translate_ctx` and `translate_in` do the same for a program;
- every context key's English keeps a plain entry beside it (a unit test holds the shipped catalogues to it);
- the export to PO writes the context as `msgctxt`, to XLIFF as the unit's `name`.

A **re-run of the machine adaptation never touches the improvement
layer**: the translator writes the local layer, people write the
improvement layer. In a checkout an improved entry can be **promoted**
into the shipped catalogue.

Documents follow the same rule: a twin is `docs/i18n/<lang>/…` in a
checkout, or `$AO_DATA/lang/docs/<family>/<lang>/…` on an installation;
the documents window serves whichever exists.

## Every entry knows its state

| state | meaning |
|---|---|
| shipped | the catalogue the build carries |
| machine | the installation's machine translation |
| suggested | a proposal (a reader's "this reads wrong", an AI review) — not served until reviewed |
| reviewed | a person wrote or accepted it |
| approved | a second person approved it (the `approve` permission — the `approver` role; never the author's own text when the estate has accounts) |

Each improvement entry records its author, its date, the text it
improved on (the window shows the difference) and who approved it.

## The quality checks

Cheap and automatic, on every translation, shown in the window:

- **placeholders** — a message's `{name}` placeholders survive (`$1`,
  `$2` … in a pattern's value); a value that drops one is refused before
  it is written;
- **markup** — code marks, bold marks and tags as many as in English;
- **terminology** — the fleet's terms (run, chain, package, policy …)
  as the glossary says: the docs translator's curated `terms.<lang>` and
  every approved term of the improvement layer;
- **consistency** — the same English, translated the same way;
- **length / usability** — a GUI text that grows past where it is shown
  (a button, a column head), a message that is not one line;
- **untranslated and wrong script** — English left in place, a Chinese
  text without Chinese characters, CJK where it does not belong.

The **score** of a language and kind is *coverage × clean*: the share of
texts present, times the share of those without a finding. The window
shows it beside the share shipped · machine · suggested · reviewed ·
approved.

## What it costs

The window's **$** panel and `GET /api/v1/translations/costs?lang=<code>`
count what is missing and price it with the docs translator's price table
(`docs/site/docs.yaml` `translate.prices`; check the pricing pages
before deciding). For a language **not here yet**, that is the whole
fleet:

An example of what adding one language (`tr`) to the whole fleet costs, as
the window counts it (USD, Claude = claude-sonnet-5-5 over Message Batches;
the counts and the prices are those of the count — the window shows the
current ones):

| part | entries / pages | characters | claude | deepl |
|---|---|---|---|---|
| messages (unique templates) | 572 | 35,945 | $0.16 | $0.90 |
| GUI texts | 2,363 | 147,552 | $0.67 | $3.69 |
| **messages + GUI texts** | **2,935** | **183,497** | **$0.83** | **$4.59** |
| documents (README + docs/md of every family) | 429 pages | 8,137,353 | $27.14 | $203.43 |
| **everything** | | **8,320,850** | **$27.98** | **$208.02** |

Reading the figures:

- The documents' figure counts the pages' whole bytes; the translator never sends code blocks, links, paths or front matter, so what it sends is less.
- DeepL's figure is its usage price only (plus the plan's base fee).
- The **language of the product** — messages and GUI texts — costs about one US dollar per language with Claude.
- The documents are where the cost is; they can be adapted per family (`--only`) as a customer needs them.
- The translation memory sends nothing it has translated before, so a re-run after a release costs only what changed.
- Each applied run's actual characters and cost are kept in `$AO_DATA/lang/costs.jsonl` and listed in the window.

## How to run it

**In the window** (Configuration → message catalogue, `/chains?go=msgcat`):

1. **$** → type the code (`tr`) → *≈ cost*, then *＋ add the language*.
2. **⚖** → a set (`all` is one; define others, e.g. `eu: [de, fr, it, pl, pt, es]`)
   and a rule `english → tr` (or a set), kind messages · GUI texts ·
   documents · all, family all or one, engine claude or deepl → *save*.
3. **≈** on the rule: the estimate — the window's own and the
   translator's `--estimate` — then *confirm and run*: a recorded run in
   the runs window; the table refreshes when it ends.
4. Review: pick the language in the **language** head, *state:
   suggested / unreviewed / findings*, ▸ a row — edit, accept, reject,
   approve; bulk acts on everything shown.

**On the command line** — THE translate command of family ao, `aoex
translate` (all kinds, any languages, the sets and rules, the status, the
costs; see family ao [Translation — `aoex translate`](../../../ao/docs/md/translation.md)):

```
aoex translate --lang tr --estimate true                       # messages, GUI texts, documents
aoex translate --lang tr --kind messages,gui --yes true        # a recorded run, its cost kept
aoex translate --lang tr --kind docs --family wfen --yes true  # documents, into $AO_DATA/lang/docs
aoex translate --rules true --rule <name> --estimate true           # a stored rule, as the window applies it
aoex translate --status true --set all
```

The rules and sets the window writes live beside the catalogues —
`specs/catalogs/translation-rules.yaml` and `language-sets.yaml` of the
lang checkout, or `$AO_DATA/lang/` on an installation — and the
command reads the same ones.

## The AI review pass

`aoex translate --review true --lang <lang>` lets a second model read each
catalogue entry beside its English:

- it scores accuracy, fluency and fit; below `--review-threshold` it proposes a better text with its reason and a back-translation;
- a proposal lands in the improvement layer as a *suggestion* — a person accepts or rejects it, nothing is served before;
- `--review-scope machine` (the default) leaves out what a person reviewed or approved, `all` takes those too;
- a proposal that drops a placeholder is refused; the engine is claude, DeepL has no review mode;
- `--estimate true` counts and sends nothing, `--yes true` runs.

## What is not built

- a reader's "this reads wrong" from anywhere in the GUI: the API
  (`POST /api/v1/translations/suggest`) and the window's 💬 exist, the
  in-place hover action is not built;
- help and man pages, card descriptions, the parameter vocabulary,
  settings, catalogue and scenario texts are listed read-only — they have
  no localisation path (catalogue keys + gen-man per language + the
  router's `--help` per `AO_LANG` would make them one).
