# RB121 · GridCraft GC102 round 2 · correctness review

- **Reviewer:** RB121 (Claude Opus 5.5, high), independent of the writer P17b and of RB89, RB90 and RB122.
- **Date:** 13 December 2026, 21:37–21:57 UTC.
- **Candidate:** GC102 in `P17-gridcraft-gates/gridcraft.tsv`. `xtask joins docs --hash gridcraft GC102
  docs/system/plan/work/P17-gridcraft-gates` prints `365eef93375239b1` (run from plugins-home at 21:52 UTC).
- **Method:** I read RULES, AGENTS, X67, amended X70, X71 (LEDGER:629), RB89, RB90, the row and the pinned source
  (gridcraft `b47485df8184`, craft-libs `842aedc3b7fd`). I wrote findings G1 to G4 and the four brief items from the
  row and my own probe. Only then did I read the committed report's Round 2 section.
- **Probe:** `~/.cache/rb121-1213/src/main.rs`, dependency-free Rust with no comments, SHA-256
  `405e6b99a9c56a30d71ec186bec64236682c6d9d577bd24afe601befd3e75ffc`. Commands and outputs are under "Probe".

## Verdict in one paragraph

**Reject.** Round 2 closes RB89 F2, F6 and F7 and most of RB90. All the fixed-case figures I recomputed are
bit-exact (measured). My own generator reproduces the writer's eight bases and the walks I checked. But four wrong
hosts pass every case, held clause and null with probability about 1, and the row does not declare any of them
uncredited:

- **G1.** A spill compare whose tolerance is relative to the largest spill cell, at 1e−13. It escapes the F1
  closure: C7 and C9 change by 9.1e−13 of the largest cell, and a credited mirror of C7 changes by 4.6e−14.
- **G2.** A host that type-checks only the y range, or a T1 key without the x type tags. No case or draw ever puts
  text or a blank in x.
- **G3.** A host that, on leaving #VALUE!, shows the spill it held before the error. Every fit→#VALUE!→fit
  excursion in the row returns to bit-identical outputs. This breaks the R×T factorisation.
- **G4.** A T1 key that omits the binding's package or version. Only the function name ever varies.

The hard counterexample (a T1 key without the binding) is caught by C11 and C12, through the Recalc and Enabled
readouts after Undo.

## Findings

### G1 (important, escapes F1's closure): a spill-relative compare tolerance below 9.1e−13 passes

**The fault.** The host's T2 compare (`spills_as_before`, `crates/calc/src/recalc/pass_host.rs:204-214`, reached
from `crates/calc/src/recalc.rs:684`) treats the spill as unchanged when every cell moves by at most τ times the
largest spill cell's magnitude. Take τ = 1e−13. The skipped spill leaves E2 at its old bits and F2 stale.

**Why it passes (measured, `fixed.txt`, `held.txt`).**

- The smallest spill-relative change in any fixed case is 9.1369e−13 (C7, slope only, |a| = 500) and 9.1329e−13
  (C9). Both are above τ, so the host recomputes and is right.
- C8 moves only the anchor, by 2.1349e−9 of the largest cell, also above τ.
- In 40,000 held draws (seeds 0–19,999 and 9,000,001–9,020,000) the smallest change is 1.2885e−5 of the largest
  cell. No held step changes the slope alone: 0 slope-only steps in 640,362 walk steps.
- So the host passes eight draws with probability 1.

**Why it is wrong on credited inputs.** Witness W1 is C7 mirrored as y′ = 9500 − y. Least absolute deviation is
equivariant under that map, so a′ = 10000 and b′ = −b:

| | x | y | H2 | outputs (measured) |
|---|---|---|---|---|
| W1 s0 | 0,0,0,0,46757,46815,59 | 10000,10000,10000,10000,−480,−493,10000 | 46842 | a `40C3880000000000`, b −0.22413756229013837 `BFCCB08A25EBAFF4`, F2 −499.051692794661 `C07F30D3BBD2E820` |
| then | B2 and B3 10000 to 9999 in one transaction | | | kept |
| then | A8 59 to 57 | | | a same bits, b −0.2241375627469828 `BFCCB08A26E6D717`, F2 −499.0517141941673 `C07F30D3D2434B00` |

- Every input is inside the credited range: n 7, integer x in [0,46842], y in [−500,10000], H2 46842.
- The optimum is unique (exact oracle).
- The slope moves by 4.5684e−14 of the largest cell, below τ. The host leaves E2 and F2 stale, and F2 is off by
  2.14e−5.

**Why it is not declared.** The uncredited sentence covers "a spill or anchor compare whose per-cell relative
tolerance is below 2.0382e−9". This host is not a per-cell compare. On W1 it treats a per-cell change of
2.0382e−9 relative as no change, which the row's own null list says fails ("treats a per-cell change of 2.04e−9
relative or more … as no change"). RB89 F1 named this family explicitly ("τ relative to the largest spill cell").
Round 2 kills it only at 1e−9 (`TolSpillMax1e9`).

**MX1 class:** "Wrong arithmetic passes a tolerance".

**Fix (one sentence).** Add W1 as fixed case C7m, read five ways with the history script. Declare
spill-relative tolerances below 4.57e−14 uncredited, or prove a floor. My estimate of the floor is
1/(46842·10500·46842) ≈ 4.3e−14 (paper, unproved).

### G2 (important, never-issued trigger): no x cell ever holds text or a blank

**The fault.** Either of two hosts:

- **G2a.** An adapter that refuses non-numbers only in the first argument range (y). It coerces text in the second
  range (x) to its number and a blank to 0.
- **G2b.** A T1 key that hashes y's type tags but only x's values.

**Why it passes (measured, `fixed.txt`).**

- 0 of the 122 fixed-case states I encoded (C1, C2, C4 (a)–(k), C7–C13, history included) has a non-number x cell.
  C4 puts text and blanks only in B4 and B5. C13 puts them only in B4.
- The held walk draws only integers.
- So G2a gives the oracle's output in every state, and G2b can never meet an x type change. The pass probability
  is 1.

**Why it is wrong on credited inputs.** W2 is x 0,'1,2,3,4 (A3 the text '1) with y 1,3,7,7,9 and H2 5. The oracle
gives #VALUE!, but G2a gives 1, 2, 11. W3 has A3 blank instead. The oracle gives #VALUE!, but G2a gives 3, 1.5,
10.5.

**Why it is credited.** The closed list names "each of the 2n x and y cells with its type tag". The T axis does not
restrict type changes to y. The refusal column says "Text, blank or ragged ranges … give #VALUE!". The row also
claims that a host which "coerces text or blanks" fails. G2b is visible only to the X69 receipt (argument hash at
each T1 hit), which is uncredited.

**MX1 class:** "Key omits a dependency or substitutes a weaker identity". RB89 F4 asked for type transitions, and
round 2 added them for y only.

**Fix.** In C4 (f) and (i), also run the same transitions on A3: number to text, text to number, number to blank
and blank to number, with the history script.

### G3 (important, breaks the R×T factorisation): every #VALUE! excursion returns to identical outputs

**The fault.** A host that hides the spill when D2 turns into #VALUE!. On the next fit it shows the spill and F2 it
held before the error instead of the new result. The same happens when Undo or Redo leaves #VALUE!. One example is
a skip that compares only the footprint or the anchor on the way out of an error state. Another is an adapter side
table of hidden tails.

**Why it passes (measured, `excursion.txt`).**

- The modelled host fails 0 readouts over every fixed case, history included.
- The reason: every fit state in C4 (f)–(k) reads 1, 2, 11, and every fit state in C13 reads 34/37, 1/37,
  1.0540540540540542. So the fit after each excursion is bit-identical to the fit before it.
- Held draws reach #VALUE! only through the walk's refusing fallback. That fallback occurred in 3 of 320,078 walk
  steps, plus 3 return refusals in 20,000 draws (`held9-fresh.txt`).
- So at most about 6 in 20,000 draws contain an excursion, and the eight-draw pass probability is at least 0.997.

**Why it is wrong on credited inputs.** Both witnesses start from x 0..4, y 1,3,40,7,9, which gives 1, 2, 11. Then
B4 becomes the text '40, giving #VALUE!.

- **W4.** Then y becomes 40,4,7,10,13 in one transaction. The correct result is 1, 3, 16. The host shows 1, 2, 11
  (E2 and F2 stale). It fails at the forward step and again at Redo.
- **W5.** Then y becomes 3,5,43,9,11. The correct result is 3, 2, 13. The host shows 1, 2, 11.

**Why the factorisation does not cover it.** The row factorises R×T because "a type change always moves the spill
into or out of #VALUE!, where R and M are undefined". That is true per step. But the host carries state across the
excursion, and the net change in R from the last fit to the next fit is defined. The row tests only "neither"
(identical fits). So this is a two-axis fault (T with R across the excursion), not a three-axis one. X71 credits it
only through a full product or a checkable invariant, and the row gives neither. RB89 F3's suggested fix returned
to the same values, and round 2 copied that pattern.

**MX1 class:** "Only part of a changed region is refreshed, or one direction is skipped".

**Fix.** Add W4 and W5 (b only and a only across the excursion). Make one of C4 (h) or (k) return to a different
fit, so that Undo, Redo, Undo 2 and Redo 2 cross an excursion whose two ends differ.

### G4 (medium, F5 partly open): the binding's package and version never vary

**The fault.** A T1 key built from (package, function) or from (function) alone, without the version. After a
version change it returns the older version's result.

**Why it passes.** The row binds "two frozen entries of one package by package, function and version". Only the
function name ever differs, so this key gives the right output in every state, and the pass probability is 1. Only
the X69 receipt clause, "binds SHA-256 of … the binding ID", sees the omission, and it is uncredited until X69.

**Why it is in scope.** The closed list of cached inputs names "the binding" without restriction. Package and
version are not among the held inputs the row lists (H2, formats, anchor, orientation, calc mode, precision).

**Runner observable:** X69's recomputed argument hash at each T1 hit. I am not asking for more row text there.

**Fix (wording).** Add "package and version are held at the single frozen package and version; only the function
is credited for cache coverage" to the held list.

### G5 (low, X71 wording): R×B, M×B and C×B rest on an adapter requirement, not a checkable invariant

- **What is true at the pin.** The cited lines hold. `write_back` takes `results: HashMap<Key, Value>`
  (`recalc.rs:653-659`), and `spills_as_before` reads only cell values. Undo and Redo restore `e.wb` snapshots and
  call `calc.rebuild` (`edit.rs:195-240`).
- **What is not checkable.** T1 and the binding live in the table.function adapter, which is absent at the pin. So
  "the binding reaches only the guest call and the T1 key" cannot be read in source. The report itself calls it "a
  requirement on the adapter".
- **What runs under MEDREGX.** Only R = both, M = coarse and the single-cell and binding-edit triggers. A
  binding-conditioned shortcut (an adapter that skips write-back for its second entry when the result moved by less
  than 1e−6) breaks M×B and passes with probability 1. I judge such a host contrived.
- **Fix.** Restate the three pairs as an adapter requirement that the runner checks (`obs.route_trace@1`: the entry
  actually invoked per occurrence). Otherwise mark them uncredited.

### G6 (low, replay): the third value's "shuffled range" is ambiguous

The row says "the first value of its shuffled range". If a replayer reuses the class's walk shuffle, the third value
differs from the writer's in 8 of 8 printed draws. If it draws a fresh shuffle after the walk, all eight match:
45701, −139, 45737, −463, 342, −486, −103 and −154 (`third.txt`).

Because the held run replays from recorded values, this does not break replay of the recorded eight. It does leave
the generator specification non-deterministic.

**Fix.** Write "a fresh shuffle(...) of its range, drawn after the history commands".

### G7 (note): the third value often reproduces the restored state

- In 3,046 of 20,000 draws (15.2%), no value of the last class gives a fit that differs from both the undone and
  the restored states.
- In 2,043 draws (10.2%), the third value's fit equals the restored state's fit. That makes X67(7)'s
  revision-collision witness void in that draw.
- The eight-draw pass probability of a host keyed on a revision that Undo restores is then at most 0.102^8 ≈
  1.3e−8 (measured rate, independence assumed), so this is no escape.

### Nits

- **num() exponent branch.** The uncredited list calls it "unreached in range". C8 writes E2 = 1/46841 through the
  Debug path as `2.134881834290472E-5` (craft-libs `842aedc3b7fd` `crates/xlsx/src/write.rs:17-19`), and the row
  itself expects that text. Either say which branch is meant (integers ≥ 1e15) or drop the clause.
- **Absolute tolerance.** C7 and C9 move by 4.5684e−10 absolute. The smallest distinct slope gap with denominators
  ≤ 46842 is 1/(46842·46841) = 4.5576e−10. An absolute τ in [4.5576e−10, 4.5684e−10) is neither caught nor
  declared. Whether a unique credited fit reaches that gap is unverified.
- **History registration.** The one-command multi-step history is registered at
  `crates/engine/src/cmd/edit.rs:80-81` (`"{steps?: 1}"`). The row cites only 195-240.
- **C13's starting book.** "The C11 book bound to MEDREGX" does not say whether C13 runs in the process that ran
  C11 and C12. This matters only for cache carry-over (see the hard counterexample).

## Brief items: pass or fail and the deciding clause

| # | Wrong implementation | Result | Deciding clause or reason |
|---|---|---|---|
| 1a | Breaks the R×T invariant: shows the pre-error spill on leaving #VALUE! (G3) | **passes** (p ≥ 0.997) | none; every excursion returns to identical outputs |
| 1b | Breaks the B invariant: adapter shortcut only for MEDREGX on near changes (G5) | **passes** (p = 1) | none; contrived, and the invariant is not checkable at the pin |
| 1c | Checking the invariants in the row | R×T is checkable from the oracle but does not cover excursions. R×B, M×B and C×B cite correct pinned lines but assert an adapter property | report Round 2 "Not verified" agrees |
| 2a | Undo with steps 2 and Redo with steps 2 as one command | exists | `edit.rs:80-81` registers `edit.undo` and `edit.redo` with `{steps?: 1}`. `edit.rs:195-240` loops `steps` times, then one `calc.rebuild` and `d.revision += 1` (216, 239) |
| 2b | Stale only after Undo 2 that crosses a type transition, showing the pre-command outputs | fails | C4 (g) and (j) (Undo 2 from #VALUE! to a fit) and C4 (h) and (k) (Undo 2 from a fit to #VALUE!), Live |
| 2c | Same, showing the intermediate snapshot's outputs | fails | C4 (f) and (i) and C13 (intermediate #VALUE!, target a fit), Live |
| 2d | Same, showing an earlier fit across the error | **passes** | G3 (all fits equal) |
| 3a | MEDREGX is absent at the pin. Is the row runnable? | yes, with conditions | The adapter and MEDREG are also absent. The row defines MEDREGX exactly (the oracle with roles swapped, refusals included), so the reference package can carry it. The positive control (X70(6)) needs that reference MEDREGX |
| 3b | Binding fault caught without assuming the entry is correct | yes | Every MEDREGX state is compared with the oracle, not with the entry. A host that calls MEDREG for a MEDREGX formula shows 1, 2, 11 where 34/37 or 38/39 is expected (C11 s1 and s2, C12 s2, C13 every fit) |
| 4a | Admission free of fault conditions | yes | Unique optimum is validity. b ≠ 0 conditions on the reference (the date-system class must change a), in the manner of X67(1), not on a catalogue mutant. The base fails in 545 to 591 of 20,000 draws |
| 4b | Totality | 0 infeasible in 40,000 draws (measured, two seed ranges). My count of 591 repairs on seeds 9,000,001–9,020,000 matches the report | not proved |
| 4c | Does the refusing fallback change what a draw tests? | negligibly | 3 refusing steps in 320,078 and 3 return refusals in 20,000 draws. The "keeps" fallback is 7.1% of steps. Refusing states are compared as #VALUE! per the oracle, which departs from X67's "a refusal fails the step" by stated rule. This rarity is also why the held walk cannot cover G3 |

## Hard counterexample: a result cache keyed on (sheet, cell) and arguments but not on the bound entry

Modelled in `hard` mode over C11, C12 and C13. Five readouts are taken after every forward step and every history
command; the probe models Live, Recalc and Enabled, since File and Absent carry the snapshot values. Calculate Now
is `recalc_all` (`crates/engine/src/cmd/formulas.rs:1116-1122`), so it consults T1.

| Host | Result | First failing readouts (measured, `hard.txt`) |
|---|---|---|
| Key includes the binding (control) | passes | 0 failing readouts |
| V1: no binding, never invalidated | fails | C11 s1 (rebind to MEDREGX): Live, Recalc and Enabled show 1, 2, 11 instead of 34/37 |
| V2: no binding, entries cleared on a formula edit but not on Undo or Redo | fails | C11 Undo: Live is right (snapshot), but Recalc and Enabled show MEDREG's 1, 2, 11 instead of 38/39. C12 Undo: Recalc shows MEDREGX's 38/39 instead of 1, 2, 11 |

- **Which cases decide.** C11 and C12 decide within their own case. C13 never switches the binding, so it catches V2
  only through entries carried over from C11 and C12 in the same process (C12 s0 above). So "C11 to C13 catch it"
  holds for C11 and C12. C13 adds the type tags under the second binding.
- **Which readouts decide.** For V2 these are the Recalc readout (its values are credited; only the zero-call
  count waits for X69) and the same-process Enabled reopen. Live, File and Absent carry the snapshot and pass.
- **Ablation, by inference from these readouts.** The report says "Recalc alone frees none". For V2, removing
  Recalc and Enabled together would free it.

## RB89 F1 to F7 and RB90

| Finding | Status | Note |
|---|---|---|
| F1 tolerance | **partly open** | Per-cell relative is closed down to the declared 2.0382e−9. Absolute is closed except a 0.24% band (nit). Spill-relative is open below 9.1e−13 (G1) |
| F2 Redo and multi-step | closed | Every case and the walk issue Undo, Redo, Undo 2 and Redo 2. 2b and 2c above |
| F3 fit to #VALUE! and back | **partly open** | The transitions exist in both directions, but every return is value-identical (G3) |
| F4 type tags | **partly open** | Closed for y. x is never changed (G2) |
| F5 binding | **partly open** | Closed for the function (hard counterexample). Package and version never vary (G4) |
| F6 unbounded draw | closed | Bounded generator, 0 infeasible of 40,000 (measured) |
| F7 catalogue filters | closed | Admission is validity only (4a) |
| RB90 replay | closed for the eight draws | My generator reproduces all eight bases (seeds 1213001–1213008), the walks of 1213001 and 1213005, and all eight third values once a fresh shuffle is drawn. The row text is ambiguous on that shuffle (G6) |

## Seams

- **Earlier commit.** Between `607466faeaf4` (the xtask seams commit) and `b47485df8184`, `git diff --name-only`
  lists only `crates/engine/src/cmd/edit/paste_special.rs`, `edit/tests.rs`, `insert.rs`, `insert/links.rs`,
  `review.rs` and `tests.rs`. No line the row cites differs.
- **Lines read at the pin:** `edit.rs:80-81` and `195-240`, `recalc.rs:653-693`, `pass_host.rs:204-214`,
  `arith.rs:18-22`, `eval.rs:419-431`, `value.rs:233-235`, `sheet_read.rs:986-1000`, `formulas.rs:1116-1122`, and
  craft-libs `write.rs:10-20`. Each matches the row's description.

## Probe

- **Source:** `~/.cache/rb121-1213/src/main.rs`, SHA-256
  `405e6b99a9c56a30d71ec186bec64236682c6d9d577bd24afe601befd3e75ffc`.
- **Build:** `TMPDIR=~/.cache/rb121-1213/tmp CARGO_TARGET_DIR=~/.cache/rb121-1213/target cargo build --release
  --offline -j 3` (under 3 s).
- **Oracle.** Exact least absolute deviation over i128. Every pair with x_i < x_j is scored as scaled integers,
  compared by cross-multiplication, and the optimum must be unique. Each coefficient is rounded once by an IEEE
  division of exact integers. −0 becomes +0. F2 is `snap_add(a, b·H2)` as in `arith.rs`. MEDREGX swaps the ranges.
- **Generator.** As the row states it. `RB121_FRESH=1` draws a fresh shuffle for the third value.

| Run | Output (SHA-256) | Content |
|---|---|---|
| `rb121probe fixed` | `fixed.txt` (`ae3800c5…`) | Every state of C1, C2, C4 (a)–(k) and C7–C13, plus W1, with bits. Smallest spill-relative change per case. x type count. W2 and W3 |
| `rb121probe hard` | `hard.txt` (`05eb5eea…`) | Control, V1 and V2 |
| `rb121probe excursion` | `excursion.txt` (`990cc988…`) | The G3 host over every fixed case, plus W4 and W5 |
| `rb121probe held 0 20000` | `held.txt` (`eb38ba33…`) | 20,000 draws, generator statistics |
| `RB121_FRESH=1 rb121probe held 9000001 20000` | `held9-fresh.txt` (`41b47788…`) | The writer's totality range |
| `rb121probe held 9000001 20000` | `held9-reuse.txt` (`f9fef9c6…`) | The same range, reusing the walk shuffle |
| third-value comparison, seeds 1213001–1213008 | `third.txt` (`44193217…`) | Both readings of the third-value rule |

**Fixed-case figures reproduced bit-exactly (measured).** C1, C2, C4 (every fit state 1, 2, 11 and unique), C7,
C8, C9, C10, C11 (34/37, 1/37, 1.0540540540540542, then 38/39, 1/39, 1.1025641025641026, then 1, 2, 11), C12 and
C13. I did not encode C3, C5 or C6.

## Limits

- **Nothing ran in GridCraft.** No GridCraft code, adapter, guest or runner ran. Every host above is a model on the
  oracle. The probe models readouts as values; it does not model File bytes or the Absent reader.
- **G3 is modelled abstractly.** G3's host is modelled as "show the last fit before the error". I did not build it
  as a patch to `write_back`.
- **G1's floor is unproved.** The floor of 4.3e−14 is a paper estimate. W1's 4.57e−14 is measured.
- **G5's host is contrived,** and I rate it low.
- **Not checked.** The writer's probe `~/.cache/p17b-1213` was not run (RB122's area). Of the eight printed draws I
  checked the bases of all eight, the walks of two and all eight third values. C3, C5, C6, the 1904 twin readouts
  and the xlsx clauses were not recomputed.

Verdict GC102: reject 365eef93375239b1
