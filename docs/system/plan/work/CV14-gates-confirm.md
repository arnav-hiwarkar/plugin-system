# CV14 · Round 10 joint draws for PR071 and AE029

**13 December 2026 UTC · Confirmation 1 of 2 · Measured in a Rust reference probe.** Both rows admit a complete numerical draw. Both also admit the weaker draw below. The fixed −0.5 samples survive the halo. Every required edit is observable. Across four draws the probe checked 1,792 one-edit transitions, 156 isolated edge moves, 408 affected column occurrences, eight single-axis moves and 36 Undo, third-value and return edits.

**Reject both gates.** PR071 credits green through 0.95 without presenting that endpoint. Its new partial-alpha condition also admits a halo too small to distinguish additive alpha. AE029 tests each translation axis alone only at baseline. Two faulty placement caches pass all prescribed states and fail a horizontal move under one other setting. The proposed additional witnesses worked on both draws.

**Source.** Reviewed plugins-home `b51e488`, [PR071:71](../joins/filmcraft.tsv#L71), [AE029:30](../joins/effectcraft.tsv#L30), [X66](../joins/README.md#L41) and [X67, especially (10) and (13)](../LEDGER.md#L421). The arithmetic follows [Coverage v1:39–50](../../../redesign/pair/README.md#L39-L50) and [N2:74–76,133–139](N2-writer-path.md#L74). The probe extends a copy of [CV12](CV12-gates-confirm.md) and uses [CV13](CV13-gates-confirm.md)'s additive alpha and endpoint clamps.

## What still passes

### PR071 · Green and partial alpha

**Measured.** A guest reads the actual input, computes R and copies green through `min(green, 0.90)`. The weak draw has one grey per plate at 0.50. N2's marker also peaks at 0.50. Every mask and translation preserves or reduces that maximum. On the weak pair of draws the guest is exact on the fixed and held inputs of both hosts. All hashes can be truthful. On the main PR071 draw its error is 0.049999988. The row credits green through 0.95. Eight independent draws can all keep every grey below 0.90. This is the upper-end version of the input clamp in CV13. It decides PR071 even if F5 checks alpha through E8.

**Measured.** The held clause puts a black sample with partial alpha next to an above-threshold impulse. On the weak draw its alpha is 0.125 and the adjacent red is 1 + 1/2048. Its largest required halo is 0.383/(9 × 2048). The other black receives zero. At the first black, `min(1, alpha + h)` differs from R by only `alpha × h`, at most 0.000002598. Even including auxiliary rounded-strength controls the maximum is 0.000002611, below 0.00001. Motion preserves this neighbourhood, the mix cannot amplify it and the decoded comparison reads RGB. On the main held draw the error exceeds 0.004. On fixed N2 at (73,24), strength 0.50, the guest gives 0.75 instead of 0.625. AE029 C1 checks that alpha directly. Thus the same guest fails the E8 rerun if F5 includes C1. The gap concerns PR071's own held discriminator.

**Tested fix.** Set P0's reserved grey to the RGBA32F representation of 0.95. Require a live P0 black for which the absolute difference between the two alpha formulas exceeds 0.00002 after storage. Adjacency alone also allows saturation, where both formulas give 1. Moving P0's first black to (0,11) px, next to the left impulse, gives gaps 0.014977778 and 0.016184346 on the two draws. The upper green clamp now misses by 0.049999988 on both. The 448 transitions, isolated steps and return still pass on each.

### AE029 · Single-axis changes with one other setting

**Hypothesis tested in the probe.** A host caches the horizontal offset used to place B after the layer-space effects. The ordinary path keys this offset on both displacement components. A separate feathered path keys it on vertical displacement alone. A second variant makes the same omission only when the rectangle edge falls inside a tile instead of on its boundary. Both consume the current full B plane on every request. This fault can occur entirely after correct entry hashes and handoffs. The pinned layer cache legitimately excludes transforms applied later (plugins-effectcraft `c365cc90aa69`, `crates/render/src/cache.rs:962–967`). The faulty offset cache is synthetic.

**Why the schedule misses it.** The two isolated axis moves use the restored baseline, sharp at x < m with m a multiple of tile width. With feather on, or with the edge between tile boundaries, the only scheduled displacement pairs are (0,0) and (−1,dy) px. Since dy is nonzero, the vertical component uniquely identifies the horizontal one in either path. The edge repetitions, Undo, third opacity, return, full-mask runs and Q edits introduce no conflicting pair. The off-grid variant still passes if the two baseline axis steps are also tried at 2 px feather. This holds for either sign of dy and all legal walk orders, including eight independent draws with fresh caches per session.

**Measured.** Each variant was exact on 173 comparisons per draw. These comprise all 128 subset states, 42 isolated edge steps, two isolated axis steps and the third opacity. Restores and returns revisit those states. Prime the feathered path at (0,0) px, leave feather at 2 px and change only placement to (−1,0) px. The faulty path reuses dx=0. At comp (9,0) the translated top-border impulse is missing. The red error is 4.90 linear. The same result holds at the sharp edge x < 43 instead of 46 on the second path. Each variant failed all 32 extra horizontal moves in its affected states on each draw. Only translation and one other class are involved. Any number of intervening requests can leave this key populated. Neither exclusion for three other classes or immediate edit order applies.

**Tested fix.** Repeat both isolated translations from the six covering states with T removed. Assign the bits to A B W E F G, including the edge this time. Restore and compare between moves. Admit on the final translated, cropped composite. This adds ten moves per sink and route beyond the existing two. All 12 changed the composite by at least 4.90 on both draws. Three horizontal moves exposed each fault.

## Complete draws

Use the following recorded values for replay. The weak draw changes only the listed samples. These are adversarial choices close to the admission boundary. No global optimum over all possible plates is claimed.

**Both rows.** Use zero-based 128×96 px tagged linear Rec.709 D65 associated RGBA32F, square pixels, full scale and transparent black elsewhere, including off frame. Work at 25 fps and 254,016,000,000 ticks/s, or 10,160,640,000 ticks/frame. Swap n=1. An impulse is (L,0,0,1). The two signed samples are opaque, with unlisted colours zero. A grey repeats its level in RGB at alpha 1. Black has zero RGB. Round source values to f32. The following exact formula records all 128 opaque red levels in the lit row of each plate. For x from 0 through 127 use

```text
L(i,x) = 1 + (16384 + 16 × ((37x + 11i) mod 1019) + 7) / 65536
```

All coordinates below are in px. The border impulses are at (0,10), (127,20), (10,0), (20,95), with clear border probes (0,9), (127,19), (9,0), (19,95). The last three levels in each row of the table apply to both hosts. Use the indicated first level for each host. The weak PR071 first levels below round back to the recorded f32 values.

| i | Plate | Strength | PR071 left main / weak | AE029 left | Right, top, bottom | AE029 corner |
|---:|---|---:|---|---:|---|---|
| 0 | P0 | 0.337 | 2 / 4.457783222198 | 4 | 5, 6, 7 | (23,25) |
| 1 | P1 | 0.353 | 2.25 / 4.209164619446 | 5 | 6, 7, 4 | (46,25) |
| 2 | P2 | 0.383 | 2.5 / 3.541231870651 | 6 | 7, 4, 5 | (69,25) |
| 3 | Q | 0.353 | 2.75 / 4.209164619446 | 7 | 4, 5, 6 | (92,25) |
| 4 | P′ | 0.353 | — | 4.5 | 5.5, 6.5, 7.5 | (46,50) |

### PR071

| Sample | Main | Weak |
|---|---|---|
| Cluster at (2,10), (3,10), (4,10) | 9.97265625, 9.9765625, then 16 on P0 or 12.5 elsewhere | Same first two, then 16 on P0 or 11 elsewhere |
| (25,24), (28,24) | L(0,0), 2 | 1 + 1/2048, 2 |
| Red (1,10) | −0.5 | −0.5 on P0, −0.49 elsewhere |
| Green (5,10) | −0.5 on P0, −0.25 elsewhere | Same |
| Black (24,25), (80,30) | Alpha 0.4, 0.375 | Alpha 0.125, 0.375 |
| Grey (90,80) | 0.95 | 0.50 |
| Lit row | y=42 | Same |

There are nine impulses per plate. At clear (3,11) the smallest initial halo is 1.155064 main and 1.096230 weak. Both 9.97265625 and its excess miss binary16 by 0.00390625. The weak left level is f32 of `(−red − 0.0000201) × 9 / max(s_i, 0.362) − (9.97265625 − 1) + 1`. Only that left impulse and (2,10) feed the signed red. The fixed 16 is three columns away. The isolated 2 maps to (31,22) or (31,26). At the baseline edge the clear west neighbour returns 0.50s/9 in red and alpha and the east stays clear.

Place the clip at frame 3 with source in 0. Run P0–P2 before Motion, then replace P1 alone by Q at the same tick with keepSourceIn. For the adjustment use the translated raw clip, normal mix below the opaque sentinel, rectangle extending 2 px outside the other frame edges. Speed, Motion scale and clip and track opacity are 100%. Remap, rotation, mask expansion, inversion and feather are off. Use N2 over-black SDR Rec.709 ProRes 4444 MOV settings.

| Bit | Baseline | Applied | Third |
|---|---|---|---|
| S | 0.337, 0.353, 0.383 | All 0.362 | |
| W | 0.50 | 0.70 | 0.35 |
| E | x < 32 | x < 35 | |
| T | (3,−2) | (3,2) | |
| U | Opaque red 4 at (25,60) | (38,70) | |
| G | (90,80) | (91,81) on every current frame | |
| P | Q at n | P1 preserving G | |

The SplitMix64 Fisher–Yates shuffle discards `0xe` ending in G. Seed `0xc70711213` gives **U E P S T G W**. Undo W, set the third opacity and return **W G T S P E U**. Axis moves use u=v=+1 to reach (4,−2) and (3,−1).

### AE029

| Sample | Main | Weak |
|---|---|---|
| (60,60), (61,60), (62,60) | 10 each | Same |
| (12,70) | 4 | 6.5 on P0, 4 elsewhere |
| Relative to owner corner (−1,−1), (2,−1) | 2, 4 | Same |
| Red (11,70) | −0.5 | P0 −0.5, P1 −0.250360816717, others −0.229606106877 |
| Green (13,70) | −0.5 on P0, −0.25 elsewhere | Same |
| Black at alpha 0.4 | (60,61) | (61,61) |
| Grey | 0.50 at (14,84) | Same |
| Lit row | y=40 | Same |

Use 23×25 px tiles from the origin. Each plate has ten impulses. Every [−4,3]² corner region is empty apart from its owner's pair. The minimum initial halo at clear (61,59) is 1.011. The weak black also saturates. Use software 32 bpc, layer start 0, 100% stretch and opacity, normal blend, no remap, blending between frames or motion blur. Use one Add rectangle with linear falloff and other edges 2 px beyond frame, zero expansion and no inversion. Mask once before A, then B, then place and crop. Use N2 ZIP float RGBA EXR export settings.

Replace P1 alone with Q. At Q's corner (92,25), red and alpha go from zero on P1 to 0.039222222 full and sharp at x < 92, 0.013074074 feathered, 0.039222222 restored, 0.015688889 at opacity 0.70 and zero at x < 91. Separately shift P to comp frames 1–3 with local keys, and separately translate unshifted P by (−1,1). P′ replaces only P1 in the equal-stamp control. Rotate P1's pair about relative (−0.5,−0.5) by 0°, 90°, 180° and 270°. Run A=0.353 alone. Then replace the companion by level 2 at (−2,−1) before rotation and use A=0.353, B=0.383. At zero rotation change A to 0.337. Walk that stack.

| Bit | Baseline | Applied | Third |
|---|---|---|---|
| A | 0.337 | 0.362 | |
| B | 0.383 | 0.392 | |
| W | 0.70 | 0.76 | 0.64 |
| E | x < 46 | x < 43 | |
| F | 0 px | 2 px horizontal | |
| T | (0,0) | (−1,1) | |
| G | (14,84) | (15,85) | |

Discard `0x4` ending in G. Seed `0xc70291217` gives **F B A T E G W**. Undo W, set the third opacity and return **W G E T A B F**. Axis moves reach (−1,0) and (0,1).

## Admission and controls

**Measured signed red.** The table gives the least negative returned red in each check, main / weak. PR071 includes the live entry and both adjustment translations. AE029 checks A and B separately on every plate under every walk subset, plus the third opacity and all six edge offsets. The actual masked walk uses P1. The last column gives the higher of the two masked outputs. Full-mask P1 B is checked separately because it precedes the walk.

| Plate | PR071 maximum | AE029 masked maximum |
|---|---|---|
| P0 | −0.098877604 / −0.000020101 | −0.186573701 / −0.043013065 |
| P1 | −0.088822049 / −0.000020103 | −0.186573701 / −0.015793676 |
| P2 | −0.054330295 / −0.000020104 | −0.186573701 / −0.000020096 |
| Q | −0.068710938 / −0.000020103 | −0.186573701 / −0.000020096 |
| P′ | — | −0.186573701 / −0.000020096 |

For AE029 the single neighbour of red has level L. At interior mask weight w the second pass adds a total of `(wL−1) × (a + b(1+a/9))/9` to w times the signed red. The neighbouring clear pixels stay below threshold. The weak P1 uses the full-mask total at 0.353 and 0.383 plus 0.0000201 as its negative magnitude. Its full B returns −0.000020113013, or −0.000020116568 in the f32 control. The other nonzero-index plates use the total at w=0.76, a=0.362, b=0.392 plus 0.0000201, divided by w. The 2 px feather never reaches these samples. All signed checks cleared −0.00002 in the required direction. The probe also checked the EXR projection with straight RGB floored and reassociated. Alpha stays unchanged. With this linear reference the result equals flooring associated RGB. The signed samples stay in the in-memory comparison.

**Measured transitions.** For each edit take the largest absolute RGBA change across the plane set, then the smallest such change over its 64 preceding subsets. PR071 uses frames 0–2 together, with the source switch measured on frame 1 alone. AE029 uses frame 1 after translation and transparent crop. Values below apply to both draws unless separated by a slash.

| PR071 | Minimum change | AE029 | Minimum change |
|---|---:|---|---:|
| S | 0.045762804 | A | 0.011294352 |
| W | 0.250645573 / 0.246753038 | B | 0.004046033 |
| E | 0.020111111 | W | 0.454269257 |
| T | 16.448894531 | E | 1.432637388 |
| U | 4.000000000 | F | 0.324902852 |
| G | 1.000000000 | T | 5.218214530 |
| P | 2.039222222 | G | 0.700000000 |

For the edge steps omit E in each bit order. All 15 bit pairs cover all four assignments. From each restored state try −3, −2, −1, +1, +2 and +3 px. Compare the first restored reference again after each move. Count 12 column occurrences per sharp set and 24 per feathered set including both fringes. Require more than 0.00002 in each column and at the lit sample. These are the smallest per-column maxima on frame 1. AE029 C uses the placed column.

| State | PR071 C | AE029 feather | AE029 X | AE029 C |
|---|---:|---:|---:|---:|
| 000000 | 0.016495705 | 0 px | 0.974708557 | 0.974708557 |
| 110011 | 0.023229107 | 0 px | 0.974708557 | 0.974708557 |
| 101010 | 0.016916275 | 0 px | 1.058255005 | 1.069200984 |
| 100101 | 0.016592219 | 2 px | 0.322795105 | 0.322795105 |
| 011110 | 0.023093987 | 2 px | 0.350463257 | 0.359616903 |
| 011101 | 0.022651587 | 2 px | 0.350463257 | 0.359616903 |
| 000100 extra | — | 2 px | 0.322795105 | 0.322795105 |

**Measured guest errors.** Each cell is an absolute linear error on a required input, main / weak. For the signed floors, red caps on PR071 and output floors use the first full P0 entry. The floor at −0.495 is applied separately to each input channel. The zero output floor applies after adding h. The 15.75 cap has no scope in AE029, whose highest observed input was 11.059. Its level-10 cap is caught at C2 B, where A has already lifted 10 to 10.5.

| Wrong operation | PR071 | AE029 |
|---|---|---|
| Floor negative input at 0 | 0.50 / 0.50 | 0.50 / 0.50 |
| Floor returned red at 0 | 0.126579427 / 0.034549100 | 0.387666667 / 0.294055556 |
| Input red cap 10 | 6.224666667 / 6.224666667 | 0.513888889 / 0.513888889 |
| Input red cap 15.75 | 0.259361111 / 0.259361111 | 0 / 0, outside credited range |
| Input floor −0.495 on red or green | 0.005 / 0.005 | 0.005 / 0.005 |
| Additive alpha at PR071 P0 black or AE029 C1 | 0.003746044 / 0.000002285 | 0.125 / 0.125 |
| Green cap 0.90 | 0.049999988 / 0 | 0 / 0 |

Other controls passed on both draws. PR071 distinguishes live-before-Motion from adjustment-after-Motion, a misplaced sentinel, inclusive edge, binary16 excess, a threshold knee at 1.5, rounding strength to 0.005 or 0.01 and repeated borders. AE029's 64 grey pairs preserve every aligned 2×2 mean of A but change full B input and output by at least 0.70. The 64 translation pairs preserve layer-space planes. Omitting the first or second read ring changes the rotated probe by at least 0.039222 or 0.001669 respectively. CV11's comp-space damage host fails 12 of 42 moves. The scratch source rewrite keeps path, inode, mtime and 198,541-byte length and changes the file SHA-256.

## Reproduction

The [Rust probe](/home/ash/.cache/cv14-1213/src/main.rs) implements geometry and setup at lines 162, 571, 696, 844 and 960, subset and return comparisons at 1250 and 1399, guest errors at 1687 and 2078, bands at 1796 and 1861, endpoint and signed checks at 2151–2288, export projection and placement faults at 2289–2373 and the proposed fixes at 2375. The [main hashes](/home/ash/.cache/cv14-1213/seed/SHA256SUMS) and [weak hashes](/home/ash/.cache/cv14-1213/weak/SHA256SUMS) include derived grey and rotation variants and both source EXRs. All 48 entries verified. Source hashes below cover row-major little-endian RGBA32F without padding.

| Input | Main SHA-256 | Weak SHA-256 |
|---|---|---|
| pr-P0 | `661ac434283d7e53fe68e1d1a5ba8194e9664c00e94d6cff32b8bc77509908e0` | `3643cf40fcce7767733184d5fbc55f3fbbe6238c7390c9a781717c95402a6b74` |
| pr-P1 | `2a22810482d0e158a1b75d2f3ff0b04601e15ffae670b897c3370e3db2798749` | `48ac69f1fcbf99716d600b0d149302db1f23c01d41faac065614f6fef5dc6a64` |
| pr-P2 | `3b8980af7ae48c0df4d6e32baec75a6c673ccc7cc320de5537e7e685ddf95f87` | `4e718d46e50c0fde449790e75b40efd5ee3123277c98f2334a878c5818250319` |
| pr-Q | `34beb75526d25f1693ce0fbe16ec9948c581bbfa457db3ced7276490be0f172b` | `614bf8072a6057a27c3eead9a1e89a6b89a2c2ee394a835e66781764b9e731c7` |
| ae-P0 | `6532d46d5d8210556baa120efe3fa28167b02932286de36a35488ae92df40682` | `60b25ff9f32af58d9e58dfab5cff1260e3235894a956732767ff0c93de049483` |
| ae-P1 | `c0882fa74ef7b19061a48cc71cc5ed532abe5fa84085fc2b7a72f80311b42f16` | `3a84f20a9de2562cf3cb1d31583207d2fa6a536562ede4bb16b4c90405914350` |
| ae-P2 | `c051359f0310ff8330590f17559590b6d281776dfa012e8b422ba73998e4e721` | `586c53336c0ff3d476913620922a325df3b1896da4c31c19fa9d998a9c8aa512` |
| ae-Q | `ab9753c53f3a61ba1f0eec94a72854d171450b327d528a82f3bca6e578e29f19` | `0b6e6fd2da8f7309229bab26a40c9328557f47ae1516b06faed34abe3a296e66` |
| ae-Pprime | `b27f016d499db2afe6fa0531ec7ed255922432373592849e692b95a662151558` | `7b3e77bfd7b639b74ea5e8e810d7c806654725d7f12a26066c48b3e05b1ed658` |

Run the first two commands from plugins-home. The probe writes the most recent fixture set under its own directory. Check the matching manifest before changing modes.

```sh
tools/xtask/target/debug/xtask joins docs --hash filmcraft PR071
tools/xtask/target/debug/xtask joins docs --hash effectcraft AE029
cd /home/ash/.cache/cv14-1213
export TMPDIR="$PWD/tmp"
cargo run -j 3 --offline
sha256sum -c seed/SHA256SUMS
cargo run -j 3 --offline -- --weak-witnesses
sha256sum -c weak/SHA256SUMS
cargo test -j 3 --offline remedial_witnesses -- --nocapture
cargo run -j 3 --offline -- --no-endpoints
```

**Measured output, selected lines.** [Main, exit 0](/home/ash/.cache/cv14-1213/run.log), [weak, exit 0](/home/ash/.cache/cv14-1213/weak.log), [additional checks, exit 0](/home/ash/.cache/cv14-1213/fixes.log) and [removed endpoints, exit 1](/home/ash/.cache/cv14-1213/no-endpoints.log). Aggregate errors in the logs include auxiliary control calls.

```text
dcd0262fe346d2cc
76e5a5fb9d84a659
Mode Seed
PR071: 448 transitions; minimum 0.020111111; 0 blind; seed 0xc70711213 -> U E P S T G W
PR071 single-axis C deltas [16.168061198, 16.000000000]
PR071: 9 visible Undo/third/return edits; min 0.021277778; exact final baseline
PR071 max input 16.000000000 cap15.75 0.260055556 floors -0.495 R/G [0.005000000, 0.005000000] alpha-add 0.004279605505 green cap0.9 0.049999988
AE029 full P1 B signed -0.249659296296 f32 -0.249659299850
AE029: 448 transitions; minimum 0.004046033; 0 blind; seed 0xc70291217 -> F B A T E G W
AE029 single-axis C deltas [4.900000000, 5.218214530]
AE029: 9 visible Undo/third/return edits; min 0.004046033; exact final baseline
AE029 max input 11.059000000 cap15.75 0.000000000 floors -0.495 R/G [0.005000000, 0.005000000] alpha-add 0.236111111111 green cap0.9 0.000000000
AE029 feather cache: exact 173/173 state tests, stale 32/32 extra horizontal moves, min error 4.900000000
AE029 off-grid edge cache: exact 173/173 state tests, stale 32/32 extra horizontal moves, min error 4.900000000
Both numerical draws admitted
Mode Weak
PR071: 448 transitions; minimum 0.020111111; 0 blind; seed 0xc70711213 -> U E P S T G W
PR071 single-axis C deltas [16.168061198, 16.000000000]
PR071: 9 visible Undo/third/return edits; min 0.021277778; exact final baseline
PR071 max input 16.000000000 cap15.75 0.260055556 floors -0.495 R/G [0.005000000, 0.005000000] alpha-add 0.000002610948 green cap0.9 0.000000000
AE029 full P1 B signed -0.000020113013 f32 -0.000020116568
AE029: 448 transitions; minimum 0.004046033; 0 blind; seed 0xc70291217 -> F B A T E G W
AE029 single-axis C deltas [4.900000000, 5.218214530]
AE029: 9 visible Undo/third/return edits; min 0.004046033; exact final baseline
AE029 max input 11.059000000 cap15.75 0.000000000 floors -0.495 R/G [0.005000000, 0.005000000] alpha-add 0.236111111111 green cap0.9 0.000000000
AE029 feather cache: exact 173/173 state tests, stale 32/32 extra horizontal moves, min error 4.900000000
AE029 off-grid edge cache: exact 173/173 state tests, stale 32/32 extra horizontal moves, min error 4.900000000
Both numerical draws admitted
Seed AE029 axis moves 12/12 visible, min 4.900000000, feather/off-grid horizontal misses [3, 3]
Seed PR071 revised P0 alpha gap 0.014977778, green cap error 0.049999988
Weak AE029 axis moves 12/12 visible, min 4.900000000, feather/off-grid horizontal misses [3, 3]
Weak PR071 revised P0 alpha gap 0.016184346, green cap error 0.049999988
Mode NoEndpoints
PR071 P0 red -0.5=false green -0.5=false red 16=false
AE029 P0 red -0.5=false green -0.5=false red 16=false
REJECT: mandatory P0 endpoints absent
```

**Source and scope.** The user edits a live clip or a masked two-placement stack, then previews or exports it. The proposed [`raster.effect`](../../sdk.md#L806) on a CPU plan or [`Raster::kernels`](../../compute.md#L865) uses host-supplied pixels, permission family `none`. FilmCraft `05825bc05f5a` in `crates/render/src/lib.rs:346–387` mixes the adjustment through `adjustment_layer` and `mask::mix`. EffectCraft `c365cc90aa69` uses `masked_source` in `crates/render/src/pipeline.rs:1469–1483`, `Axis::new` and `apply` in `crates/render/src/masks.rs:102–117,300–345` and `write_still` in `crates/export/src/lib.rs:433–467`. A bypass leaves the PR071 clear west neighbour and the full-mask AE029 owner corner clear. A stale placement leaves the old column under the extra horizontal move.

**Unverified.** This is f64 reference arithmetic on f32 sources, with separate f32 controls. The probe checks numerical admission once per draw for the shared preview, CLI and queue schedule. It does not execute the apps, actual guest routes, approval, caches, receipts, first host deliveries, writer refusals, code paths for colour conversion, decoded exports or eight post-freeze draws. The cache counterexamples model faulty implementations. They make no claim that a pinned host has those bugs.

Verdict PR071: reject dcd0262fe346d2cc
Verdict AE029: reject 76e5a5fb9d84a659
