# PK-SIG-R · Independent review of AM1, the shared amendment for host operations and signal identity

> **Integrator note (Opus 5.5, lead, 15 December 2026).** Packet task PK-SIG-R, file written 08:56 UTC, sha256 of the
> original `b1449a322135acad…`. Private cache paths are rewritten as `CACHE/`; the milestone files stay in the cache.
> Manager ledger line: 09:05 THREAD PK-SIG-R STOPPED after RV2 · READY FOR VOTE once the AM1 r2 delta is applied to
> AM1 (still 3eba7347…, re-digest) with two wording fixes: (1) alpha 0 with any nonzero colour is invalid output,
> refused in all three editors; (2) the EC offer prints the Working Gamma actually used. Leads decide: zero-alpha
> light reject vs allow; confirmation per document (r2) vs per placement. **Delivered, not accepted.** Votes are in
> the V records; findings in the [register](../../LIMITS.md).

15 December 2026 · packet PK-SIG-R · Opus 5.5 Medium · plugins-effectcraft 212e73e0a0af · plugins-filmcraft
9a5b06ca4b9f · plugins-photocraft f488dbacd4bb · plugins-craft-libs 51a9d4eea55d. Inputs (sha256 prefix): AM1 3eba734758ddb944,
R41 97b9ec999aea53b2, R42 13cc16ef80f44687, D41 f77654499519b2d4, D42 386ec78bb6bb6699, cases.tsv 2b9705b1b5a2dbde
(equal to plugins-home ed2af48), D04r3 52645a8eb2d5255a, D08r3 6d5c00e90fc85354, D40r2 0bcc05c1246992d5.
Source reading and arithmetic only; nothing built or run.
Reviewer did not write AM1, D41 or D42. Milestones: PK-SIG-R-m1-citations.md to PK-SIG-R-m6-extras.md in this folder.

## Deciding finding

AM1 closes the D41/D42 thread almost completely. All 26 code locators are exact at the pins (count). All ten
round trips and every count reproduce (M2). Five of the six required changes of R41 and R42 are closed; the sixth
(R41 extent) is closed in rule with its fixture missing (M3). One real hole: on PhotoCraft straight integer
documents the rounded return **erases hidden paint at zero alpha** when a far halo tail rounds alpha to zero,
with no visible change and no notice (M4 #1). A one-sentence fix closes it.

## Strongest counterexample

PC U8, pixel (R 200, alpha 0) 20 px from a bright pixel, Glow σ 24. Halo alpha .001 < .00196 (arithmetic), so
the pixel is "changed", alpha rounds to 0, B3 stores black. Picture identical; stored words (200,0) → (0,0).

## Packet extras (detail in M6)

- **0 of 300**: reproduces, but by definition. Honest form: 0 of 214 writers refused by colour admission after one
  confirmation; 151 of 214 need it; 86 not tested (counts and arithmetic, cases loaded as a set, 300 unique ids).
- **Click cost**: one accept (plus one private preview render) per placement on default EC and PC, 0 on FC; 151
  across the case set; n per document with n placements; n again after a binding change (estimate, design
  reading). A per-document assignment would make it 1 per document.
- **C1-C7 against the pins**: all hold where checked. Not verified: EC HDR anchor (C6), EC and FC mask domains
  (C7), EC blur default edge (C3). Behaviour changes vs today: PC NaN → original becomes a refusal; PC selection
  mix moves from straight to linear associated, so plugin feathers differ from PC built-in feathers.
- **Untouched pixels**: bit-equal output is preserved (no). Below-visibility touches change stored words in two
  PC straight cases: zero-alpha hidden paint (fixable) and one-code colour rewrites at alpha 1/255 to 2/255
  (inherent; fixture and inspect count).

## Verdict per section

| Section | Verdict | Exact change |
|---|---|---|
| Joint edits C1-C7 | **Accept** | Re-cite D41 and D42 lines against the cur snapshot (+8 and +7) or name the raw-draft digests |
| Write-back rule 1-6 | **Revise** | Add to step 4: "A pixel whose stored alpha is zero before and after the finish keeps its native colour words." |
| B1 binding | Accept | none |
| B2 interpretation offer | Revise | Print EC Working Gamma in the offer; state the confirmation scope (placement or document) and what reconfirms |
| B3 equality and hidden paint | Revise | Same sentence as step 4 |
| B4, B5 arithmetic and matrices | Accept | Print that native FC HDR white enters as (1,1,.99999994) |
| Ten round trips | Accept | none; all reproduce |
| B6 recount | Revise | Use denominator 214, say the 0 holds by definition, add the click cost |
| S1-S8 equal demand | Accept | Add the R41 fixture: a layer smaller than the comp in each editor. Optionally defer S4 and S6 |
| O1-O6 operations | Accept | Define O4's sx, sy as O3's per-axis s |
| Revision policy | Accept | State "lifetime of the host product" as a keep cost |
| G1 first plugin | Revise | Concepts 18 (AU1 granularity: + Halo + output validity), not 17 |
| G2 inspect | Accept | Add Working Gamma to the EC line |
| Not in AM1 | Open | R42 peak memory per route; R41 case-class moves (PC030, PR063, PC012) |

## Three required changes

1. Step 4 and B3: keep native colour words where stored alpha is zero before and after. Fixture: PC U8 (200,α0)
   20 px from white, Glow σ 24, expected (200,0); a wrong implementation stores (0,0).
2. B6 and B2: restate 0/300 as 0/214 by definition, print the confirmation cost, and fix the confirmation scope
   (recommend per document; reconfirm on copy to another document, not on a parameter change).
3. Fix the 14 moved draft locators and add the two carried items as fixtures or tables: R41's smaller-layer extent
   fixture and R42's peak-memory figures.

## Ready for a two-lead vote?

**Yes for C1-C7 now**, each independently. **The write-back rule and B6 are ready once change 1 and 2 are made**;
both are wording, not new mechanisms. Not blocked.

## Vote sheet

| Decision | Chosen | Alternative | Only an installed-editor run can settle |
|---|---|---|---|
| C1 Glow cost | 5 direct, 7 converted | 4 and 6 kernel-only | real traversal count when checks fuse |
| C2 type name | bare Image | Image<Linear709> | none |
| C3 border | clear, full denominator | clamp edges | EC default edge mode of native blur |
| C4 integer finish | host offers, artist accepts | author permission | how often artists decline |
| C5 PC straight float | rounded registered return | equality gate | none (arithmetic settled) |
| C6 HDR anchor | 203 cd/m² = 1 | unspecified scale | EC HDR working-space anchor |
| C7 Mask | Data Mask in [0,1] | arbitrary Data | EC and FC mask domains |
| Zero-alpha hidden paint | preserve when alpha 0 before and after | store black | PC reload of hidden RGB after the finish |
| Confirmation scope | per document | per placement (AM1) | user friction in real documents |

## What I could not verify

EC HDR white anchor, EC and FC mask domains, EC native blur default edge, the sRGB curve against the pinned decode
(numpy pow stands in), BT.2087 coefficients beyond 4 decimals. No timing or memory measured.
