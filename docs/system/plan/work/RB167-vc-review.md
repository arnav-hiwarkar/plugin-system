# RB167 · VectorCraft VC010 round 8 recomputation

Date: 2026-12-13 UTC. I read `plugins-home/RULES.md`, `plugins-home/AGENTS.md`, the VC010 row and manifest, and only the committed Round 8 section of `P10-vectorcraft-gates/report.md` for writer evidence. `xtask joins docs --hash vectorcraft VC010 docs/system/plan/work/P10-vectorcraft-gates` prints `8fa5e4b8dfb67f56`, matching the row and manifest at `vectorcraft.tsv:11` and `gates-vectorcraft.tsv:2`.

## Recomputed figures

The target sequence in `report.md` is S4, S5, S2, S3, S2, S4, S2, S5, S3, S4, S3, S5, S4. It has 13 targets and all 12 ordered pairs of different members of S2–S5. Both sequences apply the same sequence on the original and high-y control. For each sink and draw, each target has delete, Undo, Redo, Undo deliveries: `2 × 13 × 4 = 104` deliveries. The source count of two history clears per sequence is additional.

At `d=3.7 pt`, removing S4 leaves the radius-10 disk. At `(165,150) pt`, distance to its boundary is 5 pt, so `D−d=+1.3 pt` and the point is empty. Removing S5 leaves the radius-20 disk; the point is inside, so `D−d=−3.7 pt` and it is filled. The centre `(150,150) pt` is inside either remaining disk and has `D−d=−3.7 pt` in both cases. Thus the centre does not distinguish the substitutions; the ring does.

At `z=(40,308) pt`, the two reduced paths share bounds `(26.71302193,25)` to `(180,308) pt`: the pentagram supplies the minimum x, S2 supplies the other fixed bounds, and z supplies maximum y. The circles fit inside these bounds. A count-only key aliases the two four-subpath states. Each S5 visit then reuses the S4-deletion result at Delete and Redo, which is wrong at the ring witness. There are three S5 visits per sequence, hence six wrong deliveries per sequence, or 12 per sink and draw across the two sequences.

The hard ablation is reproduced from the report's file partition: removing both fixed sequences leaves each fixed single-deletion file with one reduced set and gives each double a fresh file. The count-only cache then has no S4/S5 count-four collision. It passes all eight report draws in this ablation. Restoring the two sequences gives the six failures per sequence above on every draw. The eight draws do not establish a general cache miss rate; they are the specified deterministic controls.

## Generator replay

I wrote a dependency-free Rust replay under `~/.cache/rb167-1213/`. It implements the report's xorshift steps, inclusive modulo draw, rejection loops, field order, and the binary64 anchor-bound calculation in the stated operation order. For every attempt, it prints the generated words before stating replay status. It compares the 46 seed-derived integer fields through the origin with the report records. The two S2 maximizer coordinates are computed witnesses, not generator words, so they are outside that comparison. All eight admitted attempts match. Attempt 4's printed generator words are also reproduced; the report labels it discarded by reference admission.

The origin calculation uses round-to-nearest binary64, `PI / 180.0`, the specified construction of P1, P2 and P3, component bounds, multiplication by `100.0`, and inclusive integer sampling. The resulting origin integers match the report on all eight admitted attempts: (6780,12739), (9383,5933), (9879,4345), (10893,13450), (2346,2551), (16923,7535), (11868,6155), and (14020,5820). The seed is `0x12130b10`; no candidate or catalogue condition is used by this replay. This agrees with the Round 8 admission statement and the independent classification in `AX1-admission-audit.md:23`: the old rounding-grid admission clause is absent, while geometry and reference transitions remain.

Probe source SHA-256: `39d5c08b3436495b7e424cad24b78b0ed0215846041b24940305e5756863cf4f` (`~/.cache/rb167-1213/src/main.rs`). The source has no code comments.

Command, run from `~/.cache/rb167-1213/`:

```text
TMPDIR="$PWD/tmp" CARGO_TARGET_DIR="$PWD/target" cargo run --offline -j 3
```

Output:

```text
attempt 1: fields=46 generated=1 38689 48679 37412 31006 3620 -431 1659 1162 1 913 1067 4 3 2 0 1 0 4 2 3 0 1 2 0 4 1 3 7093 4318 12349 3280 5764 5698 -253 6215 3588 15239 15992 14783 51 -78 173 24 6780 12739 replay=MATCH
attempt 2: fields=46 generated=2 35715 57305 48521 32170 3236 -281 2273 848 1 1134 1082 3 3 2 4 1 3 1 0 3 2 4 4 2 1 0 3 5961 7040 12643 4017 5896 6512 270 5679 3496 15108 16000 14834 70 49 64 -71 9383 5933 replay=MATCH
attempt 3: fields=46 generated=3 51291 55778 41069 54104 3494 -264 2266 1163 1 895 1064 0 3 3 1 2 3 1 3 4 0 2 3 4 1 0 2 5493 6980 12934 4249 6096 6955 -427 5947 4590 14356 14908 14815 116 -104 -102 -53 9879 4345 replay=MATCH
attempt 4: fields=46 generated=4 44671 39515 56929 57615 3860 -425 2072 981 1 1108 1080 1 3 2 2 2 3 3 1 4 2 0 3 0 2 1 4 7348 5678 11249 4434 5268 5692 160 5636 4671 14546 14248 15235 -10 -188 91 101 11260 14697 replay=discard
attempt 5: fields=46 generated=5 30128 30859 32997 39882 3400 -570 1583 727 0 1099 922 3 2 0 1 1 0 3 0 4 1 2 0 2 4 1 3 4223 5368 12437 3050 5684 5702 -328 5335 3856 14517 15583 15224 110 -138 22 -151 10893 13450 replay=MATCH
attempt 6: fields=46 generated=6 51021 44064 41584 31797 3683 -732 2221 1603 0 1079 1116 3 3 0 4 3 1 1 2 0 3 4 4 0 2 1 3 5364 7995 11319 3136 5222 6986 -68 6101 4214 15105 14711 14922 -151 -108 -136 71 2346 2551 replay=MATCH
attempt 7: fields=46 generated=7 46938 56756 59803 32138 3703 -327 2158 1907 1 1081 1120 4 3 0 3 3 1 0 2 3 1 4 2 3 1 0 4 5041 7428 12371 4003 5619 5609 412 6383 4494 15524 15582 14072 -104 93 -44 -113 16923 7535 replay=MATCH
attempt 8: fields=46 generated=8 56786 34162 37550 38105 3102 -328 1861 1435 0 919 881 0 2 2 1 1 0 2 3 1 4 0 0 2 4 1 3 6165 5369 12870 3754 6352 5921 413 6137 4467 15379 15086 14839 -51 143 153 -83 11868 6155 replay=MATCH
attempt 9: fields=46 generated=9 33330 45458 53555 39654 3521 -484 2495 1669 1 1111 851 0 0 1 2 3 1 0 4 3 2 1 4 3 2 1 0 5164 6793 11103 3933 6119 5949 39 6298 3192 15672 15808 14845 49 -57 177 -54 14020 5820 replay=MATCH
accepted recorded attempts: [1, 2, 3, 5, 6, 7, 8, 9]
target sequence length=13 distinct directed pairs=12
substitution at z=(40,150) pt, d=3.7 pt: D−d at (165,150) = +1.3 pt for S4-only (empty), −3.7 pt for S5-only (filled); centre=(150,150) is −3.7 pt filled in both
reduced bounds at z=(40,308) pt: both inputs min=(26.71302193,25) max=(180,308) pt; the moved S3 centre supplies max y
count-cache fault model: each S5 replacement uses the S4 count-4 entry and returns the small disk; the ring probe expects filled, so delete and Redo each fail
count cache with both sequences: 384 wrong deliveries across four sinks and eight draws (96 per sink; 12 per sink and draw; six per sequence)
count-cache ablation: 8/8 draws pass; 0 wrong deliveries across the eight per-file deletion checks. Restoring the sequences fails each draw
delivery count per sink and draw: 2 sequences × 13 targets × 4 history deliveries (delete, Undo, Redo, Undo) = 104
```

## X67 and X70 items relevant to this recomputation

Round 8 redraws when the final walk class is the two-valued fill toggle, matching X67(12); the report also includes its reverse-order return pass. For X67(13), the row names the signed coordinate endpoints `x=−52,552 pt` and `y=−52,308 pt`, tests those endpoint samples, and states when the reference must be transformed for a writer that floors or clamps. The report and row do not establish that an actual runner admits these inputs after storage; that is part of the unrun runner path. The report names the SVG formatter and reader conversion separately, but I did not re-run those endpoint or conversion models. X67(10), the two-point capture and delivered-byte check, and X67(11), binding reader-consumed file fields on the closed file, also depend on the runner and actual artifact. The report explicitly says no runner, native file, SVG writer, or reimport ran, so these remain limits of this recomputation. The row's current admission is based on geometry and reference transitions; I found no remaining catalogue- or rounding-mutant condition in admission, consistent with amended X70(7).

## Limits

I did not independently regenerate the S2 maximizer, rerun geometric admission, or recompute the prior fixed history, SVG writer and reader, or conversion plate models. I did not run an app, guest, host cache, runner, file writer, reader, or live sink. The ablation is the count-key state model specified by the report, not a run against VectorCraft. These are unchecked areas, not mismatches in the figures above.

Verdict VC010: accept 8fa5e4b8dfb67f56
