# RB33 · Correctness review of AniCraft AC116

**Reviewer RB33 (Claude Opus 5.5, high), 13 December 2026, 18:41–18:51 UTC.** Single review before round 2.
Candidate: [P13-anicraft-gates/anicraft.tsv](P13-anicraft-gates/anicraft.tsv) row AC116, hash `559c994cdc1ef01e`,
with [gates-anicraft.tsv](P13-anicraft-gates/gates-anicraft.tsv) and [report.md](P13-anicraft-gates/report.md).
Host pin: plugins-anicraft `3466648aa806`, read with `git --no-lazy-fetch show`. D, E and R are
`crates/doc/src`, `crates/engine/src` and `crates/render/src`. Tags: **source**, **measured**, **arithmetic**,
**hypothesis**.

## Answer

Yes. Apart from the known gaps (10)–(13), five wrong hosts or guests pass every case, held clause, walk step and
null of AC116 with non-negligible probability over eight admitted draws:

| # | Wrong implementation | Pass probability over 8 draws | Deciding gap in the row |
|---|---|---|---|
| F1 | Placement seed kept per session, lost or re-derived on save and reopen (brief item 4) | 1 (arithmetic: no step saves or reopens) | The saved column claims the parameters are saved. No case or held step saves, reopens and compares. |
| F2 | Slot hands the guest E's path in local space, plus a plugin result cache that omits the contour | 1 (source + arithmetic) | The only upstream edit is `element.set_transform`, which changes `e.transform`, never the path (E/cmds_draw.rs:376–411). The consumed contour bytes never change in any run. |
| F3 | Playback hook that reports the playhead's intended frame, not the presented picture's (brief item 2) | High on an idle runner (hypothesis, not measured) | Case 4 and the held clause compare a picture "with the frame it reports" but never say where the report comes from. |
| F4 | Host that computes the tick from the f32 rate (`k × 705,600,000 / fps`) instead of `fps_ratio` | 0.106 (measured, P13 admission with its hash stand-in) | Geometry is blind to it. Only the receipt tick sees it, and only when a run reaches 29.97, 23.976 or 59.94. |
| F5 | Host or guest that drops the high 32 bits of the 64-bit placement seed | 1 if the packing uses the low word (measured, see below) | The oracle's h does not say how (seed, v, n, j, axis) map into the kit hash, whose seed is 32 bits. |

There is also one assumption the row says it checks but does not: linear position under a classic tween (A5 below).
The time decisions themselves are sound: whole-frame evaluation, one rounding from `fps_ratio`, no export rate
conversion and the playhead as a cached class all match the source. The brief's items 1 and 3 pass, and should.

## The brief's four wrong implementations

### 1. Plugin cache keyed on (tick, own parameters, contour hash), not the stage rate: passes, correctly

- **Not a wrong implementation, if "own parameters" means the resolved parameters at the frame.** Boiler's output
  depends on time only through n(k) = ⌊tick(k)·r/705,600,000⌋. The tick already carries the rate, so the cache key is
  complete (arithmetic).
- **Do the checked frames have different ticks after a rate change? Yes.** The row compares every frame after every
  step ("every anchor of every frame"). For every pair of distinct rates in the drawn set and every frame k from 1 to 40,
  the old and new ticks differ: 0 equal pairs (**measured**, `rb33probe collide`).
- **Frame 0** has tick 0 at every rate, and the output there is the same at every rate (n = 0), so a hit is correct.
- **Common multiples** exist only across different frames: 270 cases at frames up to 40, for example frame 13 at
  13 fps and frame 17 at 17 fps, both 705,600,000 (**measured**). A tick-keyed cache hits there only when the resolved
  amplitude and the contour hash also match. Then the output is the same, so the hit is correct.
- **If "own parameters" means the stored key values,** this is P13's wrong implementation 1. The K₁ +1 witness fails it
  (P13 measured 0.371 units at frame 11 on draw 2167).

No fix needed.

### 2. Playback drops or duplicates under load, hook reports the intended frame: passes when nothing drops

- **Deciding clause.** Case 4 and the held clause say "playback compares each presented picture with the frame it
  reports". They never fix the report's source.
- **Why it passes.** On an idle runner, 160×120 frames at 13–60 fps are ready on time, so nothing drops and the
  intended frame is the presented frame. The lying hook then passes every step (**hypothesis**: likely most runs; not
  measured). Under load, the same hook fails a correct app that holds the previous picture. That is a false failure,
  not a catch.
- **The host already records the truth.** `Playback.pending` is "the frame still being filled while the playhead
  advances". `PresentedFrame { frame, keys }` records the frame and the tile keys actually shown (src/stage.rs:74–84,
  **source**). The tile keys are `frame_key(state, frame, view, onion)` (E/render_service.rs:382–395, **source**).
- **Minimal fix.**
  - The hook reports `PresentedFrame.frame` and its `keys`. For every presented picture, the verifier recomputes
    `frame_key` for the reported frame and the playback view, and requires the keys to match. Holding or skipping a
    frame is allowed. A picture that does not match its reported frame fails.
  - Add one forced repeat with no sleep. The runner holds a render barrier on a drawn frame m until the playhead has
    passed m + 1. Frame m − 1 must then be reported at least twice, and no picture may be reported as m before
    frame m's tiles exist.
- **Pass probability after the fix:** 0 for the lying hook, because its report contradicts the recomputed keys at
  the forced repeat (arithmetic).

### 3. SVG export rounds the boil offset to the SVG's precision: passes, as intended

- **Writer precision.** `num` rounds f32 values to 4 decimals (R/svg.rs:233–239, **source**). The path is moved into
  stage space before writing (R/svg.rs:220).
- **Measured error.** Over 4,000,000 coordinates in [−20, 180], the largest difference between the written number
  and the exact value is 6.38e-5 units (**measured**). The 1e-3 tolerance is 15.7 times that.
- **A guest that rounds its offsets to 0.001 first** writes at most 5.0e-4 units off (**measured**), and it also
  passes. That matches the row's stated residual, "errors below 1e-3 units pass by design".

No fix needed. Once gap (13) is added, the SVG sink needs no writer-transformed reference: its rounding is far inside
the tolerance.

### 4. Seed per document session, not per saved document: passes with probability 1

- **Deciding clause:** none exists. The saved column says "Effect parameters, path and fallback", but no case or held
  step saves, reopens and compares. P13's MX1 table lists "Video and reopen are uncredited". No sink reads a reopened
  file. The "fresh process" renders are oracle renders of the verifier's display list, not reopened documents.
- **Contract it breaks.** compute.md:1480 says "Derive a placement seed once and save its u64 value" (**source**).
- **An unflagged assumption sits behind it.** The fixture sets "placement seed 7", and the draw sets a 64-bit seed.
  The row names no operation that sets a placement seed (`missing:placement.seed.set`, a test seam). Such a seam can
  hide a session-derived seed, because the override wins for the session.
- **Minimal fix.**
  - After the baseline first deliveries and again after the return pass, save with `file.save` and reopen in a fresh
    process.
  - Rerun the first delivery on every sink. Compare it with B and the drawn seed, and require the receipt seed to equal
    the drawn 64-bit value.
  - Also reopen once after a second save from a different session, so a session counter cannot match by luck.
- **Pass probability after the fix:** 0 for a session seed. The reopened seed differs, so every anchor's hash pair
  changes (arithmetic, given F5's fix makes every seed bit reach the hash).

## Other wrong implementations that pass

### F2. Local-space contours plus a cache that omits the contour (probability 1)

- **The source.** `element.set_transform` sets `e.transform` from a decomposed transform and leaves the path alone
  (E/cmds_draw.rs:376–411, **source**). A classic tween keeps the path, or lerps the two keys' paths when they differ
  (D/eval.rs:707–715), and lerps the decomposed transforms with `pr.position` (D/eval.rs:766–779, **source**). Display
  items carry a local path plus a transform (R/svg.rs:220). In AC116, E's path is C on every key in every state. Only
  the transform moves.
- **The failure.** The SDK says `Paths` are in document space (sdk.md:1380, **source**). The row never states the
  slot's coordinate space, and it holds E's scale and rotation at identity. A host that hands the guest local C and
  applies the transform afterwards gives the same stage geometry, because a pure translation commutes with an additive
  offset (arithmetic). On that host the consumed contour never changes. A plugin result cache that omits the contour,
  P13's wrong implementation 3, then passes every translate witness and the walk. It would serve stale geometry on the
  first real path edit.
- **The receipt does not catch it.** The receipts carry "the SHA-256 of the consumed contour bytes", but no clause
  makes the verifier recompute that hash from P(k) in document space. Only the tick is "exactly as the verifier
  recomputes it".
- **Minimal fix.**
  - State that the slot consumes document (stage) space.
  - Hold a non-uniform scale and a rotation on E on every key, for example sx 1.25, sy 0.8 and 10°. A local-space
    host's offsets then differ by up to 25 % of a(k) ≥ 2 units, so at least 0.5 units.
  - Replace or add the upstream class with a path edit on key K₀: `path.move_points` (E/cmds_path.rs:31, **source**)
    moving one side's anchors by a drawn [1, 4] units. That edit changes the consumed bytes in either space.
  - Require the verifier to recompute the contour hash from the canonical bytes of P(k).

### F3. Covered under brief item 2 above.

### F4. Tick from the f32 rate (measured)

- **Where the hosts differ.** A host that computes round(k × 705,600,000 / f64(fps_f32)) agrees with `fps_ratio` at
  every integer rate. At the three fractional rates it differs:
  - 29.97 from frame 2 (47,087,087 against 47,087,088);
  - 23.976 from frame 1 (29,429,429 against 29,429,430);
  - 59.94 from frame 3 (35,315,315 against 35,315,316).

  The worst errors at frames up to 40 are 21, 8 and 11 ticks (**measured**, `rb33probe ticks`).
- **Geometry cannot see it.** At r ≤ 15/s the boil step moves by at most 4.5e-7 steps. That is inside the 1e-6 tie
  margin of admission (1), so n(k) never changes. Only the exact receipt tick catches it.
- **How often a run reaches a fractional rate.** Each draw reaches three rates: the baseline, the walk value and the
  third value. Over 200 admitted draws from seed 1213, 49 reached a fractional rate, a share of 0.245
  (**measured**, `rb33admit fracreach 1213 200`). The chance that none of eight draws reaches one, so the f32 host
  passes, is 0.755⁸ = 0.106. Admission favours low rates: 58, 59 and 23.976 are reached 10–12 times in 600 picks, 17 is reached 48 times. Output SHA-256 `0698b72abdebdf6cb560c0420d6f01366a5bf5a8c62e603cec6b2fa6bc144696`. For uniform distinct picks the share would be 1 − C(20,3)/C(23,3) = 0.356, and the miss
  0.644⁸ = 0.030 (arithmetic). In P13's own eight witness draws only one (draw 12920, 29.97) reaches a fractional rate.
- **Minimal fix.** Make every run reach a fractional rate. Either draw the walk's fps value from {29.97, 23.976, 59.94}
  in one of the eight draws, or add a fixed case: `doc.set_stage` fps 29.97 with receipt ticks at frames 2 and 5 of
  47,087,087 and 117,717,718 (**measured**). Pass probability after the fix: 0.

### F5. The oracle's hash packing is unstated (measured for one packing)

- **The gap.** The row defines h as "the kit's hash2 at the frozen kit digest mapped to [−1,1)" with five inputs
  (seed, v, n(k), j, axis). The hash is fully specified in compute.md:1480–1486 as
  `mix32(mix32(s xor x) xor y)`, with a **u32** seed. P13 says `hash2` is not at the clean kit pin and used a SplitMix64
  stand-in, but the hash text exists. The row does not say how a 64-bit seed and five inputs map to (x, y, s). The
  verifier therefore cannot compute B from the row alone.
- **Why it matters.** With a natural packing, `hash2(j, 2n + axis, (seed as u32) xor v)`, flipping the seed's high
  32 bits changes 0 of 1,296 hash values (**measured**, `rb33probe seedword`). A host that truncates the seed, or a
  JSON round trip that loses its low bits above 2⁵³, would then pass F1's fix as well.
- **Minimal fix.**
  - Pin the packing in the oracle. Follow compute.md: s = the low little-endian word of SHA-256 over (placement seed,
    Boiler's stream ID), with no clock sample, because time enters only through n. Then x = j and y = 2n + axis, and
    v is folded into the stream ID.
  - Add an admission clause: flipping any one of the seed's 64 bits changes B by at least 0.5 units.

## Time decisions

| Decision | Verdict | Evidence |
|---|---|---|
| Whole-frame evaluation only; `temporal@1` refused at bind (case 6) | Sound | `evaluate*` take `frame: u32` (D/eval.rs:239–307, **source**). `temporal@1` is offered on raster entries only (apps/anicraft.md:127). |
| tick(k) rounded once from `fps_ratio`, the APNG writer's fraction | Sound | `fps_ratio` (E/anim.rs:77–88). The APNG export uses `fps_ratio(doc.stage.fps)` and `apng_delays` (E/anim.rs:414–421, 106–131) (**source**). The f32 values of all 23 set rates map to the stated p/q, and none has a whole-tick period (**measured**). |
| Half-to-even rounding | Harmless but untested | No exact half occurs at frames 0–40 for any set rate (**measured**). Even rates are 2 × odd or 4 × odd, and k × 705,600,000 is even, so a half is impossible (arithmetic). A half-up host passes, and is right to. |
| Playhead and stage rate as cached classes | Sound | The session list is keyed by (state, scene, frame, open) (E/lib.rs:1224–1236). `frame_key` keys the picture cache by state, frame, view and onion (E/render_service.rs:382–395). Every edit makes a fresh state (E/history.rs:16–22) (**source**). |
| Edits at another frame: K₁ moves re-span key 0 | Sound | `move_keys` sets each span to run to the next key (E/cmds_timeline.rs:710–748, **source**). |
| No export converts frame rate; video uncredited | Sound | Exports evaluate `evaluate(doc, f)` per frame (E/cmds_file.rs:971–1001, E/anim.rs:375–384, **source**). |
| Drawn rates exclude every whole-tick rate (24, 25, 30, 60 and 1–240's other divisors) | Nit | The commonest rates appear only in the fixed cases, at 24 fps. Admission (5) only needs one reachable rate with a fractional period, so whole-tick rates could be allowed as walk or third values. |
| Filters-group ease for plugin parameters | Owner decision, falsifiable | `Progress::of` gives each group its own ease or the tween's (D/eval.rs:430–437). The ease walk fails a host that uses `main` or `position`. |

## The writer's flagged assumptions

| Assumption | Row depends on it | Stated in the row as falsifiable? | Finding |
|---|---|---|---|
| A1 `anim@1` key parameter write on classic keys | Yes: cases 1–3 and the walk's a₀ and a₁ | Partly. "Every walk edit is valid so a refusal fails the step" makes it fail loudly. The row names no operation ("the effect's key parameter write"). | Name it, for example `missing:anim.key.write`, so a refusal reads as missing host work, not a plugin fault. apps/anicraft.md:125 points at `Keyframe` fields (D/lib.rs:1298). |
| A2 Plugin parameters follow the filters-group ease | Yes: the oracle a(k) | Yes, as oracle text. The ease walk falsifies a different choice. | Mark it as an owner decision in the row. |
| A3 Playback hook reports each presented frame | Yes: case 4, playback sink | No. The report's source is unstated. | F3 |
| A4 `hash2` stand-in | Yes: the oracle h | No. The packing is unstated. compute.md already defines the hash. | F5 |
| A5 Drawing-object position interpolates linearly | Yes: P(k) whenever T₀ ≠ 0 | Claimed: "a cold bypass run … must give P(k) … or the run fails". In effect no: T₀ is 0 at baseline, the only place the bypass capture is named, so that capture checks P(k) = C. | The source supports linearity without a pivot (D/eval.rs:766–779), but the run never tests it. Fix: take a cold bypass capture in each state where T₀ ≠ 0 (after each translation witness and after the walk's translate step), or define B on the captured bypass contour and check P(k) separately as a host assertion. Without this, a host error here fails a correct guest, and the failure is blamed on the guest. |
| Not flagged: setting the placement seed | Yes: case 1 "placement seed 7", and the draw | No | `missing:placement.seed.set`. See item 4. |

## Citations checked (plugins-anicraft `3466648aa806`)

All verified as cited: E/history.rs:16–22, D/eval.rs:239–307, :367–438, :1096, D/easing.rs:405–424, E/anim.rs:77,
106, 342, E/cmds_timeline.rs:604, E/cmds_file.rs:856, 971, 1006, 1039 and 1164, E/lib.rs:1224,
E/render_service.rs:363 and 382, src/stage.rs:62–84, R/lib.rs:139–151 and R/svg.rs:233. Two small notes:

- `set_stage` takes fps in [1, 240] and refuses anything else (E/cmds_file.rs:158–163).
- The APNG export defaults to `background: false` (E/anim.rs:353), but the held clause says "white background". The
  row should pass `background: true` to `file.export_apng`, or render the oracle without the background for APNG.

The fixed-case numbers are right (**measured**):

- case 1: tick 264,600,000 and step 3.8625;
- case 3: tick 276,104,348 and step 4.030435;
- case 2: amplitude 7.538461685 in f32 against 7.538461538 exact;
- case 5: steps at 24 fps and r = 10.3 for frames 18–21 are 7, 8, 8, 9.

## Known gaps and time

Noted only where (10)–(13) as worded in PR071 and AE029 round 10 miss a time-specific case:

- **(11) Credited range.** Time needs stated credited ranges:
  - fps in [1, 240], refused outside (source above);
  - r in [3, 15] steps per second;
  - the playhead. The playhead may sit past the last frame (E/cmds_timeline.rs:843–848), where E is absent. The
    oracle defines nothing for k ≥ K₂ + 4. It should state that no dispatch happens there.
- **(13) Fixed endpoint samples.** Time has its own endpoints:
  - frame 0;
  - a frame exactly on a key. `evaluate_tweened` returns the key's elements without interpolating at `frame == kf.start`
    (D/eval.rs:382), so the amplitude there must be exactly a_i;
  - K₂ and the last frame. The playhead walk crosses K₁ only;
  - the rate ends 1 and 240. Both have whole-tick periods (705,600,000 and 2,940,000), so the drawn set excludes them,
    and they belong in the fixed samples.
- **(10) and (12)** add nothing time-specific. The one interacting time pair, rate × fps through n(k), is already inside
  the 1,024 one-edit transitions.

## Changes for round 2 (beyond (10)–(13))

1. Save and reopen in a fresh process at baseline and after the return pass. Compare every sink's first delivery and
   the receipt seed. Name `missing:placement.seed.set` (F1).
2. State document space for the slot. Hold a non-uniform scale and a rotation on E. Add a `path.move_points` class on
   K₀. Make the verifier recompute the contour hash (F2).
3. Bind the playback report to `PresentedFrame.frame` and its recomputed `frame_key`s, and add one barrier-forced
   repeat (F3).
4. Make every run reach a fractional rate, or add the 29.97 receipt case (F4).
5. Pin the hash packing from compute.md:1480–1486 and admit only draws where every seed bit changes B (F5).
6. Take a bypass capture wherever T₀ ≠ 0, or define B on the captured bypass (A5).
7. Name the key parameter write as missing host work (A1), and pin the APNG background.

## Measurements

- **`~/.cache/rb33-1213/probe`** (`rb33probe`): dependency-free Rust with no comments, `src/main.rs` SHA-256
  `b5bbeeb8389ec7559cc21dbd99ef7145b3b523b164bba461a1ee2118c3c4b28c`, built with
  `cargo build --release --offline -j 3`.
  - It covers rate ratios, the f32-rate host, ties, tick collisions, SVG `num` error, the fixed-case numbers and the
    seed's high word.
  - Output: `~/.cache/rb33-1213/probe-out.txt`, SHA-256
    `32b03e028cb0bdfbe85d27f4423d9691133891d5a1f0d88c2645f3a810ce2021`.
- **`~/.cache/rb33-1213/admit`** (`rb33admit`): P13's probe copied unchanged, plus one `fracreach` mode. `src/main.rs`
  SHA-256 `358cea29e70804fe316416b23339963c97dbeafff3e1e7b16564dd4a5656e23b`.
  - It counts the admitted draws whose three rates include a fractional one.
  - Output: `~/.cache/rb33-1213/fracreach.txt`.
  - It uses P13's SplitMix64 stand-in, so the admission bias carries over only as a **hypothesis**.

## Not verified

- No app, runner, renderer or exporter ran. F2 and F3 rest on source reading and arithmetic.
- How often an idle runner drops a playback frame was not measured.
- No admission rates were measured with compute.md's hash.

Verdict AC116: reject 559c994cdc1ef01e
