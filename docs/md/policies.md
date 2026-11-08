---
kind: reference
topic: policies
---

# LANG policies

*ao-lang has no policies. It has no CLI, so there is no parameter policy and no `policy set|get` for it; the fleet policy is ao-clap's ([`ao-clap/docs/md/policies.md`](../../../ao-clap/docs/md/policies.md)).*

## What decides how translation is done

- `aoex translate --engine claude|deepl`, else the translation rules' `default_engine`, else `translate.engine` of `docs.yaml`: the service that translates.
- `translators.yaml` names a default service (`default: deepl`) and a service per language (`by_language:`); `aoex translate` does not read them.
- The translation rules and language sets of `aoex translate` (`--rules`, `--set`), written by the message-catalogue window: [`language-adaptation.md`](language-adaptation.md).
- The review states of the improvement layer (reviewed, approved) decide which entries reach `$AO_DATA/lang/improve/`.
