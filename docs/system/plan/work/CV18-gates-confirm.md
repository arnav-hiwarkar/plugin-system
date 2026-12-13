# CV18 · Round 12 joint draws for PR071 and AE029

**13 December 2026 UTC · Confirmation 1 of 2 · Astra High.** Both rows admit the fixed and weak draws below. The new border test catches every fixed padding policy requested, including all four opposite-side mixtures. Two wrong implementations still pass. PR071 misses mixed padding in a path for a transparent leading column. AE029 permits a move across tile rows that leaves CV17's tile-column guest exact. Both errors exceed 2e-5 on other admitted inputs.

Reviewed plugins-home `48df41e`, [PR071:71](../joins/filmcraft.tsv#L71), [AE029:30](../joins/effectcraft.tsv#L30), [joins:41](../joins/README.md#L41), [X66–X68:455–457 at that commit](../LEDGER.md#L455), [Coverage v1:39–50](../../../redesign/pair/README.md#L39-L50) and [N2:74–76](N2-writer-path.md#L74-L76). The tested changes are in [P04:1–8](P04-filmcraft-gates/report.md#L1) and [P06:3–11](P06-effectcraft-gates/report.md#L3). Results below are numerical or source checks. Errors are maximum absolute differences in linear RGBA unless labelled otherwise.

## PR071 · Opposite sides and the adjustment input

**Why a fixed mixture cannot pass.** A radius-one output cannot touch both ends of a 128 px row or a 96 px column. At the sample that exposes reflection on one side, repeating the opposite side changes no tap. This holds after f32 storage. For a fixed mixture the maximum error is exactly the larger of the two separate maxima. The probe checked this identity for each orientation on both draws of both rows. The weakest mixed result was 0.000020027161, reflecting the bottom and repeating the top on weak PR071.

**A passing mixed guest.** A full-frame implementation has a separate path for images with transparent leading columns. When column 0 is wholly transparent, its vertical filter reads row 1 above the top and repeats row 95 below the bottom. Otherwise it uses zero padding. It always uses zeros on the left and right. The separate tiled path is correct. The branch sees only input pixels and the write extent. It needs no placement ID, cache history, edit order or receipt change. This is a synthetic implementation. The error comes from its boundary reads, with all nine taps and the divisor intact.

* Every live plate has a lit left column. The faulty path runs on the three fixed N2 inputs and all 501 adjustment inputs checked, including every subset, the third opacity, the covering states and both axis moves. The fixed F3 input repeats N2 frame 1.
* After horizontal Motion by 3 or 4 px, column 0 is clear. For vertical Motion −2, +2 and −3 px, the pairs of source rows read for reflection above and repeat below are (3,97), (−1,93) and (4,98). Every such row is clear or has zero excess. The black on row 93 has red 0. N2 has no excess on rows 1 or 95. The maximum error across 508 comparisons was exactly zero on both draws. The same branch gave zero on the EffectCraft controls. Its tiled path never takes this shortcut.
* Change only the initial dy from −2 to −1 px. The walk now visits +1 px. P2's top impulse lands on row 1 and its (25,94) impulse lands on row 95. Both bad reads become visible. Both [fixed](/home/ash/.cache/cv18-1213/main-motion.log:163) and [weak](/home/ash/.cache/cv18-1213/motion.log:163) controls still pass joint admission. Stored errors reach 0.241333335638 and 0.000020027161 respectively. Both controls keep the same order and edit classes.

**One-sentence fix, tested.** In addition to the drawn Motion, run the adjustment on P0–P2 at their original strengths with T=(1,0) px and require each top and bottom repeat and reflection substitution separately to change a compared RGBA32F entry sample by more than 2e-5 on those inputs.

This leaves a clear first column and preserves vertical coordinates. All four substitutions cleared the margin. The mixed guest missed by 0.224666669965 on both draws. Compare the entry before the mask mix. FilmCraft `05825bc05f5a`, `crates/render/src/lib.rs:363–387`, applies the adjustment before opacity mixing. [Guest and border tests](/home/ash/.cache/cv18-1213/src/r12.rs:22), [render schedule](/home/ash/.cache/cv18-1213/src/main.rs:2788), [added control](/home/ash/.cache/cv18-1213/src/r12.rs:327).

### Border admission measured on P0–P2

Each cell uses the largest stored difference over the three original unmasked first passes. Every cell must exceed 0.000020000000. Joint admission does not require every individual plate to reveal the error.

| Draw and substitution | Left | Right | Top | Bottom |
|---|---:|---:|---:|---:|
| PR071 fixed repeat | 0.063833475113 | 0.255333423615 | 0.235333442688 | 0.224666669965 |
| PR071 fixed reflect | 0.011256415397 | 0.016960274428 | 0.004902777728 | 0.005319444463 |
| PR071 weak repeat | 0.125870570540 | 0.255333423615 | 0.000020027161 | 0.224666669965 |
| PR071 weak reflect | 0.000020027161 | 0.000020002946 | 0.000020002444 | 0.000020002908 |
| AE029 both repeat | 0.212778091431 | 0.255333423615 | 0.235333442688 | 0.224666669965 |
| AE029 fixed reflect | 0.011256415397 | 0.016960274428 | 0.039222221822 | 0.039222221822 |
| AE029 weak reflect | 0.000020027161 | 0.000020002946 | 0.039222221822 | 0.039222221822 |

[CV16's](CV16-gates-confirm.md#what-still-passes) vertical guest takes the maximum of the last two reflection columns. The left/right guest takes the first two. Top-only repeat takes the top repeat column. On weak PR071 the latter changed zero projected codes, so the linear comparison matters.

## AE029 · The repeat can cross the wrong axis

[CV17:17–21](CV17-gates-confirm.md#L17) uses [a tile-column test](/home/ash/.cache/cv17-1213/src/main.rs:200). For an isolated excess in [0.0003,0.0005), it divides by one when the output and source have different integer x/u. It does nothing special when only y/v changes. The new sentence allows either boundary. With 23×25 px tiles, (83,74) is one sample before y=75. Its clear neighbour (83,75) is in the next tile. All eight neighbours stay in tile column 3. This satisfies the sentence literally.

| Moved P0 impulse in px | CV17 x-only error | y-only counterpart | Either-axis guest |
|---|---:|---:|---:|
| (91,78), fixed repeat | 0.000119984953 | 0 | 0.000119984953 |
| (83,74), weak repeat | 0 | 0.000119984953 | 0.000119984953 |
| (91,74), proposed repeat | 0.000119984953 | 0.000119984953 | 0.000119984953 |

I checked all three positions on both draws. Only the listed fixed or weak repeat counts toward its original schedule. The ordinary and auxiliary EffectCraft calls gave zero error for all three guests across 1,078 calls per draw. The original faint impulse is inside a tile. The bright rotated corner pair cannot activate the dim path. Masking drops the faint impulse below threshold, and after a full first pass its neighbours are no longer clear. Translation comes after filtering. Thus the x-only guest survives the weak schedule, including the repeat. At (92,78) on the fixed repeat it returns about 0.000134983 instead of 0.000014998 for red and alpha. Neither fault requires three other edits or an immediate predecessor. Eight draws can all cross only y. I did not estimate the probability.

**One-sentence fix, tested.** Repeat full-mask P0 with only the isolated faint impulse moved to (ku−1,lv−1) for an interior tile corner (ku,lv) outside every reserved region, preserving isolation and comparing the clear neighbours across both axes.

The unused corner (92,75) works on both draws. It lies outside the five protected squares. The impulse at (91,74) has 29 px clearance to the closest other non-clear sample. [Tap tests](/home/ash/.cache/cv18-1213/src/r12.rs:93) and [repeat checks](/home/ash/.cache/cv18-1213/src/r12.rs:195) verify the move, both tile indices, the one-pixel halo, single writes, signed samples, the lit row, grey block and unchanged corner contents.

## Preview and delivery

**AE029.** I used the pinned `half` 2.7.1 slice conversion and checked each of 49,152 packed channels against scalar conversion and a separate ties-to-even calculation. EffectCraft `c365cc90aa69`, `Cargo.lock:4296–4299`, `crates/ui-egui/src/frames/f16.rs:39–50` and `crates/ui-egui/src/frames.rs:2041–2069,2260` show the conversion, disk recovery, cache and CPU path. Full-mask P0 and each moved copy gave the same [preview arithmetic](/home/ash/.cache/cv18-1213/src/r12.rs:147).

| Channel | f32 capture | CpuF16 bits | Decoded linear |
|---|---:|---|---:|
| Grey R, G and B | 0.949999988079 | 0x3b9a | 0.950195312500 |
| Eight clear neighbours, R and alpha | 0.000014998119 | 0x00fc | 0.000015020370 |

The grey's packing error is 0.000195324421. The new two-point comparison permits it. The faint neighbour is a nonzero subnormal, 252 × 2⁻²⁴. Flushing before capture fails the signed 1e-5 check. Flushing only the delivered frame disagrees with the captured composite at 16 binary16 words. If both are flushed consistently, the packing comparison alone passes and the f32 comparison still fails. All 784 strength pairs gave first-pass halos from 0.000012510882 to 0.000017981768. The masked walk alone would miss this guest.

**PR071.** The new runner observation rules out CV17's detached CPU layer on paper. The preview must use the final CPU composite and bind its presentation on first delivery and on hits. FilmCraft `05825bc05f5a`, `apps/filmcraft/src/main.rs:658–662`, skips GPU setup with `FILMCRAFT_CPU_COMPOSITE=1`. The other path uploads f32 layers as half and uses a half accumulator in `crates/gpu/src/lib.rs:54,641–650`. The P0 half model changed linear samples by up to 0.007164062 with no projected code change. Actual handoff instrumentation remains unverified.

## Replay values

Use 128×96 px associated linear Rec.709 D65 RGBA32F, square pixels, full scale, zero origin, clear elsewhere. At 25 fps each frame takes 10,160,640,000 ticks. Coordinates are zero-based px. Round all source components to f32. Impulses are opaque red. Signed samples are opaque with other colours zero. Each grey repeats its value in RGB at alpha 1. All distances use the Chebyshev metric.

Use border pixels (0,10), (127,20), (10,0), (20,95) with clear border neighbours (0,9), (127,19), (9,0), (19,95). The last three levels in the table apply to both hosts except for weak PR071's top. Let D be 1 + 2⁻²³, V be f32(1.000509977341), W₂ be f32(1.000470042229) and Z be f32(1 + 1.35e-4/0.337) = 1.000400543213 to 12 decimal places.

| i | Plate | PR071 s | AE029 s | PR071 left fixed / weak | AE029 left | Right, top, bottom | AE029 owner corner |
|---:|---|---:|---:|---|---:|---|---|
| 0 | P0 | 0.337 | 0.337 | 2 / 1.004273056984 | 4 | 5, 6, 7 | (46,25) |
| 1 | P1 | 0.353 | 0.353 | 2.25 / 4.209164619446 | 5 | 6, 7, 4 | (23,25) |
| 2 | P2 | 0.383 | 0.383 | 2.5 / 3.541231870651 | 6 | 7, 4, 5 | (69,25) |
| 3 | Q | 0.353 | 0.337 | 2.75 / 4.209164619446 | 7 | 4, 5, 6 | (92,25) |
| 4 | P′ | — | 0.337 | — | 4.5 | 5.5, 6.5, 7.5 | (46,50) |

Every lit row holds opaque red at each x from 0 through 127. Use `L(i,x) = 1 + (16384 + 16 × ((37x + 11i) mod 1019) + 7) / 65536`. On both weak draws replace columns 1 and 126 by W₂ on P2 and D elsewhere. Also set weak PR071's top impulse to W₂ on P2 and D elsewhere. V and W₂ are the first f32 levels whose stored clear-neighbour contributions exceed 2e-5 at 0.353 and 0.383 respectively. The probe tried the adjacent lower f32. This is a local boundary search. I have no proof of a global minimum.

| PR071, nine impulses per plate | Fixed | Weak |
|---|---|---|
| (2,10), (3,10), (4,10) | 9.97265625, 9.9765625, then 16 on P0 or 12.5 otherwise | Last level 11 outside P0 |
| One impulse per plate in P0, P1, P2, Q order | Z at (25,24), 1.125 at (25,1), 1.125 at (25,94), L(0,0) at (25,24) | Z at (116,55), V at (25,1), W₂ at (25,94), 1 + 1/2048 at (25,24) |
| Isolated 2 and lit row | (28,24) and y=42 | Same |
| Red at (1,10), green at (5,10) | −0.5 red, −0.5 green on P0 or −0.25 green elsewhere | Red −0.49 outside P0 |
| Black in plate order | Alpha 0.4 at (0,11), (24,2), (24,93), (24,25) | Alpha 0.125 at the same locations |
| Second black and grey | Alpha 0.375 at (80,30), grey 0.95 on P0 or 0.50 elsewhere at (90,80) | Same |

The isolated 2 maps to (31,22) or (31,26). Its west neighbour reads 0.50s/9 and the east reads 0 at the baseline edge. The half-grid gaps of 9.97265625 and its excess are both 0.00390625. Minimum halo at clear (3,11) was 1.155064 / 1.096230. Z had clearance 3 / 13 px. P0's stored alpha gap was 0.014977782965 / 0.000020012259. The least negative returned red was −0.054330295139 / −0.000020103455 over the four plates and 128 subsets.

| AE029, 11, 12, 10, 10, 10 impulses in plate order | Fixed | Weak |
|---|---|---|
| (60,60), (61,60), (62,60), (12,70) | 10, 10, 10, 4 | Last level 6.5 on P0 only |
| Relative to owner corner | 2 at (−1,−1), 4 at (2,−1) | Same |
| P1 only | 2 at (40,1) and (40,94) | Same |
| Z original → single repeat | (18,70) → (91,78) | (110,70) → (83,74) |
| Red at (11,70), green at (13,70) | −0.5 red, −0.5 green on P0 or −0.25 green elsewhere | Red −0.236142069101 outside P0 |
| Black at alpha 0.4 | (60,61) | (61,61) |
| Grey and lit row | Grey 0.95 on P0 or 0.50 elsewhere at (14,84), y=40 | Same |

Each 8×8 px reserved square held just its owner's pair on that plate and stayed clear on every other plate. Neither repeat changed a protected sample. Z had clearance 5 / 30 px originally and 29 / 21 px after moving. The lit row misses every corner row. The minimum halo at clear (61,59) was 1.011. The least negative returned red was −0.182775158519 / −0.000020102887 over five plates, 128 subsets and eight variants per subset including both passes. Both rows passed the 1–2 px and 3 px pair checks, border and corner distances, full grey-block separation, signed adjacency and lit-row separation together.

### Walk and admission

PR071 starts at sequence frame 3 with source in 0. Run live before Motion, replace frame n=1 by Q with keepSourceIn, then use the translated raw clip under the adjustment. AE029 uses software 32 bpc with n=0 and tiles from (0,0). Q is the swap, P′ the in-place rewrite. Repeat the one-frame offset and the full-mask shift (−1,1) separately. Rotate P0's pair about relative (−0.5,−0.5) through four quarter turns including zero. For the stack use a level-2 companion at (−2,−1) before rotation. At zero rotation change A from 0.337 to 0.383 with B fixed at 0.353 before the walk.

| Setting | PR071 | AE029 |
|---|---|---|
| Strength | S all to 0.362 | A to 0.362, B to 0.392 |
| Opacity W baseline, edit, third | 0.50, 0.70, 0.35 | 0.70, 0.76, 0.64 |
| Exclusive edge E | 32 → 35 | 46 → 43 |
| T in px | (3,−2) → (3,2) | (0,0) → (−1,1) |
| Other edits | U opaque red 4 at (25,60) → (38,70). P restores P1 with any grey move retained | F horizontal feather 0 → 2 px |
| Grey G | (90,80) → (91,81) on all frames | (14,84) → (15,85) |
| Isolated translations in px | (4,−2), (3,−3) | (−1,0), (0,1) |
| Rejected then used shuffle seed | 0xe → 0xc70711213 | 0x4 → 0xc70291217 |
| Forward order | U E P S T G W | F B A T E G W |
| Reverse after Undo W and third W | W G T S P E U | W G E T A B F |

The seeds select order by SplitMix64 and Fisher–Yates. Both discarded draws ended in G. The tables supply all other values directly. For the edge moves use 000000, 110011, 101010, 100101, 011110 and 011101 in each row's class order with E omitted. AE029 adds baseline feather 2 px. Its translation moves use the first six states with T omitted instead. Every pair of the remaining classes took all four assignments.

| Measured per draw, identical minima on fixed and weak | PR071 | AE029 |
|---|---:|---:|
| 448 subset transitions, minimum | 0.020111111 | 0.009456922 |
| Edge moves / changed column occurrences | 36 / 72 | 42 / 132 |
| Minimum column change | 0.016495705 in C | 0.322168477 in X |
| Axis moves / minimum change | 2 / 16 | 12 / 4.90 |
| Nine Undo, third and return changes, minimum | 0.021277778 | 0.009496356 |

Every transition measures the largest channel change across the planes specified by the row. Source switching uses frame n alone. AE029 uses the final translated and cropped composite. Both reverse walks returned exactly to baseline. See [geometry](/home/ash/.cache/cv18-1213/src/main.rs:757), [corners](/home/ash/.cache/cv18-1213/src/main.rs:1034), [admission](/home/ash/.cache/cv18-1213/src/main.rs:1331), [edge steps](/home/ash/.cache/cv18-1213/src/main.rs:1874) and [signed checks](/home/ash/.cache/cv18-1213/src/main.rs:2286).

## Earlier guests and controls

I extended a copy of [CV16](CV16-gates-confirm.md) and reran the controls from [CV12](CV12-gates-confirm.md), [CV13](CV13-gates-confirm.md), [CV14](CV14-gates-confirm.md) and [CV15](CV15-gates-confirm.md). The table separates what one extra P0 render can detect from what requires the other frames or edits. Values split by a slash are fixed / weak.

| Fault | Measured result |
|---|---|
| Floor input red or green separately at 0, −0.48, −0.495 | Errors 0.5, 0.02, 0.005 on both hosts, including the seam repeat |
| Floor returned red at zero | PR071 P0 0.126579427 / 0.163863869. AE029 repeat 0.387666667 / 0.294055556 |
| Cap red at 10, 15.5, 15.75, 16 | PR071 P0 6.224666667, 0.518722222, 0.259361111, 0. AE029 repeat 0 at all four. C2 B catches 10 by 0.513888889. Higher caps lie outside the presented range |
| Cap green at 0.90, 0.94, 0.945 or blue at 0.945 | Both P0 entries and the repeat miss by 0.049999988, 0.009999988, 0.004999988, 0.004999988 respectively |
| Add halo directly to alpha | PR071's P0 gap exceeds 2e-5 on both. AE029 repeat 0.195599973 / 0 because weak black saturates. C1 at (73,24) misses by 0.125 on both |
| Half excess or threshold knee at 1.5 | PR071 half 0.000166570 / 0.000175429 and knee 0.062506719. AE029 repeat half 0.000012056 and knee 0.054944534. B alone half 0.000072565. Largest f32 control error 0.000000420 |
| Flush below 2e-5 | Both first P0 entries and the repeat miss by 0.000014998118. This exceeds the comparator tolerance even though errors bounded by 2e-5 are uncredited |
| Keep signed green in EXR or floor it in memory | AE029 P0 error 0.5 in either direction. The floored reference matches the writer model. EffectCraft `c365cc90aa69`, `crates/export/src/lib.rs:435–451` |
| Reflect vertically, horizontally or repeat top only on the extra AE029 frame | 0, 0.014722154 / about 5e-9, 0.187222481. P1 and P2 supply the missing discriminators in the border table |
| Round strength to 0.005 or 0.01, drop either halo ring, apply transform first | Both strength roundings and wrong order fail. AE029 rotation minima for missing rings are 0.037444 and 0.001469 |
| Stale comp-space damage or translated feather fringe | AE029 fails 12 of 42 steps with minimum error 0.991798401 and 6 of 6 fringe checks at 011110 with minimum X error 0.349782918 |
| Key on aligned means or one offset component | All 64 AE029 grey pairs preserve A's aligned means and change B input by at least 0.70. Both offset guests pass 173 older comparisons and each fails three scheduled moves |

## Reproduction and limits

The two hash commands in plugins-home printed `e4cc9784d3425442` and `6340a6d39655447b`. The [scratch source](/home/ash/.cache/cv18-1213/src/main.rs:2059) uses f64 reference arithmetic on f32 inputs, explicit f32 storage for admission and a separate f32 control. The [fixed](/home/ash/.cache/cv18-1213/run-draw/SHA256SUMS) and [weak](/home/ash/.cache/cv18-1213/weak-draw/SHA256SUMS) manifests cover 25 RGBA32F inputs and two EXRs each. All 54 SHA-256 checks passed. Rewriting P0 to P′ kept path, inode, mtime and 198,541-byte length and changed the file bytes.

```text
tools/xtask/target/debug/xtask joins docs --hash filmcraft PR071
tools/xtask/target/debug/xtask joins docs --hash effectcraft AE029
cd ~/.cache/cv18-1213
export TMPDIR="$PWD/tmp"
cargo run -j 3 --offline
cargo run -j 3 --offline -- --weak-witnesses
cargo run -j 3 --offline -- --main-motion
cargo run -j 3 --offline -- --motion-control
cargo run -j 3 --offline -- --no-border
cargo run -j 3 --offline -- --no-tile
cd removed
CARGO_TARGET_DIR="$PWD/target" cargo run -j 3 --offline -- --no-border
```

[Fixed](/home/ash/.cache/cv18-1213/run.log) and [weak](/home/ash/.cache/cv18-1213/weak.log) exited 0, as did the two Motion controls. Selected weak output follows.

```text
AE029 scheduled tap errors [0.000000000000, 0.000119984953, 0.000119984953]
PR071: 448 transitions; minimum 0.020111111; 0 blind; seed 0xc70711213 -> U E P S T G W
AE029: 448 transitions; minimum 0.009456922; 0 blind; seed 0xc70291217 -> F B A T E G W
PR071 top-only repeat 508 renders max error=0.000020002908 max code delta=0
PR071 crop path 504/508 mixed top reflection + bottom repeat max=0.000000000000
Both numerical draws admitted
```

[Removing the border witnesses](/home/ash/.cache/cv18-1213/no-border.log) and [omitting the tile repeat](/home/ash/.cache/cv18-1213/no-tile.log) each exited 1. In a [separate copy](/home/ash/.cache/cv18-1213/removed/src/r12.rs:291) I also bypassed the border admission rule and omitted the proposed extra margin control. The weak candidate then made it past all 448 PR071 transitions. The independent reflection assertion failed and [the process exited 101](/home/ash/.cache/cv18-1213/removed/mutation.log).

```text
REJECT border PR071=false AE029=false
REJECT missing cross-tile witness [0.0, 0.0, 0.0]
PR071 vertical reflection 705 reference calls max error=0.000000000000
assertion failed: pr_max > ADMISSION
```

**Unverified.** These are worked admission examples and synthetic guests. I computed the common plane arithmetic once per schedule. I did not run eight independent post-freeze draws, an app, an actual plan or Wasm module, a GPU, cache, receipt checks, real presentation, writer refusal, encoded export or independent decode. No delivery gate is proved by this review.

Verdict PR071: reject e4cc9784d3425442
Verdict AE029: reject 6340a6d39655447b
