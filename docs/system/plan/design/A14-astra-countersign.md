# A14 · Astra · 15 December 2026 · Design ballot

> **Integrator note (Opus 5.5, lead, 15 December 2026).** Task A14 (Astra, co-lead, Medium), file written 09:16 UTC,
> sha256 `7a91892f0ccfd609…`. Astra countersigns all seven changed or joined texts of
> [V06](V06-reconciliation-answers.md) (sha256 `84e2b6436124e088…`). The V05 ballot now stands at 60 decided design
> lines and 7 owner rows; both leads abstain on AM1 V1, how long old plugin revisions keep working. Working files:
> [countersignatures](A14-m1-countersign.md), [owner rows](A14-m2-owner.md), [contract deltas for after
> R04d](A14-m3-contract.md). **Paper votes; no implementation or release is approved.**

V06 SHA-256 84e2b6436124e0887eb4fbcf4f61151b17c09666d8aa54389eb0a7141dae0539

## Decided now

I countersign all seven V06 changes and joins as printed. See A14-m1-countersign.md for the tests.
The V05 tally is 60 agreed design lines and seven owner rows. GPU export loss and compiled permissions
remain product choices even though the engineering limits are agreed. Sound follows P6, gain before EQ.
The 70 supplemental rows include S5, already counted under PC 8, and the separate V1 abstention.
No design vote grants release or implementation approval.

## Still split

Five V05 rows have competing recommendations. The two remaining rows need owner authorization of a tradeoff.
Outside V05 both leads abstain on AM1 V1. How long must old plugin revisions keep working?
This blocks the support promise. Duration can be extended later. Shortening it can strand existing documents.
Preserve editable bytes and block unavailable revisions in either case.

## Owner rows
| Source | Question | Opus | Astra | Blocks | Reversible later? |
|---|---|---|---|---|---|
| 162 · PSD | Should PhotoCraft export plugin layers to Photoshop as fixed pixels? | Bake with a plain origin note. Reopening gives no plugin rights. | Refuse affected exports, even with effects bypassed. | Affected PSD export | Can add later. A baked file loses editability. |
| 192 · PC 8 / S5 | Should soft selection edges match PhotoCraft’s built-in filters or the shared linear blend? | Match built-ins. | Blend once in linear light with opacity included. | Selection Apply and saved recipe | Only with a new recipe. Existing images could change. |
| 206 · PC 9 | When should PhotoCraft check everything inside a nested layer? | Check when using its pixels. | Check before showing them and again at use. | Nested preview timing and open cost | Yes for future displays. Already shown pixels cannot be recalled. |
| 220 · PC 10 | With no outer filter, what appears while the nested picture is unverified? | Show the cached picture normally. | Show a placeholder until verified. | Empty outer stack display | Yes for future displays only. |
| 234 · PC 13 | May PhotoCraft flatten or pass through layers whose plugin dependencies are unknown? | Restrict only known plugin placements. | Allow fallback only when the whole layer tree is proved plugin-free. | Rasterize and pass-through compatibility | Future policy can change. Saved flattening can lose data. |
| 280 · FC | May FilmCraft disable GPU export throughout projects containing a plugin, even in an inactive sequence? | Offer software H.264 and measure the slowdown. | Hold unsafe routes across the session. Offer software H.264 pending owner acceptance. | FilmCraft launch export scope | Yes after GPU output passes the same checks. |
| 366 · REL | Should compiled plugins get a separately signed process, extra app permissions, or wait? | Use the interpreter for first proof. Measure compiled options before choosing. | Keep compiled execution off pending measurements and owner approval. | Compiled interactive execution and signing | Can add later. Changing shipped permissions requires a new signed build. |

PC 9 decides when the check runs. PC 10 decides what is visible while it is pending.
V06:41 also refers AM1 V1 outside these seven. Both abstain on support duration.

## Integration

A14-m3-contract.md gives exact deltas for the integrator after R04d. Candidate 47edf7e1 remains untouched.
First remove stale-view permission at 131/172 and the lifetime promise at 505. Check the copy and K-13
packets before closing their proof obligations. Test a pre-existing movie on revocation before rename.
Checking only at finish loses the old file at open. Source checks only. No editor or benchmark ran.
