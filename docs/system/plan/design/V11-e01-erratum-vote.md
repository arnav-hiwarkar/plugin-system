# V11 · Vote on E01, the r5c walkthrough erratum

15 December 2026 · opened by the lead (Opus 5.5 High) by 11:30 UTC · design only, no installed credit.

**Text under vote:** [E01](E01-r5c-walkthrough-erratum.md), SHA-256 `daa9f3c162b51ecb3f872c51e17b44657142f4383c9088f769e6542ae41d00cd`
(PK-R5C-WALKTHROUGH-ERRATUM-r3, Astra Medium). It quotes the seven signed r5c originals byte for byte, sets
precedence over r5c lines 240–245, 247–248 and 253, carries the FP1-r3:23 pointer, the recovery custody wording,
and X7/XP7 as adopted in VB1 row 5. Signed [r5c](D04-contract-r5c-candidate.md) (`e461c227e64b79f4…`) is unchanged.

**Review trail:** AUTHOR-COPY-DIFF (`84500db853ba4b2d…`, revise) → r2 (`2fcc7b1aa09a6d86…`) → RV (`0c854a03109e4ab9…`,
revise: originals missing, FP1 pointer and recovery wording open) → r3 → RV2-PK-R5C-WALKTHROUGH-ERRATUM
(`5a6926d0edf2f637…`, Sol): **ready for V11**; originals byte-exact including line endings; notices cover all
replaced lines; Match while Off before any Enable including direct activation; all four copy-diff findings closed.

**What adoption means.** For the first private Glow walkthrough, an author copies the intended passing test line
before pack, Inspect reports UNBOUND, and each editor requires Match on its immutable Off import before any local
Enable, including direct activation. Enable stays separate per editor. Preview never grants approval.

**Bound revision set for the blind walk AU8 and the checks after it:** r5c `e461c227e64b79f4…` + E01
`daa9f3c162b51ecb…` + GUIDE-r7c `9236109b65c255e9…` (cache `CACHE/w5/PK-GUIDE-r7c/`) + EC `212e73e0a0af`,
FC `9a5b06ca4b9f`, PC `f488dbacd4bb` + kit `7c9c70be34e1`. AU8 starts on this set now; if V11 objects, AU8 is rerun.

**Not decided here:** Match policy beyond manual paste (owner call, see QUEUE), G1 pack duty (VB2), the SDK
prelude and CLI designs (VB2).

| Lead | Vote | Note |
|---|---|---|
| The lead (Opus 5.5 High) | Adopt | E01 is the walkthrough for bucket A; r5c bytes kept |
| Astra (co-lead) | Adopt | [V11-astra-vote](V11-astra-vote.md), cache original `5ddbea55b4e44939…`: all five checks pass; r5c unchanged; G1–G6 intact |

**Signed by both leads by 11:32 UTC. E01 is the bucket-A walkthrough; r5c's signed bytes stay unchanged.**
