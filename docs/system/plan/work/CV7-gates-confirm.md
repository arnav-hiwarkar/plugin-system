# CV7 · Round 6 confirmation of PR071 and AE029

**13 December 2026 UTC · Confirmation 1 of 2.** Both sets of fixture constraints can hold together. PR071 passes all 448 admission comparisons on its writer-input planes. AE029 passes all 448 on the translated composite, but a literal test of B’s layer-space return fails every translation transition. Both rows also admit sparse draws that let a partial mask update pass. The verdicts reject the round-6 text. The draw tables can be replayed for the numerical checks.

**Source.** The round-6 rows were installed in plugins-home `2848746`. The hash commands below reproduced the manifest values for [PR071](/home/ash/.cache/cv7-1213/round-6/joins/filmcraft.tsv:71) and [AE029](/home/ash/.cache/cv7-1213/round-6/joins/effectcraft.tsv:30). Commit `46f0ea6` advanced the live rows to round 7 during the review. The replay commands use the preserved round-6 tables. The probe uses [X66](../joins/README.md#L41), the [amended X67 proposal](../LEDGER.md#L389) and the [Coverage v1 equations](../../../redesign/pair/README.md#L39-L50).

## Shared fixture

Use zero-origin 128×96 px, square pixels, full scale, associated linear Rec.709 D65 RGBA32F and 25 fps. Threshold is 1 and radius is 1 px. Out-of-frame samples and unlisted pixels are transparent black. Each `(x,y,L)` is red `(L,0,0,1)`. The four border levels in the tables are at `(0,10)`, `(127,20)`, `(10,0)` and `(20,95)`, in that order. The four clear neighbours one column or row earlier on those borders are lit by the reference. These are worked feasibility fixtures. The scramble seeds select the step order by Fisher–Yates with rejection sampling. The values in the tables specify the media and the remaining draws. [N2 fixture and writer settings](N2-writer-path.md#headless-fixture).

## PR071 worked draw

Every plate has `(14,60,10) (15,60,10) (16,60,10) (25,24,4) (28,24,2)`, black at `(24,25)` with alpha 0.40 and opaque RGB 0.50 at `(90,80)`. There are nine red impulses per plate. The clear cluster sample `(15,61)` has minimum halo 1.011. Both translations retain the reserved block at `(90,80)–(91,81)` and the isolated level-2 impulse. Its row is 22 initially and 26 after the flip. In both states the west neighbour at column 30 receives `w·s/9` with the initial edge, and the east neighbour at column 32 is clear. Each sentinel position meets the distance check under both translations for all four plates.

| Plate | Strength | Border levels | Source RGBA32F SHA-256 |
|---|---:|---|---|
| P0 | 0.337 | 4, 5, 6, 7 | `8b1a835c8b394e73444d8fd1f778324ea2e46caab5e46b4b6f3b1c3b48697ccc` |
| P1 | 0.353 | 5, 6, 7, 4 | `4c97313fbad84f8ee00f5ad2e8c4ccdae3fe31e5a1d001e33c396cd2a1da8031` |
| P2 | 0.383 | 6, 7, 4, 5 | `b625ab935402c5cd950b7b50cc295746a315fc6cf5561aad5831d253b0ccced7` |
| Q | 0.353 | 7, 4, 5, 6 | `004ef21676bc7ad750240eeb3d677740610b4d1d94f5adef9e8ff70b63a4cef5` |

Set `n=1`. On the live clip apply R before Motion. In the adjustment run apply R to the translated backdrop, mix at the sequence mask, then overlay the sentinel. The live placement starts at output frame 3 with source in at zero. The three source ticks are 0, 10,160,640,000 and 20,321,280,000. The matching output ticks are 30,481,920,000, 40,642,560,000 and 50,803,200,000. The rectangle’s other three edges are 2 px outside the frame. Give the adjustment itself identity Motion and full frame extent. Use no captions, frame hold, reverse, time remap, linked effects or additional tracks. Use normal blend, 100% clip and track opacity, 100% Motion scale, zero rotation and zero feather or expansion, no inversion. Export uses N2’s software ProRes 4444 MOV, SDR Rec.709 over black, no audio, alpha track or burned captions. Check alpha in the linear plane.

| Edit | Primed value | Replacement |
|---|---|---|
| S · strength | 0.337, 0.353, 0.383 | All 0.362 |
| W · mask opacity | 0.50 | 0.70 |
| E · mask right edge | x < 32 px | x < 33 px, e = 1 px |
| T · source Motion | (3, −2) px | (3, +2) px |
| U · opaque red-4 sentinel | (23,60) px | (38,70) px |
| G · reserved grey on each current frame | (90,80) px | (91,81) px |
| P · source at n | P0 / Q / P2 | P0 / P1 / P2 with the current grey state |

Order seed `0xc70711213` gives **U E P S T G W**. If G precedes P, replace Q with the already-moved P1 and retain the moved P0 and P2. The probe also checks all 32 source-return transitions with G already applied. Their minimum is 2.039222222 on frame 1. Start each of preview, blocking CLI export and queue export from the primed-state values on each route. A receipt for one sink supplies no proof for another.

## AE029 worked draw

Use 23×25 px tiles from the origin. Every plate has `(60,60,10) (61,60,10) (62,60,10) (46,70,4)`, black with alpha 0.40 at `(60,61)` and opaque RGB 0.50 at `(14,84)`. At each plate’s own corner add red 2 at offset `(−1,−1)` and red 4 at `(2,−1)`. There are ten red impulses per plate. Each owner’s two samples are the only non-clear samples in all five `[−4,3]²` corner regions on that plate. The clear cluster sample `(61,59)` has minimum halo 1.011.

| Plate | Strength | Border levels | Corner in px | Source RGBA32F SHA-256 |
|---|---:|---|---|---|
| P0 | 0.337 | 4, 5, 6, 7 | (23,25) | `d40c5bac4c8d6dba95b1dbe510435d2612acf96f4953aea94d43bc0d29ec6992` |
| P1 | 0.353 | 5, 6, 7, 4 | (46,25) | `f8a7f6303f4029f08b5a4c57efd07e63ca354fb7996444617ab4d25c1c76b4cc` |
| P2 | 0.383 | 6, 7, 4, 5 | (69,25) | `8cb9f1b3cb26a6b9e774a9ccd5d0b865e56e03b80bf883886639fe56dc009947` |
| Q | 0.353 | 7, 4, 5, 6 | (92,25) | `1b35bf50c49152a32a67ea627409a15018f0acf2acf46320388766473f882375` |
| P′ | 0.353 | 4.5, 5.5, 6.5, 7.5 | (46,50) | `aea7027b1a496d6aeb363c3b40b2dae1ad22ba3a65b2450f80517df70050d728` |

Set `n=1`. Replace only frame 1 with Q for the single-placement mask cases, and only frame 1 with P′ for the separate same-stamp rewrite. Q’s initial rectangle has right edge x = 92, with each other edge 2 px beyond the corresponding frame edge. On Q start with the full mask, then use x < 92 at 100%, horizontal feather 0→2→0 px, opacity 0.70, then x < 91. At its corner the successive red and alpha values after the source swap are 0.039222, 0.039222, 0.013074, 0.039222, 0.015689 and 0. P1 has zero there. The shifted control uses comp frames 1–3 with source frames 0–2 and the same local keys. At comp frame 2 the comp tick is 20,321,280,000 and both layer and source ticks are 10,160,640,000. For translated full-mask P choose `dy=+1`.

For P1 seam controls start at its corner, rotate the two local impulses about `(−0.5,−0.5)` by 0°, 90°, 180° and 270°, and test a single placement at 0.353. For the two-placement variant put the companion at offset `(−2,−1)` with level 2 before rotation. Use A at 0.353 and B at 0.383. Restore the zero turn and change only A to 0.337. From that stack prime separately for every sink with the mask below. The layer is ordinary 2D footage at 32 bpc with no remap or blur, 100% stretch and opacity, normal blend, no styles or matte, no other transform, and A before B. Use one closed Add rectangle with linear falloff, no vertical feather, expansion or inversion, and other edges 2 px beyond the frame. Stay at full scale with N2’s software, float ZIP RGBA EXR delivery.

| Edit | Primed value | Replacement |
|---|---|---|
| A · first strength | 0.337 | 0.362 |
| B · second strength | 0.383 | 0.392 |
| W · mask opacity | 0.70 | 0.76 |
| E · mask right edge | x < 46 px | x < 45 px, e = 1 px inward |
| F · horizontal feather | 0 px | 2 px |
| T · layer translation | (0,0) px | (−1,+1) px |
| G · reserved grey | (14,84) px | (15,85) px |

Order seed `0xc70291213` gives **A W E F T B G**. The grey block ends at column 15, below the walk bound `m−6=40` and below even the leftmost plate’s bound of 17. It is outside every corner region and retains the full selected opacity under both edge positions and both feather values. Its move changes B’s full input and output by at least 0.70 with all 64 possible prior subsets of other edits. Each aligned 2×2 mean of A is identical before and after the move. Transparent crop retains both grey locations. The inward edge affects the owner sample at column 45, well away from the grey. The four lit borders and the corner witnesses belong to the unmasked plates. The masked walk can leave the right border clear. These constraints fit together.

**Measured file control.** The P1→P′ rewrite kept the path, inode, mtime (16:40:00 UTC) and 198,541-byte length. SHA-256 changed from `86bb51e032950629efbb3416815d1c27df0e345b6e7f5fc240846f556572f2dc` to `ee8eaac5339697567098dbbf35d934e0c8de9ef744c6e9a88909a38d71e5a0c4`. `ffprobe` reported EXR, 128×96 and `gbrapf32le`. These are uncompressed source files. The [hash record](/home/ash/.cache/cv7-1213/hashes.txt) includes the moved-grey renditions and all one- and two-placement rotations. Raw-plane hashes cover exact row-major, little-endian RGBA32F with no header.

## Admission and negative controls

The dependency-free [Rust probe](/home/ash/.cache/cv7-1213/src/main.rs:1184) renders all 128 subsets independently and compares each with its successor for each unused edit. The seven edits have fixed replacement values and commute at the state level. For PR071 the source choice and grey position are independent switches, so a swap retains the current grey. Each edit has 64 predecessor subsets, for 448 transitions. Each comparison takes the maximum absolute linear RGBA change over the full relevant planes. PR071 uses all three frames except for P, which uses frame 1. AE029 uses the composite of source frame 1 after the chosen translation and crop. A minimum above `2e-5` guarantees that no plane within `1e-5` of the predecessor reference can also satisfy the successor reference. The proof applies to the selected delivered plane and one-edit transition.

| Edit | PR071 minimum change | Edit | AE029 minimum change |
|---|---:|---|---:|
| S | 0.037500000 | A | 0.011294352 |
| W | 0.217200000 | B | **0.004046033** |
| E | **0.020111111** | W | 0.454269257 |
| T | 10.543000000 | E | 0.933333333 |
| U | 4.000000000 | F | 0.499304054 |
| G | 1.000000000 | T | 5.218214530 |
| P | 2.039222222 | G | 0.700000000 |

The PR071 minimum is red at `(32,21)` on source frame 0, with S already applied. The AE029 minimum is red at `(9,0)` on source frame 1 with no edits yet applied. The [CV5](CV5-gates-confirm.md#legal-draws-that-defeat-the-walk) and [CV6](CV6-gates-confirm.md#L34) controls below preserve the original picture and parameter values. The original outward edge is replayed where needed to expose the old fault. The admission enumeration itself is independent of the order seed.

| Prior draw | Blind transitions | Rejection reason |
|---|---|---|
| CV5 PR071 cropped swap | P 64/64 | Both T values crop the only changed column |
| CV5 PR071 cropped grey | G 32/64 | The flip crops both grey locations |
| CV5 PR071 hidden sentinel | U 32/64 | After T, the two sentinel locations already match the opaque backdrop |
| CV5 AE029 outward edge, feather and masked-out grey | E 32/64, F 32/64, G 64/64 | The outward edge is out of range. The inward replay still rejects G on 64/64 transitions and the block fails the column bound |
| CV6 W2 | E 32/64 | Witness row `2−8=−6` fails the new row bound and makes E blind after T |
| CV6 W3, grey (90,85) and m = 46 | G 64/64 with the new edge direction | Block ends at x = 91 and the limit is 40 |
| CV6 W4, outward edge, tested also with grey corrected to (30,85) | E 32/64, F 32/64 on the corrected-grey replay | Edge x < 47 was the wrong direction. The sharp edge changed only clear pixels |

```sh
cd /home/ash/Projects/artCraft/work/plugin-system/plugins-home
tools/xtask/target/debug/xtask joins docs --hash filmcraft PR071 /home/ash/.cache/cv7-1213/round-6/joins
tools/xtask/target/debug/xtask joins docs --hash effectcraft AE029 /home/ash/.cache/cv7-1213/round-6/joins

cd /home/ash/.cache/cv7-1213
TMPDIR="$PWD/tmp" cargo run -j 3 --offline
TMPDIR="$PWD/tmp" cargo run -j 3 --offline -- --negatives
TMPDIR="$PWD/tmp" cargo run -j 3 --offline -- --cv6-w3
TMPDIR="$PWD/tmp" cargo run -j 3 --offline -- --pr-reuse-plane
TMPDIR="$PWD/tmp" cargo run -j 3 --offline -- --narrow-edges
```

Selected output. Full logs are [draws](/home/ash/.cache/cv7-1213/pass.log), [negative controls](/home/ash/.cache/cv7-1213/negatives.log), [W3](/home/ash/.cache/cv7-1213/w3.log), [entry reuse](/home/ash/.cache/cv7-1213/pr-reuse.log) and [edge updates](/home/ash/.cache/cv7-1213/narrow-edges.log).

```text
3b207cb1d7e2e9d1
b21247b945ff9a0e
PR071 Visible: 448 transitions; minimum 0.020111111; 0 blind; seed 0xc70711213 -> U E P S T G W
AE029 G: 64 equal thumbnails; min full B input/output change 0.700000000/0.700000000
AE029 T: 64 layer-space B transitions are identical before placement
AE029 Visible: 448 transitions; minimum 0.004046033; 0 blind; seed 0xc70291213 -> A W E F T B G
worked draws admitted under the delivered-plane reading
all inherited blind draws rejected
rejected: block ends at x=91, limit is 40, G min=0.000000000
PR071 held adjustment reuse: 384 frame states, minimum wrong entry delta=1.000000000, writer delta=0
narrow updates indistinguishable: PR071 64/64 E transitions; AE029 32/32 sharp E transitions
draws=0 negatives=0 w3=1 pr-reuse=0 narrow-edges=0
```

## Findings that change the verdicts

**AE029 measures the wrong boundary if read literally.** H says “plane delivered by B” at source frame n. The row applies the ordinary footage layer transform after A and B. The pinned `content_buf_timed` runs the effect stack before `layers.rs` places the layer. `layer_key` explicitly excludes the transform from the content cache. T alone therefore changes B’s layer-space output by exactly zero for every possible draw. The probe confirms zero on all 64 T transitions and a minimum of 5.218214530 after placement on this draw. State the admission plane as the final linear composite after translation and transparent crop. Apply the unchanged-plane null at this same boundary. A can legitimately keep identical outputs when only B’s strength changes. [EffectCraft pipeline at c365cc90aa69](../../../../../plugins-effectcraft/crates/render/src/pipeline.rs#L1650), [layer placement](../../../../../plugins-effectcraft/crates/render/src/layers.rs#L569), [content key](../../../../../plugins-effectcraft/crates/render/src/cache.rs#L962).

**Both rows admit a mask update that repaints too few columns.** In PR071 set e = 3 with the whole table otherwise unchanged. A warm adjustment mix that updates only the first newly included column gives exactly the reference on all 64 E transitions. The other two columns receive no halo. In AE029 set e = 3 and move the common red-4 impulse from `(46,70)` to `(42,70)`. A warm sharp-mask cache that drops only the first two removed columns still has the exact reference X on all 32 sharp E transitions. The third removed column x = 43 is clear. The impulse at x = 42 keeps feather visible after the step. Full comparisons and receipts can be genuine in both cases. The `--narrow-edges` run checks both legal draws and measures the same admission minima as above. A stale cache across the entire edge edit fails. A cache that refreshes too short a strip passes. Require a sharp 3 px control with a reference change larger than `2e-5` in each crossed column, in C for PR071 and masked X for AE029. Check that stage as well as the delivered plane. Use the current exclusive edge in PR071’s null because the drawn column `x_m` is intentionally included after the outward edit. [Independent CV8 confirmation and the exposed controls](CV8-gates-confirm.md#two-passing-hosts).

**PR071’s warm entry-plane comparison has a separate hole.** A cache can preserve the correct input digest, return the genuine full result on every cold dispatch, then store a shortened result for held adjustment hits. Simulate a cache that keeps columns below the initially drawn edge plus 3 px and fills the remainder with zeros when it serves a whole entry plane. The actual current full input hash stays available from the cold dispatch. The writer still receives an exact C because the mixed region never reaches the cleared columns. All 384 tested frame states have an entry-plane error of at least 1.0 and zero writer-plane error. The fixed warm F5 clip replay can keep its existing lineage checks. The held-walk clause recomputes the consumed-input hash for hits and compares R for dispatched entry planes. An exact hash of the shortened returned bytes still says nothing about whether those bytes match R. Check every reused whole entry plane against R or require its byte hash to match the verified producer’s returned-plane hash with the same input and strength. [Probe](/home/ash/.cache/cv7-1213/src/main.rs:675), [round-6 PR071](/home/ash/.cache/cv7-1213/round-6/joins/filmcraft.tsv:71).

## Closed input classes and limits

**PR071.** The seven classes cover the changes in this walk. At FilmCraft `05825bc05f5a`, `TrackItem::effect_time_at` also reads the timing and hold state. `clip.replaceFromBin` can clamp the source in and clears frame hold. Equal media ranges, source in zero and hold off keep projection fixed here. It also writes the item name, which the generic `FxCtx` carries. Coverage v1 on supplied pixels depends on the resolved strength and samples. The name is unused by this kernel. The adjustment’s own full-size identity Motion and zero-feather Add rectangle pin its screen coverage, while source Motion and the upper sentinel change as listed. A general host cache can still key incorrectly on an unwalked mode or clock map. Those settings receive no walk credit. [Pinned track time](../../../../../plugins-filmcraft/crates/project/src/track.rs#L194), [source replacement](../../../../../plugins-filmcraft/crates/engine/src/clip_ops/replace.rs#L56), [adjustment mix](../../../../../plugins-filmcraft/crates/render/src/lib.rs#L346).

**AE029.** On ordinary footage, `masked_source` reads the source at mapped time and applies mask coverage. `layer.replaceSource` retains timing, effects, transforms and masks on the layer. Supplying equal-size media with the same interpretation and using fixed 2D switches, no motion blur, no remap, the listed ordered stack and fixed output settings pins these inputs during the walk. Transform affects the composite and can be omitted from a correct layer-space effect cache. The separate clock shift and same-stamp rewrite are explicit controls, with their own requests. No forced per-step drift of a fixed value was established. Verify effective project, clip and job settings at the call boundaries when running the apps. [Pinned layer replacement](../../../../../plugins-effectcraft/crates/engine/src/cmd/layer/replace.rs#L50), [mask application](../../../../../plugins-effectcraft/crates/render/src/masks.rs#L300), [source and effect boundary](../../../../../plugins-effectcraft/crates/render/src/pipeline.rs#L1469).

Both workflows use supplied pixels through `raster.effect`, `anim@1` and the `plan` or `Raster::kernels` route, permission family `none`. A no-op Coverage entry leaves the clear halo witnesses clear. The wide dirt-binding case and its media permission are outside these checks. [SDK processor](../../sdk.md#L806), [automation extension](../../sdk.md#L412), [kernel binding](../../compute.md#L865).

**Scope of the measurements.** Two complete numerical draws, 896 positive admission comparisons under the final-composite reading, and all three CV5 PR071 holes, all three CV5 AE029 holes and CV6 W2–W4 reproduced and rejected. No app, guest, actual cache, receipt, CLI, queue, ProRes or ZIP EXR round trip ran. The probe and its controls measure the reference, the same-stamp source fixture and the consequences of the specified cache behaviours. The report and scratch files hold the results.

Verdict PR071: reject 3b207cb1d7e2e9d1
Verdict AE029: reject b21247b945ff9a0e
