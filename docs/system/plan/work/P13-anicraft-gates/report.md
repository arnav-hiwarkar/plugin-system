# P13 · AniCraft AC116 converted under X66 and X67

**Round 2 (P13b) at the end of this file supersedes the row, the hash and the review names below.**

**Writer P13 (Opus High), 13 December 2026, 18:19–18:45 UTC.** Proposal only, not committed. Only AC116 changed. Every other line of [anicraft.tsv](anicraft.tsv) equals the installed join (diff: 2 changed lines, one row). [gates-anicraft.tsv](gates-anicraft.tsv) proposes gates **AG1/AC-T1** (stage scrub and app playback) and **AG2/AC-T1** (exports), hash **`559c994cdc1ef01e`**, reviews RB33-ac-review.md and RB34-ac-review.md.

**Answer.** Yes. The template carries over to a host whose output depends on the frame, with three host-specific changes. The comparison domain is vector geometry at each sink's consumed display list, plus pixels. Time adds two cached classes PR071 and AE029 lack: the playhead and the stage clock (fps). The native AniCraft caches are already sound for edits at other frames, so the hard counterexample lives in the plugin result cache the adapter will add, not in the native cache.

## Why AC116

AC116 is Boiler, a seeded per-frame wobble of a contour (`vector.effect`, `anim@1`, status `paper`, in the A1 sample). It is procedural motion applied to keyed input:

- Its output changes with time through the boil step, which depends on the exact tick.
- Its amplitude is a keyed parameter that the host interpolates between keys, so a key at another frame changes the current frame.
- Its input contour is tweened, so it is an upstream input that a cache can omit.

AC074 (motion blur) needs `missing:velocity.keys` and sub-frame evaluation, which AniCraft does not have (below). AC045 and the other ease rows are commands with no per-frame cache.

## What the source says (plugins-anicraft `3466648aa806`)

All tagged **source**. D, E and R are `crates/doc/src`, `crates/engine/src` and `crates/render/src`.

| Fact | Where |
|---|---|
| Evaluation takes whole frames only (`frame: u32`). There is no shutter, motion blur or sub-frame path. A grep for shutter, motion blur and sub-frame in `crates` and `src` finds none. | D/eval.rs:239–307 `evaluate*` |
| A classic tween's progress is `(frame − start)/duration` in f32, eased per property group. Filter lists interpolate with the `filters` group. | D/eval.rs:367–438 `evaluate_tweened`, `Progress::of`. D/filter.rs:874 `lerp_filters` |
| Moving a key re-spans its neighbours: "each span runs to the next key". So moving the key after frame k changes the progress at k. | E/cmds_timeline.rs:604 `move_keyframes`, :710–746 `move_keys` |
| Every edit makes a fresh global `StateId`. Undo restores the old id, so a hit after Undo is correct. | E/history.rs:16–22 `fresh_state` |
| The session display list is cached per (state, scene, frame, open level). The RenderService keys pictures by state, frame, view and onion. | E/lib.rs:1224 `display_list`. E/render_service.rs:363,382 `scene_key`, `frame_key` |
| App playback keeps its own view and presented-frame record. Scrub goes through the same session and RenderService caches as the stage. | src/stage.rs:62–84 `PlaybackView`, `Playback`, `PresentedFrame` |
| PNG and SVG sequences and APNG evaluate the document directly per frame, in parallel batches. They do not use the stage caches. APNG merges a frame equal to the one before it into its delay. | E/cmds_file.rs:971 `export_sequence`, :1006 `export_svg_sequence`. E/anim.rs:342–420 `export` |
| The stage rate is a stored f32 (1–240), turned into p/q by `fps_ratio`. APNG delays are exact fractions of p/q. GIF uses centiseconds. WebP uses whole milliseconds rounded from exact starts. Video passes the rate to an external encoder. | E/anim.rs:77,99,106,135. E/cmds_file.rs:1039 `gif_delays`, :856–882 `export_video`, :1164 `set_stage` |
| SVG writes f32 numbers rounded to 4 decimals. | R/svg.rs:233 `num` |

**Consequence (source → hypothesis).** The native caches key on `StateId`, so a moved neighbour key misses them correctly. The risk is the adapter's plugin result cache. AniCraft's plan asks to extend keys with "evaluated parameters … camera, frame" ([apps/anicraft.md §4](../../../apps/anicraft.md)). A cache keyed on the frame and the governing key's stored parameters looks complete and is wrong.

## The four time decisions

1. **Time is a cached input class.** The closed list contains the playhead frame. On the scrub sink the playhead moves from k* = K₁ − 3 by +1, −1, +2 and −2. It then crosses the key K₁ by +1 and −1 (K₁ − 1 ↔ K₁) and by +2 and −2 (K₁ − 1 ↔ K₁ + 1). Each move is compared. The stage clock (fps) is a second time class in the walk, because it changes the tick of every frame without changing any frame number.
2. **Edits at another frame are an edit class.** The walk changes the amplitude at K₁ and moves K₁, with k* three frames before it. Both leave frame k*'s own key untouched. Fixed witnesses move K₁ by ±1, ±2 and ±3 frames.
3. **Sinks.** Five are credited, each restored and walked on its own:
   - **Scrub:** `timeline.goto`, the session list and FrameCache. Scrub shares its caches with the stage, so it is one sink.
   - **App playback:** separate `PlaybackView` and presented-frame state.
   - **PNG sequence, SVG sequence and APNG.**

   Video launches an external encoder and is uncredited. Onion skin is held off.
4. **Fractional frame time.**
   - **Sub-frame time:** AniCraft has none. `temporal@1`, which carries the shutter, is offered on raster entries only ([apps/anicraft.md §2.2](../../../apps/anicraft.md)). A Boiler build that requires it is refused at bind (case 6). No receipt on this slot may carry a time other than tick(k) of a whole frame.
   - **Where fraction remains:** The only fractional time is a frame's tick at a rate whose period is not a whole number of ticks. The row rounds it once, half to even ([compute.md "Project absolute times to D53 ticks once, nearest even"](../../../compute.md)), from the same p/q as the APNG writer.
   - **Export:** No sink converts frame rate.
   - **Catching the whole-frame guest:** Boil step boundaries fall between frames. That catches the brief's whole-frame guest: holding each step for round(fps/r) frames passes only when the boundaries land on whole frames. The tie rule and admission (4) exclude those draws.

## The row (summary; the row text is normative)

**Oracle B (Boiler v1).** Every quantity is defined at frame k:

- **Tick:** tick(k) = round-half-even(k × 705,600,000 × q/p).
- **Boil step:** n(k) = ⌊tick(k) × r / 705,600,000⌋, with r in thousandths.
- **Amplitude:** a(k) follows the key spans with the span's filters-group ease and holds after K₂.
- **Input contour:** P(k) = C + T₀(1 − k/K₁) before K₁ and C after it.
- **Output:** anchor j is P_j(k) + a(k)·h(seed, v, n, j), where h is the kit's `hash2` at the frozen digest.

A cold bypass capture must equal P(k). The six cases cover:

1. A worked frame: tick 264,600,000, amplitude 8.0 and step 3.
2. The key three frames ahead moved by +1: amplitude 7.538462.
3. fps changed to 23: tick 276,104,348 and step 4.
4. Playback.
5. The three exports: APNG starts at k/24 s, and the held span changes at frames 19 and 21.
6. The `temporal@1` refusal.

The held clause carries the draw, the admission check, the five sinks, the fixed witnesses, the walk, Undo then a third value, the return pass, the closed list and the receipts.

**Gate names (proposed).** AG1/AC-T1 covers scrub and app playback. AG2/AC-T1 covers PNG, SVG and APNG exports. AC-T1 is the time rule this row defines.

**Seams.** AC-03 (`execute_command`, Undo snapshots) and AC-25 (`Easing`, the ease of keyed parameters) are added. Both are product needs. No seam was dropped.

## Feasibility witness (measured)

Probe: `~/.cache/p13-1213/probe/src/main.rs` (dependency-free Rust, no comments, SHA-256 `375c8eecf4c7d74a496004ea44f26f973ad2c88a46c1dee436d27c37e228e928`). It was built with `cargo build --release --offline -j 3` under `~/.cache/p13-1213`. `p13probe witness` printed eight admitted draws from draw seeds 1213 onwards to `~/.cache/p13-1213/witness.txt` (SHA-256 `78ff820b…a5a27e`). The probe's hash is a SplitMix64 stand-in for the kit's `hash2`, which does not exist at the clean kit pin (**hypothesis** that admission rates carry over).

**First admitted draw (draw seed 2167, admitted after 955 tries).** Every drawn value:

| Item | Value |
|---|---|
| Placement seed | `0x1e4f633e19e9ea88` |
| Keys and length | K₀ 0, K₁ 14, K₂ 21, frames 0–24, k* 11 |
| Amplitudes | a₀ 9.310756, a₁ 2.207206, a₂ 11.815939 (a₂ is 0.0034 from binary16 and 0.0041 from the 0.01 grid) |
| Ease, rate, variation | Linear, 10.764 /s, 860 |
| fps | 23 (ratio 23/1, period 30,678,260.87 ticks) |
| Ticks k = 0…24 | 0, 30678261, 61356522, 92034783, 122713043, 153391304, 184069565, 214747826, 245426087, 276104348, 306782609, 337460870, 368139130, 398817391, 429495652, 460173913, 490852174, 521530435, 552208696, 582886957, 613565217, 644243478, 674921739, 705600000, 736278261 |
| Boil steps | 0,0,0,1,1,2,2,3,3,4,4,5,5,6,6,7,7,7,8,8,9,9,10,10,11 |
| Walk order | a₁, variation, ease, a₀, translate-K₀, K₁ move, rate, fps |
| Walk values | a₀ 5.553622, a₁ 7.127965, move +2, CubicIn, 9.716 /s, 860→810, T₀ (−2.404104, 2.386762), fps 38 |
| Third values | a₀ 10.823473, a₁ 3.202497, move +1, QuadOut, 9.536 /s, 628, T₀ (−2.440699, −2.460846), fps 43 |

**Admission at this draw.** All 1,024 one-edit transitions, the 18 fixed witnesses, the 9 playhead moves, the Undo-then-third step and the 8 return steps change B by more than 2e-3 units and by at least 0.5 units. The smallest change is **0.505303 units**. Every boil step is at least 1e-6 from a tie for all 9 reachable fps and rate pairs. The step changes inside the held span (frames 22–24: 10, 10, 11).

The other seven admitted draws are 2334, 2521, 5117, 6479, 7022, 10150 and 12920. Their smallest changes range from 0.508 to 0.850 units. They use fps 13, 17, 17, 22, 13, 53 and 29.97. Full values are in `witness.txt`.

## Wrong implementations (measured by the probe over the eight draws)

`p13probe <implementation>` exits 0 for `Reference` (passes all 8 draws) and 1 for every wrong one below. `p13probe all` exits 0 (reference clean, every wrong one fails all 8 draws). The probe models geometry at every sink. It does not rasterize.

| # | Wrong implementation | Class | First failing step on draw 2167 |
|---|---|---|---|
| 1 | **Cache keyed on frame and the governing key's own parameters** (hard counterexample) | key omits neighbour key | scrub, fixed K₁ +1: frame 11 off by 0.371 |
| 2 | Cache keyed on frame number, not tick (stale after an fps change) | key omits clock | scrub, walk fps: frame 11 off by 10.13 |
| 3 | **Cache omitting the input contour** (P04/P06's cache missing the source plane, adapted) | key omits upstream | scrub, fixed translate x +1: frame 11 off by 0.214 |
| 4 | Key move refreshes only frames between the old and new key | partial refresh | scrub, fixed K₁ +1: off by 0.371 |
| 5 | Cache keyed on history length (restored by Undo) | Undo counter collision | scrub, fixed K₁ −1 after the +1 was undone: off by 0.799 |
| 6 | Playback shows the previous frame | wrong delivery | playback first delivery: frame 1 off by 0.504 |
| 7 | APNG merges frames whose pre-effect lists are equal | coalesce before effect | APNG first delivery: frame 22 off by 20.03 |
| 8 | Ticks accumulated from a rounded frame period | clock rounding | receipt tick 122,713,044 at frame 4 (exact 122,713,043) |
| 9 | **Guest holding each boil step for whole frames** (round(fps/r)) | whole-frame time | frame 2 off by 15.31 |
| 10 | Guest assuming 24 fps | wrong clock | frame 11 off by 7.14 |
| 11 | Guest storing the amplitude in binary16 | reduced precision | frame 0 off by 0.0017 (tolerance 1e-3) |
| 12 | Guest rounding the amplitude to 0.01 | grid rounding | frame 1 off by 0.0033 |

Row 9 passes whenever fps/r is a whole number, because n(k) = ⌊k/N⌋ exactly then (arithmetic). The tie rule rejects those draws, since every boundary is then exact, and admission (4) requires separation. Row 11 is the narrowest margin, at 1.7 times the tolerance on the first draw. Admission (4) only requires more than 2e-3 at some frame of the baseline.

## MX1 class checklist

| MX1 class | Closed by | Residual |
|---|---|---|
| Known fixtures admit a lookup | Held draw after freeze, replayed from recorded values, 8 draws (X65, X67 (4), (8)) | A guest recognising the fixed cases 1–6 still fails the held draws |
| Key omits a dependency | Closed list of 9 classes walked on every sink. Wrong 1, 2 and 3 | Held inputs (onion, camera, nested symbols, filters, GPU) are uncredited |
| Partial refresh or one direction | K₁ moves ±1, ±2, ±3 and translations ±1, ±2, ±3 in x and y from the restored baseline. Every frame is compared after every step. Contour anchors every 8 units on four sides. Wrong 4 | Damage inside one 8 px band is pixel-only and not modelled |
| Undo counter collision | Undo then a third value, and undo after each fixed witness. Wrong 5 | Redo is not exercised |
| History boundaries or failed draft | Each walk edit is one native command. A refusal fails the step | No failed-command retry path is tested (not applicable to this slot's edits) |
| Damaged hit hidden by the final mix | Each sink compares the display list its rasterizer or writer consumed, not only pixels. No mask follows the effect | — |
| Legal edit with no observable effect | Admission (2) and (3): more than 2e-3 and at least 0.5 units on every transition | — |
| Value on the rounding grid | Amplitude off the binary16 and 0.01 grids. Rates whose period is not whole ticks. Tie rule. Wrong 8, 11, 12 | Errors below 1e-3 units pass by design |
| Wrong arithmetic within tolerance, zero sign | Tolerance 1e-3 units against offsets of 2–12 units. No signed zero in geometry | Sub-tolerance arithmetic |
| Missing side, endpoint or boundary | Key crossing in both directions, frame 0, the held span after K₂, boil boundaries between frames, contour on all four sides | The stage is 160×120, inside one 256 px tile, so tile seams are not exercised |
| Declaration stands in for consumption | Receipts carry the SHA-256 of the consumed contour bytes and the exact tick, recomputed. Cold bypass capture | No read-capture runner yet (MX1 mechanism 4). No guest echo of its input hash |
| A guard ignores a field | APNG merge compares final pictures (wrong 7). Receipt tick compared exactly (wrong 8) | No writer refusal case on this row |
| Wrong sink or missing positive run | Five sinks restored separately, receipts name their sink, no other sink's hit counts | Video and reopen are uncredited |
| Header or canonical field unchecked | APNG frame starts summed from fcTL delays must equal k·q/p exactly | PNG and SVG headers are not checked beyond file names and numbers |
| Operation outside the declared surface | Only `vector.effect` and `anim@1`. `temporal@1` appears only as a refusal. Native commands are host operations | The key parameter write is adapter work (below) |
| Obligations outside the row | Oracle, draw, admission, sinks, walk and receipts are all in the held clause | — |
| No replayable joint witness | Eight admitted draws with every value listed. The amplitudes are exact at 1e-6 resolution | `hash2` stand-in (below) |
| Ambiguous expectation or units | Units are document units (stage px at scale 1), codes per channel, ticks at 705,600,000/s and seconds k·q/p | Filters-group ease for plugin parameters is this row's choice |
| Fixtures cannot separate algorithms | Admission (4) separates four named guest algorithms | A boil algorithm outside those four may coincide on some draws |

## Validation (measured, 18:34–18:38 UTC)

The joins and gates were copied to `~/.cache/p13-1213/plan/`, with this row installed in the copy. The prebuilt `tools/xtask/target/debug/xtask` was used and not rebuilt.

- `joins docs <copy>/joins` exits 0. Against the installed run the only report changes are AC-03 74→75 and AC-25 11→12. The anicraft summary line is unchanged.
- `--hash anicraft AC116` gives **`559c994cdc1ef01e`**.
- `--gates anicraft` exits 1 without reviews ("No such file"). With two stand-in files containing `accept 559c994cdc1ef01e` in `<copy>/work/` it exits 0 (AG1/AC-T1 1, AG2/AC-T1 1). With a one-digit-changed hash it reports "stale hash". The stand-ins were deleted.
- `seams <copy>/joins ..` reports 780 verified.

## What is not verified (hypothesis)

- No app, guest, runner, renderer or exporter ran. The probe compares geometry only. Pixel tolerances (2 codes) and the 0.5-unit visibility rule rest on arithmetic, not on a render.
- **Adapter work that does not exist yet.** The row assumes the following adapter pieces:
  - a key parameter write for `anim@1` on classic keys;
  - plugin parameters following the tween's filters-group ease;
  - a playback hook that reports each presented frame.

  The owner or lead should confirm the filters-group choice.
- The translation input assumes a drawing-object shape under a classic tween interpolates position linearly. The row checks this with a cold bypass capture and fails the run if it does not hold.
- The kit's `hash2` is not at the clean kit pin `7c9c70be34e1`. The probe uses SplitMix64.
- The fixed-case numbers (264,600,000, 3.8625, 276,104,347.83, 4.0304, 7.538462) are arithmetic checked with awk. The probe's tick list at 23 fps matches 276,104,348.
- My joins copy was taken at 18:34. Other studies' installed files changed afterwards (filmcraft, effectcraft). This proposal touches only anicraft.

## Round 2 (P13b)

**Writer P13b (Opus High), 13 December 2026, 18:53–19:11 UTC.** Proposal only, not committed. Only AC116 changed: `diff` against the installed [joins/anicraft.tsv](../../joins/anicraft.tsv) shows one changed row. New hash **`45e44b06e97b4c23`**. [gates-anicraft.tsv](gates-anicraft.tsv) keeps AG1/AC-T1 and AG2/AC-T1 and names RB34-ac-review.md and RB47-ac-review.md.

**Answer.** Yes. Every finding in [RB33](../RB33-ac-review.md) (F1–F5 and its four smaller notes) and every X67 amendment (10)–(13) now has a deciding clause. The probe fails all 29 wrong hosts and guests, including both hard counterexamples, and passes the reference. The row still runs on plugins-anicraft `3466648aa806`, except for three operations the row names as missing: `missing:anim.key.write`, `missing:placement.seed.set` and `missing:playback.presented.report`. These are now in the operations column. Before, the gate exercised them without declaring them (MX1 "operation outside the declared surface").

### What changed in the row

- **Fixture geometry.**
  - The local contour C has 60 anchors on the rectangle (−80,−40)–(80,40). It is placed at (80,60) with rotation 10°, scale 1.25 × 0.8 and no skew on every key.
  - `Decomposed::compose` is T·R·Shear·S (crates/geom/src/affine.rs:140, **source**). `Affine::rotate` maps (x, y) to (x cos − y sin, x sin + y cos) (affine.rs:29–31, **source**).
  - The document-space contour spans x −24.0375 to 184.0375 (**measured**), so two fixed corners lie outside the 160-unit stage on both sides.
- **Oracle.**
  - The slot consumes document space (sdk.md:1380).
  - P(k) is written out in closed form, including the new path-move class.
  - The hash packing is pinned to compute.md:1480–1486 (below).
- **Cases.**
  - Old cases 1–3 keep their numbers. Case 1's seed is now `0x9E3779B97F4A7C61`.
  - New: a 29.97 fps receipt case, a save-and-reopen seed case, and a playback case bound to `PresentedFrame` with a render barrier.
  - Exports pass `background: true`, and the SVG reference goes through the writer's own `num`.
- **Held clause.**
  - A ninth walk class: `path.move_points` on key K₀.
  - Fixed rates, fixed endpoints, out-of-range refusals and five covering states.
  - The playhead now also goes to 0, K₂, K₂ + 3 and past the end.
  - Save and reopen in three processes.
  - Seed admission and out-of-stage admission.
  - Stated credited ranges and the uncredited sub-tolerance band.
- **Other columns.**
  - Refusal adds "a stage rate outside 1 to 240 fps".
  - Saved adds "the placement seed as a u64".
  - The seams column is unchanged from round 1 (AC-03 and AC-25 added, none dropped).

### Pinned hash (F5)

The row text pins the stream seed s as follows:

- s is the low little-endian u32 word of SHA-256 over three fields: the placement seed as 8 little-endian bytes, the stream ID's length as 4 little-endian bytes, and the stream ID's ASCII bytes.
- The stream ID is `boiler.v1.` followed by v in decimal.
- There is no clock sample, because time enters only through n. compute.md says "Omit time for static streams". **Row choice:** compute.md does not fix the wire framing of the tuple, so this framing is the row's own.

The hash is then h(x, y) = 2·top24(mix32(mix32(s xor x) xor y))/2²⁴ − 1, with x = j and y = 2n + axis.

The probe's SHA-256 gives `ba7816bf…f20015ad` for "abc", which is the standard test vector. For case 1, s = `0x8d75dfdf`.

### Rate set (F4 and the brief)

| Role | Rates |
|---|---|
| Baseline draw | The 23 rates with fractional frame periods (unchanged) |
| Walk and third draws | Those 23 plus **24, 25, 30 and 60** |
| Fixed witnesses on every sink of every draw | **1, 24, 25, 30, 60, 240, 29.97, 23.976 and 59.94**, each from the restored baseline, except a rate equal to the baseline's, which the baseline itself presents |
| Fixed case | 29.97: receipt ticks 47,087,087 at frame 2 and 117,717,718 at frame 5 |
| Refused | 0.5 and 241 (E/cmds_file.rs:158–163, **source**) |

**Measured** with `fps_ratio` (E/anim.rs:75–88): 29.97 → 2997/100, 23.976 → 2997/125, 59.94 → 2997/50. The f32-rate host gives 47,087,088 and 117,717,720.

The tie rule (admission 1) now covers only drawn pairs of rate and boil rate. The fixed rates use the oracle's exact integer floor, with no margin.

### Mapping: each finding to its deciding clause

| Finding | Deciding clause | Probe (first failure) |
|---|---|---|
| **F1** seed kept per session | Case 5 (`file.save_as`, then `file.open` in a fresh process that never calls `missing:placement.seed.set`). The held clause sets the seed once, saves and reopens before the first sink. After the last return pass it saves from process 2 and reopens in process 3. Every receipt carries the drawn 64-bit seed exactly. | `SessionSeed`: case 5, receipt seed `0xb2df…` ≠ `0x9e37…7c61`. `ResaveRederives`: draw 6479, the third process. |
| **Hard counterexample 1:** seed saved, read back as 32 bits | Case 5 names the low word, the high word and the f64 value. Admission (6) requires each of them, and each single-bit flip, to change B by ≥ 0.5 units. The drawn seed has a nonzero high word and is not exact as an f64. | `Truncated32Seed`, `HighWordSeed`, `F64Seed`: all fail case 5. On the fixture each variant changes B by ≥ 17.05 units (**measured**). |
| **F2** local-space contour plus a cache blind to the contour | The held oracle states document space and gives P(k) in closed form. E holds rotation 10° and scale 1.25 × 0.8. Admission (4) separates a guest that adds offsets in local space. The new `path.move_points` class changes the consumed bytes in either space. Each receipt's contour hash must equal the SHA-256 of the cold bypass capture's contour. | `LocalSpace` and `LocalNoContourCache`: case 1, contour hash ≠ bypass capture. `NoInputCache`: fixed translate x +1, off by 0.375. |
| **F3** hook reports the intended frame | Case 6 and the held playback clause. The report is `PresentedFrame.frame` and its keys (src/stage.rs:81–84). The verifier recomputes `frame_key` (E/render_service.rs:382–395). A render barrier on frame m is held until the playhead reaches m + 1, with no sleep. Frame m − 1 must be reported at least twice, and nothing is reported as m before m's tiles exist. A playhead that waits on the barrier fails. | `IntendedFrameReport`: keys ≠ `frame_key` of reported frame 4 (draw 6479, barrier 4). |
| **Hard counterexample 2:** presents k twice, reports the repeat as k + 1 | Same clauses. The repeated picture fails the comparison against frame k + 1's oracle, and k is reported only once. | `RepeatReportsNext` (keys forged to match): frame 4 off by 11.83. |
| **F4** tick from the f32 rate | Case 4 (29.97) and the fixed 29.97, 23.976 and 59.94 witnesses on every draw. Pass probability 0. | `F32RateTick`: case 4, receipt tick 47,087,088 ≠ 47,087,087. |
| **F5** packing unstated | The held oracle pins the packing (above). Admission (4) separates a guest that uses (seed as u32) xor v. Admission (6): every seed bit, the low word, the high word and the f64 value change B. | `LowWordPacking`: case 1, off by 13.93. `DispatchLowWord` (the host hands the guest the low word): case 1, off by 15.19. |
| Bypass capture only at zero translation (A5) | A cold bypass capture in every compared state equals P(k), or the run fails as a host fault. | Reference passes. Covered by the receipt check in the probe. |
| Key-parameter write unnamed (A1) | `missing:anim.key.write`, also in the operations column | — |
| APNG has no background by default | Export case: `file.export_apng` with background true (E/anim.rs:353) | — (not modelled) |
| 24, 25, 30 and 60 never drawn | Walk and third draws, and fixed witnesses | Witness draw 25997's third value reaches a whole-tick rate. The fixed witnesses run on all eight draws. |
| **(10)** covering array | The 24 geometric steps (K₁ ±1, ±2, ±3, translation x and y ±1, ±2, ±3, path move ±1, ±2, ±3) also run from the states 111111000, 111000111, 100110110, 010101101 and 001011011 over the nine classes in walk-list order. Each column is a distinct three-of-five word. The probe checks that all four value pairs occur for all 36 class pairs. Three-class faults and edit-after-edit faults are uncredited. | `EaseHidesTranslateCache` (a cache that keys translation only under a Linear ease): state 111111000, translate x +1, off by 0.444 |
| **(11)** out-of-range input, credited range | Credited ranges: fps 1–240, boil rate 3.000–15.000, amplitude 2–12, frames 0 to K₂ + 3, input anchors in x [−40, 200] and y [0, 120]. The fixed corners of P lie outside the stage. fps 0.5 and 241 are refused. The playhead past the last frame dispatches nothing. | `ClampToStage`: case 1, off by 29.92 |
| **(12)** third value, return pass | Every class has a third value, so the order never needs a redraw. The return pass skips classes already at baseline (none can be) and admits each return step. | Admission measured on 8 draws |
| **(13)** admitted by effect, fixed endpoints, writer transforms | Admission (7): in every compared state some output anchor lies below −1e-3 and some above 160 + 1e-3 after f32 storage. Fixed endpoint samples: fps 1 and 240, boil rate 3.000 and 15.000, a₁ 2.0 and 12.0, frame 0, a key frame (a(K₁) exactly a₁, D/eval.rs:382), K₂ and K₂ + 3. The SVG reference goes through `num` (R/svg.rs:233–239). Pixel references are clipped to the same 160×120 raster. | `ClampAmplitude` (11.99): fixed a₁ 12.0, off by 0.0099. `ClampFps120`: fixed fps 240, tick 5,880,000 ≠ 2,940,000. |
| **(14)** reimported fields | No exported file is reimported. Only the native document is reopened, and every one of its consumed inputs is compared after each reopen. | — |
| CV14: endpoints fixed, never only drawn | See (13) | — |
| CV15: a tolerance witness inside the band | Case 1's anchor 18 has a y offset of −0.001565 units (seed chosen by `p13bprobe pickseed`). Errors that never exceed 1e-3 units, or 2 codes, are declared uncredited. | `FlushSmallOffsets` (flushes below 2e-3): case 1, off by 0.0016. The draws alone catch it in only 7 of 8 draws. |

### Probe (measured)

- **Source:** `~/.cache/p13b-1213/probe/src/main.rs`, SHA-256 `10b2ce1c2b07b5996dcb1b65e19cf856eab9ab446b41593a0d660fde04dd57b9`. Dependency-free Rust with no comments, copied from round 1 and extended.
- **Build:** `cargo build --release --offline -j 3` in 2–3 s, under `~/.cache/p13b-1213` only.
- **What it models:**
  - five sinks, a save and reopen across three processes, and the barrier playback with recomputed keys;
  - the receipt contour hash against the bypass capture;
  - the fixed cases 1–5, the fixed witnesses, the covering states, the walk, Undo then third value, and the return pass.
- **What it does not do:** rasterize. Pixel sinks are compared as geometry.

**Commands and outputs.**

| Command | Result |
|---|---|
| `p13bprobe all` | Exit 0. Output `all.txt`, SHA-256 `2d09aec3…1349ba`. |
| `p13bprobe <implementation>` | Exit 0 for `Reference`, exit 1 for each of the 29 wrong implementations. Output `exits.txt`, SHA-256 `b975a656…6d7b`. |
| `p13bprobe fixed` | Prints the fixed-case numbers in the row. |

**Wrong implementations it fails.**
- Round 1's 12.
- RB33's hosts: `SessionSeed`, `Truncated32Seed`, `HighWordSeed`, `F64Seed`, `ResaveRederives`, `LocalSpace`, `LocalNoContourCache`, `IntendedFrameReport`, `RepeatReportsNext`, `F32RateTick`, `LowWordPacking` and `DispatchLowWord`.
- Guests and hosts for the amendments: `FlushSmallOffsets`, `ClampToStage`, `ClampAmplitude`, `ClampFps120` and `EaseHidesTranslateCache`.

**Admission.** `p13bprobe witness` gives eight admitted draws from seed 1213. Output `witness.txt`, SHA-256 `0ac310cf06df895da8eb9c94eefe5cf7bb1f582cb1c540c1c455ce868c6ca6f2`.
- The draw seeds are 6479, 19638, 21534, 22086, 25997, 26979, 30272 and 30476.
- Baseline rates: 22, 23, 23, 26, 29, 34, 17 and 22 fps.
- Barrier frames: 4, 18, 4, 17, 18, 20, 7 and 4.
- The smallest admitted changes range from 0.518 to 0.801 units.
- About 1 in 3,700 draws is admitted. Most rejections come from round 1's amplitude-grid rule (2,439 of 3,000).

The first draw (6479) in full:
- Placement seed `0x6137c3e96be89f75`.
- K₁ 8, K₂ 14, frames 0–17.
- a 8.175198, 3.821271 and 10.356191.
- Rate 6.700 /s, variation 402, 22 fps.
- Stream seed `0xbe1233f0`.
- Walk order: translate, ease, path, variation, rate, a₁, K₁ move, a₀, fps.

Every other value is in `witness.txt`.

### MX1 classes after round 2

| MX1 class | Closed by (round 2 changes in bold) | Residual |
|---|---|---|
| Known fixtures admit a lookup | Held draws, 8 draws replayed from recorded values | A guest that recognises the fixed cases still fails the draws |
| Key omits a dependency | Nine-class closed list on every sink. **Path class, seed through reopen, contour hash bound to the bypass capture** | Held inputs are uncredited |
| Partial refresh or one direction | K₁, translation and **path** steps ±1, ±2, ±3 from the baseline **and from five covering states** | Three-class faults uncredited |
| Undo counter collision | Undo then third value. Undo after each fixed witness | Redo not exercised |
| History boundaries or failed draft | One native command per edit. **Refused rate edits (0.5, 241) must leave the next delivery unchanged** | No retry after a failed command |
| Damaged hit hidden by the final mix | The consumed display list is compared, not only pixels | — |
| Legal edit with no observable effect | Admission (2), (3) and **(6)** over 2,304 transitions, fixed and covering steps, playhead moves, the barrier pair and seed variants | — |
| Value on the rounding grid | Amplitude off the binary16 and 0.01 grids. **Fixed fractional rates, seed not exact as an f64** | Errors ≤ 1e-3 units uncredited |
| Wrong arithmetic within tolerance | **The case 1 offset −0.001565 sits inside the flush band** | Sub-tolerance errors declared uncredited |
| Missing side, endpoint or boundary | **Fixed endpoints for fps, rate, amplitude and frames, and corners outside the stage on both sides** | One 256 px tile |
| Declaration stands in for consumption | **The receipt contour hash must equal the hash of the bypass capture. The seed is read from reopened documents** | No read-capture runner yet |
| A guard ignores a field | **The playback keys are recomputed.** APNG merge. Exact tick and seed | — |
| Wrong sink, reopen source or missing positive run | Five sinks restored separately. **Two reopens in fresh processes** | Video uncredited |
| Header or canonical field unchecked | APNG fcTL starts. **No reimport, so (14) does not apply** | PNG and SVG headers not checked |
| Operation outside the declared surface | **Three missing operations declared in the operations column** | They need adapter work |
| Obligations outside the row | **Hash packing, P(k), ranges, covering states and barrier rules are all inline** | The wire framing is the row's choice |
| No replayable joint witness | Eight draws with every value, the fixture's seed and stream seed, and anchor-0 numbers | — |
| Ambiguous expectation or units | **Document space stated**, units, ticks and seconds | The filters-group ease is an owner decision |
| Fixtures cannot separate algorithms | Admission (4) now separates six named guests | Other boil algorithms may coincide on some draws |

### Validation (measured, 19:06–19:08 UTC)

The joins and gates were copied to `~/.cache/p13b-1213/plan/`, with this row and gates file installed. The prebuilt `tools/xtask/target/debug/xtask` was used and not rebuilt.

- **`joins docs <copy>/joins` exits 0.** Against the unmodified copy only three things change in the report:
  - the anicraft line, where missing_operations goes from 51 to 54 (the three declared operations);
  - AC-03 goes from 74 to 75;
  - AC-25 goes from 11 to 12.

  The same row without the `missing:` operations validated too (hash `a7bd54596d1cae51`). Its only report changes were AC-03 and AC-25.
- **`--hash anicraft AC116`** gives **`45e44b06e97b4c23`**.
- **`--gates anicraft`:**
  - It exits 1 without reviews ("No such file").
  - With stand-ins `RB34-ac-review.md` and `RB47-ac-review.md` holding `accept 45e44b06e97b4c23` in `<copy>/work/`, it exits 0 (AG1/AC-T1 1, AG2/AC-T1 1).
  - With one stand-in changed by one digit it exits 1 ("does not accept").
  - The stand-ins were deleted.
- **`seams <copy>/joins ..`** reports 780 verified.

### Not verified (hypothesis)

- No app, guest, runner, renderer or exporter ran. The probe models geometry, receipts and presented-frame records only.
- **Adapter work that does not exist yet.** The row's three `missing:` operations, and a cold bypass capture in any compared state, are adapter work.
- **From source only:**
  - `PresentedFrame.keys` are the tile keys of `frame_key` (RB33 read this; I read src/stage.rs:74–84 only);
  - `path.move_points` maps a stage delta through the inverse transform (E/cmds_path.rs, `move_points`);
  - `timeline.goto` keeps a frame past the end (E/lib.rs:1292–1297).
- The "playhead reaches m + 1 before frame m + 2 starts" rule assumes the runner can read `PlaybackView`'s playhead. It was not run.
- **Row choices:**
  - The hash wire framing.
  - The choice of fixture seed, so that case 1 has a small offset.
  - The test-only seed seam. A reviewer may prefer to read a derived seed from the first receipt.
- Admission rates are measured with the pinned hash, but only from seed 1213 onwards.
