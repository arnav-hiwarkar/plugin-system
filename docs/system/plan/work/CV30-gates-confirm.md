# CV30 · AE029 and PR071 round 18 correctness

13 December 2026 UTC. Reviewed the two candidate rows and the committed PX18b report at plugins-home
`395bf30`. The row hashes from `xtask joins docs --hash` match both candidate manifests. AX3's and AX4's
strength escapes fail the new fixed net. I found no escape from an enumerated closure or eight-draw pass
probability above 0.05 outside the declared residuals among the implementations examined. The draw-only
binary16 control meets 0.95 using the free strengths alone. This is a paper review of rendering checks.
[AE029 row 30](PX18-pixel-round18/effectcraft.tsv#L30) · [PR071 row 71](PX18-pixel-round18/filmcraft.tsv#L71)
· [PX18b](PX18-pixel-round18/report.md) · [X70 and X71](../README.md#x70--close-each-fault-axis)

## 1. Pass · strength net and AX3/AX4 closures

**Measured.** The deciding [Range] clause covers each fixed strength from exact f32 0 through exact f32 1.
The largest gap in 1,001 stored ticks is **0.001000046730 strength**, so every interval wider than 0.0011
contains a stored tick. The stated strength cutoff is conservative by 0.000099953270. Real ticks have pitch
0.001, and nearest-f32 storage increases a gap by at most two half-ULPs. The separate row δ of **0.01201
linear channel units** governs the RGB/alpha ramp. Its numeral is larger, and a strength interval must be
judged against the strength net in its own units. At exactly 0.0011 the net also contains a tick, even
though the credit sentence uses “wider than.” [X70(2)](../README.md#x70--close-each-fault-axis)
· [PX18b strength witnesses](PX18-pixel-round18/report.md#L11)

| Finding | Result in the independent bright clear-neighbour model | Deciding clause |
|---|---|---|
| AX3 guest snaps to 0.005 multiples within 0.0015 | **Pass.** 400 of 1,001 fixed strengths reject it per row. At f32(0.331), snapping to f32(0.330) changes the clear neighbour of isolated red 2 by 0.000111110508 linear. The fixed ramp independently exposes the snap. | [Range] includes 0.331 and checks the whole plane within 1e-5. The near-grid draw exclusion is gone. |
| AX4 caps strength at 0.5, holds 0.398 in (0.398,0.5), or holds 0.5 in (0.5,1) | **Pass.** 500, 101 and 499 fixed strengths respectively reject these three faults on each row. The cap alone changes the bright neighbour at 1 by 0.5 linear on AE029 and about 0.833333 on PR071. The eight-draw pass probability for each of the three is zero. | [Range] includes 0.399–0.499, 0.501–0.999 and 1. The full [0,1] credit sentence settles AX4's scope question. |
| Endpoint changes 0 to 0.0005 or 1 to 0.999 | **Pass.** One fixed strength rejects each per row. Both endpoint words are exact. | [Range] starts at `00000000` and ends at `3f800000`. |
| AX3's separate PR071 [9,10] binary16 exclusion | **Pass.** The proposal domain contains all 1,048,577 f32 words in [9,10]. Reference saturation can reweight the admitted words. The proposal contains no half-precision hole, and the inherited fixed off-half impulse and ramp still exercise the numerical fault. | [Plates], [Range] and [Admission]. |

[AX3](AX3-carveout-check.md#L16) · [AX4](AX4-escape-confirm.md#L24) · [PX18b replay rules](PX18-pixel-round18/report.md#L47)

**Pass · residual.** Snapping within 0.0009 of each 0.005 centre passes all net samples. Around a centre,
the two error bands are separated by an interval with error at most 1e-5, including the exact centre.
Each connected above-tolerance band has width below 0.0009 and lies between net points. The full
1.8-thousandth snap window includes that central gap. This fault and rounding to the net itself fall
under the stated residual. The free strengths still give the measured exposure below.
[PX18b](PX18-pixel-round18/report.md#L28)

## 2. Pass · live-draw probability

**Measured.** I counted each distribution exactly in the bright clear-neighbour model from the report.
The probe splits each domain into monotonic rounding cells, applies separate f32 operations
`h=(s/9)·excess`, and counts samples with absolute red error above 1e-5. A red comparison avoids loss
of sensitivity when alpha saturates. Each draw contains one independent sample from each free domain.
With hit counts `u` and `b`, the eight-draw pass probability is
`[(1−u/16,777,217)(1−b/1,065,353,217)]^8`. Fixture admission never redraws either free strength.
[PX18b distributions and admission](PX18-pixel-round18/report.md#L47)

| Fault and witness | Hits on 2⁻²⁴ grid | Hits on f32 words | Eight-draw pass |
|---|---:|---:|---:|
| 0.0009 snap, AE029 red 10 | 5,972,718 | 79,974,921 | 0.0158472 |
| 0.0009 snap, PR071 red 16 | 5,999,590 | 86,278,376 | 0.0147572 |
| Draw-only binary16 nearest-even, AE029 red 10 | 14,537,928 | 31,290,569 | 7.9350e-8 |
| Draw-only binary16 nearest-even, PR071 red 16 | 15,280,572 | 37,343,617 | 3.0145e-9 |
| Draw-only binary16 nearest-even, isolated red 2 on either row | 6,397,439 | 7,499,263 | 0.0202863 |

The two snap results reproduce the writer's approximately 0.016 and 0.015. The hard control leaves
fixed strengths exact. When a draw sets strength, it rounds that parameter to nearest-even binary16
before evaluating Coverage v1. The free pair catches it with probability at least **0.9999999206**
on AE029 and **0.9999999969** on PR071 across eight draws. Even the isolated red 2 comparison alone
gives at least 0.97971 under the same model. Other compared pixels and the history draws can only
add rejections. On the published seeds the bright-neighbour test caught it in all eight draws on
each row. For example, PR071 draw 7 at f32 word `3d4e9610` changes red by 0.000015795 linear.
The deciding clauses are [Range]'s identical plate at both free strengths and [Planes]'s 1e-5 comparison.
The draw-only binary16 case can enter the plate catalogue under the eight-draw alternative in X70(7).
[PX18b draw tables](PX18-pixel-round18/report.md#L68)

## 3. Pass · remaining admission and the scope of paired coverage

| Restriction | AX1 class and deciding clause |
|---|---|
| AE029 walk opacity on the 0.01 grid in [0.60,0.80]. PR071 baseline/walk opacity in [0.20,0.80] with 0.10 minimum separation. | **a.** The row defines legal fixture levels and distinct edits. These are narrower than the app's opacity range. They use neither distance to a reduced-precision representation nor a fault output. An opacity transition's required reference delta is separately **b** under [Walk] and [Geometry]. |
| PX18b third opacity proposals of 0.60–0.69 and 0.20–0.40 | **a** as restricted replay supports. With AE029 baseline 0.70, U 0.76, T 0.80, 18 hundredths meet the row's range and distinctness rules before reference admission. The replay proposes 10. With PR071's replay baseline 0.50 and edit 0.70, the 21 proposed hundredths satisfy the separation. These replay subsets do not establish uniform live sampling across the row's opacity ranges. |
| Cluster saturation on the three base strengths | **b.** The deciding predicate is `h>1.001` on AE029 or `h≥1` on PR071 from the independent reference. The smallest AE029 admitted tick for the stated cluster is 334. At the ends of the PR071 high-impulse range the minima are 273–282 for s₀ and 306–317 for s₁ and s₂. This forces the named saturation state. Free strengths and fixed [Range] bypass it. |
| AE029's negative samples on first and second passes | **b.** Compare the signed reference at (11,70) and (27,70) px under the scheduled A/B and opacity inputs against −2e-5 linear. For example A=0.999, B=0.998 at opacity 0.80 gives a reference red of +0.115234628 at (11,70) and is discarded. No reduced-precision or alternate implementation enters the predicate. |

No class-c restriction was found in the requested opacity, cluster or signed-sample predicates.
The padding substitutions compare against wrong policies. Under AX2's test, using that comparison
as a live redraw predicate under X67(15) would be a class-c method defect. PX18b instead checks it
after selecting a proposal and aborts the replay on a failed assertion. I found no escaping fault
from that distinction. Redrawing on a catalogue or candidate outcome would violate [Admission] and
amended X70(7). The independent replay establishes the proposal calculation and the saturation and
signed predicates. The runner still has to freeze and enforce the full live proposal and admission law.
[AX1 classes](AX1-admission-audit.md#L7) · [AX2 distinction](AX2-admission-confirm.md#L14)
· [Amended X70(7)](../README.md#L343) · [PX18b step 4](PX18-pixel-round18/report.md#L64)

**Pass · conditional coverage is declared.** The strength net is taken on a full-coverage ramp.
It is crossed with the explicit guest routes. It has no full product with opacity, crop or tile grid.
PR071 tests all translations at each fixture's original admitted strength. AE029 tests its 25 odd tile
grids on the seam witnesses with their stated strengths, and the walk uses its drawn grid. Both rows
test local history pairs. I verified all 15 binary column pairs in the six-state array realize all four
levels. That array says nothing about crossing all 1,001 strength levels with another axis. The form of
the independent reference also gives no factorisation proof about the guest or host implementation.

For a falsifier, an implementation can drop the halo in a narrow opacity band around 0.50 on AE029
when strength lies in (0.10,0.20). On an opaque red 4 masked by 0.50, at 0.15 a clear neighbour should
gain 0.016666668 linear. The fixed half-opacity case uses 0.50 strength and the walk uses opacities
of at least 0.60. A PR071 implementation can drop the adjustment gain around opacity 0.13 over the
same strength band. For isolated red 2 at 0.15 that loses 0.002166667 linear. PR071's held opacity
range starts at 0.20. Both examples pass the stated scope and fail their explicit new case.
The deciding residual is “Unproved pairs and faults needing three or more axes are uncredited beyond
explicit cases.” Those faults are catalogue candidates under X71. An overlay that failed a scheduled
opacity/edge edit or a local binary pair would still fail. [X71](../README.md#x71--history-operations-and-interacting-axes)
· [PX18b scope](PX18-pixel-round18/report.md#L135)

## 4. Pass · endpoint positive controls and round-16/17 closures

**Measured, source.** I rebuilt the ramp plane independently and accumulated the nine-tap excess.
All 12,288 RGBA32F pixels per host preserved input bits at s=0. At s=1 the largest difference from an
independent f64 calculation was 4.24e-7 linear for AE029 and 8.48e-7 for PR071. The brightest clear
neighbour returns red 1 and 1.666666627 respectively, with alpha 1 on both. In particular PR071
keeps the over-range red and clamps only its alpha gain at this guest boundary. At both strengths the
zero-halo pixels preserve their words. AE029 [Ingress] injects exact working values for the direct
ramp. For native ingress I checked that opaque authored red 10 still maps to working word `41200001`.
PR071's ramp is compared before the host's adjustment mix and ProRes packing. A simple half-mask
control with isolated red 2 yields zero halo after AE029's pre-mask threshold and 1/18 linear red at a
clear PR071 neighbour after its adjustment mix at s=1. With s=0 both add zero. That traces Coverage v1
through `raster.effect` with supplied pixels and permission family none. A bypass leaves the clear
neighbour dark. Deciding clauses are [Range], [Ingress], [Planes] and X70(6).
[Coverage v1](../../../redesign/pair/README.md#L39) · [SDK](../../sdk.md#L80)

**Source trace.** EffectCraft `c365cc90aa69`, `crates/render/src/color.rs:67–92,156–184,287–299`
and `crates/render/src/pipeline.rs:1469–1482`, supplies the pre-mask working inputs. FilmCraft
`05825bc05f5a`, `crates/render/src/lib.rs:346–387` and `crates/render/src/mask.rs:170–177`,
mixes the adjustment after the effect. Its software export float transfer remains downstream at
`crates/export/src/pipeline.rs:591–607`. The writer and installed-app positives still require the
integration's current-content check and the corresponding X69 runner controls.
[CV28 pinned model](CV28-gates-confirm.md#pinned-positive-control) · [CV26 PR071 pin](CV26-gates-confirm.md#decisions)

| Inherited closure | Result and deciding clauses |
|---|---|
| PR071 round 16 history and geometry | **Pass by row diff and inherited evidence.** [Walk] still covers the native one-step Undo and Redo, ordered pairs, forks and first delivery. [Geometry] and [Padding] still require each pose and translation on its own plate. Multi-step commands and unproved combinations retain their stated scope. |
| AE029 round 17 history and geometry | **Pass by row diff and inherited evidence.** [Walk], [Branches], [Cursor] and [Switch] preserve equal-class siblings, both addressing modes, partial Redo, below-tip counted Undo and switches with active continuations. The per-grid, per-pose, corner and straight-seam requirements remain in [Padding], [Geometry] and [Planes]. |
| Both rows' formats, ingress, tiers, rewrite and custody | **Pass by row diff and inherited evidence.** PR071 still requires the float encoder input and independent LUT/alpha ties. AE029 still separates decoded source, interpreted working plane, exact half ties and EXR writer-floor control. Both still check first delivery and reuse and require independent same-stamp source validation, with the existing channel RAM and X69 limits. |
| Typed catalogue and regression inputs | **Pass by set comparison and the new witnesses.** All 836 previous entries are byte-identical in the 848-entry catalogue. All 12 additions have fixed net kills. The row text still binds the respective round-16 and round-17 catalogue digests. The round-18 catalogue is separately recorded in PX18b. Its new entries follow from the mandatory fixed [Range] and null checks. |

Only AE029 column 10 and PR071 columns 10 and 12 changed in the studies. After removing the new
draw, range and null clauses and PR071's [9,10] impulse edit, the acceptance cells are byte-identical
to the installed rows at `395bf30`. The independent probe reproduced all 16 draw tuples, including
proposal counts, ticks, PR071 high words, phase, opacity, order and both free words. PX18b reports
passing fixed, weak and per-draw regression checks on 848 entries. I verified the binding and
preserved clauses by diff, and did not rerun every history image, conversion catalogue case or
full-fixture admission margin. [CV26](CV26-gates-confirm.md) · [CV27](CV27-gates-confirm.md)
· [CV28](CV28-gates-confirm.md) · [CV29](CV29-gates-confirm.md) · [PX18b regression evidence](PX18-pixel-round18/report.md#L120)

## Replay and limits

Dependency-free Rust 1.99.1 on x86_64 GNU/Linux with glibc 2.44.
The scratch data under `~/.cache/cv30-1213/` come from the committed report, the candidate studies and
catalogue, and both installed studies plus the round-17 catalogue at `395bf30`.

```sh
cd ~/.cache/cv30-1213
TMPDIR="$PWD/tmp" CARGO_TARGET_DIR="$PWD/target" cargo run --offline --release -j 3 -- "$PWD"
```

Source SHA-256 `ec8ae0aea4540949a97a966695431a71fa5801522e6e3e04289659be7268b65a`.
Output SHA-256 `a2c534b5ae1844432e978ef657bac953a9eb803ac810372eebf6c215ced4ba88`.
No live host, guest, cache, file writer, preview or RN2 mediator ran. Probability figures are for
the named numerical faults under the stated independent free-draw law. The preserved controls and
observability obligations do not establish live X69 or E/F delivery credit.

Verdict AE029: accept 3d018c179f650b19
Verdict PR071: accept 8e0ecea74329c403
