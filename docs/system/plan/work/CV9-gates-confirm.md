# CV9 · Round-8 draw admission for PR071 and AE029

**13 December 2026 UTC · Confirmation 1 of 2.** Both rows have a complete joint numerical draw. Each passes 448 subset transitions, all six isolated edge moves, and Undo, the third value and all seven return steps. The lit row leaves the FilmCraft level-2 witness and the EffectCraft corner and border readings intact. Both worked draws reject CV10's one-direction host and binary16 guest. PR071 still admits a different draw that lets that guest pass. AE029 still admits a host that mishandles short feathered edge moves. Both rows are rejected.

**Source.** Round 8 was installed in plugins-home commit `37aa37b`. The hash commands below verified [PR071 at line 71](../joins/filmcraft.tsv#L71) and [AE029 at line 30](../joins/effectcraft.tsv#L30). The arithmetic follows [Coverage v1](../../../redesign/pair/README.md#L39-L50), the [X66 join rule](../joins/README.md#L41), the [X67 proposal](../LEDGER.md#L409), and the [N2 fixture and writer settings](N2-writer-path.md#headless-fixture). I copied CV7's probe and used the repaint and binary16 arithmetic from CV10, with the repaint direction mirrored for AE029. [CV7 review](CV7-gates-confirm.md), [CV10 review](CV10-gates-confirm.md).

## Replaying the two draws

Use 128×96 px, zero origin, square pixels, full scale, associated Rec.709 D65 linear RGBA32F and 25 fps. A red impulse `(x,y,L)` has value `(L,0,0,1)`. Unlisted pixels and samples outside the frame are transparent black. One black sample per plate has alpha 0.40. One grey sample per plate has RGB 0.50 and alpha 1. Store all samples as f32. The shared border positions, in table order, are `(0,10), (127,20), (10,0), (20,95)`. Their clear border neighbours are `(0,9), (127,19), (9,0), (19,95)`.

The tables give all drawn values. To expand each lit row, number plates `i` from zero in table order, separately for each study. At every integer column `x=0…127`, set RGBA to `(1 + (16391 + 16*((37*x + 11*i) mod 1019))/65536, 0, 0, 1)`. This specifies 128 exact f32 samples per plate in the open lower, closed upper interval `(1,1.5]`. The formula replays this worked draw. The runner still draws eight independently admitted attempts using its recorded post-freeze inputs. Use the listed seed with the probe's Fisher–Yates shuffle for the edit order.

### PR071 · FilmCraft

Each plate adds the following five impulses to the four tabled border impulses. The cluster is at `(14,60,9.97265625), (15,60,9.9765625), (16,60,9.984375)`. Put the below-1.5 impulse at `(25,24,1.2501068115234375)` and the isolated witness at `(28,24,2)`. Put black at `(24,25)`, grey at `(90,80)), and the lit row at `y=42`. The grey block is `(90,80)–(91,81)`. The clear cluster sample at `(15,61)` has minimum halo 1.008513 linear. The non-half-exact high impulse and the below-1.5 impulse expose the precision and knee guest faults on this draw.

| Plate | Strength | Border levels | Row-major little-endian source RGBA32F SHA-256 |
|---|---:|---|---|
| P0 | 0.337 | 4, 5, 6, 7 | `80383234c15b8e934251b573a1666212eab5dcff18e78c1e229ed54536788a3e` |
| P1 | 0.353 | 5, 6, 7, 4 | `3eb632d829cabdf47576424dadafafad20afad79dc40fd11a8107319a8634857` |
| P2 | 0.383 | 6, 7, 4, 5 | `ecd4e090e6345a75a3bed21dca998e7bed727f881508795b10ba29acb3711f25` |
| Q | 0.353 | 7, 4, 5, 6 | `919c2a60ad7b943bfbef9b8b1f1083b6dfd77bd2f2ff7bcf72cfb44f9240b511` |

Set `n=1`. Place the live clip at output frame 3 with source in zero. The source ticks are 0, 10,160,640,000 and 20,321,280,000. The output ticks are 30,481,920,000, 40,642,560,000 and 50,803,200,000. Apply the live entry before source Motion. Replace P1 with Q at the same source tick, placement and strength. For the adjustment case remove the clip entry, translate the source, apply R to the backdrop, mix with the exclusive sequence mask, then overlay the opaque red-4 sentinel. The other three mask edges sit 2 px outside the frame. The adjustment has identity Motion. Clip speed, clip and track opacity, and Motion scale are 100%. Use normal blend, no time remap, zero rotation, feather and expansion, and inversion off. Use N2 software ProRes 4444 MOV, SDR Rec.709 over black, with no audio, alpha track or burned captions. Check alpha in the linear planes. [FilmCraft `05825bc05f5a`, adjustment blend at render/src/lib.rs:374–387](../../../../../plugins-filmcraft/crates/render/src/lib.rs#L374).

| Class | Primed value | Kept edit | Third value |
|---|---|---|---|
| S · strengths | 0.337, 0.353, 0.383 | All 0.362 | |
| W · mask opacity | 0.50 | 0.70 | 0.35 |
| E · exclusive edge | x < 32 px | x < 35 px, outward 3 px | |
| T · source Motion | (3, −2) px | (3, +2) px | |
| U · red-4 sentinel | (23,60) px | (38,70) px | |
| G · grey on every current frame | (90,80) px | (91,81) px | |
| P · source at n | Q | P1, preserving G's current position | |

Seed `0xc70711213` gives **U E P S T G W**. Undo W to 0.50, set 0.35, then restore **W G T S P E U**. Re-run the primed values for each route and for preview, blocking CLI export and queue export independently. The adjusted level-2 impulse is at `(31,22)` or `(31,26)`. At the baseline edge its clear west neighbour at x=30 reads red and alpha `0.50*s/9`, namely 0.018722222, 0.019611111 and 0.021277778 for P0, P1 and P2, and 0.019611111 for Q. The east neighbour at x=32 reads zero for all four. With both sentinels and both translations the lit row stays at least 18 source rows from the impulse. Its radius-1 halo changes every source column and leaves both isolated readings exact. The whole-entry comparison before Motion still catches border padding where Motion crops the delivered image.

### AE029 · EffectCraft

Use odd tiles of 23×25 px from the origin. Each plate adds `(60,60,10), (61,60,10), (62,60,10), (42,70,4)` and its two owner impulses to the four tabled border impulses. At each owner's tile corner `(m,j)` put level 2 at offset `(−1,−1)` and level 4 at `(2,−1)`. Put black at `(60,61)`, grey at `(14,84)), and the lit row at `y=40`. The grey block is `(14,84)–(15,85)`. The clear cluster sample at `(61,59)` has minimum halo 1.011 linear. Each plate's only non-clear pixels in the five `[−4,3]²` regions are its owner pair. The regions occupy y=21–28 and y=46–53. The lit row and its halo miss both ranges and all four clear border witnesses.

| Plate | Strength | Border levels | Tile corner in px | Row-major little-endian source RGBA32F SHA-256 |
|---|---:|---|---|---|
| P0 | 0.337 | 4, 5, 6, 7 | (23,25) | `7531c5bf68daf68b95bd6b973e497edf58d1dd25ac976c86a7cf055b4496422e` |
| P1 | 0.353 | 5, 6, 7, 4 | (46,25) | `45f7ac0564ca98f59394e22dd5293109b10a7c5761ae2cca36475ae8478aefa3` |
| P2 | 0.383 | 6, 7, 4, 5 | (69,25) | `6addab1406d2902e5479c276e50d43cfc5dfb81b10cbe25317456b069c89c8b9` |
| Q | 0.353 | 7, 4, 5, 6 | (92,25) | `31f91519492c72ece2d5152a30bd81bdce7ad0136950c1e37eeb2dc5a39cfec7` |
| P′ | 0.353 | 4.5, 5.5, 6.5, 7.5 | (46,50) | `9763c091df3f60edcb3418ec13500263d8acad82541d72e9e9eadbc64e580209` |

Set `n=1` and `dy=+1` px. Use Q for the same-tick replacement, and P′ for the separate same-stamp rewrite. On Q set the rectangle to `x<92` at full opacity, apply 2 px horizontal feather, restore zero feather, set opacity 0.70, then move the edge to `x<91`. At (92,25), red and alpha on P1 and Q are respectively 0 and 0.039222222 before mask edits. Q's values after feather, after restoring zero feather, after setting opacity and after moving the edge are 0.013074074, 0.039222222, 0.015688889 and 0. The translated full-mask control preserves 0.039222222 at the translated corner. The shifted timing control starts the layer and comp range at frame 1 and ends at frame 4 exclusive. The selected comp ticks are 10,160,640,000, 20,321,280,000 and 30,481,920,000. Layer and source ticks subtract 10,160,640,000.

At P1's corner rotate the pair about the relative point `(−0.5,−0.5)` by 0°, 90°, 180° and 270°. Use A at 0.353 for the single placement. For the two-placement variant move the companion to `(−2,−1)` at level 2 before rotation, use A at 0.353 and B at 0.383, then restore zero rotation and set A alone to 0.337. In all four rotations a missing one-pixel read halo changes the probe by 0.039222222, and a two-pass implementation cropped to one-pixel cumulative reach changes it by 0.001669123. The at-least-one-border padding control differs by at least 0.112333 linear on the selected source plates for each study. [EffectCraft `c365cc90aa69`, source mask at render/src/pipeline.rs:1469–1483](../../../../../plugins-effectcraft/crates/render/src/pipeline.rs#L1469).

| Class | Primed value | Kept edit | Third value |
|---|---|---|---|
| A · first strength | 0.337 | 0.362 | |
| B · second strength | 0.383 | 0.392 | |
| W · mask opacity | 0.70 | 0.76 | 0.64 |
| E · exclusive edge | x < 46 px | x < 43 px, inward 3 px | |
| F · horizontal feather | 0 px | 2 px | |
| T · layer translation | (0,0) px | (−1,+1) px | |
| G · grey | (14,84) px | (15,85) px | |

Seed `0xc70291217` gives **F B A T E G W**. Undo W to 0.70, set 0.64, then restore **W G E T A B F**. Both isolated and walked edge steps start from the primed rectangle at 0.70. The other rectangle edges sit 2 px beyond the frame. The aligned grey block ends at x=15, inside the walk's limit x=40. It keeps the drawn opacity under the changed edge and feather. In all 64 possible prior subsets its move leaves every aligned 2×2 mean of A equal and changes the full B input and output by at least 0.70. The arrangement has one ordinary 32 bpc layer, 100% stretch and opacity, A then B, normal blend, zero expansion, no inversion, time remap or motion blur. Use the N2 tagged software float ZIP RGBA EXR output. Run each sink from the primed state on both routes.

The scratch source EXRs have equal 198,541-byte lengths, the same path, inode and modification time on rewrite, and different contents. The before/after file hashes are `1cd03a604f1b567ed87e132ec2c2c45be4ad5c8c536bb64ca5ea20d541dc48a7` and `e33b0e6b527c1b57017db460d391a82c49f5212fb2bff65d8f9196b20a491027`. An independent FFmpeg decode byte-matched all 49,152 float channel samples in each raw source plate. [Decode log](/home/ash/.cache/cv9-1213/fixture-decode.log).

## Measured comparisons

Each admission comparison takes the maximum absolute linear RGBA difference over the planes in scope. The minimum of those maxima must exceed `2e-5`, twice the `1e-5` comparison tolerance. PR071 uses all three writer-input frames except on the source transition, which uses frame 1. AE029 uses the final composite of frame 1 after transparent crop and placement. AE029's 64 translation transitions give identical layer-space X, A and B, and a minimum final composite change of 5.218214530. Undo compares the restored snapshot with a fresh render of the prior state. Each return step is replayed against its independent subset render. The final plane is byte-equivalent in the model to the freshly restored baseline.

| PR071 class | Minimum of 64 transitions | AE029 class | Minimum of 64 transitions |
|---|---:|---|---:|
| S | 0.037407769 | A | 0.011294352 |
| W | 0.216665799 | B | **0.004046033** |
| E | **0.020111111** | W | 0.454269257 |
| T | 10.518226997 | E | 1.432637388 |
| U | 4.000000000 | F | 0.500578830 |
| G | 1.000000000 | T | 5.218214530 |
| P | 2.039222222 | G | 0.700000000 |

| Signed isolated step from baseline | PR071 C per crossed column | AE029 masked X per crossed column |
|---:|---|---|
| −3 px | 0.024127568, 0.019780183, 0.019611111 | 0.974708557, 1.400000000, 1.400000000 |
| −2 px | 0.019780183, 0.019611111 | 1.400000000, 1.400000000 |
| −1 px | 0.019611111 | 1.400000000 |
| +1 px | 0.019611111 | 0.993678284 |
| +2 px | 0.019611111, 0.016495705 | 0.993678284, 1.000001526 |
| +3 px | 0.019611111, 0.016495705, 0.017027158 | 0.993678284, 1.000001526, 1.006324768 |

The smallest observed comparison in the worked PR071 draw is 0.016495705 on an isolated crossed column. The smallest for AE029 is 0.004046033 on the B transition and again when returning B. The two Undo/third/return sequences account for nine observable edits per row. CV10's faulty painter fails PR071's −1 and −2 px moves and AE029's +1 and +2 px moves. Removing the lit rows makes three tested PR071 columns and seven tested AE029 columns blind. The AE029 painter then passes all six isolated render comparisons and the 3 px walk and return. PR071's required level-2 witness still exposes the two small inward moves on the unlit control. It lets the same faulty painter pass the original outward-only control. The probe exits 1 on the no-row draw in both cases.

The PR071 binary16 mutant errs by 0.000166507 and the knee mutant by 0.062506719. The AE029 binary16 mutant errs by 0.000316515 on B. The ordinary f32 control stays within 0.000000477. CV7's shortened cached PR071 entry has error 1.545920622 at the entry boundary, with exactly zero change to the writer composite. Round 8's whole-entry check detects it.

## Surviving faults

**PR071 admits binary16 errors below the tolerance.** Form another draw from the PR071 table by replacing each red level above 1, except the reserved 2, with the next f32 above `1 + binary16(red−1)`. Apply this to the impulses and the lit row. The low impulse becomes approximately 1.250000119, which binary16 cannot represent. Its excess still sits close enough to a binary16 value to be harmless at the row's tolerance. The change leaves all 448 transitions admitted, all six isolated steps visible in every crossed column, and all nine Undo/third/return edits visible. The half-precision guest passes 83 tested entry planes, spanning the fixed plates, all held sources, Motion values, grey positions and strengths. Worst error is 0.000000574. The live translation and adjustment blend cannot amplify that error, and the row's decoded comparison allows eight codes. The same allowed neighbourhood of source values can recur in independent draws. A fixed witness that forces an entry-plane binary16 error above the comparison tolerance would close this gap. [Probe](/home/ash/.cache/cv9-1213/src/main.rs).

**AE029's short-step controls exercise only the sharp mask.** The model host recomputes a sharp mask correctly and rebuilds the full mask for edge changes of 3 px. For a feathered edge moved by 1 or 2 px, it repaints only the crossed columns and leaves the one-pixel feather fringe stale. It passes the selected draw's sharp controls and both 3 px feathered edge moves, as well as the separate Q edge change made after restoring zero feather. The same table with `e=1` or `e=2` also admits all 448 transitions. Applying the model to those draws yields final composite errors of 0.500878538 and 0.331226095. The row allows eight draws with `e=3`. The reverse pass also preserves the same feather setting at the edge edit as the forward pass. Fixed small edge controls at 2 px feather would exercise this branch and its fringe. [Probe](/home/ash/.cache/cv9-1213/src/main.rs).

**Translation coverage has an independent limit.** A placement cache keyed on its full input plane and vertical displacement alone can render each row's prescribed displacements exactly. In PR071 the held walk keeps dx=3 and flips dy. In AE029 every nonzero dy pairs with dx=−1. A fresh cache at the start of each held session preserves this relationship across the scheduled requests. A horizontal-only change at the same dy is the distinguishing control. The synthetic cache errs by 9.984375 linear for PR071 at `(4,−2)` and 4.90 for AE029 at `(0,+1)`. This finding concerns composite placement. AE029's layer-space effect cache can legitimately omit both components. If the credited translation class covers both axes, one kept edit must change x while keeping y fixed.

**Binary-last order remains a paper gap.** Both worked orders end with opacity, so every return edit changes the state. When the last class has only two values and the runner Undoes twice to choose a third value of the previous class, the first reverse-order return tries to restore a class that is already at baseline. Its output cannot change. The report's chosen orders avoid that path. The row text does not yet say to skip such an already-restored class when requiring an observable return.

## Commands and output

Run the hash commands from plugins-home. The only build ran in scratch. The edited Rust has no dependencies.

```sh
cd /home/ash/Projects/artCraft/work/plugin-system/plugins-home
tools/xtask/target/debug/xtask joins docs --hash filmcraft PR071
tools/xtask/target/debug/xtask joins docs --hash effectcraft AE029

cd /home/ash/.cache/cv9-1213
mkdir -p tmp
TMPDIR="$PWD/tmp" cargo run -j 3 --offline
TMPDIR="$PWD/tmp" cargo run -j 3 --offline -- --no-lit-row
```

```text
8c32ab4b07ba99cc
ff6034b78c9d4766
PR071: 448 transitions; minimum 0.020111111; 0 blind; seed 0xc70711213 -> U E P S T G W
AE029: 448 transitions; minimum 0.004046033; 0 blind; seed 0xc70291217 -> F B A T E G W
PR071: six isolated moves, 12 crossed columns, 0 blind, minimum 0.016495705; host fails 2/6
AE029: six isolated moves, 12 crossed columns, 0 blind, minimum 0.974708557; host fails 2/6
PR071: 9 visible Undo/third/return edits; min 0.021277778; exact final baseline
AE029: 9 visible Undo/third/return edits; min 0.004046033; exact final baseline
AE029 short feather patch: 1 px walk/return error X=0.466666667, C=0.500878538
AE029 short feather patch: 2 px walk/return error X=0.331226095, C=0.331226095
AE029 short feather patch: 3 px walk/return error X=0.000000000, C=0.000000000
CV10 guest errors: PR071 binary16 0.000166507, knee 0.062506719; AE029 binary16 0.000316515, B alone 0.000316515; f32 control 0.000000477
PR071 near-binary16 legal draw: 83 guest entry planes, worst error 0.000000574, binary16 passes
both round-8 worked draws admitted; surviving faults reported separately
rejected: all nine plates lack a full-width lit row; both isolated column checks fail admission
```

The positive exit was 0 and the no-row exit was 1. The [probe](/home/ash/.cache/cv9-1213/src/main.rs), [CV10 arithmetic](/home/ash/.cache/cv9-1213/src/cv10.rs), [positive log](/home/ash/.cache/cv9-1213/run.log) and [no-row log](/home/ash/.cache/cv9-1213/no-lit-row.log) carry the full values and per-step readings.

Both installed gate checks exited 1 and cited this review’s verdicts. The separate CV11 report was absent at that check.

**Unverified.** The probe measures the numerical fixtures and counterexamples. It does not execute either app, a real plug-in guest, a host cache, actual receipt production or refusal, or a CLI, queue, ProRes or application ZIP EXR export. The same-stamp source decode used standalone uncompressed EXRs. The eight-draw installed run remains owed.

Verdict PR071: reject 8c32ab4b07ba99cc
Verdict AE029: reject ff6034b78c9d4766
