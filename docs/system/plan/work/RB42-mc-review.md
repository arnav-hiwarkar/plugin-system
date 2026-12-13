# RB42 · Independent MN112 round 2 recomputation

**13 December 2026, 19:14 UTC** (`date -u`). Candidate row: `7c7e194bb258e184`, recomputed by `tools/xtask/target/debug/xtask joins docs --hash materialcraft MN112 docs/system/plan/work/P12-materialcraft-gates` in `plugins-home` at commit `2d373d8`. The candidate is line 40 of `docs/system/plan/work/P12-materialcraft-gates/materialcraft.tsv`; draw inputs and writer results are from `docs/system/plan/work/P12-materialcraft-gates/report.md:50-66`. I read `RULES.md`, `AGENTS.md`, the row, the Round 2 report and RB32 before writing this review. The report's first two printed draws are draw 1 and draw 2 below.

## Independent probe

I wrote `~/.cache/rb42-1213/src/main.rs` from the row before opening `~/.cache/p12b-1213/probe/src/main.rs`. It has no dependencies or code comments. It evaluates the row's triangle function, f64 weighted-average and downstream reference at the preview and bake sizes. It enumerates all contexts of the eight single-edit classes, handles the resolution edit with nearest plus bilinear/box resampling, evaluates the baseline and five covering states for all six phase steps, checks endpoint stamps over the states, and models the three requested wrong implementations. It also checks the range fixture's expected weighted values and the stated RGB F32 EXR contract.

Command from the workspace root (`-j 3`, offline):

```text
CARGO_TARGET_DIR=$HOME/.cache/rb42-1213/target TMPDIR=$HOME/.cache/rb42-1213/tmp cargo run --manifest-path $HOME/.cache/rb42-1213/Cargo.toml --offline -j 3 --release
```

Output:

```text
draw=1 transitions_total=2048 transitions_per_sink=1024 min_D=1.097487939e-2 min_N_non_q=1.787669067e-2 min_resample=1.470522954e-2 phase_min_column=2.660875587e-4 stale_swap_max=9.099074728e-1 binary16_guest_max=4.336340452e-4 clamp_both_min_case_gap=2.500000000e-1 stamp_path_pass=true N_extrema=(-5.000000000e-1,1.500000000e0) D_extrema=(-2.808057888e-1,1.282098691e0)
draw=1 range_case3_weighted=[-0.5, 0.0, 1.0, 1.5] zero_one_cells=[-0.5, 1.5] exr_RGB_F32_expected=true signed_values=[-0.5, 1.5] distinct_port_stamps=true bake_D_range=[-0.11277920207432793, 1.115063197925672]
draw=2 transitions_total=2048 transitions_per_sink=1024 min_D=1.716614533e-2 min_N_non_q=2.278478726e-2 min_resample=1.428332858e-2 phase_min_column=2.648929941e-4 stale_swap_max=2.610711908e-1 binary16_guest_max=4.492915502e-4 clamp_both_min_case_gap=2.500000000e-1 stamp_path_pass=true N_extrema=(-5.000000000e-1,1.500000000e0) D_extrema=(-2.949509401e-1,1.279073980e0)
draw=2 range_case3_weighted=[-0.5, 0.0, 1.0, 1.5] zero_one_cells=[-0.5, 1.5] exr_RGB_F32_expected=true signed_values=[-0.5, 1.5] distinct_port_stamps=true bake_D_range=[-0.14078699170119802, 1.1129731082988021]
```

Each draw has 1,024 transitions per sink, 2,048 over both. The minimum ordinary D transition, N transition and resolution resample gap are all above 2e-5 on both draws. The smallest phase-step column margin is 2.648929941e-4, above 2e-5. Both N and D stay below zero in cell 0 and above one in cell 1 across the checked states.

The range case's weighted outputs are −0.5, 0, 1 and 1.5. The two ports carry the signed −0.5 and 1.5 stamps in their distinct cell patterns; port B at weights (0,1) yields −0.5 and 1.5. Clamping both inputs changes the four fixture outputs to 0, 0.25, 0.75 and 1, each at least 0.25 from the row reference. The RGB F32 expectation is consistent with three equal copies of the same grayscale value, but I did not create or decode an EXR.

The three named faults were modeled on these draws:

- W15 clamp-both-inputs: case 3 differs by at least 0.25 at every fixture cell.
- W23 stale-swap-unordered-port-content: retaining the pre-swap N plane differs from the swapped reference by up to 0.909907473 on draw 1 and 0.261071191 on draw 2.
- W7 binary16 guest: maximum N errors are 4.336340452e-4 and 4.492915502e-4, above 2e-5.

## Comparison and limits

The writer's probe output reports 1.732380e-4 as the draw 1 phase minimum and 6.387047e-5 as the minimum across all eight draws. My independent phase minimum for draw 1 is 2.660876e-4. Both pass the admission threshold, but I did not reproduce the writer's exact phase margin. My resampling margin also differs from the writer's 6.998654e-3 for draw 1; the row does not fully specify nearest-neighbor sample coordinates, and my probe uses center-based nearest sampling. I therefore do not treat these exact-margin differences as a counterexample. The three tested quantities remain above 2e-5 under my row-derived calculation.

This review recomputes two draws only, as requested. It does not verify the other six draws, execute MaterialCraft, inspect the host cache or route, build the runner trace, or produce/decode EXR files. The EXR channel and raw-value statements remain contract consistency checks, not observed host behavior.

Verdict MN112: accept 7c7e194bb258e184
