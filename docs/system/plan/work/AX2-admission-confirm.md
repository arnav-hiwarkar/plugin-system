# AX2 · second reading of AX1's class-c admission calls

Reviewer: AX2 (Claude Opus 5.5, medium). Written 2026-12-13 21:53 UTC (`date -u`). Workspace HEAD `d4bb363`.

## Method

I read column 10 of each row myself before I opened [AX1](AX1-admission-audit.md). I split each cell at `. ` and `; `
and cite sentences as `s<n>` in that split. I used the classes AX1 uses. **a**: input legality or feasibility. **b**: a
margin between reference outputs on legal inputs or states. **c**: admission depends on a fault, a rounding or
precision variant, or a property chosen to expose a wrong implementation. Amended X70(7) bars class c. I also marked
**fixed** for a predicate that checks only fixed inputs. It selects no draw, so X70(7)'s ban does not reach it. X70(7)
in fact asks the fixed witnesses to kill the catalogue.

**Line between b and c (my test).** Take the second term of the comparison. It is **b** when the term is the
reference's own output at a state the executed schedule visits, such as the predecessor state, a scheduled value or
the other branch. The term may be carried onto the new grid by the least mapping needed to compare at all. This is
the edge's null outcome, which RULES' trace requires every row to name. It is **c** when the term is the reference on
a state no correct schedule visits, built by applying a fault: rounding, quantizing, zeroing, a stale intermediate
inside a recomputed pipeline, or a rank flip. Two questions then measure the harm. (i) Would a correct host's pass
probability change if the clause were removed? (ii) Would an uncatalogued fault's catch probability change? Both
terms come from the reference, so (i) is no for every clause below except the FG062 tie guard. (ii) is yes exactly
when the clause rejects some legal draws.

Hashes: `xtask joins docs --hash <study> <row> <dir>` at the time of writing. MN112 `ce17b55c2be46448` and TG174
`68afe32bc9dc5a7c` (installed joins), FG062 `7eb75f73025b59f9`, PD034 `f1642bc79376635d`. LC082 now hashes to
`ebd51142848ff21c` because round 7 has landed (c852e98). The nine LC082 admission sentences quoted below have the same
bytes at round 6 (`275c8e3`) and round 7 (md5 of each sentence, measured). SO121 round 2 comes from
`git show d4bb363~1:…/P20-solidcraft-gates/solidcraft.tsv`.

## Sentence table

| Row | Quote (col 10) | AX1 | AX2 | Reason |
|---|---|---|---|---|
| TG174 r4 | s152 "admit only if near-chart edge repeat, reflection or unchanged padding differs from the far-chart oracle beyond twice tolerance in that block row" | b | **fixed** (c-shaped) · disagree with the reason | Edge repeat, reflection and unchanged padding are wrong padding rules, not states any schedule visits, so the predicate is c-shaped. s153 says the asymmetric control rows (fixed tuples, s115–117) and the fixed y=100 pair serve the block rows. If those fixed rows alone meet it, it is a fixed-witness kill check, which X70(7) permits. The lit active row is drawn (y in 40..55, s177), so if that row were ever needed, the clause would condition the draw. Unverified: I did not compute the margins of the fixed rows. |
| TG174 r4 | s191 "Admit each draw only if every one of its 6*2^6=384 directed binary one-edit transitions … changes some reference sample by more than twice the tolerance in each of the five compared output domains" | b | b · agree | Both terms are reference states the walk visits. |
| TG174 r4 | s193 "Also admit only if rounding each float class alone to binary16, 0.01 and 0.005 produces a change greater than two stored codes in RGB or Height somewhere in the binary cube" | c | **c** · agree | Rounded classes are fault states. Test (ii) is yes: RB105 measured 23.9% rejection over 200,000 attempts (AR2:53, not re-run by me). s196 "Draw admission is reference-only." contradicts s193. Round 5 (P15e) removes it. |
| TG174 r4 | s190 "redraw the order until its last class admits a third value"; s250/s253 history admission "Redraw only for a missing reference discriminator" | a | a / b · agree | Legality of the order; margins between visited states. |
| MN112 | s83 "Change only size, 64 to 128 px and back … => admit only if every destination pixel on N and D separately differs by more than 2e-5 from every old-size resample defined below, including all four downscale phases at the origin" | c ("selects draws") | **fixed**, b · disagree | This is the fixed case `[MC-R1, resolution]` (s81–82: T(16u)², constant 0.5, weights 0.25/0.75, h 0.5, q 0.75). No value in it is drawn, so it selects no draw. Its second term is the reference's own old-size output, a state the case visits, mapped to the new grid. See the MN112 section. |
| MN112 | s141 "A joint draw is admitted only if … every reachable one-edit transition … changes the reference output plane D_ref by more than 2e-5 at some sample, for classes 1 to 7 also changes N_ref …" | b | b · agree | Visited states. |
| MN112 | s141 tail "and for class 7 in each direction leaves every resample of the old reference listed here more than 2e-5 from the new reference on N and on D" | c | **b** · disagree | This is the class-7 form of "the edit changes the reference". Planes of different sizes cannot be compared without a mapping. s145 confirms it: "with class 7 judged by the resample rule". Test (ii): recorded minimum resample gaps run from 3.31e-4 (draw 6) to 5.12e-3. That is 16.5 to 256 times the 2e-5 threshold (P12 report lines 89–152, report figures, not recomputed). When round 3 tightened the convention (all four downscale phases), the same eight seeds and candidate counts survived (report:217). So on the eight recorded search runs no candidate failed only this clause (measured by P12). |
| MN112 | s132 draw rule "each of g, h, o, q, wA and wB at least 0.0005 from every multiple of 0.005 and not exact in binary16" (inherited by walk and third values, s133–134) | not classed | **c** · AX1 missed it | This is the same carve-out AX1 classes c in AE029 and PR071. Grid distance and binary16 exactness are properties chosen to expose rounding guests. s151 redraws for "input" requirements, so it conditions the draw. Test (ii) is yes. Each band removes 0.001/0.005 = 20% of a value's range. For the six base values 0.8⁶ = 26.2% of the box remains. The eight walk and third values bring it to 0.8¹⁴ ≈ 4.4% (arithmetic, edge effects ignored). The binary16 exclusion has near-zero measure for continuous f32. |
| MN112 | s146 phase witnesses "admitted only if it changes N_ref and D_ref by more than 2e-5 in every column of the lit row"; s150 reserved cells below −2e-5 and above 1+2e-5; s135 order redraw; s151 "Redraw the whole tuple only for the stated input, order, transition, endpoint or geometry requirements" | b, a/b | b, a, a, a/b · agree | The phase edits are executed steps. The reserved cells are fixed endpoint witnesses (X70(2)). s151 inherits s132's c. |
| LC082 r6 | s139 "Admit only if … the stored R at the two endpoint blocks exceeds 1+0.00002 and falls below −0.00002 … and the matching pair about the base gives positive and negative magnitudes strictly between 0.00001 and 0.00002" | b | a / b · agree | Endpoint and signed near-zero coverage of reference values. |
| LC082 r6 | s140 "require in each channel a level where binary16 nearest-even rounding of P, of base minus P or of R, one at a time, each changes the returned channel by more than 0.00002" | c | **c** · agree | Binary16 variants are fault states. Its rejection rate was not measured (unverified). |
| LC082 r6 | s144 "Admit only if clearing either fixed input to zero and sending either drawn input to its nearest 1/64 multiple would each alter R by more than 0.00002 in every channel" | c | **c** · agree | Zeroing and 1/64 quantization are fault states. The zero input is legal, but no step of the schedule zeroes it. s147–152 (band counts) are **a**. |
| LC082 r6 | s179 "admit only if the sampled f32 plane has a channel value below −0.00002 and above 1.00002 in each RGB channel" | (b/a) | a · agree | Endpoint coverage (X70(2)). The fixed side marks (1.75, −0.75, 1.75; s1) supply it, so it should never bind (hypothesis). |
| LC082 r6 | s263–268 transition admission, "Redraw the entire candidate input set on any admission miss. Never redraw for a candidate implementation failure."; s286 "Admit only if the active C changes above 0.00002 both ways"; s390 Clear levels "substitute each other scheduled value" | b | b · agree | Scheduled or visited states only. s392 says "These are reference comparisons". |
| LC082 r6 | s310 "Admit the out-and-back only if C separates the crops in every output row by more than 0.00002" | b | b · agree | The old crop's output is the null outcome. |
| LC082 r6 | s310 "and if the incorrectly selected Thumb under the tight crop also differs from the correct tight C by more than 0.00002 somewhere on that grid" | c | **c** · agree | Hard counterexample checked. Thumb is a legal tier, and the reference can evaluate on it. But (tight crop, Thumb) is a state the correct schedule never visits. It is a stale intermediate inside a recomputed pipeline, a partial-update fault, and the row names it "incorrectly selected". The plain null (old full-crop C) is already covered by the first half. F0's body is drawn from salts (s69), so this conditions the draw. Rejection rate not measured. |
| FG062 r5 | (1)–(4), (9): transitions, fixed witnesses and returns change B by more than 2e-3 and at least 0.5 units; G at least 24 wide; I1 radius factor below −0.05; small steps stay in range | a/b | a / b · agree | Visited states; endpoint coverage; legality. |
| FG062 r5 | (5) "each randomness lies at least 1e-5 from binary16 and 0.001 from the 0.01 grid, and replacing a baseline randomness by its binary16 or 0.01-grid value changes B by more than 2e-3 units" | c | **c** · agree | Domain carve-out plus a fault-state margin. |
| FG062 r5 | (6) "some has a thousandths fraction in [0.6,0.9] and none lies within 1e-6 units of a rounding tie" | c | **split** · partial disagree | "Some in [0.6,0.9]" is **c**: it is chosen so truncation and rounding differ. "None within 1e-6 of a tie" is **a**. Test (i) is yes: near a tie, a correct host with legitimately different float order could print the other neighbour and fail. So the clause protects the positive control. It does not expose a fault. |
| FG062 r5 | (7) "some anchor coordinate lies 0.0025 to 0.005 from the 0.01 grid"; (8) "num(c) + num(t) unequal to num(c + t)"; "Otherwise every choice is redrawn" | c | **c** · agree | 0.01 snapping and round-before-add are fault states. The redraw inherits c. |
| PD034 r3 | "every box fits its displayed crop, 5.39·s+6 is at most w (one Helvetica line, no wrap)" | a | a · agree | Legality and no wrapping. |
| PD034 r3 | "x0 differs from y0" | a | a or c · negligible | It probably targets an x/y swap (hypothesis: no report reason read). The draws are k/10000 with k not divisible by 10, about 450,000 values on [10,60], so P(x0=y0) ≈ 2.2e-6 per page. Test (ii) is effectively no. |
| PD034 r3 | "every /Rect coordinate's shortest decimal has at least four fractional digits and changes when narrowed to binary32, and every one of the ten layout operands … gives a different string at two decimals than at three" | c | **c** · agree | Binary32 narrowing and two-decimal formatting are fault states. "Admission reads only the reference output, never a wrong implementation." does not cure this: the reference output is compared with a faulted copy of itself. Rejection rate not measured. |
| SO121 r2 | "initial 2H>r+1" | c | **c** · agree | It compares no outputs. It requires an internal ranking (side area above cap area, report:616,623 at `d4bb363~1`) that only an index-by-area host reads. Test (ii) is yes: it removes 18% of the grid, and RB123 F1 measured `G_squat`'s pass probability over eight draws as 1. Its own "No catalogue filtering" is contradicted. |
| SO121 r2 | "flip 2H<r−1 and far H above cross H by more than 2r+0.5" | not classed | c-shaped, non-binding | Same purpose (ranking inversion), but RB123:50 says flip and far are built to satisfy it, so it never fires (RB123, not rechecked). |
| SO121 r2 | pairwise gaps 0.5 mm, distinct walked values, H in [1.5,130] mm, r ≤ 60 mm, max(\|Δr\|,\|ΔH\|) > 0.02 mm on listed edges | a/b | a / b · agree | Legality, plus margins between visited states. |

Counts over the six rows. AX1's class-c sentences confirmed as c: 10 (TG174 s193; LC082 s140, s144, Thumb; FG062
(5), (7), (8); PD034 /Rect and two-vs-three decimals; SO121 2H>r+1). Downgraded: 2 (MN112 s83 to fixed/b; MN112 class-7
resample to b). Split: 1 (FG062 (6)). New c that AX1 missed: 1 (MN112 s132 grid carve-out). Disagreement on reason
only: 1 (TG174 s152, fixed rather than b).

## MN112

**Decision-changing observation: the resample clause is (b), not (c).**

- **What it compares.** Both terms come from the reference. One is the new-size plane. The other is the
  reference's own old-size plane, which the walk visits just before the size edit. It is carried to the new grid by
  pixel-centre nearest, bilinear or box resampling at factor 2, with all four downscale phases. The report says the
  convention is "a model used only for admission, never a host operation" (P12 report:272). For a size edit, the
  edit's null outcome *is* the old plane. The only way to compare it with a plane of another size is through such a
  mapping. The row enumerates the plausible mappings rather than picking one, which follows X70's
  close-by-enumeration rule. This matches the hard counterexample exactly: two reference outputs, the second
  resembling a stale cache.
- **Why the LC082 Thumb clause differs.** The Thumb term evaluates the pipeline on a mixed state (new crop, old
  tier), which no schedule visits. MN112 never builds such a state.
- **Test result.** (i) A correct host's pass probability does not change, because both terms are reference-only.
  (ii) An uncatalogued fault's catch probability changes only if the clause rejects legal draws. On all eight recorded
  draws the margin is at least 16.5 times the threshold (min 3.31e-4, draw 6). Tightening the convention in round 3
  changed no seed or candidate count (P12 report:217). A binding draw would need a new-size plane within 2e-5 of an
  old-size resample everywhere, which kinked generators with aA in [1.5,6.5] at 64 px do not give (hypothesis; no
  exhaustive search). s83 is a fixed case and selects no draw.
- **Separate finding: the draw rule has a class-c clause.** MN112's draw rule s132 has the grid and binary16
  carve-out ("at least 0.0005 from every multiple of 0.005 and not exact in binary16") that AX1 classed c in AE029
  and PR071, and AX1 did not flag it here. It conditions the draw on properties chosen to expose rounding guests. It
  keeps about 26% of the six-value base box and about 4.4% once the walk and third values are included
  (arithmetic). The bands it removes are 0.001 wide. Weight bands that narrow (below the 1/64 per-weight gap) are
  declared uncredited (s79–80), and I found no fault that escapes outside the declared residuals. The carve-out is also
  redundant: the fixed G2 base control (s156–158) already requires binary16, 0.01-grid and 0.005-grid guests to miss
  N_ref by more than 2e-5.

**Recommendation.**

- **Breach.** Mark installed MN112 (`ce17b55c2be46448`) as **breaching the letter of X70(7) in its draw rule only**
  (s132). The resample clause and the fixed resolution case are compliant and should stay as written.
- **Fix.** Delete "each of g, h, o, q, wA and wB at least 0.0005 from every multiple of 0.005 and not exact in
  binary16" from s132, together with its "by their base rules" inheritance for the walk and third values (keep the
  0.1 and 0.05 separations). Keep s158's fixed G2 rounding control as the kill for those guests. Regenerate the eight
  admitted records. Seek a correctness review and a recomputation review of the new hash before crediting X70
  compliance.
- **Severity.** No escaping wrong implementation is known, so this is a ruling of the same kind as AE029 and PR071.
  Apply the same decision to all three installed rows. Optional wording at the same revision: in s83, write "require
  of these fixed inputs" instead of "admit only if", and call the class-7 clause the size edit's null margin. That
  stops future audits from reading them as draw filters.

## Limits

- This is a text audit. I generated no draws, ran no probe or host, and measured no rejection rates except where I
  cite the source: RB105's 23.9%, RB123's 18%, and the P12 margins and seed stability.
- I did not check whether TG174's fixed rows alone meet s152 in both block rows.
- The MN112 carve-out percentages are interval arithmetic with edge effects ignored.
- I did not read AE029 or PR071 again. Their parity with MN112 rests on AX1's quotes.
