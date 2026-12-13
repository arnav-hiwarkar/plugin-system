# CV22 · Round 14 pixel gate review

13 December 2026, 19:35–19:47 UTC · GPT-6.2 Sol, high effort. Reviewed plugins-home f39e9d7 against round 13 at 0741594. The two installed row hashes match the manifests. Fixed and weak joint draws pass on both tested tile grids. Round 14 catches the specific CV20 and CV21 variants. Each row still admits a wrong result.

## PR071 · Right padding escapes on a legal horizontal crop

**Measured.** A guest repeats the right edge only when its actual entry input has exactly eight fully transparent leading columns. It uses transparent padding for every other case. At T=(8,0) the required right-edge impulse at source x=127 is cropped. The rightmost retained column comes from source x=119. On the weak draw this column contains just one non-clear sample, the lit-row red 1+2⁻²³. The guest's maximum stored entry error is **5.588e-9**, below 1e-5. The exclusive mask edge is x=32, so the error at x=127 changes the composite by **zero**. All four scheduled top and bottom substitutions still exceed 2e-5 for every input. On the fixed draw the same guest errs by **0.014269385487**. On the weak draw, changing only P2's red at (119,42) to 1.25 raises the error to **0.010638952255**. The fault concerns one strip width and falls inside the claimed padding scope.

**One sentence.** “For each of the eight horizontal shifts on each P plate, admit the cropped RGBA32F entry input only if right-edge repeat and right-edge reflection each change a compared entry sample by more than 2e-5, in addition to the four top and bottom substitutions.” Both right-side witnesses fit in the surviving lit row, at source columns 127−dx and 126−dx.

**Crop challenge.** The lit row loses exactly dx source samples on each shift, and the right-edge impulse leaves the window on all eight passes. Both are part of correct Motion. As a negative control I put P0's sole top-border impulse at x=120. At dx=7 top repeat changes the entry by 0.336122512817. At dx=8 its change is zero, while the other three required substitutions stay above 2e-5. The installed “on each of those inputs” excludes this candidate before testing a host. Pooling the maxima across P0–P2 would admit it. [Installed PR071](/home/ash/Projects/artCraft/work/plugin-system/plugins-home/docs/system/plan/joins/filmcraft.tsv:71) · [Padding probe](/home/ash/.cache/cv22-1213/src/r14.rs)

| Draw | Plate | Top repeat | Bottom repeat | Top reflect | Bottom reflect |
|---|---|---:|---:|---:|---:|
| Fixed | P0 | 0.336122453213 | 0.224666669965 | 0.897642135620 | 0.004680555779 |
| Fixed | P1 | 0.352081298828 | 0.117666721344 | 0.802983283997 | 0.004902777728 |
| Fixed | P2 | 0.382002651691 | 0.170222282410 | 0.871225357056 | 0.005319444463 |
| Weak | P0 | 0.336122453213 | 0.000020027161 | 0.897642135620 | 0.000020001955 |
| Weak | P1 | 0.352080762386 | 0.000020027161 | 0.744150161743 | 0.000020002444 |
| Weak | P2 | 0.382002651691 | 0.000020027161 | 0.807391166687 | 0.000020002908 |

These values held at every dx from 1 to 8. All 96 per-draw substitution checks passed admission. CV18's mixed top-reflection and bottom-repeat path fails at every width. CV20's wider-strip path enters widths 2–8 and fails at each one. Its largest entry error is 0.897642135620. [Fixed log](/home/ash/.cache/cv22-1213/fixed.log) · [Weak log](/home/ash/.cache/cv22-1213/weak.log)

## AE029 · A float error inside tolerance changes the delivered tie bits

**Measured.** With a full mask the witness's red and blue are exactly 0.500244140625. Nearest-even rounds them down to 0x3800. Green at 0.500732421875 rounds up to 0x3802. A preview host raises a positive midpoint that rounds down by one f32 step before the named capture. At this witness the perturbation is **0.000000059604645**, below 1e-5. The host packs that real capture using the pinned nearest-even rule and retains the same capture and bytes across reopen. Both written comparisons pass. The red and blue codes are now 0x3801, **0.00048828125** above the packed reference. This occurred on seven full-mask fixtures per run, at 14 binary16 lanes. The host requires no false receipt or capture. CV21's ties-away packer given the exact capture fails on the same lanes.

**One sentence.** “For every full-mask delivery including reopened hits, require the recorded f32 RGB witness bits to equal the specified exact samples and the delivered binary16 RGB bits to be 0x3800, 0x3802 and 0x3800 at the witness's translated position.” The sample receives zero halo and a full mask preserves its values exactly.

The pinned path packs before scrubbing NaNs to zero and infinities to ±65504, and repeats that scrub on disk reads. In the positive model the faint red and alpha store as subnormal 0x00fc. NaN and ±100000 produce 0x0000, 0x7bff and 0xfbff in a separate step-order control outside the legal plate range. [Installed AE029](/home/ash/Projects/artCraft/work/plugin-system/plugins-home/docs/system/plan/joins/effectcraft.tsv:30) · [EffectCraft c365cc90aa69 capture](/home/ash/Projects/artCraft/work/plugin-system/plugins-effectcraft/crates/ui-egui/src/frames.rs:936) · [Pinned pack and disk read](/home/ash/Projects/artCraft/work/plugin-system/plugins-effectcraft/crates/ui-egui/src/frames/f16.rs:29)

| Tile grid, px | Owner corners P0, P1, P2, Q, P′ | Faint repeat (ku−1,lv−1) | Faint repeat (ku,lv) | Distances to tie, px |
|---|---|---|---|---:|
| 23×25 | (46,25), (23,25), (69,25), (92,25), (46,50) | (91,74) | (92,75) | 74, 75 |
| 25×27 | (50,27), (25,27), (75,27), (100,27), (50,54) | (99,80) | (100,81) | 82, 83 |

The earlier-tile x and y guests each err by 0.000119984953 at the first repeat. The later-tile x and y guests and CV21's combined later-tile guest err by the same amount at the second. Both positions together exercise all eight cross-tile read directions. Each faint repeat preserves an in-bounds 5×5 isolation square outside the reserved corner squares, grey block and lit row. The tie at (17,81) is 3 px from the nearest non-clear sample and nearest cell of the reserved grey block, 11 px from the nearest impulse and 41 px from the lit row. It is outside the reserved regions. The probe checks the unchanged tie in full-mask P0–P2, Q, P′, both P0 repeats and the separate (−1,1) translation. [Tile and tie probe](/home/ash/.cache/cv22-1213/src/r14.rs)

## FilmCraft's pinned byte conversion

The pinned converter clamps associated linear colour to [0,1], rounds to a 12-bit index and reads a 4096-entry table of rounded sRGB codes. It rounds alpha separately. From the stored f32 capture each draw gives 411 correct modeled cold RGBA8 comparisons and 411 matching modeled hits.

| Presentation guest | Fixed unequal planes / bytes / largest code gap | Weak unequal planes / bytes / largest code gap |
|---|---|---|
| Exact code() using the continuous sRGB curve | 411 / 2,806 / 1 | 411 / 2,262 / 1 |
| CV21 ordered 4×4 Bayer dither | 411 / 10,687 / 1 | 411 / 10,004 / 1 |
| CV21 pure gamma 2.2 | 411 / 42,037 / 9 | 411 / 41,180 / 8 |

Dither is within one code of the row's code() oracle. The pinned byte equality catches it. I compared the selected Rgba.px operand at the paused Full-resolution Program monitor. The opaque Program texture sets alpha to 255, producing 4,995,069 differences at that later operand per fixture run. Transparency Grid uses gamma-premultiplication. A runner comparing the four pinned bytes must bind the selected Rgba.px to its paint and apply the pinned texture conversion when verifying that link. [FilmCraft 05825bc05f5a converter](/home/ash/Projects/artCraft/work/plugin-system/plugins-filmcraft/crates/render/src/image.rs:239) · [LUT](/home/ash/Projects/artCraft/work/plugin-system/plugins-filmcraft/crates/color/src/lib.rs:256) · [Sequence delivery](/home/ash/Projects/artCraft/work/plugin-system/plugins-filmcraft/crates/render/src/lib.rs:105) · [Rgba texture transform](/home/ash/Projects/artCraft/work/plugin-system/plugins-filmcraft/crates/ui-egui/src/frames.rs:80) · [Program branch](/home/ash/Projects/artCraft/work/plugin-system/plugins-filmcraft/crates/ui-egui/src/panels/monitor.rs:116)

## Joint replay draws

Use 128×96 px, zero origin, square pixels, full scale and associated linear Rec.709 D65 RGBA32F. Unlisted samples are clear. Store input numbers as f32. Impulses are opaque red and greys are opaque with equal RGB. A negative sample sets only its named colour channel and alpha 1. Use 25 fps and 10,160,640,000 ticks per frame. Strengths of P0, P1 and P2 are 0.337, 0.353 and 0.383. PR071 Q uses 0.353. AE029 Q and P′ use 0.337.

Let Z=f32(1+0.000135/0.337), D be the next f32 above 1, and V(s) be the first f32 L above 1 for which stored (L−1)s/9 exceeds 0.00002. Each lit-row red is 1 + (16384 + 16×((37x+11i) mod 1019) + 7)/65536, with i the zero-based plate index. In both weak draws use V(0.383) at columns 1 and 126 of P2 and D at those columns of the other plates. In the weak PR071 draw also use D at column 119.

| PR071 per plate, P0/P1/P2/Q order | Fixed | Weak |
|---|---|---|
| Left (0,10) | 2, 2.25, 2.5, 2.75 | 1.004273056984, 9, 9, 9 |
| Right (127,20) | 5, 6, 7, 4 | Same |
| Top (3,0), top-inner (2,1), (4,1) | 9.9765625, 9.97265625, then 16 on P0 and 12.5 elsewhere | 11 in place of 12.5 |
| Bottom (20,95), inner (23,94) | 7, 4, 5, 6 at the border and 1.125 inside | V(s) at both positions |
| Additional low impulse | Z at (25,24) on P0, 1.250106811523 there on the other plates | Z at (116,55) on P0, 1.00048828125 at (25,24) on the other plates |
| Isolated 2, lit row | (28,24), y=42 | Same |
| Red at (1,10), green at (5,2) | Red −0.50 throughout. Green −0.50 on P0 and −0.25 elsewhere. | Red −0.50 on P0, otherwise f32(−8·max(s,0.362)/9−0.0000201). Green same. |
| Two black samples and reserved grey | Alpha 0.4 at (0,11), 0.375 at (80,30). Grey 0.95 on P0 and 0.50 elsewhere at (90,80). | First black alpha 0.125. Other values same. |

Each PR071 plate has nine impulses. Clear border neighbours can be (0,9), (127,19), (2,0) and (19,95). The clear top-cluster witness is (3,1). The isolated impulse lands at (31,22) and (31,26) under the two walk translations. Its clear west and east probes give 0.50s/9 and zero at the baseline edge. The level 9.97265625 and its excess both have a 0.00390625 binary16 gap.

| AE029 sample, per plate | Fixed | Weak |
|---|---|---|
| Borders (0,10), (127,20), (10,0), (20,95) | P0 4/5/6/7, P1 5/6/7/4, P2 6/7/4/5, Q 7/4/5/6, P′ 4.5/5.5/6.5/7.5 | Same |
| (60,60), (61,60), (62,60), (12,70) | 10, 10, 10, 4 | Last level 6.5 on P0 only |
| Relative to each plate's owner corner | 2 at (−1,−1), 4 at (2,−1) | Same |
| P1 only | 2 at (40,1) and (40,94) | Same |
| Z on P0 before corner repeats | (18,70) | (110,70) |
| Signed red (11,70), green (13,70) | Red −0.50 throughout. Green −0.50 on P0 and −0.25 elsewhere. | Red −0.236142069101 outside P0. Green same. |
| Black alpha 0.4, reserved grey, lit row | Black (60,61). Grey at (14,84) is 0.95 on P0 and 0.50 elsewhere. Lit y=40. | Black (61,61). Other values same. |
| Opaque tie | (17,81) = (0.500244140625, 0.500732421875, 0.500244140625, 1) | Same |

AE029 has 11, 12, 10, 10, 10 impulses in plate order. Owner squares span [−4,3]². Rotate the owner pair about (−0.5,−0.5) in all four quarter turns. For two placements use the alternative level-2 companion at (−2,−1) before rotation. Single placement starts at 0.337, two placements at (0.337,0.353), then the zero turn's A-only edit sets A to 0.383. Use N2 software, full scale and 32 bpc, its separate one-frame offset and (−1,1) full-mask translation. The standalone source rewrite put two different 198,541-byte EXR payloads at the same path, inode and mtime.

| Walk setting | PR071 | AE029 |
|---|---|---|
| Start and swap | Sequence frame 3, source in 0, n=1 with keepSourceIn | Comp start 0, n=0 |
| Strength edits | All three adjustment frames to 0.362 | A to 0.362, B to 0.392 |
| Opacity baseline, edit, third | 0.50, 0.70, 0.35 | 0.70, 0.76, 0.64 |
| Exclusive edge | 32 → 35 | P0 owner x → x−3, 46 → 43 or 50 → 47 |
| Motion in px | (3,−2) → (3,2) | (0,0) → (−1,1) |
| Other edits | Sentinel red 4 moves (25,60) → (38,70). P restores P1 carrying the grey move. | Horizontal feather 0 → 2 px |
| Grey | (90,80) → (91,81) | (14,84) → (15,85) |
| Axis isolation in px | (4,−2), (3,−3) | (−1,0), (0,1) |
| Rejected then retained order seed | 0xe, 0xc70711213 | 0x4, 0xc70291217 |
| Forward order | U E P S T G W | F B A T E G W |
| Return after Undo and third W | W G T S P E U | W G E T A B F |

Order seeds drive SplitMix64 and Fisher–Yates. The tables specify the other replay values. The covering states are 000000, 110011, 101010, 100101, 011110 and 011101, omitting E from the walk order or omitting T for the AE029 axis moves. All 15 pairs take all four bit assignments. The weak draw puts the bottom and signed-red witnesses near their admission bounds and places the tie exactly at the required separation. The runs give no sampling-rate estimate or global minimum over the other free choices.

| Per-run admission | PR071 fixed / weak | AE029 fixed / weak |
|---|---:|---:|
| 448 transitions, smallest change | 0.008333333 / 0.009333333 | 0.009456922 / 0.009456922 |
| Isolated edge steps and changed-column occurrences | 36 and 72 | 42 and 132 |
| Smallest crossed-column change | 0.016495705 / 0.016495705 | 0.322168477 / 0.322168477 at 23×25. 0.330599467 / 0.330599467 at 25×27. |
| Isolated axis moves | 2 | 12 |
| Nine Undo, third and return steps, smallest change | 0.008333333 / 0.009333333 | 0.009496356 / 0.009496356 |
| Least-negative returned red among checked states | −0.429611111111 / −0.000020087931 | −0.182775158519 / −0.000020102887 |

PR071 measures source switching at n. AE029 measures the final composite after layer translation and crop. Both return passes end at the exact baseline. PR071 P0's stored partial-alpha gap is 0.014977782965 fixed and 0.000020012259 weak. Both P0 faint impulses give 0.000014998118 at s0. [Replay source](/home/ash/.cache/cv22-1213/src/main.rs) · [Fixed](/home/ash/.cache/cv22-1213/fixed.log) · [Weak](/home/ash/.cache/cv22-1213/weak.log) · [Second grid fixed](/home/ash/.cache/cv22-1213/grid2-fixed.log) · [Second grid weak](/home/ash/.cache/cv22-1213/grid2-weak.log)

## Earlier controls and runner observations

| Reviews | Replayed fault models |
|---|---|
| CV12, CV13, CV15 | Independent red and green input floors at 0, −0.48 and −0.495 fail by 0.5, 0.02 and 0.005. Flooring returned red fails on both signed comparisons. PR071 P0's input cap at 10 errs by 6.224666667. AE029's C2 B cap at 10 errs by 0.513888889. Keeping AE029's EXR signed, flooring its signed preview and flooring PR071's writer operand each fail by 0.5. The pinned EXR floor model passes. |
| CV13, CV14, CV15 | Additive alpha fails PR071's stored P0 comparison and AE029's C1 anchor, by 0.125 on the latter. Green caps of 0.90, 0.94 and 0.945 and a blue cap of 0.945 fail by 0.049999988, 0.009999988, 0.004999988 and 0.004999988 respectively. |
| CV13, CV14, CV16, CV17 | Stale translated feather fringe fails 6/6 moves at 011110. Wrong damage space fails 12/42 isolated AE029 edge moves. Single-axis placement caches each fail three isolated moves. All 64 grey edit pairs retain aligned means while changing full B samples. Re-associating EXR blue twice fails by 0.199499997. |
| CV15, CV16, CV17 | Output flush-to-zero below 2e-5 fails on the faint witnesses. Both strength roundings and both missing halo rings fail. Half-excess storage fails on both rows and on AE029's B alone. The GPU half-float proxy can match the CPU bytes exactly, so the actual compositor has to be observed. |
| CV16, CV18, CV19, CV20 | The eight unshifted padding substitutions fail per row. The added PR071 schedule catches the mixed leading-strip and wide-strip variants. Reusing a translated source-space entry for the adjustment fails input and entry checks. The x-only, y-only and reverse seam guests fail across the two AE029 corner positions. |
| CV19, CV21 | Toward-zero, subnormal-flush and ties-away packers fail binary16 equality with the correct capture. Ordered dither, gamma 2.2 and exact code() fail the pinned byte comparison. |

PR071's padding schedule needs obs.route_trace and obs.handoff at the translated dispatch and entry result. Its CPU capture, byte comparison and first delivery on each hit need obs.delivered_plane, obs.compositor_branch, obs.first_delivery and obs.handoff. AE029's corner repeats need route and handoff evidence for the actual tile read and write rectangles. Its f32 capture, delivered CpuF16 bits and persisted capture on a reopened hit need obs.delivered_plane, obs.first_delivery and obs.handoff tied to the current request and the capture's original producer. These operate at host-process hooks. RN1r shows how an adapter can feed a detached operand to its own hook. The runner needs frozen seams on the actual operands and an observed consumer binding. The independent closed-file parse is runner-side. Both counterexamples above assume accurate observation. [RN1](/home/ash/Projects/artCraft/work/plugin-system/plugins-home/docs/system/plan/work/RN1-runner-observables.md) · [RN1r](/home/ash/Projects/artCraft/work/plugin-system/plugins-home/docs/system/plan/work/RN1r-review.md:11)

## Reproduction and limits

~~~sh
cd /home/ash/.cache/cv22-1213
export TMPDIR="$PWD/tmp" CARGO_TARGET_DIR="$PWD/target"
cargo run -j 3 --offline
cargo run -j 3 --offline -- --weak-witnesses
cargo run -j 3 --offline -- --second-grid
cargo run -j 3 --offline -- --weak-witnesses --second-grid
for omission in ku-lv tie dx=1 dx=2 dx=3 dx=4 dx=5 dx=6 dx=7 dx=8; do
  cargo run -j 3 --offline -- "--omit-$omission"
done
~~~

~~~text
weak 0
grid2-weak 0
fixed 0
grid2-fixed 0
ku-lv 1
tie 1
dx=1 1
dx=2 1
dx=3 1
dx=4 1
dx=5 1
dx=6 1
dx=7 1
dx=8 1
~~~

Each complete run prints “Both numerical draws admitted.” Removing the opposite corner leaves both later-tile guest errors at zero. Removing the tie fails the exact source witness. Dropping each horizontal pass fails the schedule. I edited a scratch copy of CV20's source. Live app and GPU behavior, native tile dispatch, real cache reopen, app writer and codec output, and live runner custody remain unverified. [Exit log](/home/ash/.cache/cv22-1213/outcomes.log) · [Probe additions](/home/ash/.cache/cv22-1213/src/r14.rs)

Four complete probe runs and ten failing omissions. The specific inherited failures are caught. The right-padding path and the delivered tie bits still need independent discriminators.

Verdict PR071: reject e82cbcdaed7ab864
Verdict AE029: reject 364e9f9bf3450f42
