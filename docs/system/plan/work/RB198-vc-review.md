# RB198 · VectorCraft VC010 round 9 recomputation

Date: 2026-12-13, 22:53–22:58 UTC (`date -u`). Role: bounded recomputation. Writer evidence read: only the committed `P10-vectorcraft-gates/report.md`, sections "Round 9" and "Round 8". No writer scratch directory was read. Nothing was committed.

## 1. Hash and what changed

- `tools/xtask/target/debug/xtask joins docs --hash vectorcraft VC010 docs/system/plan/work/P10-vectorcraft-gates` prints `0618a8287af04f19`. This matches the round 9 report and the manifest. (measured)
- Against the installed `docs/system/plan/joins/vectorcraft.tsv`, `diff` shows only line 11 (VC010) changed. (measured)
- The candidate TSV has SHA-256 `c15326a2…b99e`, as the report says. Round 8's TSV from commit `100a987` has SHA-256 `48092d21…0dc8`, as the report says. Lines 1–10 and 12–101 are byte-identical between them. (measured)
- On VC010, only columns 9 and 10 differ. Column 10 goes from 410 to 443 pieces when split at `. `. (measured, matches)
- **Nit (wording, not a figure the row depends on).** The report says "37 new pieces and 4 changed ones". An ordered diff gives 33 inserted pieces and 3 replaced ones (old pieces 135, 314 and 328, which are the writer-tie credit, the "cleared count 2" check and the per-coordinate credit). The s31 change is not an edit of s31. A new piece is inserted after it ("The six also run with 4.8177 and 4.818359375 pt on one live placement in the offset substitution block"). That makes 36 strings that are new, not 37, and 3 changed, not 4. The net count (443 − 410 = 33) and the row content are right. Only the report's tally is off.
- Column 9 adds the uncredited clause: "scale or offset cache keys or dirty checks whose cells are not intervals or are narrower than 0.002 in factor or 0.007 pt in offset except where they merge two values of the scale or offset substitution block". This matches the report. (measured)

## 2. Recomputed figures

Probe: dependency-free Rust, `~/.cache/rb198-1213/probe/src/main.rs`, SHA-256 `ee11798a0c3e19d770e4f03244e32a0aa7917df0d6eb81095c112fb25458de35`. It has no code comments. It was built and run with `TMPDIR=~/.cache/rb198-1213/tmp CARGO_TARGET_DIR=~/.cache/rb198-1213/probe/target cargo build --offline -j 3`. Output is in `~/.cache/rb198-1213/probe.log`, SHA-256 `f481e879ea948fe9855c32e5afe862d9e444d6515c409236eaa27ea75d7d7798`. The recorded table copied from the report is `recorded.txt`, SHA-256 `5c0eb8e6…f1cc0`. Arithmetic is exact: i128 integers in units of 1e-6 for scale and 1e-9 pt for offset.

### Scale block (Finding 1)

| Figure | Report | Recomputed |
|---|---|---|
| z_s for 1.100, 1.101, 1.102 | (38,162.5), (37.98,162.625), (37.96,162.75) pt | same |
| Misplacement per 0.001 of factor | 0.12659 pt | 0.12659 pt |
| Raw y endpoint error per step | 0.125 pt (eps 0.001) | 0.125 pt |
| Stale ordered pairs where y witnesses ±3.6u / ±3.8u flip | 6 of 6 | 6 of 6 (2 of the 4 y witnesses flip in each) |
| Scaled S4 at s=1.1 | centre (159,162.5) pt, r 22 pt | same; 121 pt from z_s, so S3 stays isolated |
| scaled-or-not, direction, nearest 0.1, floor 0.1 | 4/4/4 | 4/4/4 each |
| ceil 0.1, 0.05, 0.02, 0.01, 0.005 | 2/2/2 | 2/2/2 each |
| nearest or floor 0.05, 0.02, 0.01, 0.005 | 4/4/4 | 4/4/4 each |
| nearest / floor / ceil 0.04 | 4/4/4 each | 4/4/4 each |
| nearest, floor, ceil 0.002 | 2/2/2 | 2/2/2 (half-up or half-even ties) |
| exact | 0/0/0 | 0/0/0 |
| Recorded draws with s, s′ in one cell | nearest 0.1: 2,6,7,8; nearest 0.05: 6,7,8; floor 0.04: 8; ceil 0.04: 7,8; others none | same |

The cache model delivers the baseline, then for each value: edit, Undo, Redo, Undo. A hit keeps the stored result and refreshes LRU order. Retention is unbounded, LRU 2 or LRU 3.

**Proof that every interval key ≥ 0.002 fails.** The argument is correct. 1.100 to 1.102 spans exactly 0.002. Cells at least that wide can hold at most one boundary strictly inside the span. A boundary at 1.101 itself still leaves 1.101 and 1.102 together under floor, or 1.100 and 1.101 under ceiling. So two consecutive factors share a cell, and LRU 2 is enough to keep the stale entry. (paper, confirmed by sweep)

**Sweep.** I used floor cells with phase k·w/97, k = 0…96. This reproduces the report's figures exactly. Widths 0.00200 to 0.20000 in 0.00005 steps give 0 misses out of 384,217. Widths 0.00100 to 0.00195 miss 799 of 1,940. Ceiling gives the same. Half-up nearest misses 797 of 1,940. (measured)

**Binary floating keys.** I also checked the binary values. In f64, 1.1/0.002, 1.101/0.002 and 1.102/0.002 are 550.0, 550.5 and 551.0. In f32 they are 550.0, 550.49994 and 551.0. Floor keys still merge 1.100 with 1.101, so binary rounding does not rescue the zero-phase 0.002 key. (measured)

### Offset block (Finding 2)

| Figure | Report | Recomputed |
|---|---|---|
| Gaps across 4.49…4.51 pt | ≥ 0.0021875 pt, span 0.02 pt | 0.0021875, 0.0078125, 0.0078125, 0.0021875 pt; span 0.02 pt |
| 4.8177 vs 4.818359375 pt | 0.000659 pt, inside eps | 0.000659375 pt |
| nearest 0.10 | 8/8/8 | 8/8/8 |
| floor or ceil 0.10 | 6/6/6 | 6/6/6 |
| nearest 0.05 | 8/8/8 | 8/8/8 |
| floor or ceil 0.05, 0.02 | 6/6/6 | 6/6/6 |
| nearest 0.02 | 4/4/4 | 4/4/4 with ties to even, **6/6/6 with ties half up** |
| nearest, floor, ceil 0.01; nearest 0.005 | 4/4/4 | 4/4/4 |
| floor or ceil 0.005 | 2/2/2 | 2/2/2 |
| any 0.002 or 0.001 key, exact | 0/0/0 | 0/0/0 |
| Recorded draw pairs in one cell | nearest 0.10: draw 8 3.7550/3.8105; floor or ceil 0.10: draw 5 3.0128/3.0859; others none | same |
| Smallest recorded tick gap | ≥ 0.05 pt | 0.0555 pt |
| Smallest recorded \|s−s′\| | ≥ 0.02 | 0.037 |

**Nit.** The report does not say how its "nearest" key breaks ties. 4.49 and 4.51 pt are ties on a 0.02 grid. Under half-up, nearest 0.02 gives 6 wrong deliveries, not 4. The key fails either way, so the row is not affected.

**Proof that every interval key ≥ 0.007 pt fails.** The argument is correct. Separating the five values needs four boundaries inside a span of 0.02 pt. That needs a width of at most 0.02/3 ≈ 0.00667 pt. (paper)

**Sweep.** Floor cells, phase k·w/97. Widths 0.00700 to 0.20000 pt give 0 misses out of 374,517. Widths 0.00200 to 0.00695 pt miss 3,350 of 9,700, and the largest missed width is 0.0066 pt. This matches the report exactly. With ceiling the miss count is 3,348, and with half-up nearest it is 3,351, with the largest missed width 0.00665 pt. All are still below 0.007. (measured)

**Hard counterexample.** The (scale nearest 0.01, offset nearest 0.01 pt) key gives 4 wrong deliveries in each block. This matches the report. (measured)

### Writer plates through path d (Finding 3)

The plate is built from round 7's replay rule, as restated in round 8 (report.md:235). X is t, t−δ, t+δ for odd j from 129 to 10,047. Y is the same with j stopping at 6,143. Vertex n is (X[n], Y[n mod 9024]).

| Figure | Report | Recomputed |
|---|---|---|
| X ties, Y ties, X entries, Y entries | 4,960 / 3,008 / 14,880 / 9,024 | same |
| Tokens per split plate | 29,760 | 29,760 |
| First contour start | `M8.062 8.062 L8.062 8.062 L8.063 8.063 L8.188 8.188` | same |
| Second contour start (vertex 7440) | `M318.062 318.062` | same |
| X ties in mutant range (<64 or ≥256 SVG) | 3,424 | 3,424 |
| Y tie occurrences in that range | 1,920 | 1,920 |
| Mutant differs per split plate | 2,672 | 2,672; transpose has the same multiset; total 5,344 |
| First difference | 8.0625 → 8.063 instead of 8.062 | j=129: half-even gives 8.062 |
| 4.8125 pt cardinals | in [64,256) after +64 | 68.8125 SVG, outside the mutant's range |

The source line citations for `basic_shape` and `path_d` (output.rs:462, 406–445) were not re-read at the pin. (limit)

### Two draws end to end (all nine attempts replayed)

The replay follows the round 8 generator section (report.md:259–270). It starts at seed `0x12130b10` and uses xorshift 13/7/17. I(a,b) = a + next() mod (b−a+1). It applies the stated rejection loops and field order. The origin uses binary64 anchor bounds: five S1 vertices, P0+(0,−15), P0, P3, z, and eight circle anchors, then multiplication by 100.0 and ceil/floor. The walk shuffle restarts from [0,1,2,3,4] when the last code is 1.

The generator words are printed for every attempt before the comparison, and all appear in `probe.log`. All 46 integer fields through the origin match the recorded table for attempts 1, 2, 3, 5, 6, 7, 8 and 9. Attempt 4 produces `4 44671 39515 56929 57615 … 11260 14697`, which is RB167's printed attempt 4, and the report discards it. The two draws asked for in full are attempts 1 and 9. Attempt 1 ends at origin (6780,12739). Attempt 9 ends at origin (14020,5820). Both match. (measured)

I did not recompute the S2 maximizer witnesses or the geometric admission checks in step 9 and 10. (limit)

### Three RB167 figures the writer says are unchanged

| Figure | RB167 | Recomputed |
|---|---|---|
| Target sequence S4,S5,S2,S3,S2,S4,S2,S5,S3,S4,S3,S5,S4 | 13 targets, 12 distinct ordered pairs | 13, 12 (all 12 of 4×3) |
| D−d at (165,150) pt, d=3.7 pt | +1.3 pt with S4 deleted, −3.7 pt with S5 deleted | +1.3 / −3.7 pt |
| Deliveries per sink and draw | 2 × 13 × 4 = 104 | 104 |
| Eight admitted origins | as listed | match (above) |

## 3. Findings

- No figure I checked fails to reproduce. No draw is unreplayable.
- Two nits, neither affecting the row:
  1. Report tally: 36 strings are new (33 inserted, 3 changed), not 37 new with 4 changed.
  2. The tie rule for "nearest" keys is unstated. Nearest 0.02 pt gives 6, not 4, under half-up. It still fails.
- Feasibility: both blocks use fixed values on the fixed F0 geometry. The scaled S3 disk stays isolated: scaled S4 is 121 pt away with radius 22 pt. I checked S4 only. The writer's hand check of S1 and S2 is not recomputed here.

## 4. Limits

- Paper model only. No app, guest, real cache, runner, writer or importer ran.
- I did not do the following:
  - re-run the reference admission (step 9–10) or the S2 maximizers;
  - recompute walk-order catches for the recorded draws (cited from RB166);
  - re-read the pinned source lines (`output.rs`, `edit.rs`, `effect.rs`);
  - check the X67/X70/X71 obligations. That is RB197's correctness review.
- The cache model covers only single-scalar keys with unbounded, LRU 2 or LRU 3 retention, as the report states.
- Sweep phases follow my reading of "97 phases" as k·w/97. That reading reproduces the report's counts exactly.

Verdict VC010: accept 0618a8287af04f19
