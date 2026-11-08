---
kind: reference
topic: providers
---

# LANG providers

*The outside services that translate. ao-lang keeps them in `specs/catalogs/translators.yaml` — one row per service with the env var its key is read from and its URL; no key is ever in the file. It has no `specs/provision/providers.yaml`.*

## The services

| Service | Row | Key from | Reached at |
|---|---|---|---|
| DeepL | `deepl` | `DEEPL_AUTH_KEY`, `DEEPL_API_KEY` | `api-free.deepl.com` (key ends `:fx`) or `api.deepl.com` |
| Google Gemini | `gemini` | `GEMINI_API_KEY`, `GOOGLE_API_KEY` | an OpenAI-compatible endpoint |
| OpenAI | `openai` | `OPENAI_API_KEY` | `api.openai.com` |
| Anthropic Claude | `anthropic` | `ANTHROPIC_API_KEY` | `api.anthropic.com` |
| local runtime (ollama) | `local` | none | `127.0.0.1:11434`, nothing leaves the host |

- `default: deepl`; every shipped language (`de fr es it pl pt zh`) maps to deepl.
- `aoex translate --engine` takes `claude` or `deepl` only; its default is the translation rules' `default_engine`, else `translate.engine` of `docs.yaml`.
- `aoex translate` does not read `translators.yaml`: the rows `gemini`, `openai`, `anthropic` and `local` are catalogued services no command calls.
- The provider framework ao-prvd points to this catalogue for translation ([`ao-prvd/docs/md/prvd.md`](../../../ao-prvd/docs/md/prvd.md)).
