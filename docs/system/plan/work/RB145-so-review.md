# RB145 · SolidCraft SO121 recomputation

**Checked:** 2026-12-13 UTC. **Scope:** independent recomputation from the SO121 row, the pinned SolidCraft source and the committed Round 3 report. This is not a correctness review of SolidCraft or the runner.

## Result

The row hash reproduces as `c98f762138c56f5a` with `tools/xtask/target/debug/xtask joins docs --hash solidcraft SO121 docs/system/plan/work/P20-solidcraft-gates`. I independently recomputed the fixed squat control in both units, the C5 pair coverage across axes, and draws 2, 5 and 7 from the printed generator. All checked figures match the row and Round 3 report.

The pinned source is `solidcraft@979804475607c41c923b03001259d636a620a88f`; the app checkout HEAD is `1dd23931a8531f6bbb430a43d1f5ac39ee9b6aba`. The SolidCraft seam records resolve at `fbbba21c490a4c23f18f25a37293f722fed1f225` (`xtask seams docs/system/plan/joins ..`: 780 verified). Some cited source lines differ between the seam revision and the row pin: same-number ranges differ in `doc/src/eval.rs` (10731–10747, 10913–11020, 25644–25778, 32636–32654), `engine/src/cmd/features.rs` (2259–2272, 7417–7424), `engine/src/lib.rs` (6077–6158), and `io/src/lib.rs` (1599–1629, 2921–2942). The report identifies the row pin explicitly. `docs/system/apps/solidcraft.md` says its product facts are study-only and asks readers to verify both revisions; I used the pinned code for the source check.

At the pin, history exposes single-step `edit.undo` and `edit.redo` (`engine/src/cmd/edit.rs:81–96,396–426`); checkpoint restore replaces history (`:105–116`). I did not run those operations. The row covers them through its ordered stack snapshots and runner observables.

## Probe

The dependency-free Rust probe is `/home/ash/.cache/rb145-1213/src/main.rs`, SHA-256 `830e3f1889d889ed05a43a61a44f67ffaa8074bbb9e00a2ace0006343b0efb77`. `Cargo.toml` SHA-256 is `a9c2bf42e9219bb43e49e00637c0cc0cc028ac68e51ce4395af1aba71c744c42`. No code comments or third-party dependencies.

Run from the plugins-home root:

```sh
TMPDIR=/home/ash/.cache/rb145-1213/tmp \
CARGO_TARGET_DIR=/home/ash/.cache/rb145-1213/target \
cargo run --offline -j 3 \
  --manifest-path /home/ash/.cache/rb145-1213/Cargo.toml
```

The build and run completed in under one second after compilation. Captured stdout is `/home/ash/.cache/rb145-1213/probe-output.txt`, SHA-256 `5e6a09c2244dac09e9f73071d4817502e4ad3eaf2676522365d020b7ae87369d`.

```text
C5 rows=144 pair_total=213 pairs={(0, 1, 9), (0, 2, 6), (0, 3, 6), (0, 4, 6), (0, 5, 6), (0, 6, 6), (0, 7, 6), (0, 8, 12), (1, 2, 6), (1, 3, 6), (1, 4, 6), (1, 5, 6), (1, 6, 6), (1, 7, 6), (1, 8, 12), (2, 3, 4), (2, 4, 4), (2, 5, 4), (2, 6, 4), (2, 7, 4), (2, 8, 8), (3, 4, 4), (3, 5, 4), (3, 6, 4), (3, 7, 4), (3, 8, 8), (4, 5, 4), (4, 6, 4), (4, 7, 4), (4, 8, 8), (5, 6, 4), (5, 7, 4), (5, 8, 8), (6, 7, 4), (6, 8, 8), (7, 8, 8)}
omit_axis_X rows=96 missing_pairs=19
C6 mm L_mm=[30.00000000000000000,40.00000000000000000,3.12500000000000000] r=25.50000000000000000 H=3.12500000000000000 baseZ=-1.56250000000000000 r_minus_2H=19.25000000000000000
C6 in L_mm=[30.47999999999999687,38.09999999999999432,3.17499999999999982] r=24.89590334461914978 H=3.17499999999999982 baseZ=-1.58749999999999991 r_minus_2H=18.54590334461914836
draw 2 seed=0x36b37f3f7ddf7440 attempt=1
  mm Z [19.2880,13.1720,5.9700] a=1.906 c=0.117 prime=20.0610 order=[1, 2, 3, 0] walk=[29.0100,23.7500,2.4940,7.797] alt=18.7780 reopen=17.0370 group=[33.4350,35.2170] r=13.584276071407 H=5.970000000000 2H-r-1=-2.644276071407 spare=1.121 swaps=[2, 1]
  in X [0.7636,1.3928,0.7313] a=0.772 c=0.193 prime=1.1113 order=[3, 0, 2, 1] walk=[0.2285,1.3028,0.5020,3.238] alt=0.2343 reopen=0.5314 group=[1.1956,1.2237] r=20.750563433683 H=19.395440000000 2H-r-1=17.040316566317 spare=7.290 swaps=[1, 0]
round2 insertion-filter initial 2H>r+1: mm=false (-2.644276071407), second=true (17.040316566317)
round2 replay draw2 attempt1 admitted_by_shape_filter=false mm_delta=-2.644276071407 in_delta=17.040316566317
round2 replay draw2 attempt2
  mm Z [34.0130,14.2740,12.5190] a=1.025 c=0.112 prime=15.3810 order=[2, 3, 1, 0] walk=[11.2390,9.8130,12.2300,8.905] alt=22.6340 reopen=39.5560 group=[22.3550,36.3490] r=19.468367676485 H=12.519000000000 2H-r-1=4.569632323515 spare=1.749 swaps=[0, 0]
  in X [1.1412,0.6317,0.4311] a=0.710 c=0.070 prime=0.9812 order=[3, 2, 0, 1] walk=[0.2326,0.6661,0.9605,7.794] alt=1.1945 reopen=0.8700 group=[1.1292,0.8519] r=10.422736319339 H=28.986480000000 2H-r-1=46.550223680661 spare=5.024 swaps=[0, 1]
draw 5 seed=0x1159ec6bfbbee87f attempt=1
  mm Z [21.2370,28.4240,7.8230] a=0.497 c=0.043 prime=10.3600 order=[0, 2, 3, 1] walk=[7.9840,18.4820,16.9570,7.256] alt=17.1070 reopen=7.6000 group=[5.5600,12.3930] r=18.237729586181 H=7.823000000000 2H-r-1=-3.591729586181 spare=6.271 swaps=[2, 1]
  in X [0.5586,0.8517,0.7032] a=1.195 c=0.200 prime=0.5216 order=[1, 2, 3, 0] walk=[0.4510,0.8332,0.9992,7.130] alt=0.6051 reopen=0.5523 group=[0.2646,0.6491] r=15.221936587784 H=14.188440000000 2H-r-1=12.154943412216 spare=6.305 swaps=[2, 1]
round2 insertion-filter initial 2H>r+1: mm=false (-3.591729586181), second=true (12.154943412216)
draw 7 seed=0x4dc8dfdefa53e0a9 attempt=1
  mm Y [31.7630,28.2220,18.1850] a=0.277 c=0.061 prime=6.2430 order=[0, 3, 2, 1] walk=[37.2510,34.7510,36.3580,3.373] alt=22.7980 reopen=5.9340 group=[8.3140,39.4810] r=18.577152963842 H=28.222000000000 2H-r-1=36.866847036158 spare=1.818 swaps=[1, 1]
  in Z [0.3166,1.3746,0.2505] a=1.509 c=0.198 prime=0.8877 order=[2, 3, 1, 0] walk=[0.4164,1.2441,1.1292,1.075] alt=0.1962 reopen=0.8454 group=[0.2501,0.1567] r=19.423477567844 H=6.362700000000 2H-r-1=-7.698077567844 spare=8.280 swaps=[0, 0]
round2 insertion-filter initial 2H>r+1: mm=true (36.866847036158), second=false (-7.698077567844)
```

For the coverage output, factor indices are axis, allowance, unit, chord, return order, checkpoint Redo, cap traversal, E edit route, and last class. Their level counts are 3, 3, 2, 2, 2, 2, 2, 2, and 4. The printed per-factor-pair counts reach the full 213 combinations. I ran the falsifiable mutation with `--omit-axis-x`; it exited 101 at the `pair_total == 213` assertion, reporting 96 rows and 194 pairs. Removing X loses 19 previously present combinations.

The fixed control's inch dimensions above are the baseline user inputs `[1.2, 1.5, 0.125] in` scaled by 25.4 in binary64. Its reference is Z-axis, so H is the third physical dimension, the base is `−H/2`, and the radius is `hypot(Lx/2,Ly/2)+0.5 mm`. The probe reproduces the report's 3.125 mm and 3.175 mm physical heights and 25.5 mm and 24.89590334461914978 mm radii. Both have `r−2H > 0`, so the fixed control is squat at insertion.

### Round 2 counterexample

The generator uses the report's xorshift64 shifts 13, 7, 17 with XOR after each shift and wrapping arithmetic; seed `B + (i+1)·0x9e3779b97f4a7c15`; grid draws by modulo; and the reported unit, axis, class order and grid ranges. For draw 2, attempt 1 produces the Round 3 pair printed above. Its mm Z member has `2H−r−1 = −2.644276071407 mm`, so Round 2's insertion filter `initial 2H > r + 1 mm` rejects the pair even though the inch member passes. The next pair from that same continuing stream is the report's Round 2 attempt 2: mm Z baseline `[34.013,14.274,12.519]`, and inch X `[1.1412,0.6317,0.4311]`, with the values printed above. Under Round 3, the deleted filter no longer rejects attempt 1, and its two designs match the committed Round 3 draw 2 record. This reproduces the report's change from attempt 2 to attempt 1 and shows why the row no longer conditions admission on the squat shape.

Draw 5 and draw 7 attempt 1 also match the committed report's recorded dimensions, units, axes, allowance, chord, prime, walk order and values, alternative, reopen and grouped values. The probe independently checks selected generator values against those records. I did not recompute their entire admission predicate or every printed derived field.

## Limits

This bounded replay did not build or run SolidCraft, its reference control, a guest, the native runner, B-rep operations, the cache, file readers/writers, STL mesher/importer or the 69-fault catalogue. Live cache adoption and native runner delivery remain unverified as the committed report states. I did not audit every line of the report, all eight draws, every fixed C1–C6 transition, the 496 session outcomes or the full fault-axis catalogue. These are limits of this recomputation, not findings against the row.

Verdict SO121: accept c98f762138c56f5a
