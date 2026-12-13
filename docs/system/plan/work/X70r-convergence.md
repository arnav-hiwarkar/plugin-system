# X70r · Does X70 converge?

13 December 2026, 19:53–20:02 UTC (`date -u`). Second-model challenge of X70, Opus High. Plugins-home HEAD `57a84fe`. I read RULES.md, AGENTS.md, X67 to X70 in the [README](../README.md#decision-log) and [LEDGER](../LEDGER.md), every confirmation review CV12–CV23, the round-5 to round-14 history in the [P04](P04-filmcraft-gates/report.md) and [P06](P06-effectcraft-gates/report.md) reports, [MX1](MX1-finding-classes.md), [MX3r](MX3r-recount.md) and the installed rows ([PR071](../joins/filmcraft.tsv#L71), [AE029](../joins/effectcraft.tsv#L30)). I did not read PX15. Probe: `~/.cache/x70r-1213/main.rs`, output in `run.log` (std only, no comments, `rustc -O`, 10 s).

## Summary

- **X70 closes the discrete axes, and only those.** Geometry, conversions and cache tiers are finite at the pins. The closures are about 864 translated runs for PR071, 50 tile runs for AE029, 16 bypassed conversion deliveries and about 13 forced tier observations. That cost is affordable (arithmetic; no app ran).
- **X70 does not close five axes it never names.** These are the oracle disagreeing with the pinned host (5 of 27 distinct findings), the tolerance composing with an exact quantiser (CV22), a witness erased by crop, timing-conditioned host paths, and provenance. Together they hold 8 of the 27 distinct findings.
- **Some faults cannot be closed by any finite rule.** A fault confined to a narrow band of a continuous input, or one triggered by an arbitrary predicate on the content, escapes every finite witness set. X70 has to declare a measured residual for these, or the stop condition stays out of reach.
- **The catalogue is a regression test, not a closure.** Used as a filter on the draw, it is also infeasible. Four of CV23's mutants already need about 1,470 draws per admitted draw. It would also bias the held draw. It should be a check that the fixed witnesses kill every catalogued mutant.
- **Images of earlier findings make up 12 of 27 distinct findings (44 %), and 4 of 5 in round 14.** These are mirrors, neighbouring steps, binades or tiers, and X70 removes them. Faults with a new mechanism fell from 3, 3, 4, 2 and 2 per round to 1 in round 14. That decline is what makes the frontier finite.

**Verdict: adopt with changes.**

## 1 · Every CV12–CV23 finding, by the axis it exploited

A "finding" is a reason the review gave for rejecting a row. The tables leave out notes and faults the row caught. A finding marked **image** is the mirror image, next step, next binade or next tier of a fault fixed earlier. A finding marked **new** uses a mechanism not seen before. The image or new call is my own judgement (hypothesis).

| # | Review file:line | Row | Wrong implementation or text fault | Axis | Image or new |
|---:|---|---|---|---|---|
| 1 | [CV12:11–13](CV12-gates-confirm.md#L11) | both | output red floored at 0, exact when the negative red is weak | value range (sign) | image (CV11 input floor) |
| 2 | [CV12:15](CV12-gates-confirm.md#L15) | PR071 | working red capped at 10, error under tolerance | value range (endpoint) | new |
| 3 | [CV12:19](CV12-gates-confirm.md#L19) | AE029 | EXR writer floors RGB, so the signed expectation fails | oracle vs pinned conversion | new |
| 4 | [CV13:7–25](CV13-gates-confirm.md#L7) | AE029 | same writer floor; a correct host fails every export | oracle vs pinned conversion | duplicate of 3 |
| 5 | [CV13:27–41](CV13-gates-confirm.md#L27) | PR071 | additive alpha; no partly transparent pixel gets halo | value range (alpha interior) | new |
| 6 | [CV13:43–56](CV13-gates-confirm.md#L43) | both | credited ranges end at drawn bounds; clamps near an end pass | value range (endpoint) | image of 2 |
| 7 | [CV14:13](CV14-gates-confirm.md#L13) | PR071 | green capped at 0.90 | value range (endpoint) | image of 6 |
| 8 | [CV14:15–17](CV14-gates-confirm.md#L15) | PR071 | partial-alpha discriminator smaller than the tolerance | value range (magnitude) | image of 5 |
| 9 | [CV14:19–27](CV14-gates-confirm.md#L19) | AE029 | placement-offset cache keyed on one component under feather | cache key × class | new |
| 10 | [CV15:19–48](CV15-gates-confirm.md#L19) | both | outputs below 2e-5 flushed to 0 | value range (near zero) | new |
| 11 | [CV15:50–67](CV15-gates-confirm.md#L50) | PR071 | green ceiling 0.95 still a drawn bound | value range (endpoint) | duplicate of 7 |
| 12 | [CV15:69–89](CV15-gates-confirm.md#L69) | PR071 | compositor unnamed; GPU half precision fails a correct host | oracle vs pinned conversion | new |
| 13 | [CV16:11–21](CV16-gates-confirm.md#L11) | both | vertical reflection at the frame border | spatial (side) | image (transposed left/right) |
| 14 | [CV16:23](CV16-gates-confirm.md#L23) | PR071 | top-only edge repeat with a 2^-23 excess | spatial (side) | new |
| 15 | [CV17:5–13](CV17-gates-confirm.md#L5) | PR071 | CPU receipt, but the GPU delivered the preview | receipt binding | new |
| 16 | [CV17:17–21](CV17-gates-confirm.md#L17) | AE029 | near-threshold tiled fault; witness never on a seam | spatial (tile seam) | new |
| 17 | [CV17:23](CV17-gates-confirm.md#L23) | AE029 | preview delivers CpuF16; 1e-5 fails a correct host | oracle vs pinned conversion | new |
| 18 | [CV18:11–17](CV18-gates-confirm.md#L11) | PR071 | mixed padding when column 0 is clear | spatial (strip-conditioned) | new |
| 19 | [CV18:37–49](CV18-gates-confirm.md#L37) | AE029 | seam repeat can cross the other axis | spatial (seam axis) | image of 16 |
| 20 | [CV19:7–20](CV19-gates-confirm.md#L7) | PR071 | preview delivers RGBA8, so no linear plane exists | oracle vs pinned conversion | new |
| 21 | [CV19:31–45](CV19-gates-confirm.md#L31) | AE029 | same seam-axis fault | spatial (seam axis) | duplicate of 19 |
| 22 | [CV20:16–18](CV20-gates-confirm.md#L16) | PR071 | separate path for clear strips 2 px or wider | spatial (step) | image of 18 |
| 23 | [CV20:31–33](CV20-gates-confirm.md#L31) | AE029 | faint witness on one side of the corner only | spatial (direction) | image of 19 |
| 24 | [CV21:26–50](CV21-gates-confirm.md#L26) | PR071 | byte equation names `code()`, not the pinned LUT | oracle vs pinned conversion | new |
| 25 | [CV21:52–69](CV21-gates-confirm.md#L52) | AE029 | 5 of 8 read directions | spatial (direction) | duplicate of 23 |
| 26 | [CV21:71–87](CV21-gates-confirm.md#L71) | AE029 | no binary16 tie presented; ties-away packer passes | conversion (tie rule) | new |
| 27 | [CV22:5–11](CV22-gates-confirm.md#L5) | PR071 | right padding escapes when T=(8,0) crops the witness | spatial (side × crop) | image of 22, plus crop |
| 28 | [CV22:24–28](CV22-gates-confirm.md#L24) | AE029 | capture moved 1 f32 step inside tolerance flips tie bits | tolerance × conversion | new |
| 29 | [CV23:26–57](CV23-gates-confirm.md#L26) | PR071 | right, top and bottom strips | spatial (side) | image of 22 |
| 30 | [CV23:59–72](CV23-gates-confirm.md#L59) | AE029 | disk tier written only above 937.5 µs (timing) | cache tier (+ timing) | image (memory → disk) |
| 31 | [CV23:74–88](CV23-gates-confirm.md#L74) | AE029 | packer wrong outside the [0.5,1) binade | conversion (exponent) | image of 26 |

### Counts per axis

31 findings, of which 27 are distinct (4 duplicates: 4, 11, 21, 25).

| Axis | Raw | Distinct | Images among distinct | Rounds seen |
|---|---:|---:|---:|---|
| Spatial side, direction, step, seam | 11 | 9 | 6 | 11–14 |
| Value range, endpoint, sign, near zero, alpha interior | 8 | 7 | 4 | 9–10 only |
| Conversion mutant (tie, binade, tolerance flip) | 3 | 3 | 1 | 13–14 |
| Oracle disagrees with the pinned host conversion (a correct host fails) | 6 | 5 | 0 | 9–13 |
| Cache tier | 1 | 1 | 1 | 14 |
| Receipt binding and provenance | 1 | 1 | 0 | 11 |
| Process boundary (close, reopen, sink) as primary axis | 0 | 0 | 0 | — (reopen appears inside 30) |
| Timing or order as primary axis | 0 | 0 | 0 | — (timing appears inside 30) |
| Other: cache key × edit class | 1 | 1 | 0 | 10 |
| **Total** | **31** | **27** | **12** | |

New mechanisms per round (distinct, not images): round 9: 3 (2, 3, 5). Round 10: 3 (9, 10, 12). Round 11: 4 (14, 15, 16, 17). Round 12: 2 (18, 20). Round 13: 2 (24, 26). Round 14: 1 (28). The images per round were 2, 2, 1, 1, 2 and 4.

Two facts from this table drive the verdict.

1. **The value axis stopped producing findings after round 10.** Fixed endpoint witnesses closed monotone clamps exactly (CV13:54). The near-zero witness, together with "an error that never exceeds 2e-5 is uncredited", closed the near-zero band (CV15:48). This is direct evidence that closure plus a declared residual converges.
2. **Reviewers' "nothing else" claims did not hold.** CV15 ([P04:30](P04-filmcraft-gates/report.md#L30)), CV19 ([CV19:95](CV19-gates-confirm.md#L95)) and CV21 ([CV21:117](CV21-gates-confirm.md#L117)) each said nothing else lay outside the declared classes once their sentences were added. The next round found 5, 3 and 5 distinct faults. So closure has to come from construction, not from a reviewer's search.

## 2 · Closure per axis: finite or open, and its cost

Every count below is arithmetic from the credited ranges in the installed rows. PR071 credits T=(dx,dy) with dx and dy in [−8,8], strengths on a 0.001 grid in [0.33,0.40] at least 0.002 from any multiple of 0.005, and red [−0.5,16]. AE029 credits odd tile sides u and v in [23,31]. Neither row has run in an app, so all run times are unmeasured.

### 2.1 Spatial: finite, but X70's words undercount it

- **Symmetry group.** A 128×96 frame has 4 symmetries: identity, x-flip, y-flip and half-turn. Transposition is not a symmetry of a non-square frame. So "every mirror image" cannot produce the top/bottom witness from the left/right one. CV23's G2 guest was caught only after a full-height lit column was *constructed* ([CV23:43,55](CV23-gates-confirm.md#L43)). X70 must require the transposed construction explicitly.
- **Translations.** CV23 proposed 32 axis-only steps: (dx,0) and (0,dy) for dx, dy in ±1..8. Those cover a strip on one side. They miss a guest that fires only when *two* sides are clear, for example the right two columns and the top two rows. The full credited set is 17² − 1 = 288 nonzero (dx,dy). Each T clears exactly one horizontal and one vertical strip, so the 288 cover every pair of strip widths from 0 to 8.
  - Arithmetic for that conjunction guest under axis-only steps: it fires only when the drawn T has dx ≤ −2 and dy ≥ 2. That is 7 × 7 = 49 of the 256 legal drawn T, so it fires on 0.191 of draws. Its eight-draw pass probability is therefore at most (1 − 0.191)^8 = 0.18. This is an upper bound, because the walk adds more values of T. With all 288 inputs the pass probability is 0.
- **Witness erasure.** Every substitution has to be admitted on each translated input *after* crop, never pooled across plates. That is how round 14 caught CV22's pooled candidate ([CV22:11](CV22-gates-confirm.md#L11)). The lit row and the lit column must stay in frame under every T: row y in [8,87] and column x in [8,119].
- **Tile seams (AE029).** There are 5 × 5 = 25 legal grids and two corner placements per grid ([CV21:69](CV21-gates-confirm.md#L69)), so 50 full-mask P0 runs. Today the row draws one grid. A guest wrong on one grid only passes eight draws with probability (24/25)^8 = 0.72.
- **Cost.** PR071 needs 288 T × 3 plates = 864 adjustment inputs, against 24 in round 14. That is 6,912 reference-side admission checks (8 per input). On both routes it is 1,728 guest dispatches. At an assumed 0.05–0.2 s per runner-observed dispatch, that is 1.4–5.8 min, which is unmeasured. AE029 needs 50 runs per route, 100 in all.
- **Open part.** A trigger on the content itself is not geometric. Examples are "pad wrongly when column 0's red sum is below 0.5" and the faint-level band at a seam (16). No symmetry closes these. They belong to 2.2 and 2.7.

### 2.2 Value range: infinite in principle (the hard counterexample)

Red is continuous in [−0.5,16]. A guest wrong only for input red in a narrow interior band (L, L+w) is a real fault shape. One example is a piecewise fast-math approximation with one bad segment. No finite set of witnesses closes every band. X70 does not mention this axis. There are three ways to close it, and one is wrong:

- **Not the runner.** The runner sees what happened. It cannot choose inputs the row never asks for.
- **Monotone faults are already closed.** Fixed endpoint witnesses catch any clamp or saturation that is monotone in the input (CV13:54). This is why rounds 11–14 had no value findings.
- **A δ-net with a declared resolution (recommended).** One ramp plate puts isolated impulses at Chebyshev pitch 3. That gives 1,376 positions per 128×96 plate (probe). With levels spaced evenly over the 16.5-wide red range, every band wider than δ = 16.5/1,376 ≈ 0.012 holds a fixed witness. Bands narrower than δ are declared uncredited.
  - One ramp plate per legal strength (28 strengths) and per route is 56 runs per row.
  - The δ-net replaces chance with a stated resolution. For comparison: a random draw of 36 impulse samples, uniform on (1,16), detects a band of width 0.155 with only 0.95 probability over eight draws (arithmetic: 1 − 0.05^(1/8) = 0.312 per draw; 1 − 0.688^(1/36) = 0.0103 per sample; 0.0103 × 15 = 0.155).
- **Exhaustive sweeps cost too much in the app.** f32 has 33.5 M values in [1,16), which is about 24,400 ramp plates per strength. That fits only a kit-level sweep of the guest outside the app (hypothesis; not costed).
- **Limit of the net.** The net covers single-source halos. A halo summed from several impulses ranges up to 9 × 15 excess, so a cluster ramp would be needed to credit that range. Otherwise sums above one source's range stay uncredited.

### 2.3 Conversion functions: finite, by quotient enumeration plus a random complement

Measured in the probe (`run.log`):

| Conversion | Decision structure | Enumerated samples | 128×96 plates |
|---|---|---:|---:|
| f32 → binary16, RNE, preview values in [−1.21,28] | 35,800 grid points. Each interval gets the grid value, tie−1 ulp, tie, and tie+1 ulp, which covers every (guard, sticky) pair | 143,198 per channel | 11.65 → 12 (R, G and B in parallel) |
| Same, alpha in [0,1] | 15,361 grid points | 61,441 | fits in the alpha channel of 5 of those 12 |
| FilmCraft LUT index ⌊clamp(v)·4095+0.5⌋ in f32 | 4,095 boundaries, found by scanning all f32 in [0,1] | about 8,192 | under 1 |
| FilmCraft `alpha_u8` | 255 boundaries | 510 | same plate |
| Every f32 in [−1.21,28], exhaustive | — | 2,172,313,929 per channel | 176,783 (not feasible in the app) |

The scan agrees with CV23 ([CV23:18](CV23-gates-confirm.md#L18)): f32 and f64 index arithmetic differ at 2,048 values. An independent f64 nearest-even oracle agrees with the probe's packer on all 143,198 samples.

Mutant kills on the quotient set compared with 10^6 uniform f32 samples (probe):

| Wrong packer | Quotient set | 10^6 uniform |
|---|---:|---:|
| toward zero (CV19) | 53,698 | 500,225 |
| subnormal flush (CV19) | 8,182 | 4 |
| flush [2^-14,2^-13) (CV23) | 8,192 | 5 |
| ties away (CV21) | 17,900 | 62 |
| ties away only at \|v\| ≥ 1 (CV23) | 2,540 | 56 |
| ties toward zero | 17,899 | 66 |
| sticky ignored | 17,900 | 250,141 |
| carry lost at mantissa 0x3ff | 19 | 1 |
| negatives ties-away | 7,788 | 4 |
| wrong when the low 4 bits are 1011 (breaks the structure) | **0** | 62,331 |

The quotient set kills every packer that depends only on sign, exponent, kept mantissa, guard and sticky. It misses a packer that also reads the discarded bits, and random samples catch that one. **So each conversion plate needs the quotient set plus one random f32 plate.** The random plate holds 36,864 samples, so it detects any wrong fraction ≥ 8.1e-5 with probability 0.95.

**The comparison target decides whether CV22's fault is caught.** The CV22 host captures a positive tie one f32 step low and then packs it correctly. Over 20,224 positive ties, it differs from RNE of the *plate input* at 10,112. It differs from RNE of the *host's capture* at 0. X70 says the plate is "delivered with the effect bypassed" but does not say what it is compared with. It must compare the delivered bits with Q(plate input bits). More generally, wherever the reference is exact (bypass, full mask, zero halo), the comparison must be bit-exact and never within 1e-5.

Cost: 12 + 1 binary16 plates on the AE029 preview, 1 LUT plate on the PR071 preview, and 1 writer-floor plate on each of the 2 AE029 EXR sinks. That is 16 bypassed deliveries.

### 2.4 Cache tiers: finite per pin, closed only by a source inventory

The tier set is a fact about the host source, not about symmetry. AE029 names memory, disk and the kit entry cache (W8 package 31). I did not inventory FilmCraft's tiers (unverified).

- **Count.** AE029 has memory on 3 sinks, disk on 1 (preview), and entry on 3: 7 tiers. PR071 has memory and entry on 3 sinks: 6 tiers, assuming no disk tier (unverified). Each forced tier needs 4 states: fresh, warm hit, after a rewrite, and after reopen. That makes (7 + 6) × 4 = 52 observations.
- **What X70 gets right.** "Forced and confirmed from outside the host" is correct.
- **What X70 does not say.** A tier missing from the inventory is uncredited. And a tier whose write depends on wall-clock time must be forced deterministically or declared uncredited. Example: `pays_off` writes a disk entry only when the render took longer than about 937.5 µs ([CV23:67](CV23-gates-confirm.md#L67)). RULES 17 bans tests that rest on timing.
- **Unverified.** Whether EffectCraft exposes a setting for the read rate that CV23's fix relies on.

### 2.5 Process boundary and sinks: finite, owned by X67

Three sinks per row, plus close and reopen. X67 (2), (6) and (10) already enumerate them. X70 needs no change here, but it should cite X67 so this axis is visibly closed.

### 2.6 Timing and order: not named by X70

Walk order is seeded, and adjacent edits are declared uncredited by X67. The only timing finding (30) came through a cache tier. X70 should add the rule from 2.4: a host path that depends on wall-clock time is forced deterministically or uncredited.

### 2.7 Receipt binding and provenance: not closable by row text

Finding 15, and CV19's hard counterexample ([CV19:63–67](CV19-gates-confirm.md#L63)), are caught only by observing which compositor ran. That belongs to X69 (`obs.compositor_branch`, `obs.handoff`, `obs.first_delivery`). X70 should say plainly that these clauses stay uncredited, or held under two reviews, until the X69 mechanism passes its control.

### 2.8 Axes X70 does not mention

| Axis | Distinct findings | Closure |
|---|---:|---|
| The oracle disagrees with the pinned host, so a correct host fails | 5 (3, 12, 17, 20, 24) | A positive control. The pinned host with the reference guest must pass the row. Until the runner can run that, a paper model of each pinned conversion stands in, as CV21 did. No catalogue of wrong implementations can find these, because the wrong party is the row |
| A tolerance composed with an exact quantiser | 1 (28) | Compare bit-exactly wherever the reference is exact, and compare a conversion plate with Q(input) (2.3) |
| A witness erased by another transform (crop, translation, mask) | inside 14, 22, 27 | Admit each witness on each input after the transform, never pooled (2.1) |
| A host path that depends on wall-clock time | inside 30 | Force it or declare it uncredited (2.4) |
| A cache key interacting with an edit class | 1 (9) | X67's pairwise covering arrays. X67 already declares interactions of three or more classes uncredited |
| A trigger on arbitrary content, or a narrow value band | none yet as a primary finding, but 16 depends on one | A declared residual (2.2 and section 4) |

## 3 · The catalogue as an admission filter

**It cannot be a rejection sampler.** CV23 measured per-draw kill probabilities: G1 0.070, G2 0.156, and about 0.25 each for the two packers (6 of 8 fixtures pass). The chance that one draw kills all four is 0.070 × 0.156 × 0.25 × 0.25 = 6.8e-4, assuming independence. That means about 1,470 draws per admitted draw, and about 11,800 for eight. Each further mutant with kill probability k multiplies the cost by 1/k. CV23 counts about 40 mutants so far.

**Conditioning also biases the held draw.** Once the draw is conditioned on public mutants, it is no longer the unconditioned distribution that the residual in 2.2 is measured against.

**What works instead.** Type the catalogue.

- **Plate mutants** are pure functions of plates and parameters: guest arithmetic, padding, packers, LUTs and writer floors. Each must be killed by the *fixed* witnesses alone. The one exception is a mutant whose kill probability over eight draws is at least 0.95 under the unconditioned draw, such as X65's known-fixture lookup. If a plate mutant survives the fixed witnesses, the row gains a fixed witness. That is a row change, and a row change is a new round.
- **Host mutants** depend on host state, timing or provenance: the stamp-only disk check, the GPU used on warm hits, the capture moved within tolerance. They cannot be evaluated at admission. They become historical-fault controls for the runner, as X69 already requires ("until the actual mechanism passes the control and rejects the historical fault").

**What it buys.** On these terms the catalogue makes every known fault a permanent, deterministic kill. It does not stop the next new mechanism, which arrived at 1–4 per round and 1 in round 14.

## 4 · Is there a finite generating set?

**Yes, but only together with declared residuals.** No finite set exists without them.

- **Why none exists without residuals.** Take any fixed witness set F and the held draw distribution D. A guest that is wrong exactly on a trigger set W, where W misses F and has D-measure p, passes eight draws with probability (1 − p)^8. For any p > 0 such a W exists inside the credited range: a band narrower than δ, or a content predicate. So "no finding outside the declared uncredited classes" is reachable only if the declared classes include such triggers. CV13:54 already called them backdoors, but no row declares them.
- **The generating set, with residuals.** Seven closures:
  1. Spatial: the 4 symmetries, the transposed construction, all 288 T, all 25 grids × 2 corners, and admission per input after crop.
  2. Value: endpoints, near zero, and a δ-net.
  3. Conversion: the quotient set plus a random plate, compared with Q(input).
  4. Cache tiers: the source inventory, forced and confirmed from outside.
  5. Sinks and reopen: X67.
  6. Provenance: X69.
  7. A positive control.
- **The residuals.** Five declared residuals:
  1. Value bands narrower than δ.
  2. Triggers on content predicates whose eight-draw pass probability under the unconditioned draw is ≤ 0.05 and that no catalogued mutant shares.
  3. Interactions of three or more classes, and adjacent edits (X67).
  4. Errors that never exceed 2e-5 (already declared).
  5. Tiers missing from the inventory.
- **Prediction (falsifiable).** Adopt X70 as worded, and the next reviews (CV24, CV25) should report at least one finding on an axis from 2.8. A distinct finding that is a mirror, step, binade or tier image of a round-9 to round-14 fault would falsify the claim that X70 closes the discrete axes.

## 5 · Paste-ready changes

**Replace the X70 decision text in README.md and LEDGER.md with:**

> X70 (amended after X70r). A converted row closes each fault axis by enumeration or declares it uncredited; it does not add witnesses one review at a time. (1) Geometry: every geometric witness runs under the frame's four symmetries (identity, x-flip, y-flip, half-turn) and an explicitly constructed transposed witness (a lit column beside the lit row); every translation in the full credited set (PR071: all 288 nonzero (dx,dy) in [−8,8]²), every credited tile grid (AE029: all 25 odd u,v in [23,31]) with both corner placements; each witness is admitted on each input after crop and never pooled across plates. (2) Values: monotone faults are closed by fixed endpoint witnesses; interior faults by a fixed δ-net (isolated impulses at pitch 3 spanning each credited channel range, one plate per legal strength), and a fault confined to an input band narrower than the row's stated δ is uncredited. (3) Conversions: every value conversion the comparison crosses gets bypassed plates holding, per channel, every representable value in the credited range with the value one f32 ulp below its upper tie, the tie and one ulp above (binary16: 143,198 samples, 12 plates; FilmCraft LUT: 4,095 boundaries, 1 plate), plus one plate of uniformly random f32 samples; delivered bits are compared with the pinned conversion of the plate's input bits, never of the host's capture, and wherever the reference is exact the comparison is bit-exact. (4) Cache tiers: the row lists the tiers found in the pinned host source; each is forced deterministically and confirmed by a runner observation outside the host; a tier not listed, or a host path conditioned on wall-clock time that the runner cannot force, is uncredited. (5) Provenance clauses (compositor, capture, first delivery, handoff) stay uncredited or under two reviews until the X69 mechanism passes its control. (6) Positive control: the pinned host with the reference guest must pass the row (a paper model of each pinned conversion until the runner runs). (7) The cumulative catalogue is typed: every plate mutant must be killed by the fixed witnesses alone (or be killed in eight unconditioned draws with probability at least 0.95); host mutants become runner historical-fault controls; admission never conditions the draw on the catalogue. Stop condition: a confirmation review rejects only for a wrong implementation that escapes an enumerated closure, or whose eight-draw pass probability under the unconditioned draw exceeds 0.05 outside the declared residuals; its other new mutants are added to the catalogue without a new round.

**Evidence column:**

> X70r classified 31 findings (27 distinct) from CV12–CV23: spatial 9, value 7, oracle-vs-pinned-host 5, conversion mutants 3, cache tier 1, provenance 1, cache key 1; 12 of 27 are images of earlier fixes (4 of 5 in round 14); new mechanisms per round 3,3,4,2,2,1. Probe: the binary16 quotient set kills all nine structural packer mutants including CV19/CV21/CV23's; a structure-violating packer needs the random plate; CV22's host is caught at 10,112 of 20,224 ties only when compared with Q(input). Rejection sampling over four CV23 mutants needs about 1,470 draws per admitted draw.

**Source column:** add `[X70r](work/X70r-convergence.md)`.

## Limits and what I could not verify

- No app, guest, adapter, GPU, codec, runner or installed gate ran. Every cost in seconds is an assumption. Every run count is arithmetic.
- The probe models the binary16 RNE packer in software. An independent f64 oracle agrees with it on all 143,198 samples. I did not link the pinned `half` 2.7.1 crate.
- The LUT boundary count comes from an exhaustive scan of f32 in [0,1] using the pinned formula. The table bytes were not rebuilt.
- I judged each finding's axis and its image or new label from the review text (hypothesis). A blind second classifier was not run.
- Not inventoried: FilmCraft's cache tiers, and whether EffectCraft has a way to set the disk-cache read rate. The δ-net and cluster limit are paper constructions, not checked against every spacing rule in the rows.

Verdict X70: adopt with changes
