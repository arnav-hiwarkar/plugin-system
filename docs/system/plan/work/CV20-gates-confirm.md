# CV20 · Round 13 confirmation of PR071 and AE029

13 December 2026, 19:24–19:33 UTC. Confirmation 1 of 2, GPT-6.2 Sol High. Reviewed plugins-home `0741594` against `48df41e` and checked both installed row hashes. The fixed and weak draws meet the numerical admission rules. Round 13 catches the exact CV18 and CV19 border, tile-axis and conversion faults. Two variants still pass. PR071 admits a schedule that misses faulty padding on a wider transparent strip. AE029 tests both axes, but on each axis the faint impulse is on just one side of the seam. [Round-13 rows](../joins/filmcraft.tsv#L71), [AE029](../joins/effectcraft.tsv#L30), [Coverage v1](../../../redesign/pair/README.md#L39-L50).

## PR071 padding

Measured on the consumed RGBA32F entry input. After a 1 px right shift every first column is transparent. Each table entry is the maximum change over P0–P2 after storage. Every substitution must exceed 0.000020000000.

| Draw | Top repeat | Bottom repeat | Top reflect | Bottom reflect | CV18 mixed guest |
|---|---:|---:|---:|---:|---:|
| Fixed | 0.235333442688 | 0.224666669965 | 0.004902777728 | 0.005319444463 | 0.224666669965 |
| Weak | 0.000020027161 | 0.000020027161 | 0.000020002444 | 0.000020002908 | 0.000020027161 |

The eight unshifted border checks passed on both draws of each row. Their respective smallest single-side changes were 0.004902777728 and 0.000020002444 for PR071, and 0.011256415397 and 0.000020002946 for AE029. The CV18 guest reflects above the top and repeats below the bottom only when column 0 is clear. It was exact on the 508 inherited FilmCraft comparisons, then failed the new 1 px shift on both draws. The extra pass reads the effect result before the opacity mix. FilmCraft `05825bc05f5a` applies the adjustment to the Motion backdrop and then mixes it. [Border log, weak](/home/ash/.cache/cv20-1213/weak.log), [FilmCraft render/src/lib.rs:363](/home/ash/Projects/artCraft/work/plugin-system/plugins-filmcraft/crates/render/src/lib.rs:363).

**Passing counterexample.** A separate convolution path for a fully transparent strip two or more columns wide uses CV18's mixed padding. It uses transparent padding with zero or one clear leading column, on tiles, and everywhere else. This path uses only the current consumed pixels and extent. On each admitted layout it is exact on all 508 inherited comparisons and all three new passes. Its wide-strip path is used in 504 inherited comparisons, but the drawn vertical shifts −2, +2 and −3 px leave no red excess at the source rows the faulty reads reach. The new pass has exactly one clear leading column, because the lit row reaches source column 0. At the legal Motion (3,1) px the faulty result differs by 0.235333338380 on the fixed draw and 0.000020027161 on the weak draw. The weak control with baseline (3,−1) and walk Motion (3,1) is itself jointly admitted. At (3,0) px the same guest differs by 0.224666669965 and 0.000020027161 respectively. The counterexample needs no interaction between edit classes, stale receipt or prior edit. [Fault and preview probe](/home/ash/.cache/cv20-1213/src/r13.rs), [Alternate admitted Motion](/home/ash/.cache/cv20-1213/motion-control.log).

One-sentence fix for this variant. “Run the same P0–P2 padding check for each leading clear-strip width from 1 through 8 px by applying T=(dx,0) at the original strengths for each positive dx in the credited Motion range.” The local (3,0) control checks the variant directly.

## AE029 corner and direction

Both layouts use P0's existing faint impulse. Moving it changes exactly two input samples, preserves its distance of at least 3 px from every other non-clear sample, and keeps the entire 5×5 px isolation square in bounds and clear apart from the impulse. The square misses the lit row, the grey block and every protected corner square. The three listed neighbours are clear and in the tile to the right, the tile below, and the diagonal tile respectively.

| Row tile grid, px | P0, P1, P2, Q, P′ owner corners, px | Faint impulse repeat, px | Clear crossing neighbours, px | Nearest non-clear, px |
|---|---|---|---|---:|
| 23×25 | (46,25), (23,25), (69,25), (92,25), (46,50) | (91,74) | (92,74), (91,75), (92,75) | 29 |
| 25×27 | (50,27), (25,27), (75,27), (100,27), (50,54) | (99,80) | (100,80), (99,81), (100,81) | 37 |

The fixed and weak draws both gave a 0.000119984953 maximum error for each direction-independent CV18/CV19 one-axis guest, including the guest that triggers on either axis. The tests using just one seam axis reproduced the earlier miss on the other axis. A halo overlapping a **non-clear** next-tile neighbour cannot hide either original fault under the round-13 isolation rule. Each 1 px neighbour and every competing halo source for that neighbour are within 2 px of the impulse. Each of those input positions is clear apart from the impulse. The five protected corner squares are centred on the same grid, with a separation of at least one 23 px tile side on some axis. An unowned grid corner's 1 px halo cannot reach one of those squares. Any clear reserved sample inside the halo still receives the reference contribution in the full-mask pass and is compared. [Geometry and guest checks](/home/ash/.cache/cv20-1213/src/r13.rs), [25×27 weak run](/home/ash/.cache/cv20-1213/grid2-weak.log).

**Passing counterexample.** Use the same divide-by-one fault for a faint sample read only from a tile with a greater x index than the output tile. The counterpart checks only a greater y index. These model faults in the right or bottom halo input path. Both had zero error on 1,078 ordinary and auxiliary calls per draw and on both legal round-13 replays. At (ku−1,lv−1) no output neighbour has a smaller tile index than the impulse. Put the faint impulse at (ku,lv) instead, in the same isolated corner, and both faults miss by 0.000119984953. This is an error in the credited 1 px halo even on a single full-mask placement. The brighter four-way seam runs never trigger these faint-sample variants. [Reverse direction controls](/home/ash/.cache/cv20-1213/src/r13.rs), [23×25 fixed run](/home/ash/.cache/cv20-1213/fixed.log).

One-sentence fix. “Also repeat full-mask P0 with the faint impulse on the opposite side at (ku,lv), preserving the same isolation and comparing its clear neighbours across both axes in each repeat.”

**Source limit.** These are two legal grids in the AE029 proposal. EffectCraft `c365cc90aa69` sends the software preview through `comp_frame` and `cpu_frame`. Its CPU effect stack calls `apply` on a buffer, and the pinned plugin frame holds a whole buffer slice without tile read and write rectangles. I found no switch at this preview seam for either proposed odd grid. Actual tiled preview dispatch at two sizes remains unverified and depends on the kit adapter. [EffectCraft frames.rs:2260](/home/ash/Projects/artCraft/work/plugin-system/plugins-effectcraft/crates/ui-egui/src/frames.rs:2260), [pipeline.rs:961](/home/ash/Projects/artCraft/work/plugin-system/plugins-effectcraft/crates/render/src/pipeline.rs:961), [effects plugin.rs:724](/home/ash/Projects/artCraft/work/plugin-system/plugins-effectcraft/crates/effects/src/plugin.rs:724).

## Preview and runner observations

**FilmCraft.** At `05825bc05f5a` the comparable float operand is the image passed to `over_black_with_alpha_rgba8` in `render_sequence_rgba8`. Its RGB conversion clamps to [0,1], rounds the LUT index to the nearest of 4,096 entries and uses the pinned sRGB table. Alpha is quantized separately to 8 bits. Each of 387 captures per draw passed the float criterion. The modelled correct fresh and cached RGBA8 frames matched byte for byte. A host that only truncates RGB codes instead of rounding the table entries fails every frame even when the float capture is correct. The weak example at (3,7) px has red 0.00016000225, for which the required byte is 1 and truncation gives 0. [Pinned render/src/lib.rs:105](/home/ash/Projects/artCraft/work/plugin-system/plugins-filmcraft/crates/render/src/lib.rs:105), [image.rs:256](/home/ash/Projects/artCraft/work/plugin-system/plugins-filmcraft/crates/render/src/image.rs:256), [color/src/lib.rs:255](/home/ash/Projects/artCraft/work/plugin-system/plugins-filmcraft/crates/color/src/lib.rs:255).

| PR071 model, per draw | Fixed | Weak |
|---|---:|---:|
| Largest f32 capture error | 0.000000451152 | 0.000000465393 |
| Correct byte comparisons on modelled fresh and cached deliveries | 387 each | 387 each |
| Truncation failures | 387 frames, 70,600 bytes | 387 frames, 68,944 bytes |
| Largest truncation difference | 1 code | 1 code |
| Binary16 resolve proxy equal to CPU RGBA8 | 321 of 387 | 353 of 387 |

On the cited `Rgba.px` operand the two-point equation is satisfiable. The actual opaque Program texture replaces alpha with 255. Transparency Grid instead runs a different alpha-aware conversion. A comparison of the final texture bytes to `over_black_with_alpha_rgba8` would fail on a correct host, e.g. at any clear pixel with captured alpha 0. Specify the selected `Arc<Rgba>.px` before `color_image` for byte equality and follow its texture generation to the actual Program paint. The first delivery and every hit need that binding. The 8-code export comparator tolerates the truncation example. The warm-GPU proxy also has many byte-equal frames, so the compositor observation still matters on hits. [FilmCraft frames.rs:80](/home/ash/Projects/artCraft/work/plugin-system/plugins-filmcraft/crates/ui-egui/src/frames.rs:80), [monitor.rs:820](/home/ash/Projects/artCraft/work/plugin-system/plugins-filmcraft/crates/ui-egui/src/panels/monitor.rs:820), [textures.rs:6](/home/ash/Projects/artCraft/work/plugin-system/plugins-filmcraft/crates/ui-egui/src/app/textures.rs:6).

**EffectCraft.** At `c365cc90aa69`, `cpu_frame` receives the float image on the 32 bpc software path. The probe compared the pinned `half` 2.7.1 conversion against scalar ties-to-even and checked both tie directions. The 0.949999988079 grey packs to `0x3b9a` (0.9501953125). The faint clear red and alpha, 0.000014998119 each, pack to `0x00fc` (0.000015020370). Rounding toward zero changes 378/377 words on the fixed/weak repeat, and flushing subnormals changes 16 on each. In the pin `finite` runs **after** packing. It is a no-op on these finite, in-range draws and is applied again on disk reads. A reopened hit must link to its original float capture and compare that capture against the current requested reference. [EffectCraft frames.rs:922](/home/ash/Projects/artCraft/work/plugin-system/plugins-effectcraft/crates/ui-egui/src/frames.rs:922), [frames.rs:2041](/home/ash/Projects/artCraft/work/plugin-system/plugins-effectcraft/crates/ui-egui/src/frames.rs:2041), [f16.rs:29](/home/ash/Projects/artCraft/work/plugin-system/plugins-effectcraft/crates/ui-egui/src/frames/f16.rs:29).

**Trust needed by the round-13 clauses.** PR071's pre-conversion capture, presented bytes, branch on first delivery and hits, and capture-to-paint binding depend on `obs.delivered_plane`, `obs.first_delivery`, `obs.compositor_branch` and `obs.handoff`. Its new padding pass also depends on `obs.route_trace` and the entry operand/result handoff for the actual translated dispatch. AE029's repeat depends on observed tile write and read rectangles and consumed bytes. Its float capture and delivered CpuF16 frame, including memory and disk hits across reopen, depend on `obs.delivered_plane`, `obs.first_delivery` and `obs.handoff`. These are host-process seams. A runner needs frozen capture points on the actual operands and a separate record of the first delivery and producer generation. A host frame label or an adapter-owned capture call can identify an unrelated image. The runner's independently opened export and source files are a distinct filesystem observation. [RN1](RN1-runner-observables.md), [RN1r](RN1r-review.md#1-where-each-observable-is-recorded).

## Joint draws

Use 128×96 px, associated linear Rec.709 D65 RGBA32F, square pixels, full scale and zero origin. Coordinates are zero-based px. At 25 fps and 254,016,000,000 ticks/s each frame is 10,160,640,000 ticks. Round input levels to f32. Impulses are opaque red. Grey repeats its level in RGB with alpha 1. Signed samples are opaque with other colours zero. Black has RGB zero. Unlisted samples are transparent black.

Put border impulses at (0,10), (127,20), (10,0) and (20,95), with clear border neighbours at (0,9), (127,19), (9,0) and (19,95). The right, top and bottom values below are shared except for the weak PR071 top and bottom. Let D = 1 + 2⁻²³, V = f32(1.000509977341), W₂ = f32(1.000470042229) and Z = f32(1 + 1.35e-4/0.337) = 1.000400543213 to 12 places.

| i | Plate | PR071 strength | AE029 strength | PR071 left fixed / weak | AE029 left | Right, top, bottom |
|---:|---|---:|---:|---|---:|---|
| 0 | P0 | 0.337 | 0.337 | 2 / 1.004273056984 | 4 | 5, 6, 7 |
| 1 | P1 | 0.353 | 0.353 | 2.25 / 4.209164619446 | 5 | 6, 7, 4 |
| 2 | P2 | 0.383 | 0.383 | 2.5 / 3.541231870651 | 6 | 7, 4, 5 |
| 3 | Q | 0.353 | 0.337 | 2.75 / 4.209164619446 | 7 | 4, 5, 6 |
| 4 | P′ | — | 0.337 | — | 4.5 | 5.5, 6.5, 7.5 |

The entire lit row holds opaque red `L(i,x) = 1 + (16384 + 16 × ((37x + 11i) mod 1019) + 7) / 65536`. On both weak draws use W₂ in columns 1 and 126 of P2 and D at those columns on the other plates. For weak PR071 also use W₂ on P2's top and bottom border impulses and D on the others' top and bottom border impulses. The weak levels V and W₂ are the first f32 values whose stored clear-neighbour contributions exceed 2e-5 at 0.353 and 0.383. The weak draws target local admission margins. Global minimality over legal draws is unverified.

| PR071, nine impulses per plate plus separate lit row | Fixed | Weak |
|---|---|---|
| (2,10), (3,10), (4,10) | 9.97265625, 9.9765625, then 16 on P0 and 12.5 elsewhere | Last level 11 outside P0 |
| Other drawn impulse in P0, P1, P2, Q order | Z at (25,24), 1.125 at (25,1), 1.125 at (25,94), L(0,0) at (25,24) | Z at (116,55), V at (25,1), W₂ at (25,94), 1+1/2048 at (25,24) |
| Isolated 2, lit row | (28,24), y=42 | Same |
| Signed red (1,10), green (5,10) | Red −0.5. Green −0.5 on P0 and −0.25 elsewhere | Red −0.49 outside P0 |
| First black, P0, P1, P2, Q | Alpha 0.4 at (0,11), (24,2), (24,93), (24,25) | Alpha 0.125 at those locations |
| Second black, reserved grey | Alpha 0.375 at (80,30), grey 0.95 on P0 and 0.50 elsewhere at (90,80) | Same |

The isolated 2 lands at (31,22) or (31,26). Its west neighbour reads 0.50s/9 and east reads 0 at the baseline edge. The half-grid gaps of 9.97265625 and its excess are both 0.00390625. P0's stored alpha gap was 0.014977782965 / 0.000020012259 fixed / weak. Across four plates and 128 signed walk subsets the least negative returned red was −0.054330295139 / −0.000020103455.

| AE029, 11, 12, 10, 10, 10 impulses in plate order | Fixed | Weak |
|---|---|---|
| (60,60), (61,60), (62,60), (12,70) | 10, 10, 10, 4 | Last level 6.5 on P0 only |
| Relative to each plate's owner corner | 2 at (−1,−1), 4 at (2,−1) | Same |
| P1 only | 2 at (40,1) and (40,94) | Same |
| Z on P0 before corner repeat | (18,70) | (110,70) |
| Signed red (11,70), green (13,70) | Red −0.5. Green −0.5 on P0 and −0.25 elsewhere | Red −0.236142069101 outside P0 |
| Alpha 0.4 black | (60,61) | (61,61) |
| Reserved grey, lit row | Grey 0.95 on P0 and 0.50 elsewhere at (14,84), y=40 | Same |

For each AE029 grid use the five owner corners and extra P0 position from the earlier table. The 8×8 px squares contain just the owner's two provisioned samples and are clear on other plates. The smallest clear-cluster halo was 1.011. Across five plates, 128 walk subsets and eight variants per subset including both placements, the least negative returned red was −0.182775158519 / −0.000020102887 fixed / weak. The replay checked border and pair distances, grey-block separation, signed adjacency, range endpoints, distinct plates and lit-row separation together. [Draw and admission source](/home/ash/.cache/cv20-1213/src/main.rs), [Fixed run](/home/ash/.cache/cv20-1213/fixed.log), [Weak run](/home/ash/.cache/cv20-1213/weak.log).

### Walk and admission

PR071 sequence start is frame 3, source in 0, swap n=1 with keepSourceIn. AE029 is 32 bpc software with n=0 and tiles starting at (0,0). Q is the media swap, P′ the same-stamp in-place rewrite. AE029 repeats the one-frame start offset and the full-mask (−1,1) px shift separately. Rotate the P0 pair around relative (−0.5,−0.5) through all four quarter turns. The two-placement variant starts with level 2 at (−2,−1) for the companion and uses (A,B)=(0.337,0.353). In the zero turn change only A to 0.383 before the walk.

| Setting | PR071 | AE029 |
|---|---|---|
| Strength edits | S all to 0.362 | A to 0.362, B to 0.392 |
| Opacity baseline, edit, third | 0.50, 0.70, 0.35 | 0.70, 0.76, 0.64 |
| Exclusive edge | 32 → 35 | P0 owner x → x−3, 46 → 43 or 50 → 47 |
| Motion in px | (3,−2) → (3,2) | (0,0) → (−1,1) |
| Other edits | U moves red 4 from (25,60) to (38,70). P restores P1 carrying any grey move | F sets horizontal feather 0 → 2 px |
| Grey | (90,80) → (91,81) | (14,84) → (15,85) |
| Isolated axis settings in px | (4,−2), (3,−3) | (−1,0), (0,1) |
| Rejected, retained shuffle seed | 0xe, 0xc70711213 | 0x4, 0xc70291217 |
| Forward order | U E P S T G W | F B A T E G W |
| Return order after Undo W and third W | W G T S P E U | W G E T A B F |

The seed fixes the order through SplitMix64 and Fisher–Yates. The tables specify all other replay values. Edge steps use 000000, 110011, 101010, 100101, 011110 and 011101 in walk-list order with E omitted. AE029 adds baseline 2 px feather. Its isolated translations use the six states with T omitted. All 15 pairs of bits take all four assignments.

| Measured per primary run | PR071 | AE029 on each grid |
|---|---:|---:|
| 448 subset transitions, minimum change | 0.020111111 | 0.009456922 |
| Isolated edge steps / changed column occurrences | 36 / 72 | 42 / 132 |
| Minimum column change | 0.016495705 in C | 0.322168477 in X |
| Isolated axis moves / minimum change | 2 / 16 | 12 / 4.90 |
| Nine Undo, third and return steps, minimum change | 0.021277778 | 0.009496356 |

Every transition uses the maximum sample change. PR071 measures source switching only on frame n. AE029 measures the final composite after translation and crop. The return pass equalled each baseline exactly. [Primary run logs](/home/ash/.cache/cv20-1213/fixed.log), [Second grid](/home/ash/.cache/cv20-1213/grid2-fixed.log).

## Earlier fault replays

| Reviews | Fault models and result |
|---|---|
| CV12, CV13, CV15 | Flooring input red or green separately at 0, −0.48 or −0.495 gives errors 0.5, 0.02 and 0.005 in both rows. Flooring output red at zero fails. Red cap 10 errs by 6.224666667 in PR071 P0 and 0.513888889 at AE029 C2 B. PR071 catches caps 15.5 and 15.75 by 0.518722222 and 0.259361111. Cap 16 leaves the credited PR071 inputs intact. It is above AE029's tested inputs. |
| CV13, CV14 | Green caps 0.90, 0.94, 0.945 and blue cap 0.945 fail by 0.049999988, 0.009999988, 0.004999988 and 0.004999988. Adding halo straight to alpha fails on P0 in PR071 and by 0.125 at the AE029 C1 anchor. |
| CV13, CV15, CV17 | Flooring the signed preview or FilmCraft writer-input plane fails by 0.5. Keeping signed colour in AE029 EXR fails by 0.5. The pinned colour floor model passes. The AE029 writer variant that associates blue twice fails by 0.199499997. |
| CV14 | Both stale offset variants pass 173 older comparisons and each fails three of the scheduled 12 axis moves. The stale post-transform damage fault fails 12 of 42 AE029 moves, with minimum wrong difference 0.991798401. The stale feather fringe fails all six checks at 011110 by at least 0.349782918. |
| CV15, CV16, CV17 | Flushing small float outputs misses by 0.000014998118 on both original faint impulses and the added repeat. The 1e-5 comparator catches it. Both strength roundings and both missing halo rings fail. Half-excess error is at least 0.000166570 in PR071 and 0.000072565 on AE029 B. |
| CV16, CV18 | Each fixed edge-repeat or reflection policy fails the border comparison. The mixed opposite-side policies and CV18's leading-column branch fail on the new pass. The wider-strip variant above passes. |
| CV17, CV19 | A warm GPU delivery behind a CPU report fails with a trusted branch-and-paint binding. The half-float proxy differs by at most 1 code and can match exactly, so the numeric check alone is insufficient. |
| CV19 | Translating a reused source-space entry instead of using the consumed backdrop gives a maximum input difference of 16. Returned-entry errors reach 0.241333333333 fixed / 0.129079732471 weak, and composite errors reach 0.168933333333 / 0.090355812730. |
| CV17, CV18, CV19 | The x-only, y-only and either-axis tile guests fail the new corner repeat. The reverse x-only and reverse y-only guests above pass. The AE029 binary16 RTZ and subnormal-flush guests fail byte equality. |

The CV13 translated feather fault is outside PR071's stated zero-feather scope. A saturation above the credited channel limit is also outside scope. The two surviving variants operate on the rows' credited input, within one edit class or one single-pass halo. [Inherited findings](CV18-gates-confirm.md#earlier-guests-and-controls), [CV19 variants](CV19-gates-confirm.md#probe--wrong-implementations-tested), [Current probe output](/home/ash/.cache/cv20-1213/weak.log).

## Reproduction and limits

The unchanged CV18 probe copy is in [base](/home/ash/.cache/cv20-1213/base/Cargo.toml). CV20 derived its probe from that copy and ran offline with one build at a time. The workspace hash commands printed `f04a2ee7bcf28a9f` and `cca99cf8328988a5`.

```sh
tools/xtask/target/debug/xtask joins docs --hash filmcraft PR071
tools/xtask/target/debug/xtask joins docs --hash effectcraft AE029
cd ~/.cache/cv20-1213
export TMPDIR="$PWD/tmp" CARGO_TARGET_DIR="$PWD/target"
cargo run -j 3 --offline
cargo run -j 3 --offline -- --weak-witnesses
cargo run -j 3 --offline -- --second-grid
cargo run -j 3 --offline -- --second-grid --weak-witnesses
cargo run -j 3 --offline -- --no-extra-motion
cargo run -j 3 --offline -- --no-tile
cargo run -j 3 --offline -- --motion-control
```

Selected output from the weak run and removal controls.

```text
PR071 extra adjustment T=(1,0) top/bottom repeat then reflect [0.000020027161, 0.000020027161, 0.000020002444, 0.000020002908] mixed=0.000020027161
AE029 scheduled tap errors [0.000119984953, 0.000119984953, 0.000119984953]
AE029 reverse guest across ordinary calls=1078, x/y=[0.000000000000, 0.000000000000]
PR071 width>=2 path 504/508 max=0.000000000000, legal T=(3,1) control=0.000020027161
PR071 preview 387 float/correct-byte pairs, max float error=0.000000465393; truncation rejected 387/387, 68944 differing bytes, max 1
AE029 opposite-quadrant control witness=(92, 75) reverse x/y=[0.000119984953, 0.000119984953]
Both numerical draws admitted
REJECT PR071 T=(1,0) missing or below admission margin
REJECT missing cross-tile corner witness [0.0, 0.0, 0.0]
```

The four primary runs exited 0 and checked 3,584 subset transitions. Each removal control exited 1. The alternate weak Motion control also exited 0. Two surviving variants were measured. App binaries, installed guests, live adapters, cache hooks, GPU and physical presentation, and actual codec output remain unverified. The EXR replay verifies the modelled same-size, same-path, same-mtime rewrite changed bytes. The reviewed hooks and preview stages are pinned source evidence. [Exit codes](/home/ash/.cache/cv20-1213/statuses-final.log), [Motion control](/home/ash/.cache/cv20-1213/motion-control.log), [No Motion log](/home/ash/.cache/cv20-1213/no-extra-motion.log), [No corner log](/home/ash/.cache/cv20-1213/no-tile.log).

Verdict PR071: reject f04a2ee7bcf28a9f
Verdict AE029: reject cca99cf8328988a5
