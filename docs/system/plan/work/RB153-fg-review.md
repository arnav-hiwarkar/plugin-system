# RB153 · FigCraft FG062 round 6 recomputation

Reviewed the candidate in `docs/system/plan/work/P16-figcraft-gates/figcraft.tsv:58` and Round 6 in `docs/system/plan/work/P16-figcraft-gates/report.md:3-188`. The candidate row hash from `xtask joins docs --hash figcraft FG062 docs/system/plan/work/P16-figcraft-gates` is `c801b6593306a2fd`.

## Probe

I wrote a dependency-free Rust probe at `/home/ash/.cache/rb153-1213/src/main.rs`. It implements the row's SplitMix64, attempt stream, micro draws, order shuffle, origins, Blobs anchor and Bézier control geometry, width-preserving twin rule, fixed rounding operands and old-start stream. It compares the computed fixed-witness control movement against the report's 0.791017-unit figure.

Command, from `plugins-home`:

```sh
TMPDIR=/home/ash/.cache/rb153-1213/tmp cargo run --offline -j 3 --manifest-path /home/ash/.cache/rb153-1213/Cargo.toml --target-dir /home/ash/.cache/rb153-1213/target --release > /home/ash/.cache/rb153-1213/output.txt
```

The command completed in under 2 seconds. Probe SHA-256: `901a2e1f2d0fc685cd9384f004814564a304d68babc44992ff3fbecbea905f0d`. Full stdout: `/home/ash/.cache/rb153-1213/output.txt`.

## Recomputed figures

The new start and the listed attempt counts reproduce every value in draws 1613 and 1614. The probe consumed 33 words per attempt. Each attempt line prints the baseline, walk and third seeds; the admitted payload prints the baseline, walk, third, order and origins.

```text
draw 1613 try 3: words=99 base_seed=0xea8d10f3e891f7a5 walk_seed=0xff1171b2eacabaab third_seed=0x1d76f6b69b170498
base=0.422110,39.496209,5.071709,1.580247,550.183012
walk=[0.590689, 56.521214, 27.903153, 0.422077, 46.248695, 311.146441]
third=[0.953210, 17.951462, 19.088460, 1.836042, 53.066474, 434.457544]
order=main.gap(L), main.sibling_width(R), main.seed(L), i1.randomness_override(R), frame_p.width(L), i1.sibling_size_override(L), main.randomness(R)
attempt 1 seeds=db11382351253a26/b38dc3d14527b84c/9b87f3016886303a
attempt 2 seeds=d32f3a0b3b87c9db/e2d58ace76bf9abd/1936db2b7b69e40e
attempt 3 seeds=ea8d10f3e891f7a5/ff1171b2eacabaab/1d76f6b69b170498

draw 1614 try 10: words=330 base_seed=0x40443263aae7398e walk_seed=0x263f035e811deffd third_seed=0x2816be72d3a99b1d
base=0.786616,65.226485,27.069425,1.851579,354.097378
walk=[0.451715, 57.450725, 6.042365, 0.395817, 18.014527, 478.556400]
third=[0.875760, 82.909337, 17.643413, 0.678378, 91.504402, 569.203091]
order=main.sibling_width(R), frame_p.width(R), main.seed(R), i1.sibling_size_override(R), i1.randomness_override(L), main.randomness(L), main.gap(L)
attempt 1 seeds=c079fd1c11d223f7/4ef8aae3a4a5240e/76fd3644e8a8a14e
attempt 2 seeds=f158a2f6f95b389c/f74e92f8c368e4eb/59c750a1e1ccbea8
attempt 3 seeds=5f6ab3a80b83c7f7/5792ee9f51d40c82/3e6a965f3b894cd8
attempt 4 seeds=e5ba5ed27cda3a0a/6c0def55a1725422/2c03f03a396482e5
attempt 5 seeds=e8deb402345f7377/81a74ceace40b6d2/379991c97c9c42dc
attempt 6 seeds=4a7822d6d2a21bb5/5332c75649ba94a9/0f36c0cee52914c0
attempt 7 seeds=77ce652f03d8c388/20defb5fc43d7b9d/effc35272582d830
attempt 8 seeds=8cb23884583f2e95/2ef98252e92e0072/621191d297f0315b
attempt 9 seeds=982c6d24ac444cd8/dd0850979cfaed89/1766d053e2abf0ce
attempt 10 seeds=40443263aae7398e/263f035e811deffd/2816be72d3a99b1d
```

Round 6's width-preserving rule produces 204 twins, with all three offsets preserving each plate's I1 and I2 widths. None of the three offsets fits at width 56 (P=240, I1 S=120, gap=40) or 608 (P=640, I1 S=8, gap=0), giving the six declared infeasible cells. At width 64 the phases are 0.25, 0.5 and 0.75. The probe's phase test passes with all three and fails when the 0.5 twin is removed.

The rounding net produces 40 values, exactly `n/20 + 0.0436` for n=0..39, from 0.0436 through 1.9936; the first is 0.0036 from the 0.01 grid. The geometric and fixed-value checks reproduce:

- Seed 7, randomness 1.5, width 408: anchor 0 x = 248.388799278, matching 248.388799.
- Case 1, seed 7 and randomness 0.5: with G width 248 and origin x 84.5, anchor 0 x = 277.013809004, 0.003809 from the 0.01 grid.
- Case 9, seed 7 and randomness 1.5: the Bézier control x is 258.783951893, matching 258.783952. At translation 62.0625, rounding the operands gives 320.847; rounding their sum gives 320.846.
- Draw 1613's smallest fixed-witness control movement is 0.791017 units, matching the report and exceeding the 0.001-unit geometry tolerance.

The old stream starts consecutive attempts one word apart: draw 1613 try 1 word 2 and the next attempt's word 1 are both `0x06a9a1c8671942d1`. Under that old start, draw 1614 try 1's walk seed and draw 1620 try 1's baseline seed both equal `0xa240704a22bf349b`. With the new mixed start, draw 1614's walk seed is `0x263f035e811deffd` and draw 1620's baseline seed is `0x46de8c73f6b6648d`; they differ. The new start also yields 24 distinct baseline, walk and third seeds across the eight listed draw attempts.

## Limits

I did not independently reimplement admission clauses (1)-(11), so the retry counts are the row's recorded attempt numbers; this probe recomputes the stream payloads at those attempts. I did not compare the other six draws against their report tables, nor run a FigCraft host, guest, export or renderer. These are limits of this bounded recomputation, not observed mismatches.

Verdict FG062: accept c801b6593306a2fd
