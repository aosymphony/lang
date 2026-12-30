---
kind: reference
topic: commands
---

# LANG commands

*lang has no commands of its own: it is the translation substrate (the catalogs and `lang-lib`), with no `aoex lang` command. The translation work is the command `aoex translate` of family ao ([`ao/docs/md/translation.md`](../../../ao/docs/md/translation.md)).*

## The library surface (`lang-lib`)

| Function | What it does |
|---|---|
| `languages()` | the embedded languages |
| `all_languages()` | the embedded ones plus the languages only the local overlay has |
| `catalog(lang)` | the English → `lang` map: the embedded catalog, the local layer over it, the improvement layer over that |
| `translate(lang, s)` | one string; the English original when no entry exists |
| `message_key(text)` | the catalog key of a message template (`re:` pattern when it has placeholders) |
| `overlay_dir()` | the local overlay directory |
| `problems_in(dir)` | what keeps a local layer from being used: one line per file that does not read or parse, and per entry that is no text |

## The command that does the translating — `aoex translate`

```sh
aoex translate --lang tr --estimate true                       # the cost; sends nothing
aoex translate --lang tr --kind messages,gui --yes true        # a recorded run
aoex translate --lang tr --kind docs --family wfen --yes true  # documents
aoex translate --status true --set all
```

- `--kind messages | gui | docs | help | all`; `--engine claude | deepl`.
- `aoex translate --help` lists every flag.

## In the GUI

- Configuration → message catalogue: add a language, define sets and rules, estimate, run, review ([`language-adaptation.md`](language-adaptation.md)).
