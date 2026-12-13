# AX4 · Second reading of AX3's three escape claims

13 December 2026, 22:06–22:20 UTC (`date -u`). Reviewer AX4, Claude Opus 5.5 high, adversarial. Read on plugins-home
`a04bbfd8c107aabc7b37de1aaf566701d35791be`. The probe recomputed the FNV-1a hash of each installed line. All three
match the brief: AE029 `3422376312644699` (`joins/effectcraft.tsv:30`), PR071 `872123ef68256186`
(`joins/filmcraft.tsv:71`) and MN112 `ce17b55c2be46448` (`joins/materialcraft.tsv:40`).

I settled scope and coverage from each row's column 10 and its committed report first. Only then did I read
[AX3](AX3-carveout-check.md) in detail. Quotes are from column 10 unless a report is named.

## Summary

| Row | AX3 claim | AX4 decision |
|---|---|---|
| AE029 | Escape. A guest snaps strength to the nearest 0.005 multiple only inside the excluded band. Pass probability 1. | **Scope ambiguous.** The arithmetic, the coverage gap and observability all hold (measured). The row never states which strengths it credits. One added sentence would settle it (below). |
| PR071 | Escape for strength, with the same guest. | **Scope ambiguous**, for the same reason and with the same settling sentence. There is no strength-rounding null to weigh. |
| MN112 | Escape. A native Switch snaps opacity q only inside the band. Pass probability 1. | **Escape refuted.** The arithmetic holds (measured, 40× tolerance). But the faulty part is MaterialCraft's own pinned Switch node. The row does not credit that node's arithmetic: its interior-value credit is limited to the grey and weight slices, and its walk credits q only as a cache input. |

All three AX3 findings are the measurable cost of the class-c draw carve-outs that [AX1](AX1-admission-audit.md)
(AE029, PR071) and [AX2](AX2-admission-confirm.md) (MN112) already flagged under amended X70(7). They are not a
separate defect. Delete the band, keep the fixed rounding witnesses, and the same wrong implementations pass eight
draws with probability between 9e-10 and 5e-3 (arithmetic below). Every one of those is under 0.05.

## AE029 · EffectCraft

**1 · Scope.** These are the only sentences in column 10 that bound strength:

- Draw: "Three distinct s_i on the 0.001 grid in [0.33,0.40], at least 0.002 from every multiple of 0.005."
- Fixed: "[Range] Separately run one fixed full-coverage guest plate per route at each of the 28 legal strengths and
  0.25 and 0.50."
- Residual next to it: "Narrower bands and multi-source sums beyond the isolated ramp have only the explicit
  controls. Do not infer generality for arbitrary content triggers."
- Closing residual of the held clause: "Credit only the products explicitly run here. Unproved pairs and faults
  needing three or more axes are uncredited beyond explicit cases."
- Null: "strength rounds to the 0.01 or 0.005 grid".

No sentence states a credited strength range. Column 10 gives credited source ranges ("Decoded source R [−0.5,10], G
[−0.5,0.95], B [0,0.95], A [0,1]") but none for strength. There are three readings. None is excluded by the text.

| Reading | Basis | Effect on AX3's escape |
|---|---|---|
| (a) Lattice: credit only the 28 legal strengths, 0.25 and 0.50 | "28 legal strengths". X70(2) builds its value closure as "one plate per legal strength". "Credit only the products explicitly run here". The PX17 report's Products paragraph ("all 30 strengths on the entire ramp … No factorisation is assumed for untested products") and its Uncredited list ("arbitrary strength and shift pairs … narrow bands"). | Declared residual, not an escape. |
| (b) Interval [0.33,0.40] plus 0.25 and 0.50 | The draw interval read as the claim. | Escape confirmed. |
| (c) Coverage v1's keyable [0,1] (AX3's basis, `docs/redesign/pair/README.md:41`) | The comparison is "independent untiled Coverage v1". | Escape confirmed, and a larger escape follows (below). |

The null does not decide it. Under reading (a), rounding any legal strength moves it by at least 0.002. That changes
the clear neighbour by at least 2.2e-4 on the fixed [Range] plates, so the null is already true. The [Range] δ
sentence concerns content bands ("beyond the isolated ramp", δ=0.01201 linear in channel values), so it does not
decide it either. The PX17 report's "narrow bands" residual is unqualified, but the manifest hash binds only the row
([X66](../README.md#L74), RB12). It cannot carry scope.

**Reading (c) proves too much.** Apart from 0.50, the largest strength the row ever runs is 0.398 (measured over all
42 scheduled values). A guest that clamps strength to 0.5 is exact at every scheduled and admitted strength. At
strength 1 it is wrong by 0.055555556 linear at the clear neighbour of an isolated red 2. A guest that holds 0.398
anywhere in (0.398, 0.50) is wrong by 0.005777776 at 0.45. Both pass with probability 1. The clamp is a monotone fault.
X70(2) closes monotone faults by fixed endpoint witnesses, and strength 1 is never a fixed sample. So under reading
(c), the row breaks an enumerated closure whatever the band does, and AX3's near-grid guest is the less important
symptom. CV28 and CV29 ([CV26](CV26-gates-confirm.md#L27) uses the same "28 legal strengths and two named strengths"
framing for PR071) accepted the row without raising strengths above 0.40. That suggests the authors meant reading (a).
It is a hypothesis about intent, not text.

**2 · Coverage.** Measured. Strengths found in column 10 and the PX17 report: 0.25 and 0.50 (C1–C5, [Range], the
equal-strength substitutions in C4), 0.337 ([Planes] tail), the 28 legal ticks, and the fixed, weak and eight
supplementary H strengths 0.337, 0.353, 0.383, 0.362, 0.343, 0.348, 0.392, 0.373 and 0.387 (A-only 0.383). The
scheduled set has 42 entries. Three are grid centres (0.25, 0.50, 0.5), where the snap is the identity. None is moved
by the snap. Every drawn, walk, branch and third strength inherits the band rule ("both by the s_i rule"; "Use the
same strength and opacity grids"). Opacity w and w″ sit on the 0.01 grid but are applied by the host mask, not by the
guest. No fixed, weak, supplementary or admitted input reaches the band through the guest. AX3 is right on coverage.

**3 · Plausibility and observability.** The guest receives the strength value. Coverage v1 makes it a guest parameter
(`raster.effect@1`, keyed through `anim@1`). A table shortcut keyed on the received f32 is realisable. A threshold of
0.0015 moves all 28 residue-1 and residue-4 ticks and no legal tick, even after f32 storage (measured: 0 legal f32
values inside 0.0015). At 0.002, 14 of the 28 legal f32 values fall inside by roundoff (measured), so AX3's boundary
note holds. Falsifier: at strength f32(0.331) with opaque red 2 isolated on clear, the neighbour red is
0.036777779460. The shortcut at 0.330 gives 0.036666668952. The difference is **0.000111110508 linear in f32**
(0.000111109681 in f64), 11.1 times the 1e-5 [Planes] tolerance. The [Planes] clause compares "all signed linear
inputs, intermediate returns and CPU composites before output encoding", so binary16 preview and EXR conversions
cannot hide it. The same difference appears at 0.334, 0.336 and 0.399 (measured). Alpha at that neighbour moves by
the same amount.

**Decision: scope ambiguous.** The fault is real, unexercised and observable. Whether it escapes depends on a
sentence the row does not have. Either of these settles it:

- Narrow, so no escape: add to [Range] "Strength credit is limited to the 28 legal strengths, 0.25 and 0.50. An error
  at any other strength is uncredited."
- Broad, so escape confirmed: state "Credited strength range [0,1]". Under X70(2) the row then needs fixed strength
  samples 0 and 1. It also needs either fixed [Range] plates at all 43 excluded ticks, or the band deleted from the
  draw.

Deleting the band is what AX1's X70(7) reading asks for anyway. With the band gone, the three base strengths alone
leave the snap guest a per-draw miss probability of C(43,3)/C(71,3) = 0.2159 and an eight-draw pass probability of
**4.7e-6**. With the five distinct walk strengths these fall to 0.0739 and 8.9e-10 (exact combinatorics on the 71-tick
lattice). The unconditional 0.005-rounding catalogue guest stays killed by the fixed [Range] plates at the 28 legal
strengths, so X70(7)'s "killed by the fixed witnesses alone" still holds.

## PR071 · FilmCraft

**1 · Scope.** It uses the same sentences as AE029: the same draw rule, "[Range] … each of the 28 legal strengths and
0.25 and 0.50", "Narrower bands … Do not infer generality for arbitrary content triggers", "Credit only the products
explicitly run here." Its null list has no strength-rounding item. No credited strength range is stated, so readings
(a)–(c) apply unchanged. Under reading (c) the same clamp-at-0.5 guest passes with probability 1: PR071's largest
non-0.50 strength is also 0.398, and s′ inherits the band rule.

**2 · Coverage.** Measured over column 10 and the PX16 report. F2 and F4 use 0.25 and 0.50. F3 uses adjustment
strength 0.50 (its mask opacity 0.50 is host-side). [Range] uses the 28 legal strengths plus 0.25 and 0.50. The
SIMD tail uses 0.337. Fixed and weak H strengths are 0.337, 0.353, 0.383, 0.362 and 0.392. The decimals 0.21–0.38 in
the PX16 draw table are third opacities, not strengths. No scheduled strength is moved by the snap. I agree with AX3's
separate binary16 finding (no escape): the [9,10] rule restricts one designated impulse and the fixed ramp kills the
near-half snap. I did not recompute AX3's 17-of-21 figure.

**3 · Plausibility and observability.** The guest receives the strength through `raster.effect` and `anim@1`. [Planes]
compares "the entire entry input and output including masked-out samples … within 1e-5 per channel" for every
dispatch. This is upstream of ProRes, the CPU Program texture and Motion, so the 0.000111110508 difference
(measured, as for AE029) is observable on both routes.

**Decision: scope ambiguous**, with the same settling sentence as AE029. There is no null to weigh. Deleting the band
gives four strengths per draw (s_0, s_1, s_2, s′). The per-draw miss probability is 0.1270 and the eight-draw pass
probability is **6.8e-8** (measured).

## MN112 · MaterialCraft

**1 · Scope.** These sentences decide it:

- Subject: "MC-R1 credits the two-input subset of the product's six-input node, and inputs 3 to 6, wider weights and
  saturation or clamping outside the range are uncredited." The credited implementation is the MN112 node.
- Interior values: "For interior single-axis faults credit bands wider than the maximum gaps of 1/128 grey and 1/64
  per weight, total or normalized share on the specified slices. Narrower or open equal-gap bands, off-slice joint
  triggers and unsampled exact codes are uncredited except for the explicit endpoint, key and conversion checks."
  This is a positive list. Opacity is not one of its axes, and a 0.001-wide band is narrower than either net.
- Walk: "The closed list of cached input classes, which is this row's walk, is: … (8) q, a parameter downstream of N,
  after which N's correct result is unchanged and a warm hit for N is correct." The walk credits q as a cache input
  (X67), not as Switch arithmetic over its whole range.
- Host: "Host controls must reject the enumerated key collisions, omitted or unordered inputs, stale history or first
  delivery, cross-sink or route reuse, fallback, false completion, changed handoff, false digests and changed file
  fields." … "No credit for unsampled conditional combinations beyond these controls". Native blend arithmetic is not
  an enumerated host fault.
- Producers: "D from the host's Switch blend (nodes/src/ops.rs:369-387)". D is named as the host's own pinned node,
  and the positive control runs "the reference guest on the same pinned host".

AX3 answered the interior-value sentence by reading it as limited to case 9. Even on that reading, the sentence only
grants credit, and it grants none for q. AX3's other argument was that the walk credits q. That is true for cache
coverage. AX3's own host keeps q in the graph and the cache key and recooks correctly, so the walk's closure is not
escaped.

**2 · Coverage.** Measured. All 112 drawn values over the 8 recorded draws (g, o, q with their walk and third values,
wA with its walk and third values, wB, h) lie at least 0.0005 from the 0.005 grid. The closest o or q is 0.0005166.
The fixed Switch opacities are o = 0.2724124 and q = 0.6139212 (distances 0.0024124 and 0.0010788), D4 at 0.75,
resolution q at 0.75 and the stamp Switch at 1. The snap moves none of them. No fixed or admitted case puts o or q in
the band. AX3 is right on coverage.

**3 · Plausibility and observability.** q is applied after the guest on the D path: D = Switch(fg N, bg h, q), and the
guest never sees q. I read the pinned Switch at plugins-materialcraft `66008fcf601f`, `crates/nodes/src/ops.rs:369–387`
with `crates/nodes/src/atomic/blend.rs:64–107` (source). It clamps opacity to [0,1] for modes 0–8. For 0 < o < 1 it
computes `flush(flush(bg).mul_add(1 − o, flush(flush(fg)·o)))`. There is no table and no grid. The fault would need a
different MaterialCraft, not a different plugin integration. The plugin system replaces no native node (RULES 1–3: an
app holds only wiring). Falsifier, measured with that pinned arithmetic: in draw 1's cell 0 (N = −0.5, h =
f32(0.50295794)), q = f32(0.6004) gives D = −0.099217981100 and q = 0.6 gives −0.098816849291. The difference is
**0.000401131809 grey**, 40.1 times 1e-5 (f64: 0.000401130186). f32(0.6004) sits 0.0004 from the grid, inside the
excluded band. It is 0.1811 from q′ and 0.0689 from q″ (measured). AX3's figures reproduce exactly.

**Decision: escape refuted.** Deciding clauses: the interior-value credit sentence above, which lists grey and weight
slices only and declares narrower bands uncredited. The walk's own wording, which credits q as a cached input class.
The enumerated host-control list. The named producer, which is the pinned native Switch. A native Switch wrong in a
narrow opacity band is an uncredited app-arithmetic fault, not a plugin escape. It may be added to the catalogue as a
host note, but it gives no reject ground. Separately, AX2's recommended fix (delete the 0.0005 band) would make even a
credited q snap visible. With the band gone, the three q values miss the band with probability about 0.8³ = 0.512 per
draw, giving an eight-draw pass probability of about **4.7e-3**. With o included it is 2.2e-5. These are interval
approximations that ignore the separation rules (arithmetic, not a draw replay).

## Replay

Measured. A dependency-free Rust probe at `~/.cache/ax4-1213` (`Cargo.toml`, `src/main.rs`). Run
`TMPDIR=$PWD/tmp CARGO_TARGET_DIR=$PWD/target cargo run --offline -j 3 -q -- <plugins-home>`. Source SHA-256
`f1ec3ae56baa4c9f69104d2673b7ebb836a56134115bc1450bc316d0c5efb54b`; output `probe.log` SHA-256
`58d46bfc3f8f789b38bb71e790f307cfb927640ce7bb98eecd928d7557dfa440`. It computes:

- FNV-1a 64 of each installed line, read from the joins.
- The 71-tick lattice split: 28 legal, 15 centres and 28 snap-moved ticks.
- f32 boundary counts at thresholds 0.002 and 0.0015.
- The 42 scheduled strengths against the snap.
- Falsifiers at 0.331, 0.334, 0.336 and 0.399.
- The reading-(c) clamp and gap guests.
- The 112 MN112 drawn values and 6 fixed opacities against the 0.0005 band.
- The MN112 falsifier through a copy of the pinned `blend_px` Switch branch.
- Band-free pass probabilities.

I took the MN112 draw values from the P12 report's "Eight replay witnesses" (`P12-materialcraft-gates/report.md`, the
lines after 77). I checked them against AX3's table and did not regenerate them. I took strengths from column 10 and
the PX16 and PX17 reports. I did not rerun AX3's probe; its source and log SHA-256 match AX3's report.

## Limits

- No app, guest, runner, preview, writer, GPU route or cache ran. Every figure is arithmetic on the pinned operation
  order or on the recorded draws.
- The probability with the band removed is exact for the strength lattice. For MN112 it is an interval approximation.
- I did not regenerate the PX16/PX17 supplementary records, and I did not recompute AX3's PR071 binary16 sample counts.
- The intent behind reading (a) is inferred from the wording and from earlier accepting reviews. It is unverified.
