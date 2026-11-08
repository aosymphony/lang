---
kind: reference
topic: scripts
---

# LANG scripts

*ao-lang ships one script: the fleet's shell entry point. It has no cards, so it has no standalone shell forms and no generators.*

## The entry point

- `scripts/aoex.sh` — delegates to the fleet driver in `ao-ao/scripts`; every argument passes through.

```sh
scripts/aoex.sh lang test unit   # the lang-lib tests: every catalog parses, same keys, every message template has its entry
```

## What is not here

- The translation itself is `aoex translate` of family ao, from ao-ao (`scripts/aoex.sh ao translate` in an ao checkout): [`ao-ao/docs/md/translation.md`](../../../ao-ao/docs/md/translation.md).
