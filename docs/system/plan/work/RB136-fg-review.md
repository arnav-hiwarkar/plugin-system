# RB136 · FG062 round 5 recomputation

13 December 2026 · 21:44 UTC

Checked the candidate row in `docs/system/plan/work/P16-figcraft-gates/figcraft.tsv` and the Round 5 section of its committed `report.md`. The pinned source is FigCraft `3edf3755897f43165a997b715e1c8bc99f77027e`; I read the page history selector in `crates/engine/src/session/undo.rs`. The row hash command returned `7eb75f73025b59f9`.

## Recomputed figures

- The crossed width rule gives 70 widths from 56 to 608 units, in steps of 8. My dependency-free probe recomputed the placement and resolved frames for each width and counted 420 width-by-sink plates across the six sinks. At width 56 it gives P = 240, I1 S = 120, gap = 40, I1 G = (−528.5, −288.25, 56, 96), I2 G = (−608.5, −152.25, 136, 96), and SVG matrix x = 12 + 120 + 40 = 172. At width 608 it gives P = 640, I1 S = 8, gap = 0, and G widths 608 and 576. For the width-56 anchor, the independent Blobs formula gives local x 34.09258 and world x −494.407420.
- The probe independently implemented the row's Blobs formula: SplitMix64 values, `u₀ = top53(mix(seed xor mix(1)))`, radius `1 − r·u₀`, and anchor x `w/2 + 0.36·w·radius`. At I1's 408-unit G width and randomness 1.5, seeds 7, 8 and 9 yield anchor x values −392.111201, −327.613104 and −333.592615 after adding G origin −640.5. At width 56, seed 7 yields −494.407420. These match the page Redo, scope-blind Redo, paint-order, and width-56 figures in Round 5. The probe checked the printed SplitMix64 vectors too. The pinned selector returns the latest page-owned step for page scope and the latest file step for file scope (`undo.rs`, `pick_for_page` and its call in `travel`), consistent with the fixture sequence.
- The probe enumerated each `|L|` from 16 through 144 using the Round 5 size rule and checked every width/randomness, width/seed, and randomness/seed pair. Row counts are 41 for `|L|` 16–41; `|L|` for 42–70; 82 for 71–82; 123 for 83–123; and 164 for 124–144. All pair sets are complete.
- Hard counterexample: with the Round 4 rule `M = max(41, |L|)` at `|L| = 75`, `M = 75` yields 11,160 of 11,195 pairs, missing 35 randomness/seed pairs. The first missing pair is randomness level 34 and seed-list index 29. Round 5 uses `M = 41 × ceil(75/41) = 82`, which yields all 11,195 pairs.
- Round 5 says the generator, admission rule, eight admitted draws, class seed lists, guest design and length array are unchanged from Round 4. Its printed Round 4 table has eight admitted draws (1613–1620), matching the unchanged-draw claim; RB112's prior recomputation accepted the Round 4 figures. I did not regenerate the stochastic admission search.

## Probe

Command, run in `/home/ash/.cache/rb136-1213`, with its target and temporary directories inside that cache:

```sh
TMPDIR=/home/ash/.cache/rb136-1213/tmp CARGO_TARGET_DIR=/home/ash/.cache/rb136-1213/target cargo run --manifest-path Cargo.toml --offline -j 3
```

Probe SHA-256: `8e6d345480dea6f1a1c258c6b90968916cdd266a537fdd456a772c9df6accadc`.

```text
width plates: 420 across six sinks; widths 56..608 step 8
width 56: P=240, I1 S=120, gap=40, I1 G=(-528.5,-288.25,56,96), I2 G=(-608.5,-152.25,136,96), SVG x=172, anchor x=-494.407420
width 608: P=640, I1 S=8, gap=0, G1=608, G2=576
round-5 design rows |L|=16..144: 16..41 -> 41; 42..70 -> |L|; 71..82 -> 82; 83..123 -> 123; 124..144 -> 164; all pair sets complete
|L|=75 round-4 M=75, observed pairs=11160/11195, missing=35, first absent randomness-seed pair=(34, 29); round-5 M=82, pairs=11195/11195
width 56 removal negative control: 69 widths remain; plate rejected
Redo/paint-order anchor x: -392.111201, -327.613104, -333.592615
```

The width-56 removal negative control rejects the plate. The probe does not invoke FigCraft or any sink implementation.

## Limits

The study is a paper model. I did not run a guest, FigCraft session, export, reader, history command, or paint. I did not independently regenerate all eight draw attempts or their admission predicates; the committed Round 5 report identifies the generator and admissions as unchanged from the Round 4 table. This bounded recomputation covers the listed arithmetic and design-coverage claims, not uncredited behaviors or actual runtime outputs.

Verdict FG062: accept 7eb75f73025b59f9
