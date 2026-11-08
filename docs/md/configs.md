---
kind: reference
topic: configs
---

# LANG configuration

*What configures the translation substrate: the shipped catalogs, the local layers on an installation, two environment variables, and the key files of the translators.*

## The shipped catalogs — `specs/catalogs/`

| File | What it holds |
|---|---|
| `de.yaml`, `es.yaml`, `fr.yaml`, `it.yaml`, `pl.yaml`, `pt.yaml`, `zh.yaml` | `"English string": "translation"`, embedded in `lang-lib` |
| `translators.yaml` | the translation services: which env var holds each key, and its URL ([`providers.md`](providers.md)) |

- English is the source language; it has no catalog.
- A new shipped language: add `specs/catalogs/<code>.yaml` and register it in `lib/src/lib.rs`.

## The local layers — on an installation

| Path | What it holds |
|---|---|
| `$AO_DATA/lang/<code>.yaml` | the machine adaptation on site, any language |
| `$AO_DATA/lang/improve/<code>.yaml` | the reviewed and approved entries |
| `$AO_DATA/lang/costs.jsonl` | each applied translation run's characters and cost |

## Environment

| Variable | Meaning |
|---|---|
| `AO_LANG_OVERLAY` | the overlay directory, instead of `$AO_DATA/lang` |
| `AO_DATA` | the data root; default `/dat/ao` |

## The translators' keys

- Claude: `$AO_HOME/config/ai/keys.env`.
- DeepL: `$AO_HOME/config/docs/deepl.env`.
- Keys are never in a catalog and never in `~/.config`.
