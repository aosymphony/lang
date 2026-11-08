---
kind: reference
topic: policies
---

# LANG policies

*ao-lang has no policies. It has no CLI, so there is no parameter policy and no `policy set|get` for it; the fleet policy is ao-clap's ([`ao-clap/docs/md/policies.md`](../../../ao-clap/docs/md/policies.md)).*

## What decides how translation is done

- `translators.yaml`: the default service (`default: deepl`) and the service per language (`by_language:`).
- The translation rules and language sets of `aoex translate` (`--rules`, `--set`), written by the message-catalogue window: [`language-adaptation.md`](language-adaptation.md).
- The review states of the improvement layer (reviewed, approved) decide which entries reach `$AO_DATA/lang/improve/`.
