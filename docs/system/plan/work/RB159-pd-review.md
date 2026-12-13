# RB159 · PD034 Round 4 recomputation

**2026-12-13 22:13 UTC · plugins-home HEAD `a04bbfd8c107aabc7b37de1aaf566701d35791be`**

The committed Round 4 report and row identify the same candidate: `tools/xtask/target/debug/xtask joins docs --hash pdfcraft PD034 docs/system/plan/work/P18-pdfcraft-gates` printed `4ac75e7542dab49c`. I used the Round 4 section at the top of `docs/system/plan/work/P18-pdfcraft-gates/report.md`, the row at `pdfcraft.tsv:33`, and pinned PDFCraft source at `80acbd07015b`. I did not read a writer scratch directory.

## Probe

I wrote a dependency-free Rust probe in `~/.cache/rb159-1213/src/main.rs`, with no code comments. It implements the Round 4 SplitMix64 generator, candidate construction and admission order; the stated affine maps; Rust's three-place formatter; and the 13 arithmetic inputs. It asserts admission and the inherited-rotation reference result. The pinned model's `view_matrix_for` at `crates/model/src/lib.rs:118-127` uses the same 90-degree matrix. The page rotation implementation applies `rem_euclid(360)` at `crates/model/src/lib.rs:86-87`.

Command:

```sh
cd ~/.cache/rb159-1213
CARGO_HOME="$PWD/cargo-home" TMPDIR="$PWD/tmp" CARGO_TARGET_DIR="$PWD/target" cargo run --offline -j 3 --quiet
```

Probe SHA-256: `f75a0a7c839f4c2ba79a2262279141ad69d68103a17ea11e7a5c7972020b1aa5`.

## Results

The generator and all page records below match the committed Round 4 printed replay for draws 0 and 7. Each was admitted on its first candidate. State and consumed-word counts are from the probe; its full output also prints every consumed word for each attempt. The probe applies the resulting same geometry to both named xref kinds.

```text
draw=0 attempt=1 state_before=0x5018121300000000 consumed=43 state_after=0xe369843b6182d787 admitted=true
rot 270 crop [23.1154 15.5478 541.912 697.8161] REVIEW-07 off [49.8428 14.3211] size [94.4932 31.6246] s=11.9 -> Rect [37.4365 553.4801 69.06110000000001 647.9733]
rot 90 crop [35.626 26.4492 465.68809999999996 723.9267] REVIEW-48 off [39.8587 34.2842] size [139.9048 26.7069] s=8.54 -> Rect [404.69699999999995 66.3079 431.40389999999996 206.21269999999998]
rot 0 crop [37.57 37.4253 475.0991 655.6614] REVIEW-44 off [51.1461 18.2696] size [89.3537 26.5878] s=10.21 -> Rect [88.7161 55.694900000000004 178.0698 82.2827]
rot 180 crop [11.3302 51.9019 492.32439999999997 748.1103999999999] REVIEW-57 off [59.9861 10.6142] size [124.4641 38.8455] s=9.65 -> Rect [307.8742 698.6506999999999 432.33829999999995 737.4961999999999]
xref=table pages=4 expected_rects_checked=4
xref=stream pages=4 expected_rects_checked=4

draw=7 attempt=1 state_before=0x5018121300000007 consumed=45 state_after=0x1fd877ae6017cfb8 admitted=true
rot 270 crop [32.0183 39.2733 534.5414 670.0317] REVIEW-54 off [57.6236 15.9516] size [108.4411 39.3403] s=11.51 -> Rect [47.9699 503.967 87.31020000000001 612.4081]
rot 180 crop [42.9798 35.4622 497.5052 681.8589] REVIEW-06 off [54.3005 26.6806] size [134.6358 28.9224] s=9.28 -> Rect [308.5689 626.2559000000001 443.2047 655.1783]
rot 90 crop [29.5062 18.3612 556.005 576.7689] REVIEW-78 off [29.3644 19.6642] size [121.4371 34.1123] s=8.75 -> Rect [502.2285 47.7256 536.3408 169.1627]
rot 0 crop [29.2384 45.4397 549.1414 723.3392] REVIEW-04 off [25.1366 42.2422] size [91.9512 23.8565] s=10.42 -> Rect [54.375 87.6819 146.3262 111.5384]
xref=table pages=4 expected_rects_checked=4
xref=stream pages=4 expected_rects_checked=4
```

The 13 arithmetic controls reproduce the row's reference outputs:

```text
B3D 26.85150000000000148 -> 26.852
B3  26.85150000000000858 -> 26.852
B3U 26.85150000000001569 -> 26.852
T1D 32.06249999999999289 -> 32.062
T1  32.0625             -> 32.062
T1U 32.06250000000000711 -> 32.063
T3D 32.18749999999999289 -> 32.187
T3  32.1875             -> 32.188
T3U 32.18750000000000711 -> 32.188
Mul9Div10 32.0625 -> 32.062; alternate 32.06250000000000711 -> 32.063
SubGroup 32.06250000000000711 -> 32.063; alternate 32.0625 -> 32.062
InsetWidth 89.18749999999998579 -> 89.187
InsetHeight 19.18749999999999645 -> 19.187
```

For C12 fixture `(k,j)=(0,1)`, the inherited `/Rotate 90` and effective crop `[36 48 576 744]` map the displayed box corners to `/Rect [532 66 552 156]`. Using the same crop but the leaf-only default rotation 0 gives `[54 72 144 92]`. The largest coordinate difference is 498 pt, exceeding the row's 0.01 pt guest tolerance. Thus the probe passes on the row's inherited fixture and fails the leaf-only host.

## Limits

I checked draws 0 and 7, not the other six draws. The probe independently reproduces the generated page inputs and geometry for both xref-kind labels, but it does not construct or parse PDF bytes, verify the report's input/save SHA-256 receipts, or independently exercise the pinned incremental writer in either xref kind. I did not rerun all 18 C12 fixtures or the full C7 file checks. These are limits on this bounded recomputation; none changes a figure checked above.

Verdict PD034: accept 4ac75e7542dab49c
