---
kind: reference
topic: plans
---

# LANG plans

*ao-lang ships no plan. Translation runs on demand: `aoex translate` with `--estimate` first, then `--yes`. A translation run planned ahead stands in the workflow engine's plan like any other run ([`ao-wfen/docs/md/plans.md`](../../../ao-wfen/docs/md/plans.md)).*

## Before a run

- `aoex translate --estimate` gives the cost per kind × language × engine and sends nothing.
- `--budget-chars N` stops a run before it sends more characters than N.
