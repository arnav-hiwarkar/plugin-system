# RB171 · SO121 round 4 recomputation

Checked the committed Round 4 section of `docs/system/plan/work/P20-solidcraft-gates/report.md`, the SO121 row at fingerprint `7a5529be2b06b98d`, and the cited SolidCraft pin. The hash command reproduced `7a5529be2b06b98d`.

## Recomputed controls and reloads

The C7 stock is on Z, so the physical stock dimensions are `[w,d,h]` converted to mm and the radius is `hypot(w/2,d/2)+0.5 mm`. The dependency-free probe printed the following round-trip binary64 values. The inch conversion values show normal binary64 multiplication by 25.4.

| Control | Physical stock dimensions in mm | Radius in mm |
|---|---|---:|
| C7 mm, d=19.75 | [20, 19.75, 30] | 14.55402522411284139 |
| C7 mm, d=20 | [20, 20, 30] | 14.64213562373095101 |
| C7 mm, d=20.25 | [20, 20.25, 30] | 14.73079846670593618 |
| C7 in, d=0.79 | [20.32000000000000028, 20.06599999999999895, 30.47999999999999687] | 14.77888962769864634 |
| C7 in, d=0.8 | [20.32000000000000028, 20.32000000000000028, 30.47999999999999687] | 14.86840979371064542 |
| C7 in, d=0.81 | [20.32000000000000028, 20.57400000000000162, 30.47999999999999687] | 14.95849124217323123 |

The C6 whole-mm squat insertion is `[30,40,3] mm`, `r=25.5 mm`, `H=3 mm`, base z `−1.5 mm`, and `r−2H=19.5 mm`. The inch C6 control is `[30.47999999999999687,38.09999999999999432,3.17499999999999982] mm`, `r=24.89590334461914978 mm`, `H=3.17499999999999982 mm`, base z `−1.58749999999999991 mm`. The mm far height is 47 mm as the row specifies.

The P(13) sequence reproduces these required first deliveries:

| Event | Expected geometry | Stack result |
|---|---|---|
| First `file.revert_saved`, reading B at its original path and mtime | Baseline B: `r=25.5 mm`, `H=3 mm`, base z `−1.5 mm` | Undo and Redo empty |
| Second `file.revert_saved`, reading far save F at the same path and mtime | Far F: `r=25.5 mm`, `H=47 mm`, base z `−23.5 mm` | Undo and Redo empty |

A host that keys the kept model by path and mtime, or reuses the first stock's geometry on the second revert, returns B's `H=3 mm` geometry for F. Its H/base error is 44 mm, versus the row's 0.01 mm geometry tolerance. This is the row's concrete same-process counterexample.

## Draw replay

I regenerated draw 2 and draw 5 from the row's seed derivation, xorshift64 stream, grid ticks, role mapping, and swap rule. Each entered on attempt 1 according to the committed transcript. Printed inputs, order, alternate, reopen/group values, witnesses, and swaps match the report. The calculated baseline radii are also shown at 12 decimals; the transcript records its design fields to the stated grid precision.

The seam verifier's SolidCraft entries use `fbbba21c490a` from `docs/system/plan/joins/seams.tsv`; I ran `xtask seams docs/system/plan/joins ..` and it verified 780 symbols. The row and Round 4 report cite source pin `979804475607c41c923b03001259d636a620a88f`. The SolidCraft checkout HEAD is `185db6fb8ce0eae6341a3d13d628d361ab1b9998`. The Round 4 report's same-line recount says 9 of the original 24 cited source ranges differ between pin and checkout and 15 match; it says the nine differing ranges are the same ones identified in Round 3. The row's cited history and file paths were available at the pinned revision; for example `engine/src/cmd/edit.rs:81–96` exposes single-step Undo/Redo, `engine/src/cmd/file.rs:518–521` sends revert through open, and `io/src/design/import_cache.rs:122–150` binds the kept key to content and path.

## Probe

Command from `/home/ash/.cache/rb171-1213`:

```sh
TMPDIR="$PWD/tmp" CARGO_TARGET_DIR="$PWD/target" cargo run --manifest-path "$PWD/Cargo.toml" -j 3 --offline --quiet > "$PWD/out"
```

Probe SHA-256: `bea595a38a7e40ea8742445dc6921b069e8b256879752de0e04282a19d788282`  
Output SHA-256: `4116d155e4d133ae777a24699cdda20240559d5d87fb8a36d2ee074cbf77e031`

```text
C7 mm: dims_mm=[20.00000000000000000, 19.75000000000000000, 30.00000000000000000] r_mm=14.55402522411284139 H_mm=30.00000000000000000 base_z_mm=-15.00000000000000000
C7 mm: dims_mm=[20.00000000000000000, 20.00000000000000000, 30.00000000000000000] r_mm=14.64213562373095101 H_mm=30.00000000000000000 base_z_mm=-15.00000000000000000
C7 mm: dims_mm=[20.00000000000000000, 20.25000000000000000, 30.00000000000000000] r_mm=14.73079846670593618 H_mm=30.00000000000000000 base_z_mm=-15.00000000000000000
C7 in: dims_mm=[20.32000000000000028, 20.06599999999999895, 30.47999999999999687] r_mm=14.77888962769864634 H_mm=30.47999999999999687 base_z_mm=-15.23999999999999844
C7 in: dims_mm=[20.32000000000000028, 20.32000000000000028, 30.47999999999999687] r_mm=14.86840979371064542 H_mm=30.47999999999999687 base_z_mm=-15.23999999999999844
C7 in: dims_mm=[20.32000000000000028, 20.57400000000000162, 30.47999999999999687] r_mm=14.95849124217323123 H_mm=30.47999999999999687 base_z_mm=-15.23999999999999844
C6 mm insertion: dims_mm=[30.00000000000000000, 40.00000000000000000, 3.00000000000000000] r_mm=25.50000000000000000 H_mm=3.00000000000000000 base_z_mm=-1.50000000000000000
C6 in insertion: dims_mm=[30.47999999999999687, 38.09999999999999432, 3.17499999999999982] r_mm=24.89590334461914978 H_mm=3.17499999999999982 base_z_mm=-1.58749999999999991
reload B: dims_mm=[30.00000000000000000, 40.00000000000000000, 3.00000000000000000] r_mm=25.50000000000000000 H_mm=3.00000000000000000 base_z_mm=-1.50000000000000000
reload far F: dims_mm=[30.00000000000000000, 40.00000000000000000, 47.00000000000000000] r_mm=25.50000000000000000 H_mm=47.00000000000000000 base_z_mm=-23.50000000000000000
path-mtime host at second revert supplies B geometry; reference F geometry max component error = 44.00000000000000000 mm; tolerance = 0.01 mm
C6 whole-mm insertion r-2H = 19.50000000000000000 mm
draw 2 mm axis=Z seed=0x36b37f3f7ddf7440 baseline=[19.2880, 13.1720, 5.9700] a=1.906 c=0.117 walk=[29.0100, 23.7500, 2.4940, 7.797] last=0 order=[1, 2, 3, 0] last_alt=18.7780 E_alt=1.121 dprime=15.1720 reopen=17.0370 group=[33.4350,35.2170] r_mm=13.584276071407 H_mm=5.970000000000 flip=5.3360 far=32.3180 swaps=[2,1]
draw 2 in axis=X seed=0x36b37f3f7ddf7440 baseline=[0.7636, 1.3928, 0.7313] a=0.772 c=0.193 walk=[0.2285, 1.3028, 0.5020, 3.238] last=0 order=[3, 1, 2, 0] last_alt=0.2343 E_alt=7.290 dprime=1.3128 reopen=0.5314 group=[1.1956,1.2237] r_mm=20.750563433683 H_mm=19.395440000000 flip=0.2018 far=1.7678 swaps=[1,0]
draw 5 mm axis=Z seed=0x1159ec6bfbbee87f baseline=[21.2370, 28.4240, 7.8230] a=0.497 c=0.043 walk=[7.9840, 18.4820, 16.9570, 7.256] last=2 order=[0, 1, 3, 2] last_alt=17.1070 E_alt=6.271 dprime=26.4240 reopen=7.6000 group=[5.5600,12.3930] r_mm=18.237729586181 H_mm=7.823000000000 flip=6.6040 far=39.2400 swaps=[2,1]
draw 5 in axis=X seed=0x1159ec6bfbbee87f baseline=[0.5586, 0.8517, 0.7032] a=1.195 c=0.200 walk=[0.4510, 0.8332, 0.9992, 7.130] last=1 order=[0, 2, 3, 1] last_alt=0.6051 E_alt=6.305 dprime=0.7717 reopen=0.5523 group=[0.2646,0.6491] r_mm=15.221936587784 H_mm=14.188440000000 flip=0.2076 far=1.5863 swaps=[2,1]
```

## Limits

I did not regenerate all eight draw pairs or rerun the 592-session model, fault catalog, or ablations. I did not run SolidCraft, the trusted runner, the native kept-model cache, the SDK guest, or B-rep/STL checks. Those remain outside this bounded recomputation. The two sampled draws and fixed controls reproduce, and the committed report records admitted draws.

Verdict SO121: accept 7a5529be2b06b98d
