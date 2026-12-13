# CV12 · Round 9 joint draws for PR071 and AE029

**13 December 2026 UTC · Confirmation 1 of 2 · Measured in a Rust reference probe.** Both draws exist. All 896 one-edit comparisons, 78 isolated edge moves, 204 column checks, four single-axis moves and 18 Undo, third-value and return edits cleared the required margin. Neither translation nor the grey move hid an edge witness. The requested wrong guests and damage host all failed on these seeds.

**Reject both rows.** Another legal draw makes a guest that floors the computed red channel at zero exact on both rows. PR071 also lets an input cap of 10 pass within tolerance. The issue is the size and sign of the expected difference. The geometry and order constraints can coexist.

**Source.** The reviewed versions are plugins-home `10c5b67`, [PR071:71](../joins/filmcraft.tsv#L71), [AE029:30](../joins/effectcraft.tsv#L30), [X66](../joins/README.md#L41) and X67 (LEDGER.md:415 at that commit). Arithmetic follows [Coverage v1:39–50](../../../redesign/pair/README.md#L39-L50) and [N2:74–76,133–139](N2-writer-path.md#L74). The probe adapts local copies of [CV9](CV9-gates-confirm.md) and [CV11](CV11-gates-confirm.md). These are numerical fixtures for the [FilmCraft report](P04-filmcraft-gates/report.md) and [EffectCraft report](P06-effectcraft-gates/report.md).

## What still passes

**Measured · both rows.** In every plate below, replace only the negative-red value −0.5 with −0.0625. In the same run make the PR071 high-level substitution below. Leave the negative green at −0.25. The two changes affect separate samples. Both draws still pass every admission check. The P0 red sample now leaves the first full-mask entry at +0.273476128 in PR071 and +0.049833333 in AE029. Even AE029's lowest opacity, 0.64, leaves the level-4 neighbour above threshold. The two samples lie well inside the rectangle at every feather and edge setting.

A guest can compute `red_out = max(0, red_in + h)`, copy green and blue and use the correct alpha. This loses negative red on the main draw. It changes **zero** samples on the alternative, including A's output feeding B. The guest reads the exact supplied bytes, so input hashes still agree. All later planes remain identical. The input-floor guest from CV11 still fails on that same alternative. Its green error is 0.25. These are different faults.

**Measured · PR071 only.** Replace 12.5 at (16,60) by the next RGBA32F value above 10, exactly `10 + 2⁻²⁰`. The independent 9.97265625 half witness remains in place. The smallest clear cluster halo is still 1.009099. A guest that caps its working red at 10 after reading the input errs by at most 0.000000994 over the probe's PR071 calls. The cap changes zero projected red codes, including at the three mix weights. In this row only one pixel per plate is above 10. The bound before storage is `2⁻²⁰ × (1 + 0.40/9)` at its centre and less elsewhere. Translation, the adjustment mix and the sentinel cannot amplify it. The receipt can truthfully name the consumed and returned bytes. The output test allows 0.00001. AE029's C2 B entry already catches that cap.

**Paper · repair.** Require at least one unmasked returned red below −2e−5 on every plate. Keep the negative green. In PR071 require the above-10 impulse to exceed 10 by more than 2e−5 **after** RGBA32F storage, or test the capped reference directly. The main draw satisfies both. Eight random draws give no deterministic protection against a legal set of weak witnesses. No escape probability was measured.

**Source · separate delivery issue.** At plugins-effectcraft `c365cc90aa69`, `crates/export/src/lib.rs:433–451`, `write_still` floors RGB before linear conversion in the RGBA EXR branch. AE029's full-mask P0 expects green −0.25 at (37,70). The existing writer loses that sign. A signed export path is owed for this gate. The mathematical draw remains feasible.

## Replay values shared by the two seeds

Use zero-based (x,y) in px, 128×96, square pixels, origin (0,0), full-scale linear Rec.709 D65 associated RGBA32F, 25 fps and 254,016,000,000 ticks/s. A frame is 10,160,640,000 ticks. Use transparent black off frame and at every unlisted sample. An impulse at level L is (L,0,0,1). The single black has alpha `f32(0.4)`. The single grey is (0.5,0.5,0.5,1) and begins at the even origin of its 2×2 block. Each signed sample is opaque with the other two colours zero.

Use n=1. In each row, plate index i starts at 0 in the table below. Border levels are in order (0,10), (127,20), (10,0), (20,95). The clear border witnesses are (0,9), (127,19), (9,0), (19,95). Each full-width row has 128 opaque red samples. The recorded values at x=0 through 127 are given exactly by

```text
L(i,x) = 1 + (16384 + 16 × ((37x + 11i) mod 1019) + 7) / 65536
```

This formula compresses the recorded samples. It imposes no distribution on the eventual runner. The order seeds below feed the copied SplitMix64 Fisher–Yates shuffle with rejection of biased remainders. The initial test orders end in G and exercise the redraw. All remaining choices are fixed by the tables. The hashes cover row-major little-endian source RGBA32F without padding.

| i | Plate | Strength | Border levels | AE029 owner corner (px) |
|---:|---|---:|---|---|
| 0 | P0 | 0.337 | 4, 5, 6, 7 | (23,25) |
| 1 | P1 | 0.353 | 5, 6, 7, 4 | (46,25) |
| 2 | P2 | 0.383 | 6, 7, 4, 5 | (69,25) |
| 3 | Q | 0.353 | 7, 4, 5, 6 | (92,25) |
| 4 | P′, AE029 only | 0.353 | 4.5, 5.5, 6.5, 7.5 | (46,50) |

| Row and plate | Source SHA-256 |
|---|---|
| PR071 P0 | `4a1ed49bda4f11c6db6ec5cc1459961141c448150ea35b7f0407f4a25043aabf` |
| PR071 P1 | `a32495a93e1461fec6cc5348c7ddfc55f457a9d26065aa41356125bc1b4dc9e9` |
| PR071 P2 | `9bfa575543ea8ec5d7ef8ce61feada7e1448f171f4c10fcb80497205f388dc93` |
| PR071 Q | `1decfc9870c60e7549fe08c9bda32d9bc1c53ea7e16b4a60c38a2d780bce81d7` |
| AE029 P0 | `4e1ecea7602418785faba2e974a3e6342586380af9ab213e2942cfe48791a2e3` |
| AE029 P1 | `4f2b1aa1d1b5f25a41f5adfc2ed3e8a0a4e1a79ae5b151fa7a47063a5b14d583` |
| AE029 P2 | `f12f39fee43b25beac30fba1104cf4977ca5e772ff6134d07b2d7223772753fe` |
| AE029 Q | `89978ccb5a7ac26e7d586b8c32feff010b4fe61d228f758051259dd3be430fac` |
| AE029 P′ | `522c6f9d24fbe683452792c2d8607b996180d7395fc574f6e8e0721016357070` |

### PR071 · FilmCraft

Each plate has nine impulses. Add (14,60,9.97265625), (15,60,9.9765625), (16,60,12.5), (25,24,L(0,0)) and (28,24,2) to the four borders. Put black at (24,25), grey at (90,80), red −0.5 at (13,60), green −0.25 at (17,60) and the lit row at y=42. The signed samples each touch one cluster endpoint. Both are 18 rows from the lit row. At (15,61) the minimum halo is 1.102710. The nearest half-precision gaps for 9.97265625 and its excess are both 0.00390625. The positive green in the required grey is a control. I read the stated green range [−0.5,0] as the scope of the signed-channel claim. A hard ceiling of zero on all source green would contradict the required grey.

Place the live clip at output frame 3, source in 0. Use P0, P1, P2, then replace only P1 with Q at the same tick. Apply the clip entry before Motion. For the adjustment, remove the clip entry and compute B from the translated source, then mix B and R(B,s) below the sentinel. Use the current exclusive edge and normal blend. Other mask edges sit 2 px outside the frame. Keep clip speed, scale, clip and track opacity at 100%, with no remap, rotation, feather, expansion or inversion. Use N2 SDR Rec.709 over black for the ProRes 4444 MOV. Alpha stays in the linear comparisons. Source for the blend is plugins-filmcraft `05825bc05f5a`, `crates/render/src/lib.rs:374–387`, `mask::mix`.

| Class in bit order | Baseline | Walk | After Undo |
|---|---|---|---|
| S strengths | 0.337, 0.353, 0.383 | all 0.362 | |
| W mask opacity | 0.50 | 0.70 | 0.35 |
| E exclusive edge | x < 32 | x < 35 | |
| T Motion (px) | (3,−2) | (3,2) | |
| U opaque red-4 sentinel (px) | (25,60) | (38,70) | |
| G grey on all current frames (px) | (90,80) | (91,81) | |
| P frame 1 | Q | P1, preserving G | |

Reject order seed `0xe` (U P T E W S G). Seed `0xc70711213` gives **U E P S T G W**. Undo W to 0.50, set 0.35, then restore **W G T S P E U**. Independent axis steps use u=v=+1, giving (4,−2) and (3,−1) px. The isolated impulse maps to (31,22) and (31,26) under the two walk translations. At x=30 the baseline red and alpha equal 0.50s/9. At x=32 both are zero. The lit row maps to y=40 or 44 and covers all crossed x values from 29 through 34.

### AE029 · EffectCraft

Use 23×25 px tiles from the origin. Each plate has ten impulses. Add (60,60,10), (61,60,10), (62,60,10), (36,70,4) and the owner's two impulses to the borders. Those two are level 2 at (−1,−1) and level 4 at (2,−1) relative to the owner corner. All other samples of every reserved [−4,3]² square are clear. Put black at (60,61), grey at (14,84), red −0.5 at (35,70), green −0.25 at (37,70) and the lit row at y=40. Both signed samples touch the level-4 impulse. Their distance from the lit row is 30 px. The corner squares occupy y=21–28 and 46–53. The minimum halo at (61,59) is 1.011.

Use a 32 bpc software layer with start 0, 100% stretch and opacity, normal blend, no remap, frame blending or motion blur. Use a single Add rectangle, linear falloff, other edges 2 px outside, no expansion or inversion. Mask once before A, pass A to B, then translate and crop. The source seam is plugins-effectcraft `c365cc90aa69`, `crates/render/src/pipeline.rs:1469–1497`, `masked_source`. The specified export is N2 ZIP float RGBA EXR.

Replace P1 with Q. For Q at (92,25), red and alpha go from zero on P1 to 0.039222222 full and at x < 92, then 0.013074074 with 2 px feather, 0.039222222 after restoring sharp, 0.015688889 at 0.70 opacity and zero at x < 91. Separately run P with layer start and in point at comp frame 1, out at 4 exclusive, and separately unshifted P translated (−1,1) px. For the separate rewrite replace P1 by P′. The scratch uncompressed source EXRs were each 198,541 bytes at equal path, inode and mtime. SHA-256 changed from `16bdd0c660cebfd1c141d95ecf3d13457a8fe1d58ce13fceda3eb34b741ea612` to `ed0831bcc98e6a49d37244c7f973b68f97f0276eabb627c097df414c874ad71e`.

Rotate only P1's local pair around relative (−0.5,−0.5) by 0°, 90°, 180° and 270°. Use A=0.353. For two passes replace the companion by level 2 at (−2,−1) before rotating and set B=0.383. At zero rotation change A alone to 0.337. Start the walk from that two-pass source with the rectangle below. The aligned grey block ends at x=15, below the limit 40. In all 64 prior subsets the grey edit preserved all aligned 2×2 means of A and changed B's full input and output by at least 0.70.

| Class in bit order | Baseline | Walk | After Undo |
|---|---|---|---|
| A first strength | 0.337 | 0.362 | |
| B second strength | 0.383 | 0.392 | |
| W mask opacity | 0.70 | 0.76 | 0.64 |
| E exclusive edge | x < 46 | x < 43 | |
| F horizontal feather | 0 px | 2 px | |
| T layer translation (px) | (0,0) | (−1,1) | |
| G grey (px) | (14,84) | (15,85) | |

Reject order seed `0x4` (A E B T W F G). Seed `0xc70291217` gives **F B A T E G W**. Undo W to 0.70, set 0.64, then restore **W G E T A B F**. Independent translations are (−1,0) and (0,1) px. The lit row maps to y=40 or 41, and even the outer feather columns x=42 and 49 remain in frame after a −1 px shift.

## Admission and controls

**Measured.** For each of seven classes, compare 64 pairs of subset renders. Measure the maximum absolute channel change anywhere on the current linear planes. PR071 uses frames 0–2 together, except the switch uses frame 1 alone. AE029 uses frame 1 after placement and crop. The minimum of the 448 maxima must exceed 2e−5. Each first restored render is checked against the corresponding subset. Both last edits have a third value. The third is active at the first return, so zero classes are already restored and all seven return steps must change output. Both runs restore the exact original plane set.

| PR071 class | Smallest change | AE029 class | Smallest change |
|---|---:|---|---:|
| S | 0.040901693 | A | 0.011294352 |
| W | 0.236902604 | B | **0.004046033** |
| E | **0.020111111** | W | 0.454269257 |
| T | 12.911806424 | E | 1.432637388 |
| U | 4.000000000 | F | 0.324902852 |
| G | 1.000000000 | T | 5.218214530 |
| P | 2.039222222 | G | 0.700000000 |

Drop E from each bit order. All 15 pairs take 00, 01, 10 and 11. From each restored state try −3, −2, −1, +1, +2, +3 px. A sharp set checks 12 column occurrences. A feathered set checks 24 by enumerating changes to the three-tap weight, including both fringes. The table gives the smallest per-column maximum at frame 1. The probe also checks the lit sample itself in every affected column. AE029 C uses the translated column.

| State | PR071 C | AE029 feather | AE029 X | AE029 C |
|---|---:|---:|---:|---:|
| 000000 | 0.016495705 | 0 px | 0.974708557 | 0.974708557 |
| 110011 | 0.023229107 | 0 px | 0.974708557 | 0.974708557 |
| 101010 | 0.016916275 | 0 px | 1.058255005 | 1.069200984 |
| 100101 | 0.016592219 | 2 px | 0.322795105 | 0.322795105 |
| 011110 | 0.023093987 | 2 px | 0.350463257 | 0.359616903 |
| 011101 | 0.022651587 | 2 px | 0.350463257 | 0.359616903 |
| 000100 extra feather baseline | — | 2 px | 0.322795105 | 0.322795105 |

**Measured.** CV11's host repaints sharp layers using the comp-space interval shifted by dx. It rebuilds feathered layers. It fails all six steps in each of 110011 and 101010. The smallest error in either X or the final composite is 0.993678284. CV9's guest rounds the positive excess to binary16. Its PR071 P0 entry misses by 0.000146277. Flooring negative inputs misses by 0.5 in both P0 entries. Capping input red at 10 misses by 2.593611111 in PR071 P0 and 0.513888889 in AE029 C2 B. Removing both signed samples from every plate makes each input-floor error zero and the probe exits 1.

## Reproduction

[Probe](/home/ash/.cache/cv12-1213/src/main.rs) lines 1187–1395 cover subset admission and return, 1507–1650 signed inputs and clamp comparisons, 1661–1840 the array and damage, and 1841 onward the order and direct controls. The [binary16 guest](/home/ash/.cache/cv12-1213/src/cv10.rs) uses the CV9 arithmetic. [Source hashes](/home/ash/.cache/cv12-1213/SHA256SUMS) include the derived grey and rotation variants. From plugins-home run the first two commands. Build only in scratch.

```sh
tools/xtask/target/debug/xtask joins docs --hash filmcraft PR071
tools/xtask/target/debug/xtask joins docs --hash effectcraft AE029
cd /home/ash/.cache/cv12-1213
export TMPDIR="$PWD/tmp"
cargo run -j 3 --offline
cargo run -j 3 --offline -- --weak-witnesses
cargo run -j 3 --offline -- --no-negatives
```

**Measured output, selected lines.** [Main, exit 0](/home/ash/.cache/cv12-1213/run.log), [weaker legal draw, exit 0](/home/ash/.cache/cv12-1213/weak.log), [missing negatives, exit 1](/home/ash/.cache/cv12-1213/no-negatives.log). Reference calls include auxiliary checks and rerenders. They count neither host deliveries nor independent draws.

```text
65859fdeee1b5a42
7aadbbfcc67f5d3d
Mode Seed
Covering array: 15 pairs x 4 assignments
order redraw 0xe U P T E W S G -> 0xc70711213 U E P S T G W
order redraw 0x4 A E B T W F G -> 0xc70291217 F B A T E G W
PR071: 448 transitions; minimum 0.020111111; 0 blind; seed 0xc70711213 -> U E P S T G W
PR071 single-axis C deltas [12.691001302, 12.500000000]
PR071: 9 visible Undo/third/return edits; min 0.021277778; exact final baseline
AE029: 448 transitions; minimum 0.004046033; 0 blind; seed 0xc70291217 -> F B A T E G W
AE029 comp-space damage fails 12/42, min wrong X=0.993678284 C=0.993678284
AE029 single-axis C deltas [4.900000000, 5.218214530]
AE029: 9 visible Undo/third/return edits; min 0.004046033; exact final baseline
PR071 P0 half excess error 0.000146277, cap 10 error 2.593611111, AE029 C2 B cap 10 error 0.513888889
Both numerical draws admitted
Mode Weak
PR071 705 reference calls: input floor 0.250000000, red cap 10 0.000000994, output red floor 0.000000000, cap red code delta 0
PR071 cap 10 mixed red code delta 0
AE029 1078 reference calls: input floor 0.250000000, red cap 10 1.164154778, output red floor 0.000000000, cap red code delta 4
Both numerical draws admitted
Mode NoNegatives
PR071 P0 input floor error 0.000000000, signed red out 0.335976128, green out 0.000000000
AE029 P0 input floor error 0.000000000, signed red out 0.112333333, green out 0.000000000
REJECT missing negatives on all nine plates, both input-floor guests pass
```

**Unverified.** The probe uses f64 reference arithmetic on RGBA32F source values and a separate f32 guest control. It exercises one numerical schedule shared by preview, blocking CLI and queue on plan and Wasm routes. It does not run the real apps, plugins, grants, cache, receipts, writer refusal, codecs, decoded exports or eight independent post-freeze draws. Those delivery checks remain open.

Verdict PR071: reject 65859fdeee1b5a42
Verdict AE029: reject 7aadbbfcc67f5d3d
