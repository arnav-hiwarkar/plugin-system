# RB108 · LightCraft LC082 round 4 recomputation

Date: 13 December 2026 UTC (probe run at 20:50:43 UTC, `date -u`).
Row: LC082, hash `4d99a9b7d122b2d8` (`tools/xtask/target/debug/xtask joins docs --hash lightcraft LC082 docs/system/plan/work/P14-lightcraft-gates`).
Gate: LG1/LC-R1, manifest `P14-lightcraft-gates/gates-lightcraft.tsv` line 2, slot RB108.
Round read: round 4, P14d (`P14-lightcraft-gates/report.md` lines 1–163).

## Scope

This is a bounded recomputation. It checks the figures the brief names and nothing else. It is not the correctness review.

Inputs, in order:

1. The LC082 row (`P14-lightcraft-gates/lightcraft.tsv` line 83, 48,021 characters of acceptance text). I read the trace, the case list, the net, the draw generator and the replay table in the row.
2. `P14-lightcraft-gates/report.md`, round 4 only.
3. I did not open RB87, RB88, the round-3 sections, `~/.cache/p14d-1213/`, or any app checkout. I wrote the probe before I read anything from the cache, and I did not read the cache at all.

## Probe

Dependency-free Rust, one file, no code comments. Built offline inside `~/.cache/rb108-1213/`. Nothing was run in any app checkout.

Command:

```sh
cd ~/.cache/rb108-1213/probe
export TMPDIR=$HOME/.cache/rb108-1213/tmp CARGO_TARGET_DIR=$HOME/.cache/rb108-1213/target
cargo build --release -j 3 --offline
$HOME/.cache/rb108-1213/target/release/rb108probe > $HOME/.cache/rb108-1213/run.log
```

Hashes (SHA-256):

| File | SHA-256 |
|---|---|
| `~/.cache/rb108-1213/probe/src/main.rs` | `af24380408165b4265a28b979a82cae4cd6f61de32c07e352492e22f4bf94578` |
| `~/.cache/rb108-1213/run.log` | `4cee6c5f14472be6f5f07fbfb48a0b9784cf72fd84b1d5ed15652fc2104bdc14` |

Exit code 0. Real time 0.161 s. The line `strength values` is shortened here for width. The full line is in `run.log`.

Output:

```text
PASS 42 numerators distinct
PASS 44 strengths including 0.75 and 0.875
strength values: [0.732, 0.733, 0.737, ... 0.932, 0.933, 0.75, 0.875]
PASS 748 is in the sweep, 750 is not
1401;604d77009c9b2fcc;45a8d26c21154ea6;747,843,917;1;Y V O F S E;3f47e600 3f44d900 3f404e00;3f475300 3f40aa00 3f461080;596203,855171,606841 455545,83609,863779 63895,172733,848135 469031,971417,963891
PASS draw 1401 matches report row
1402;d516109fbc34ae7f;fae4b84c10ea35c8;732,822,907;3;E V Y O F S;3f473f80 3f41a500 3f47de00;3f42e400 3f475180 3f460800;81253,229191,331969 178239,708749,880667 844171,218645,690053 1003059,358405,1010775
PASS draw 1402 matches report row
1403;fd5e9a83078b9037;f910efc03c8b67c4;762,832,908;3;Y E V O F S;3f401b80 3f445c80 3f418380;3f43e200 3f445b00 3f401e00;197113,998393,301929 93977,189623,192511 867655,621451,741767 202745,611435,609293
PASS draw 1403 matches report row
1404;493f4e87b3a8ab2f;95376ce629ff6218;757,842,932;-2;S V F O Y E;3f459780 3f454500 3f43d980;3f410c00 3f47fb00 3f431480;441593,491041,834059 1006783,841481,339807 714007,740397,995365 870411,724635,825091
PASS draw 1404 matches report row
1405;6802d24ee833c803;315bf34362d85ca3;747,838,908;-3;S V Y O F E;3f440180 3f419e00 3f477400;3f465180 3f46c280 3f41b100;732951,836627,876197 176499,176963,855881 352133,163917,298475 46513,747377,835909
PASS draw 1405 matches report row
1406;2fe1ecace818924a;dda6f3bb6482f88d;743,842,903;3;Y E F V O S;3f412500 3f40c480 3f467400;3f444680 3f441780 3f45b200;470029,170945,833395 1013871,164629,695947 430413,838351,722029 342661,478465,296857
PASS draw 1406 matches report row
1407;d270744ddd556814;eef53aa177d5994e;732,837,908;3;O V E F Y S;3f440a00 3f42ab00 3f46ee80;3f44a700 3f46ac80 3f40bb80;42375,211059,853631 76505,53389,431323 598339,82427,206475 444371,561201,429075
PASS draw 1407 matches report row
1408;1c92c79db3374848;b8f9c6d5ed0cf33e;762,812,912;-2;F O V Y S E;3f442400 3f41ba00 3f46d980;3f419f00 3f406780 3f42f680;881935,964547,601681 597961,848365,340709 176629,988607,569347 737195,334997,175669
PASS draw 1408 matches report row
permutation restarts in seeds 1401-1408: 28
PASS no draw uses s 748 or 750
PASS smallest lower-band numerator is 8389
8389*2^-23 = 1.0000467300e-3
8389*2^-23 * f32(0.732) = 7.3203419971e-4
PASS magnitude lies in band (0.001,0.03)
PASS binary32 product exceeds 0.000732 and 0.00002
PASS 8388*2^-23 is below the band edge
pick A, green, s=0.75 reference: [0.75, -0.046875, 0.65625]
PASS reference R for green at pick A
PASS swatch differences exact in binary32
PASS binary64 product rounded once equals binary32 word
Green0750 with swatches: failing cells 6 first n=512 pick A s=0.75 wanted [0.75, -0.046875, 0.65625] got [0.0, 1.0, 0.0]
Green0750 without swatches: failing cells 0
PASS Green0750 fails the extended net at 6 of 6 cells
PASS Green0750 passes the net without swatches
Green0748 with swatches: failing cells 6 first n=512 pick A s=0.748 wanted [0.748, -0.04675, 0.6545] got [0.0, 1.0, 0.0]
Green0748 without swatches: failing cells 0
PASS Green0748 fails at 6 of 6 cells
PASS Green0748 passes without swatches
BandZero0748 with swatches: failing cells 6 first n=512 pick A s=0.748 wanted [0.7684532, 0.32725, 0.2805] got [0.748, 0.32725, 0.2805]
PASS BandZero0748 fails the net
band red wanted at pick A, s=0.748: 0.7684532 (f32 bits 3f44b959)
failures 0
```

Note on the probe's own checks. The first build had one check I wrote myself, "no permutation restarts". It failed because the rule in the row restarts the permutation 28 times across the eight seeds. The report never claims zero restarts; it claims zero rejected admission attempts. I relabelled the check as a printed count and reran. The final run has zero failures.

## Results against the brief

| Brief item | Expected (row or report) | Recomputed | Result |
|---|---|---|---|
| Green0750 fails the extended net at 6 of 6 cells | 6 cells (3 widths × 2 picks), first at n=512 pick A | 6 failing cells, first at n=512 pick A | Reproduces |
| Green0750 wanted value, pick A | (0.75, −0.046875, 0.65625) | [0.75, −0.046875, 0.65625] | Reproduces |
| Green0750 got value | (0, 1, 0) | [0, 1, 0] | Reproduces |
| Hard counterexample: swatches removed, unit-green guest passes | Net without swatches passes | 0 failing cells without swatches | Reproduces |
| Green0748 at 6 cells, wanted (0.748, −0.04675, 0.6545) | 6 cells, wanted value as given | 6 cells, [0.748, −0.04675, 0.6545] | Reproduces |
| Green0748 without swatches | passes | 0 failing cells | Reproduces |
| BandZero0748 wanted 0.7684532, got 0.748 | P red −7/256 | wanted 0.7684532 (bits 3f44b959), got 0.748 | Reproduces |
| 42 strength formulas give the stated values | 732+5i+j, 812+5i+j, 902+5i+j, i=0..6, j=0,1, plus 0.75 and 0.875 | 42 distinct values, 44 strengths, 748 in the sweep, 750 absent | Reproduces |
| F1 smallest lower-band magnitude is 8389 × 2^-23 | 8389 is the least multiple above 0.001 | 8389 × 2^-23 = 1.0000467e-3; 8388 × 2^-23 is below 0.001 | Reproduces |
| F1 product with binary32 0.732 exceeds 0.000732 | 7.320342e-4 (RB88's figure) | 7.3203419971e-4 | Reproduces |
| Two draws replay from the generator | report rows for seeds 1401 and 1402 | all eight seeds 1401–1408 reproduce: both salts, s, dy, order, Z words, all twelve odd numerators | Reproduces (eight of eight) |
| Swatch differences exact in binary32 | exact | exact for all swatches, both picks, all 44 strengths | Reproduces |
| Binary64 product rounded once gives the binary32 word | same word | same word for every swatch and strength checked | Reproduces |

Counts I checked by arithmetic: 1,923 net samples + 17 swatches + 2 picks = 1,942. 44 × 3 × 2 = 264 requests. 17 × 44 × 3 × 2 = 4,488 exact comparisons. 576 drawn planes = 8 × 3 × 2 × 2 × 2 × 3. 17 sink and cache paths × 23 actions = 391 per draw.

## Interpretation of the falsifiable test

The brief says the probe "fails when the swatch pixels are removed and the unit-green guest is used, and passes on the row as written." I read that as two outcomes, and both hold:

- On the row as written (swatches present), the net rejects the unit-green guest in every cell. The probe reports 6 failing cells for Green0750 and 6 for Green0748.
- With the swatches removed, the guest passes. The probe reports 0 failing cells.

So the swatch pixels are the only thing that catches these guests in this model.

## Limits: what I did not check

1. The net model uses the same 1,942 values at every width. I did not model the integer selector that maps output samples to original TIFF coordinates at n = 512, 2560 and 3072. So the row's claim that all 1,942 designated samples have distinct original addresses at each n is unchecked. So is the placement of the pick samples.
2. I did not check the 1,496 strength-sweep deliveries, the History block (23 actions per draw, cursors, saved crop tier), the binary16 middle-row witnesses, the binary64 ties words (0x3f400001), the crop words (0x41840000), the band-removal counts, or the guard faults.
3. I did not check the claim that each odd numerator is at least 1/256 from the 1/64 grid. The arithmetic supports it (the residue mod 131072 lies in [32769, 98303]), but I did not run it.
4. I did not check the Undo, Redo and cursor readings against the pinned source (`engine/src/cmd/develop.rs`, `engine/src/cmd/edit.rs`). The report itself marks these as unverified.
5. I did not run any live Wasm, adapter, History, cache, renderer, codec, Add or guard path. Those need the RN2 predicates, per the report's own "Not verified" paragraph.
6. Two wording points. They are not grounds to reject:
   - The row's counterexample paragraph says "8 swatches × 44 strengths × 3 widths × 2 picks counts 2,112 colour cells". The arithmetic is right (2,112). But the final net uses 17 swatches, which gives 4,488, and the paragraph should say so.
   - The row says the replay table gives every salt, Z word and odd numerator. It does, and all of them reproduce. It does not state the count of permutation restarts (28 across the eight seeds). The restart rule itself is in the row, so a reviewer can still replay it.

## Verdict

Every figure I checked reproduces from the row and `report.md` alone. I found nothing that makes the row wrong, unreplayable or infeasible. The draw generator and its eight admitted draws replay exactly from the report.

Verdict LC082: accept 4d99a9b7d122b2d8
