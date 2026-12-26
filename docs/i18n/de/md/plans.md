---
kind: reference
topic: plans
translated_from: {source: md/plans.md, sha256: 57ed7922f3dd33c293d6ffaa265d6117330cab2419a91e6788bbbc9a901e2115, lang: de}
---

# LANG-Pläne

*lang liefert keinen Plan. Übersetzung läuft bei Bedarf: `aoex translate` zuerst mit `--estimate`, dann mit `--yes`. Ein im Voraus geplanter Übersetzungslauf steht wie jeder andere Lauf im Plan der Workflow-Engine ([`wfen/docs/md/plans.md`](../../../wfen/docs/md/plans.md)).*

## Vor einem Lauf

- `aoex translate --estimate true` nennt die Kosten je Art × Sprache × Engine und sendet nichts.
- `--budget-chars N` stoppt einen Lauf, bevor er mehr als N Zeichen sendet.
