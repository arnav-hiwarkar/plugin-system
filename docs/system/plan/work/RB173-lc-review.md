# RB173 · LC082 round 8 recomputation

Checked 2026-12-13 22:20 UTC. I read the LC082 row at `docs/system/plan/work/P14-lightcraft-gates/lightcraft.tsv:83` and the committed Round 8 section of `report.md`. The row hash command returned `0032015abdd54bde`, matching the manifest at `gates-lightcraft.tsv:2`.

## Recomputed

The independent, dependency-free Rust probe reconstructs two draws from the report's generator and verifies their salts, strengths, signed row moves, History commit orders, and permutation restarts against the admitted-draw tables. Seeds 1401 and 1402 match exactly.

Schedule arithmetic reproduces 1,064 first deliveries in each full edit phase, 304 in each preparation/move phase, and 912 in the opposite-position phase: 3,648 per draw and 29,184 across eight. The 17 wide routes crossed with two active items and two directed legs give 68 first deliveries per class and position; the two tight routes give 8. For tight shifts, multiplying `d/128` by `2^40` gives an integer for every admitted `d`, so the stated rounding rule preserves the exact offset.

The state-order counterexample also reproduces. Round 7 issues E before Y, so the shifted-E host sees no trigger and passes all eight draws. In Round 8, the second session warms both positions with `YY` before E: the shifted-start tight cases produce 8 triggers per draw, 64 total, so the host fails. Removing the second sessions returns the trigger count to zero and lets it pass all eight draws. The session orders and position state are specified in `report.md` under “Orders” and in the row's LC-R1 case.

The Round 8 report gives the smallest whole-plane C gap as 0.756835282. I did not independently recompute that pixel-plane maximum. I also did not run the host, guest, cache, runner recorder, or live delivery paths; those remain unverified as the report states. These are limits of this bounded recomputation, not observed mismatches.

## Probe

Source: `/home/ash/.cache/rb173-1213/probe/src/main.rs`  
SHA-256: `379fdec40f24e6ec75c5062b6153844652e648f705aa5414cb480c59f270e817`

Command:

```sh
TMPDIR=/home/ash/.cache/rb173-1213/probe/tmp CARGO_TARGET_DIR=/home/ash/.cache/rb173-1213/probe/target cargo run --offline -j 3 --manifest-path /home/ash/.cache/rb173-1213/probe/Cargo.toml
```

Output:

```text
routes=19 wide_paths=17 tight_paths=2
per-class-position wide=68 tight=8
phase first=1064 prepare=304 start=1064 move=304 opposite=912 total=3648 eight_draws=29184
round7 shifted-E exposure triggers=0/8 draws (E precedes Y)
round8 shifted-E exposure triggers=8 per draw, 64/64 (YY precedes E in second starting-position session)
round8 without second sessions shifted-E triggers=0, bad host passes 8/8 draws
seed=1401 salts=604d77009c9b2fcc,45a8d26c21154ea6 strengths=747,843,917 d=1 history=[3, 4, 0, 1] restarts=2
seed=1402 salts=d516109fbc34ae7f,fae4b84c10ea35c8 strengths=732,822,907 d=3 history=[1, 3, 4, 0] restarts=5
tight offset ticks=[-25769803776, -17179869184, -8589934592, 0, 8589934592, 25769803776] (offset=d/128)
```

Verdict LC082: accept 0032015abdd54bde
