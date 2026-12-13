# RB194 · CC125 round 2 recomputation

2026-12-13 22:55 UTC. I read the candidate row first, then the committed report and the earlier RB165 review. I did not read writer scratch. The row hash command prints `22b00e43f5ce4bfa`. Comparing the installed `joins/cadcraft.tsv` with the candidate finds only CC125 changed; sorted row IDs are identical.

## Recomputed figures

- **C5 values and drawings.** For each k from −11 through 16, the nearest binary64 value to 10^k and its adjacent bit values give 84 positive values; both signs give 168. Across both directions, elevation and thickness each give 336 drawings, width gives 168, and the vertex cases for k ≤ 5 give 204. Total: **1,044**. The probe prints the value and pinned-rule spelling for all 168 signed values, plus the second vertex coordinate spelling used by groups 10/20. This reproduces the report's count and the groups 38/39/43/10/20 spelling domain.
- **Pinned DXF rule.** At craft-libs `85856141f162`, `crates/dxf/src/lib.rs:756–787`, the formatter uses shortest round-trip decimal for `1e-10 ≤ |v| < 1e16` and normalized exponent notation outside that interval. My dependency-free Rust probe ports that branch and checks every C5 signed value. Representative results: `1e-9 → 0.000000001`, `-1e-10 → -0.0000000001`, the value immediately below `1e-10 → 9.999999999999999E-11`, the value immediately below `1e16 → 9999999999999998.0`, and `1e16 → 1.0E+16`. These agree with the committed report and the pinned rule.
- **C6 count and witness.** There are 9 × 9 center pairs, 21 distance ratios and 2 directions: **3,402 drawings**. The grid contains `(10,000,−10,000)` at ratios 0.65 through 0.85, including the RB164 witness region.
- **Round 2 ablations.** C1's added `MREDO Last` and `MREDO 2` observations distinguish the MREDO-count/Last fault; removing those new checks lets that fault pass, while restoring them fails it. In C5, ElevExpEarly changes group 38 at `1e-9`; NegTinyExp8 changes it at `-1e-9`. Both fail C5 and pass when C5 is removed. In C6, OffDiagRatio drops the inner copy at `(10,000,−10,000)` and `d/r=0.65`; it fails C6 and passes when C6 is removed. These match the report's R2 table and the RB164 host witnesses.

## Draw replay and RB165 checks

I implemented FNV-1a seed derivation, SplitMix64, the specified field order, Fisher–Yates shuffle and reshuffle rule, and the value mappings in a dependency-free Rust probe. D1 and D2 each use their reported seed, take one attempt and one shuffle, and every printed field agrees with the committed report. The values also match the two full draw records in RB165's round 1 replay, including the seed, order, move, third values, lineweights and colors. The probe log prints all 37 raw generator words for each attempt before the draw result; no mismatch was found. Both outputs match round 1 for these two draws.

Three carried-forward RB165 checks also reproduce:

1. For the canonical radius 5 and distance 1 semicircle, the inner/outer radii are 4 and 6 and `tan(π/4)` is `0.99999999999999989` in binary64.
2. The canonical radial residual is zero, below the row's `6.000000000000001e-9` tolerance.
3. Formatter examples `1e-11`, `3e16` and `-7e-12` spell as `1.0E-11`, `3.0E+16` and `-7.0E-12`.

The probe output is [probe.out](/home/ash/.cache/rb194-1213/probe.out), SHA-256 `29da27b5da7af705c49f0177b664f896d2d08c39894f4c2db890000fa943ffd4`. The Rust source is [main.rs](/home/ash/.cache/rb194-1213/src/main.rs), SHA-256 `97a42cefafec7bb54bc14e8231abffe436b2b570cc49295c666a2bdd1303ca00`. I ran it with `TMPDIR` and `CARGO_TARGET_DIR` inside `/home/ash/.cache/rb194-1213`, `cargo run --offline -j 3`.

## Limits

This recomputation did not run CadCraft, native OFFSET, a DXF save/reopen, plots, or the writer's full host model. I checked two seeded draws, not all eight; the other six, the full reference-only admission predicate and the complete C1–C4 fault catalogue remain unchecked here. The spelling probe follows the pinned formatter implementation but does not exercise the application Save As path. I found no checked figure that mismatches or makes the row unreplayable or infeasible.

Verdict CC125: accept 22b00e43f5ce4bfa
