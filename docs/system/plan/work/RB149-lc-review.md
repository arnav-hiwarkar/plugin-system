# RB149 · LC082 round 7 recomputation

I read the LC082 row before the committed report. The row hash command printed `ebd51142848ff21c`, matching the report's candidate.

## Recomputed figures

A dependency-free Rust probe under `~/.cache/rb149-1213/` rebuilt the draw stream for seeds 1401 and 1402 from the report's generator and shuffle rules. Both matched the printed salts, strength numerators, signed row move, permutation and restart count, all six Z words, and all 24 odd-block numerators. The source SHA-256 is `bda1c753f69a6612b2bbf4056f66ecec9eaa875eb25c69d028a1b477c1edddc9`.

The path arithmetic reproduces 17 wide paths (eight memory/disk grids plus PNG) and two tight L512 paths. Per starting rectangle, paths × two active items × two legs gives 68 wide and 8 tight first deliveries per edit class. Six edit classes total 912 deliveries per draw; the two-start-position pick controls add 152. Across eight draws that is 8,512 comparisons. Source: `P14-lightcraft-gates/report.md:10–33`.

For tight L512, the output and Mitchell intermediate are 512 × 32 px and 1024 × 128 px. The shift `4d/512 = d/128` is exact for each printed integer `d`. For seed 1401 (`d=1`), the centered sample is `(256.5, 48.5)` and the shifted sample is `(256.5, 49.5)`. Source: `P14-lightcraft-gates/report.md:21–27`.

## Stale-exposure counterexample

The probe models RB142's host behavior stated in the committed report: on a centered-tight exposure-only edit, return the outgoing result. At the report's seed-1401 witness, the requested red C value at `(4,16)` is `0.373499870`; the stale value is `0.746999741`, so the first delivery differs. The row schedules two directions × two tight paths × two picks, or 8 failing edits per draw. With the tight edit sessions removed there is no trigger and all eight draws pass. Restoring the sessions gives 64/64 failing edits and failures on all eight draws. Source: `P14-lightcraft-gates/report.md:39–42`.

This counterexample check uses the committed report's measured witness values as inputs; it does not regenerate the complete C planes. The result verifies the host fault's stated trigger and comparison arithmetic against that witness.

## Probe command and output

```sh
cd /home/ash/.cache/rb149-1213
TMPDIR="$PWD/tmp" CARGO_TARGET_DIR="$PWD/target" cargo run --offline -j 3 --release
```

The saved output SHA-256 is `49babf7a91b1a8a2e67bf3f0a851b7837ce2c111c1a70b9d7d06a712c286b273`. Draw table source: `P14-lightcraft-gates/report.md:52–103`.

```text
PASS seed 1401 salts: (6939333445358923724, 5019493146557763238)
PASS seed 1401 strength numerators: [747, 843, 917]
PASS seed 1401 row move: 1
PASS seed 1401 order/restarts: ([3, 5, 4, 2, 0, 1], 2)
PASS seed 1401 Z words: ([1061676544, 1061476608, 1061178880], [1061638912, 1061202432, 1061556352])
PASS seed 1401 odd numerators: [[[596203, 855171, 606841], [455545, 83609, 863779]], [[63895, 172733, 848135], [469031, 971417, 963891]]]
PASS seed 1402 salts: (15354478257809698431, 18078777441012823496)
PASS seed 1402 strength numerators: [732, 822, 907]
PASS seed 1402 row move: 3
PASS seed 1402 order/restarts: ([1, 5, 3, 4, 2, 0], 5)
PASS seed 1402 Z words: ([1061633920, 1061266688, 1061674496], [1061348352, 1061638528, 1061554176])
PASS seed 1402 odd numerators: [[[81253, 229191, 331969], [178239, 708749, 880667]], [[844171, 218645, 690053], [1003059, 358405, 1010775]]]
PASS stale-host seed 1401: ablated=pass restored=fail
PASS stale-host seed 1402: ablated=pass restored=fail
PASS stale-host seed 1403: ablated=pass restored=fail
PASS stale-host seed 1404: ablated=pass restored=fail
PASS stale-host seed 1405: ablated=pass restored=fail
PASS stale-host seed 1406: ablated=pass restored=fail
PASS stale-host seed 1407: ablated=pass restored=fail
PASS stale-host seed 1408: ablated=pass restored=fail
PASS RB142 tight-session ablation: 8
PASS RB142 restored centered-tight host: (8, 64)
PASS issued paths per start: (17, 2)
PASS first deliveries per class/start: (68, 8)
PASS per-draw edits plus pick-only controls: (912, 152)
PASS eight-draw reference comparisons: 8512
PASS tight output and Mitchell intermediate: ((512, 32), (1024, 128))
PASS seed 1401 exact tight shift: 0.0078125
PASS centered tight sample: (256.5, 48.5)
PASS shifted tight sample: (256.5, 49.5)
PASS tight shift exact for all printed moves: [-0.0234375, -0.015625, -0.0078125, 0.0078125, 0.015625, 0.0234375]
PASS candidate centered-tight exposure first delivery: 1052719968
PASS stale host returns outgoing exposure result: 1061108576
PASS stale host fails witness comparison: true
PASS centered-tight exposure failures: (64, 8)
PASS probe: row figures and requested counterexample reproduced
```

## Limits

I did not recompute the complete C planes, all eight draws' admission predicates, the remaining 6,000-plus comparisons outside this requested product, or live app/runner behavior. Those are outside this bounded recomputation.

Verdict LC082: accept ebd51142848ff21c
