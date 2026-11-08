---
kind: reference
topic: results
---

# LANG results

*ao-lang has no runs, so it records no results of its own. What a translation run leaves behind is written by `aoex translate` into ao-lang's layers.*

## What a translation run writes

| Result | Where |
|---|---|
| catalog entries for messages and GUI texts | `$AO_DATA/lang/<code>.yaml` on an installation, or the checkout's `specs/catalogs/<code>.yaml` |
| translated documents | `$AO_DATA/lang/docs/<family>/<lang>/…` on an installation |
| the run's characters and cost | `$AO_DATA/lang/costs.jsonl` |

- The `--out-dir auto|checkout|overlay|DIR` flag of `aoex translate` chooses where.
- Each entry keeps its state (shipped, machine, suggested, reviewed, approved): [`language-adaptation.md`](language-adaptation.md).
