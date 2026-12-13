# P17 · GridCraft GC102 converted under X66, the MX3 checklist, amended X70 and X71

## Round 2 · 13 December 2026, 20:55–21:30 UTC · writer P17b (Opus High) · proposal only, not committed

Round 2 answers RB89 (reject, seven findings) and RB90 (reject, replay gap). Only GC102 changed.
[gridcraft.tsv](gridcraft.tsv) differs from the installed join in one row (2 diff lines). GC102's refusal, saved,
acceptance and evidence cells changed. Its operations, scopes, ui, seams, compute, comparison and status cells did
not (seams and status are as round 1 left them). [gates-gridcraft.tsv](gates-gridcraft.tsv) proposes **GG1/GC-R1**
at hash **`365eef93375239b1`**, with reviews `RB121-gc-review.md=correctness` and
`RB122-gc-review.md=recomputation`.

### Answer

**Yes, on the probe (measured on a model).** The row now enumerates its fault axes under amended X70 and X71, and
every draw replays from this report alone.

- **Faults.** 52 wrong implementations ran: the 33 of round 1 and 19 new ones for RB89's findings and the hard
  counterexample. The reference passes 8 of 8 runs. 50 fail 8 of 8. The per-cell 1e−9 compare passes 8 of 8 and stays
  a declared residual, now with its exact bound.
- **Pass probability.** Every new fault is killed by a fixed case, so its pass probability over eight draws is 0,
  well below 0.05.
- **Ablation.** Removing the near-bound cases frees all eight tolerance faults. Removing the history commands frees
  five history faults. Removing the type-transition cases frees two error faults. Removing the binding cases frees
  the binding-blind cache.
- **Generator.** The walk generator is bounded and builds every draw without redrawing. 20,000 seeds gave 0
  failures (see "Generator").
- **Validator.** The row passes `xtask joins`, `xtask seams` and `--gates` with two stand-in reviews.

No GridCraft build, guest, adapter or runner ran. The adapter the row needs does not exist at the pin.

### RB89 and RB90, finding by finding

| Finding | Change in the row | Evidence (probe `run-final.txt`) |
|---|---|---|
| F1 tolerance 2.04e−9 to 1e−4 passes | C7 (slope only, 2.0382e−9 relative), C8 (intercept only, 2.1349e−9) and C9 (both, at most 2.0382e−9), each with a kept first step and the history script. The uncredited sentence now reads "a spill or anchor compare whose per-cell relative tolerance is below 2.0382e−9 (C7's change; the proved lower bound for a credited change is 2.0332e−9)" | `TolCell2e9`, `TolCell1e6`, `TolCell1e4`, `TolAbs1e9` and `TolSpillMax1e9` fail 8/8 in C7 and C9 (C8 too for 1e−6 and 1e−4). Three pattern-specific faults are each killed by one case only: `TolSlopeOnly1e6` by C7, `TolAnchorOnly1e6` by C8, `TolBoth1e6` by C9 |
| F2 no Redo or multi-step Undo | Every case with steps ends with edit.undo, edit.redo, edit.undo with steps 2 and edit.redo with steps 2. The walk issues the same four, then Undo and a third value. Every state after every history command is read five ways | `RedoNoop`, `RedoStaleF2`, `RedoDirtySlopeOnly`, `MultiUndoOneStep`, `MultiRedoOneStep`, `MultiUndoLiveFromFirst` and `SideTableRedo` fail 8/8. Five of them fail only in history readouts (stage `hist`) |
| F3 no fit moves into or out of #VALUE! | C4 (f)–(k): text and blank, single cell and transaction, each in both directions under all four history commands. C13 does the same under MEDREGX | `KeepTailOnError` (old slope left in E2) and `NoRedirtyFromError` (F2 stuck at #VALUE!) fail 8/8, only in C4t, C4b and C13 |
| F4 key ignores type tags | Same transitions: a numeric state is cached, then the same value becomes text or blank in the same process | `CacheKeyCoerced` fails 8/8 in C4t, C4b, C4r and C13 |
| F5 binding never varied | A second frozen entry, MEDREGX (x on y). C11 rebinds, edits and rebinds back. C12 ends on a rebind. C13 starts bound to MEDREGX. The binding is in the T1 key | `CacheKeyNoBinding` fails 8/8, only in C11, C12 and C13 |
| F6 unbounded "draw until" | A bounded constructive generator. Every class takes the first qualifying value of a seeded shuffle of its full finite range, with a stated fallback. Every draw admits, with no redraw | 20,000 seeds, 0 failures. See "Generator" |
| F7 catalogue filters at admission | Admission is validity only: a unique optimum and b ≠ 0. The 17-digit, non-dyadic and display filters are gone. Walk steps prefer a reference change (X67(1)) but keep a result-preserving value when no change exists. Result-preserving steps are fixed in C1 (B4 40 to 41), C7, C8, C9, C10, C12 and C4 (g), (j) | The writer faults (`Digits15Writer`, `Digits16Writer`, `FileDisplayWriter`, `DisplayStore`) still fail 8/8 through C2, C7–C9 and C11–C13, which need 17 significant digits without any draw filter |
| Nits | C4's books state y. "all x equal" replaces "equal x values". A numeric v carries no t attribute | `NaiveF64Guest` is now killed by fixed cases C11 and C13 (MEDREGX outputs 34/37, 38/39) and by the walk in 300 of 300 draws |
| RB90 replay gap | The row states the generator, its constants, the seed rule and the ordered admission. This report prints every value of all eight draws | See "The eight draws" |

### X71: axes, pairs and history

GridCraft exposes one-command multi-step history (edit.undo and edit.redo with `steps`,
`crates/engine/src/cmd/edit.rs:195-240`). So the row issues single-step Undo, single-step Redo, Undo with steps 2
and Redo with steps 2. No history operation is uncredited. Both commands call `calc.rebuild` without evaluating, and
both raise `d.revision` (`edit.rs:216`, `edit.rs:239`).

**Axes (8).**

| Axis | Levels |
|---|---|
| R: result cells that change | a only, b only, both, neither |
| M: magnitude per changed cell | near (≤ 2.2e−9 relative), coarse (≥ 1e−4) |
| T: input type change | number to text, text to number, number to blank, blank to number |
| B: binding | MEDREG, MEDREGX |
| C: trigger | single-cell edit, multi-cell transaction, binding edit |
| H: history | forward, Undo, Redo, Undo 2, Redo 2 |
| S: readout | Live, Recalc (Calculate Now), File, Absent, Enabled |
| D: date system | 1900, 1904 |

**Pairs (28).** E means the full product of level pairs is present in the fixed cases, counted by the probe from the
cases' own transitions. A two-step history command counts for each trigger it crosses. F means factorised by a
checkable invariant.

| Pair | Mark | Evidence |
|---|---|---|
| R×M | E | 6 of 6: a near C8, a coarse C1 and C10, b near C7, b coarse C2, both near C9, both coarse C1 and C11 |
| R×C | E | 8 of 8 |
| R×H | E | 20 of 20 |
| M×C | E | 4 of 4 (near and coarse, single and multi) |
| M×H | E | 10 of 10 |
| T×C | E | 8 of 8 |
| T×H | E | 20 of 20 |
| C×H | E | 15 of 15 |
| B×H | E | 10 of 10 (both directions of a rebind under all five history levels) |
| T×B | E | 4 of 4 under MEDREGX (C13). The MEDREG levels are in C4 |
| S × every other axis (7 pairs) | E | Every state after every command is read five ways |
| D × R, M, T, B, C, H (6 pairs) | E | Every case except C3 runs in a 1900 book and in a 1904 book with the same stored numbers. The walk runs S1 (1900) and S2 (1904 twin) with history |
| R×T, M×T | F | A type change always moves the spill into or out of #VALUE!, where R and M are undefined. Checkable from the oracle: Error::invalid for any non-number |
| R×B, M×B, C×B | F | `write_back` takes values only (`crates/calc/src/recalc.rs:653-659`, `results: HashMap<Key, Value>`), the T2 compare and dirtying read cell values, and history restores workbook snapshots. So the binding reaches only the guest call and the T1 key, which C11–C13 force |

Faults that need three or more axes together stay uncredited (X71). The probe's `TolBoth1e6` (R both × M near) and
`RedoDirtySlopeOnly` (H Redo × R a only) are two-axis faults, and each is killed only by the case that holds its
pair.

### Hard counterexample: Redo recalculates the slope's dependents but not the intercept's

**The fault (`RedoDirtySlopeOnly`).** After Redo the host restores D2:E2 and then recomputes F2 only if E2
changed. On a Redo that moves only the intercept, F2 keeps the value from before the Redo.

**Which clause catches it.** The R×H product, through two fixed cases:

- **C8.** Redo crosses the all-x step, which moves only a (2.1349e−9 relative). Redo 2 crosses it too.
- **C10.** Redo 2 crosses the single-cell A3 step, which moves only a (−1.5 to −1).

The failing readouts are Live, File and Absent, in both date-system books, and only after history commands.

**Probability.** It fails 8 of 8 runs, because the cases are fixed: the pass probability over eight draws is 0. The
walk alone catches it in 0 of 300 draws. A random walk almost never produces an intercept-only step, which is why
the pair needs a fixed case.

**At the pin** Redo restores a snapshot without evaluating, so this exact fault needs an adapter or host that
re-dirties after Redo. The row credits the class either way.

### Probe (measured)

- **Source:** `~/.cache/p17b-1213/probe/src/main.rs`, 1,739 lines of dependency-free Rust with no comments.
  SHA-256 `91d233bf8ddb6e12857da3242ca419aa245fc2b171af434ba1c253ab7b542d2f`. It extends round 1's probe (the
  numeric core is unchanged).
- **Build:** `TMPDIR=~/.cache/p17b-1213/tmp CARGO_TARGET_DIR=~/.cache/p17b-1213/target cargo build --release --offline -j 3`.
- **Run:** `p17bprobe 1213000 300 20000` (seed base, walk simulations, generator checks), output
  `~/.cache/p17b-1213/run-final.txt`, ending `RESULT PASS` (3 min 50 s). `p17bprobe 0 0 20000 gen` runs the generator check alone.
- **Model.** The round-1 host, plus a two-stack history with `steps`, a side table that Undo restores, a binding
  per book, Calculate Now, a second entry MEDREGX and a runner-side model of the expected inputs after each command.
  The Live readout also compares the input cells and their types.

**New wrong implementations (all fail 8 of 8).**

| Mutant | Fault | Cases failing in every run |
|---|---|---|
| TolCell2e9, TolCell1e6, TolCell1e4 | per-cell relative compare at 2.04e−9, 1e−6, 1e−4 | C7, C9 (C8 too for the last two) |
| TolAbs1e9 | absolute 1e−9 compare | C7, C9 |
| TolSpillMax1e9 | 1e−9 of the largest spill cell | C7, C9 |
| TolSlopeOnly1e6 / TolAnchorOnly1e6 / TolBoth1e6 | 1e−6 compare only on slope-only / intercept-only / two-cell changes | C7 / C8 / C9 |
| RedoNoop | Redo does nothing | every case with history, H |
| RedoStaleF2 | Redo keeps the old F2 | every case with history, H |
| RedoDirtySlopeOnly | hard counterexample | C8, C10 |
| MultiUndoOneStep, MultiRedoOneStep | steps 2 acts as one step | every case with history, H |
| MultiUndoLiveFromFirst | Undo 2 restores the inputs of the second snapshot and the outputs of the first | C1, C2, C10, C4, C11, C13, H |
| SideTableRedo | Calculate Now after Redo answers from a side table Redo did not restore | every case with history, H |
| KeepTailOnError, NoRedirtyFromError | F3 | C4t, C4b, C13 |
| CacheKeyCoerced | F4 | C4t, C4b, C4r, C13 |
| CacheKeyNoBinding | F5 | C11, C12, C13 |

**Round-1 faults.** All 31 still fail 8 of 8. Their kill sets moved: `NaiveF64Guest`, `CacheKeyPrefix` and
`CacheKeyFirst6` are now also killed by fixed cases (C7, C9, C11, C13), so the walk is no longer their only
clause. `SpillCompareTolerance` (per cell, 1e−9) passes 8 of 8 and is declared.

**Ablation (mutants that pass at least one run once the clauses are removed).**

- C3: IsoDateAs1900. C5: NoSnapDependent. C6: RangeTruncate8. C7: TolSlopeOnly1e6. C8: TolAnchorOnly1e6.
  C9: TolBoth1e6.
- Near-bound group C7, C8 and C9: all eight tolerance mutants.
- Type-transition group C4t, C4b and C13: KeepTailOnError and NoRedirtyFromError.
- Binding group C11, C12 and C13: CacheKeyNoBinding.
- Every history command (stage `hist`): RedoStaleF2, RedoDirtySlopeOnly, MultiUndoOneStep, MultiUndoLiveFromFirst
  and SideTableRedo.
- Readouts: Live frees IsoDateAs1900, Absent frees DropTailOnAbsentReopen, Enabled frees SharedStringReadAsNumber,
  File and Absent together free the six writer and tail faults. Recalc alone frees none.
- C10 and the walk H free none. C10 is there for the R×C pair (a only, single cell). The walk is the cache-coverage
  clause of X67 for all 2n cells. In this catalogue every fault it catches is also caught by a fixed case.

**Walk alone, 300 generated draws (seeds 5000001 to 5000300).** CacheKeyPrefix and CacheKeyFirst6 are caught in
299 of 300 draws, RedoStaleF2 in 297, MultiUndoLiveFromFirst in 285 and RangeTruncate8 in 106. The eight-draw pass
probabilities are 1.5e−20, 1.0e−16, 3.9e−11 and 0.031, all below 0.05. Every tolerance fault, the error-transition
faults and the hard counterexample: 0 of 300, so they rest on fixed cases.

### Generator (row text, restated)

- **Stream.** splitmix64: state += 0x9E3779B97F4A7C15. z = state. z = (z xor z>>30)·0xBF58476D1CE4E5B9.
  z = (z xor z>>27)·0x94D049BB133111EB. Output z xor z>>31, all mod 2^64.
- **Helpers.** r(lo,hi) = lo + output mod (hi−lo+1). shuffle(lo,hi) lists lo..hi in order, then for i from the last
  index down to 1 swaps index i with index r(0,i).
- **Seeds.** Draw k of 8 uses seed S+k. Here S = 1213000.
- **Base, in this order.** n = r(7,9), D = r(45292,46752), each x = D + r(0,60), each y = r(−500,500),
  H2 = D + r(0,90).
- **Admission (validity only).** The optimum is unique and b ≠ 0. A translation of x keeps uniqueness and b, so the
  1904 twin admits too and its a differs. If the base fails, the cells B2 to B(n+1) and then A2 to A(n+1) are tried
  in that order. Each draws shuffle(−500,500) for y or shuffle(D, D+60) for x, and the first value other than the
  cell's own that admits is kept. If no cell admits, the generator reports infeasible and the gate fails, never
  redraws.
- **Walk order.** Classes 0..2n−1 (class k < n is A(k+2), class n+k is B(k+2)), shuffled from the top index down
  with r(0,i).
- **Walk values.** Each class takes the first value of shuffle(D, D+60) for x or shuffle(−500,500) for y that differs
  from its current value and keeps a unique optimum whose a or b bits change ("changes"). Otherwise it takes the first
  that differs and keeps a unique optimum ("keeps"). Otherwise it takes the first that differs ("refuses"), and that
  state is compared as #VALUE!.
- **History.** edit.undo, edit.redo, edit.undo steps 2, edit.redo steps 2, edit.undo.
- **Third value.** For the last class: the first value of its shuffled range, other than its values in the undone
  and the restored states, whose unique fit differs from both. Otherwise the first with a unique fit, otherwise the
  first that differs.
- **Return.** Reverse walk order back to baseline, skipping cells already there. A return state the oracle refuses is
  compared as #VALUE!. None occurred in the eight draws.

**Totality (measured).** Seeds 9000001 to 9020000: 0 failures, and 591 of them (3.0%) needed a repair. Totality is measured, not proved. The first version
repaired only B2 and had no refusing fallback. It failed on 26 of the same 20,000 seeds: 23 bases that no B2 value
could repair and 3 walk cells with no value that kept a unique fit. The two fallbacks above replaced it. The eight
draws did not change, since none of them reaches a fallback.

### The eight draws (every value, from `run-final.txt`)

Each block gives the seed, n, x (A2…), y (B2…), H2, the repair value (none was needed), the 1900 outputs and the
1904 twin's outputs with IEEE bits, the walk order, each walk step as (class, value, tag), the third value and the
return steps. The S2 sink applies the same steps with every x value lowered by 1462. The S3 sink applies the S1
steps.

```text
draw seed 1213001 n 7 x [45693,45713,45735,45737,45748,45715,45708] y [405,327,-411,245,472,215,89] H2 45726 repair None :: a 156513.08333333334 (41031B08AAAAAAAB) b -3.4166666666666665 (C00B555555555555) F2 282.58333333334303 (4071A95555555600) :: 1904 twin a 151517.91666666666 (41027EEF55555555) b -3.4166666666666665 (C00B555555555555) F2 282.58333333334303 (4071A95555555600)
   order [0, 6, 13, 7, 11, 1, 8, 4, 9, 3, 12, 10, 5, 2]
   walk [(0, 45713, "changes"), (6, 45733, "changes"), (13, 433, "changes"), (7, -94, "changes"), (11, 360, "changes"), (1, 45692, "changes"), (8, -245, "changes"), (4, 45720, "changes"), (9, 257, "changes"), (3, 45719, "changes"), (12, -51, "keeps"), (10, 134, "changes"), (5, 45740, "changes"), (2, 45723, "changes")]
   history Undo 1, Redo 1, Undo 2, Redo 2, Undo 1, then third (2, 45701, "changes")
   return [(2, 45735), (5, 45715), (10, 245), (12, 215), (3, 45737), (9, -411), (4, 45748), (8, 327), (1, 45713), (11, 472), (7, 405), (13, 89), (6, 45708), (0, 45693)]
   walk steps that keep the fit 1 ; states the oracle refuses 0
draw seed 1213002 n 8 x [46738,46747,46734,46717,46713,46746,46694,46705] y [129,-210,231,-23,77,-186,312,-60] H2 46697 repair None :: a 372365.45454545453 (4116BA35D1745D17) b -7.96969696969697 (C01FE0F83E0F83E1) F2 204.5151515151374 (4069907C1F07C000) :: 1904 twin a 360713.75757575757 (4116042707C1F07C) b -7.96969696969697 (C01FE0F83E0F83E1) F2 204.5151515151374 (4069907C1F07C000)
   order [14, 4, 5, 13, 11, 1, 3, 6, 10, 2, 12, 0, 7, 15, 9, 8]
   walk [(14, -103, "changes"), (4, 46690, "changes"), (5, 46747, "changes"), (13, -233, "changes"), (11, -72, "changes"), (1, 46702, "changes"), (3, 46694, "changes"), (6, 46720, "changes"), (10, -316, "changes"), (2, 46703, "changes"), (12, -297, "changes"), (0, 46719, "changes"), (7, 46732, "changes"), (15, -50, "changes"), (9, 194, "changes"), (8, -235, "changes")]
   history Undo 1, Redo 1, Undo 2, Redo 2, Undo 1, then third (8, -139, "changes")
   return [(8, 129), (9, -210), (15, -60), (7, 46705), (0, 46738), (12, 77), (2, 46734), (10, 231), (6, 46694), (3, 46717), (1, 46747), (11, -23), (13, -186), (5, 46746), (4, 46713), (14, 312)]
   walk steps that keep the fit 0 ; states the oracle refuses 0
draw seed 1213003 n 9 x [45689,45694,45683,45721,45707,45707,45700,45698,45686] y [15,-370,243,-379,-350,459,481,-106,-305] H2 45728 repair None :: a 562560.8125 (41212B01A0000000) b -12.3125 (C028A00000000000) F2 -465.1875 (C07D130000000000) :: 1904 twin a 544559.9375 (41209E5FE0000000) b -12.3125 (C028A00000000000) F2 -465.1875 (C07D130000000000)
   order [6, 4, 9, 3, 2, 16, 11, 17, 0, 1, 5, 12, 8, 15, 14, 10, 13, 7]
   walk [(6, 45737, "changes"), (4, 45739, "changes"), (9, -313, "changes"), (3, 45700, "changes"), (2, 45739, "changes"), (16, 56, "keeps"), (11, 465, "changes"), (17, -432, "changes"), (0, 45694, "changes"), (1, 45722, "changes"), (5, 45736, "changes"), (12, -87, "changes"), (8, 45717, "changes"), (15, -294, "changes"), (14, -403, "changes"), (10, -75, "changes"), (13, 254, "changes"), (7, 45713, "changes")]
   history Undo 1, Redo 1, Undo 2, Redo 2, Undo 1, then third (7, 45737, "changes")
   return [(7, 45698), (13, -350), (10, -370), (14, 459), (15, 481), (8, 45686), (12, -379), (5, 45707), (1, 45694), (0, 45689), (17, -305), (11, 243), (16, -106), (2, 45683), (3, 45721), (9, 15), (4, 45707), (6, 45700)]
   walk steps that keep the fit 1 ; states the oracle refuses 0
draw seed 1213004 n 8 x [45690,45700,45704,45681,45665,45668,45678,45679] y [318,-354,-193,-298,292,97,445,224] H2 45671 repair None :: a 568177.2564102564 (412156E283483483) b -12.435897435897436 (C028DF2DF2DF2DF3) F2 217.38461538462434 (406B2C4EC4EC5000) :: 1904 twin a 549995.9743589744 (4120C8D7F2DF2DF3) b -12.435897435897436 (C028DF2DF2DF2DF3) F2 217.38461538462434 (406B2C4EC4EC5000)
   order [14, 15, 7, 13, 8, 3, 10, 11, 2, 4, 9, 0, 6, 1, 5, 12]
   walk [(14, -156, "changes"), (15, -21, "changes"), (7, 45673, "changes"), (13, -228, "changes"), (8, -212, "changes"), (3, 45655, "changes"), (10, -482, "changes"), (11, 435, "changes"), (2, 45662, "changes"), (4, 45709, "changes"), (9, 178, "changes"), (0, 45662, "changes"), (6, 45664, "changes"), (1, 45692, "changes"), (5, 45653, "changes"), (12, -365, "changes")]
   history Undo 1, Redo 1, Undo 2, Redo 2, Undo 1, then third (12, -463, "changes")
   return [(12, 292), (5, 45668), (1, 45700), (6, 45678), (0, 45690), (9, -354), (4, 45665), (2, 45704), (11, -298), (10, -193), (3, 45681), (8, 318), (13, 97), (7, 45679), (15, 224), (14, 445)]
   walk steps that keep the fit 0 ; states the oracle refuses 0
draw seed 1213005 n 7 x [46424,46422,46368,46412,46382,46391,46368] y [398,-28,378,331,241,227,404] H2 46448 repair None :: a 49907.454545454544 (40E85E6E8BA2E8BA) b -1.0681818181818181 (BFF11745D1745D17) F2 292.54545454545587 (407248BA2E8BA300) :: 1904 twin a 48345.77272727273 (40E79B38BA2E8BA3) b -1.0681818181818181 (BFF11745D1745D17) F2 292.54545454545587 (407248BA2E8BA300)
   order [10, 3, 2, 1, 12, 4, 11, 5, 6, 0, 8, 7, 9, 13]
   walk [(10, 466, "changes"), (3, 46376, "changes"), (2, 46423, "changes"), (1, 46389, "changes"), (12, 362, "changes"), (4, 46391, "changes"), (11, -281, "keeps"), (5, 46377, "changes"), (6, 46406, "changes"), (0, 46379, "changes"), (8, 392, "changes"), (7, -450, "changes"), (9, 435, "changes"), (13, -137, "keeps")]
   history Undo 1, Redo 1, Undo 2, Redo 2, Undo 1, then third (13, 342, "keeps")
   return [(13, 404), (9, 378), (7, 398), (8, -28), (0, 46424), (6, 46368), (5, 46391), (11, 241), (4, 46382), (12, 227), (1, 46422), (2, 46368), (3, 46412), (10, 331)]
   walk steps that keep the fit 2 ; states the oracle refuses 0
draw seed 1213006 n 8 x [45802,45831,45786,45783,45831,45808,45790,45772] y [85,389,-35,-296,-244,450,-75,11] H2 45794 repair None :: a -343430 (C114F61800000000) b 7.5 (401E000000000000) F2 25 (4039000000000000) :: 1904 twin a -332465 (C1144AC400000000) b 7.5 (401E000000000000) F2 25 (4039000000000000)
   order [10, 13, 0, 3, 9, 4, 2, 6, 14, 15, 12, 5, 7, 1, 11, 8]
   walk [(10, 156, "changes"), (13, -395, "changes"), (0, 45828, "changes"), (3, 45814, "changes"), (9, -353, "changes"), (4, 45788, "changes"), (2, 45793, "keeps"), (6, 45781, "changes"), (14, 464, "changes"), (15, -302, "changes"), (12, -12, "changes"), (5, 45772, "changes"), (7, 45788, "changes"), (1, 45817, "changes"), (11, -497, "changes"), (8, -487, "changes")]
   history Undo 1, Redo 1, Undo 2, Redo 2, Undo 1, then third (8, -486, "changes")
   return [(8, 85), (11, -296), (1, 45831), (7, 45772), (5, 45808), (12, -244), (15, 11), (14, -75), (6, 45790), (2, 45786), (4, 45831), (9, 389), (3, 45783), (0, 45802), (13, 450), (10, -35)]
   walk steps that keep the fit 1 ; states the oracle refuses 0
draw seed 1213007 n 7 x [45410,45417,45412,45401,45376,45391,45372] y [-443,110,107,125,-188,65,-257] H2 45421 repair None :: a -372019.1111111111 (C116B4CC71C71C72) b 8.194444444444445 (4020638E38E38E39) F2 180.75 (4066980000000000) :: 1904 twin a -360038.8333333333 (C115F99B55555555) b 8.194444444444445 (4020638E38E38E39) F2 180.75 (4066980000000000)
   order [5, 12, 6, 0, 2, 4, 7, 10, 13, 11, 1, 9, 3, 8]
   walk [(5, 45378, "changes"), (12, -452, "changes"), (6, 45398, "changes"), (0, 45366, "changes"), (2, 45364, "changes"), (4, 45385, "changes"), (7, 174, "changes"), (10, -44, "changes"), (13, 342, "changes"), (11, 391, "keeps"), (1, 45402, "changes"), (9, 428, "changes"), (3, 45422, "changes"), (8, 163, "changes")]
   history Undo 1, Redo 1, Undo 2, Redo 2, Undo 1, then third (8, -103, "changes")
   return [(8, 110), (3, 45401), (9, 107), (1, 45417), (11, -188), (13, -257), (10, 125), (7, -443), (4, 45376), (2, 45412), (0, 45410), (6, 45372), (12, 65), (5, 45391)]
   walk steps that keep the fit 1 ; states the oracle refuses 0
draw seed 1213008 n 7 x [46662,46669,46717,46673,46676,46715,46679] y [-60,-94,358,-478,320,-409,134] H2 46735 repair None :: a -354691.2 (C115A60CCCCCCCCD) b 7.6 (401E666666666666) F2 494.79999999998836 (407EECCCCCCCCC00) :: 1904 twin a -343580 (C114F87000000000) b 7.6 (401E666666666666) F2 494.79999999998836 (407EECCCCCCCCC00)
   order [11, 3, 2, 6, 13, 5, 4, 0, 1, 9, 7, 12, 10, 8]
   walk [(11, -65, "changes"), (3, 46703, "changes"), (2, 46662, "changes"), (6, 46717, "changes"), (13, -473, "changes"), (5, 46708, "changes"), (4, 46707, "changes"), (0, 46669, "changes"), (1, 46678, "changes"), (9, -73, "changes"), (7, -304, "changes"), (12, 483, "changes"), (10, -80, "changes"), (8, 322, "changes")]
   history Undo 1, Redo 1, Undo 2, Redo 2, Undo 1, then third (8, -154, "changes")
   return [(8, -94), (10, -478), (12, -409), (7, -60), (9, 358), (1, 46669), (0, 46662), (4, 46676), (5, 46715), (13, 134), (6, 46679), (2, 46717), (3, 46673), (11, 320)]
   walk steps that keep the fit 0 ; states the oracle refuses 0
```

### Validation (measured, 21:15–21:30 UTC, last pass at 21:29)

All commands ran from plugins-home on the scratch copy `~/.cache/p17b-1213/scratch/plan/{joins,gates,work}`, with
this folder's gridcraft.tsv and manifest installed.

- **`xtask joins docs <scratch>/joins`:** exit 0. Against the installed joins (exit 0), the gridcraft line is
  unchanged: 100 rows, 4 paper, 73 partial, 23 blocked, 104 missing operations, 100 shapes and 0 repeated nulls.
  The only differences are seam usage for GC-04 (83 to 84), GC-09 (9 to 10) and GC-15 (59 to 60), the same as
  round 1.
- **`xtask seams <scratch>/joins ..`:** `seams 780 verified`, exit 0.
- **`--gates gridcraft` without reviews:** exit 1, "review RB121-gc-review.md: No such file" (and RB122).
- **`--gates gridcraft` with two stand-ins:** each holds only `Verdict GC102: accept 365eef93375239b1`. Exit 0,
  `GG1/GC-R1 1`.
- **A stand-in accepting 0000000000000000:** exit 1, "does not accept 365eef93375239b1". The stand-ins were then
  deleted.
- **Hash:** `xtask joins docs --hash gridcraft GC102 docs/system/plan/work/P17-gridcraft-gates` prints
  `365eef93375239b1`.
- **Separators:** the validator splits acceptance clauses on every semicolon. The first install failed until the
  semicolons inside cases became full stops and C4 kept a single `=>`.

The installed joins and gates were not edited.

### Not verified (round 2)

- **No GridCraft code ran.** The probe models the pinned paths. The adapter, the T1 cache, MEDREGX, the absent
  reader and the binding edit do not exist at the pin.
- **MEDREGX is a row-defined second entry.** It exists only so the binding axis has two levels with different results.
- **The factorisation invariant for B** was read at `recalc.rs:653-659` and `edit.rs:195-240`. That the adapter's T1
  key is the only binding-dependent cache is a requirement on the adapter, not a fact at the pin.
- **Totality** of the generator is measured over 20,000 seeds, not proved.
- **The tolerance gap.** Tolerances from 2.0332e−9 up to 2.0382e−9 stay uncredited. No credited edit was built with a
  change in that gap.
- **Calculate Now** expecting zero guest calls is provenance and stays uncredited until X69.
- **Pair marks and the axis list are this writer's.** Whether two blind reviewers accept them is the test, and only
  RB121 and RB122 can answer it.

## Round 1 (superseded where Round 2 differs)


**13 December 2026, 20:04–20:26 UTC · writer P17 (Opus High) · proposal only, not committed.**
Only GC102 changed. [gridcraft.tsv](gridcraft.tsv) differs from the installed join in one row (2 diff lines). GC102's
seams, refusal, saved, acceptance, status and evidence cells changed. Its operations, scopes, ui, compute and
comparison cells did not. [gates-gridcraft.tsv](gates-gridcraft.tsv) proposes **GG1/GC-R1** at hash
**`58abab4521442c79`**, with reviews RB89-gc-review.md and RB90-gc-review.md.

### Answer

**Yes, on the probe.** The probe models GC102's row: six fixed cases plus the held walk over eight admitted draws.
The reference host passes. All 31 named wrong implementations fail in all 8 of 8 runs. Every case clause has at least
one wrong implementation that only it catches, so removing that clause lets the wrong implementation pass. The
validator accepts the row, and rejects it once the `held:` clause is removed. This is **measured on a model**: no
GridCraft build, guest, adapter or runner ran, and the adapter the row needs does not exist at the pin.

**The checklist did most of the work. It did not do all of it.** Items 1, 2, 4–7, 10 and 11 applied directly. Item
8 had nothing to say about a spreadsheet, item 3's literal wording cannot be met by a median fit, and item 9 applied
only in part. The probe found six spreadsheet fault classes the checklist does not name. Two of them are the reason
the hard counterexample is caught at all (see "Spreadsheet fault classes the checklist lacks").

**The round-1 claim is paper.** The row has not been reviewed. Whether two blind reviewers accept it in round 1 is
the test the brief asks for, and only RB89 and RB90 can answer it.

### Choice of row

GC102 is a `table.function` (median regression) that needs no grants. Its guest returns an exact, checkable pair, the
intercept and slope. GridCraft stores the pair as a 1×2 spill, feeds it to a native dependent, recalculates it after
every edit and after Undo, writes it to xlsx and reads it back on reopen. The other candidates, GC025, GC032, GC105,
GC110 and GC124, each add a job, a dialog or a connector sink. GC102 also keeps the study's original numbers (1, 2,
11 / 13 / 16) as case C1.

### Trace (checklist item 1)

GridCraft `b47485df8184` (HEAD on 13 December, read with `git --no-lazy-fetch show`). craft-libs `842aedc3b7fd` is
the revision GridCraft's Cargo.lock pins for `craft-xlsx`. Its blobs come from `~/Projects/artCraft/work/main/craft-libs`.
The seam IDs refer to seams.tsv, which pins the same symbols at the earlier `607466faeaf4`, an ancestor of
`b47485df8184`.

**Routes that change a cached input.**

- A cell edit or a range paste goes through one `range_set_values` transaction (`crates/engine/src/cmd/edit/cell.rs:265`, GC-15).
- The commit then recalculates (`crates/engine/src/cmd.rs:463-476`). A structural edit runs `recalc_all`. Otherwise
  `cells_changed` (GC-24) recalculates the dirty set.
- Undo and Redo swap the whole workbook snapshot and call `calc.rebuild` without evaluating anything
  (`crates/engine/src/cmd/edit.rs:195-241`).
- Opening a file builds a `DocState` that recalculates every formula (`crates/engine/src/cmd/file.rs:105`,
  `crates/engine/src/lib.rs:334-338`). `DocState::from_saved`, the path that does not recalculate, is not used by
  file open (`lib.rs:339-346`).
- The date system is read from `workbookPr date1904` before any sheet (`crates/xlsx/src/read.rs:358-363`).
- No peer or collaboration route reaches a GridCraft cell at this pin.

**Caches and their keys.**

- **T1.** No plugin result cache exists at the pin. The plan requires one keyed by "package, function and ABI
  versions, canonical arguments, explicit parameters, data generation, semantics such as date system"
  (apps/gridcraft.md, "Recalculation and cache").
- **T2.** The unchanged-spill shortcut. `write_back` skips the dependents of a spill whose cells are `==` to before
  (`crates/calc/src/recalc.rs:684`, `crates/calc/src/recalc/pass_host.rs:204-214`). `Value`'s derived `PartialEq`
  uses f64 `==` (`crates/core/src/value.rs:171-173`).
- **T3.** History snapshots (`edit.rs:195-218`, `push_entry` at `lib.rs:302-305`).
- **T4.** The file's cached `<v>` values.

**Conversions, each pinned.**

- **Guest to store:** `Value::number` keeps the f64, turns −0 into +0 and turns a nonfinite value into `#NUM!`
  (`crates/core/src/value.rs:233-235`).
- **Store to file:** craft-libs `num()`. An integer below 1e15 is written as integer text. Anything else uses Rust's
  shortest round-trip `{:?}` with `E` for the exponent, and −0 becomes `0` (`crates/xlsx/src/write.rs:10-20` and its
  test at 128-138).
- **File to store:** `str::parse::<f64>`, with zero normalized and a nonfinite value marked invalid
  (craft-libs `crates/xlsx/src/sheet.rs:442-447`). An error is `t="e"`, and an unknown error code reads as `#VALUE!`
  (sheet.rs:324, 438). GridCraft writes `Spill`, `Calc`, `Busy`, `Timeout` and `Blocked` as `#VALUE!`
  (`crates/xlsx/src/sheet_write.rs:797-802`).
- **Display:** a number is first rounded to 15 significant digits, with an exact tie at the 16th digit going toward
  zero, and then rounded half away from zero for the format (`crates/numfmt/src/decimal.rs:1-30`). The display
  never feeds the store unless precision as displayed is on (`crates/engine/src/cmd.rs:444-446,510-540`, default off
  at `crates/model/src/workbook.rs:108,125`).
- **CSV:** CSV legitimately writes 15 significant digits (`crates/numfmt/src/lib.rs:418-433`).
- **Root snap to zero:** the dependent `=D2+E2*H2` is a root addition. It gives exactly 0 when the operands have
  opposite signs and the sum is below binade(left)·2^−49 (`crates/calc/src/eval.rs:415-434`,
  `crates/core/src/arith.rs:4-22`). Inner `+` and `*` are plain f64 (`crates/calc/src/eval/array.rs:232-234`).

**History and reopen.**

- **Undo:** snapshot restore plus `calc.rebuild`, so the guest is not called until the next edit.
- **Reopen, enabled:** `recalc_all` calls the guest again.
- **Reopen, package absent:** the pin has no such path. The reader drops every non-Python spill child value
  (`crates/xlsx/src/sheet_read.rs:986-1000`), and opening recalculates, which would give an unknown-function error.
  persistence.md:682 requires "retained typed values and spill footprint marked stale". Both behaviours are adapter
  changes.

**File fields, as written and as read.**

- **Anchor D2:** the anchor carries `<f>` as an array formula with `ref` and `cm="1"`, and the workbook gets the
  dynamic-array metadata part (`sheet_write.rs:803-817`). The reader treats `cm` as dynamic (`sheet_read.rs:965`) and
  restores the spill range (`sheet_read.rs:1004-1009`).
- **Value:** `<v>` holds the cached value (`sheet_write.rs:818-836`).
- **Spill children:** a child is written as a value, inline text for text (`sheet_write.rs:837-845`).
- **Text constants:** a text constant is a shared string, `t="s"` (`sheet_write.rs:843`).
- **Workbook flags:** `date1904="1"` (`crates/xlsx/src/write.rs:513-514`). `fullCalcOnLoad` is written only when a
  formula has no value (`write.rs:562-563`, `sheet_write.rs:822-826`).
- **ISO dates:** a `t="d"` ISO date is read in the file's date system (`sheet_read.rs:934`, `parse_iso_datetime` at
  1113).

### The checklist, item by item

| Item | Status for GC102 | Where in the row |
|---|---|---|
| 1 Trace | **Applied.** See above. Every later route, conversion and field cites it | C1 setup, held "Cache tiers" |
| 2 Scope | **Applied.** Closed list: the 2n x and y cells, the date system and the binding. H2, formats, anchor, orientation, calc mode and precision as displayed are held and uncredited. Credited ranges are stated. Tolerance is zero (bit-exact). Three-class and adjacency faults are uncredited | held "Walk", "Credited", "Uncredited" |
| 3 Admission | **Applied with a narrowed wording. The literal wording cannot be met.** X67(1) asks that *every reachable* one-edit transition change the reference. Over the eight admitted draws, only 53.5–66.0% of one-cell edits in the draw distribution change a or b (measured below). A median fit ignores most moves of points off the line, so no draw is admissible as written. The row admits each *drawn* walk edit only if a, b and F2 all change, and redraws otherwise. The third-value rule is kept. The geometric parts (crossed bands, padding sides) do not apply | held "Walk" |
| 4 Draws and replay | **Applied.** Eight independent draws, replayed from recorded values | held |
| 5 Per-sink walk | **Applied.** S1 is the live 1900 book, S2 its 1904 twin, S3 the enabled same-process reopen. The baseline is restored before each sink, and receipts name their sink. Cold and absent readers are exempt from the warm-hit rule (MX3 N5) | held "Sinks" |
| 6 Reuse binding | **Applied.** SHA-256 of the cell type tags and IEEE bits of both ranges, plus the date-system byte and the binding ID | held |
| 7 History and return | **Applied.** One Undo, a third value, then a reverse-order return in which every step must change an output. Undo restores a snapshot at this pin, so the X67(7) collision lives in the adapter's key (probe `CacheKeyRevision`) | held |
| 8 Geometric and boundary witnesses | **Nothing to say.** A spill has no planes, tiles, padding or lit rows. The nearest spreadsheet geometry is range shape and spill orientation. The row credits only the 1×2 horizontal spill at D2, tests a ragged range as a refusal (C4e) and leaves other anchors and orientations uncredited | C4, "Uncredited" |
| 9 Value witnesses | **Partly applied.** Fixed range endpoints: x 0 and 46842, y −500 and 10000, n 5 and 9, H2 5 and 46842 (C1, C2, C5, C6). "Continuous levels not exact in reduced precision" becomes "a value that needs 17 significant digits", in the C2 witness and in held admission. The tie rule could not be applied. The guest's round-to-nearest cannot reach a tie from credited integer inputs (an odd denominator never ties), so it is declared. The snap's exact boundary was not constructed. The near-tolerance witness does not apply (tolerance is zero) | C2, C5, C6, "Uncredited" |
| 10 Two-point delivery | **Applied, spreadsheet form.** The guest-boundary bytes equal the oracle, and D2:E2 equal `Value::number` of those bytes. The runner observes these points itself only after X69 (uncredited until then) | held "Two points" |
| 11 Written files | **Applied, but too narrow as worded.** See "Spreadsheet fault classes" below | C1 "File" readout |
| X70(3) Conversions | **Applied.** All four conversions are identities, apart from −0 and nonfinite values. The comparison is bit-exact against the oracle, never against the host's capture. The `num()` exponent branch is unreachable in range and declared | C1 readouts |
| X70(4) Cache tiers | **Applied.** T1–T4 are listed and each is forced | held "Cache tiers" |
| X70(5) Provenance | **Applied.** Uncredited until the X69 recorder | held |
| X70(6) Positive control | **Applied on paper.** The probe's reference host passes. No pinned host ran | probe |
| X70(7) Typed catalogue | **Applied.** Guest mutants (5), host mutants (26) and declared survivors (1) are below | probe |

### Hard counterexample: displays the right value, stores a different one

The probe tests two forms of it.

- **`DisplayStore`.** The host stores the `0.00` display. Every case that has a non-integer output catches it on
  every readout, because F2 is computed from the stored D2 and E2.
- **`FileDisplayWriter`.** The live cells are right, but the writer puts the display into `<v>`. This is the brief's
  case. The probe also has three relatives: `Digits15Writer`, `Digits16Writer` and `LocaleCommaWriter`.

**Which clauses catch `FileDisplayWriter` on save and reopen.**

- The **File** readout catches it on the closed file: every numeric `<v>` must be exactly `num()` of the oracle and
  parse back to the same bits.
- The **Absent** readout catches it on reopen: a profile without the package shows the file values, which must equal
  the oracle.

**The enabled reopen never catches it.** GridCraft recalculates on open (`lib.rs:337`), so the fault is overwritten
before anything reads it. Ablation shows the clauses are needed: with File and Absent both removed,
`FileDisplayWriter`, `Digits15Writer`, `Digits16Writer`, `LocaleCommaWriter`, `ErrorAsText` and
`DropTailOnAbsentReopen` all pass. With either one kept, all of them fail. The digit writers need a value of 17
significant digits. C2's slope 9/7 = 1.2857142857142858 is one, and the held admission requires one in every state.

**Credited, on paper.** It depends on the adapter change that keeps the spill-child values on a package-absent
reopen. Without that change, the absent readout has nothing to read for E2.

### Probe (measured)

**Source and build.**

- **Source:** `~/.cache/p17-1213/probe/src/main.rs`, 1,220 lines of dependency-free Rust with no comments.
- **SHA-256:** `8e449dddf44455d3f100894f0a3f5d570885ea742f04859be29f6caa68cc87fe`.
- **Build:** `TMPDIR=~/.cache/p17-1213/tmp CARGO_TARGET_DIR=~/.cache/p17-1213/target cargo build --release --offline -j 3`.
- **Self-checks:** `rat_f64` agrees with f64 division on 1/3, 2/3, −5/7, 123456789/1000, −7/10 and 1/10. `num` matches
  craft-libs' own test values: 3, 0.1, 1E20, 1.5E-7 and −0 written as 0.

**What it models.**

- **Oracle:** an exact LAD fit over every vertex pair, in i128 rationals. It refuses a non-unique optimum, then
  rounds each coefficient correctly to binary64.
- **Dependent:** F2 = `snap_add`.
- **Host:** a calculation cache, dependent dirtying, Undo snapshots, the xlsx writer (`num()`), an absent reader that
  keeps the file values and an enabled reader that recalculates.
- **Wrong implementations:** each one changes a single behaviour.

**Runs.** `p17probe 1213` (output `~/.cache/p17-1213/run5.txt`) admitted 8 draws from 287 candidates:
seeds 1256, 1274, 1288, 1384, 1388, 1402, 1444 and 1499, with n = 8, 8, 7, 7, 9, 7, 9 and 8. Seeds 777, 99991
and 20261213 also print `RESULT PASS`, admitting 8 draws from 163, 234 and 215 candidates.

**Feasibility witness (seed 1256, every drawn value).**

- **Inputs:** n 8, x 45707, 45670, 45721, 45695, 45687, 45674, 45703, 45676, y 136, −415, 102, −378, 134, 237, 124, 495
  and H2 45670.
- **1900 book:** a = 503849/9, printed as 55983.22222222222 (`40EB55E71C71C71C`). b = −11/9, printed as
  −1.2222222222222223 (`BFF38E38E38E38E4`, 17 digits). F2 = 164.33333333332848.
- **1904 twin:** a = 162589/3, printed as 54196.333333333336, with the same b.
- **Walk** (class = x index 0–7, then y index 8–15): (14, −60), (15, 28), (8, −54), (7, 45679), (2, 45672), (12, −458),
  (13, −375), (4, 45723), (0, 45685), (3, 45724), (5, 45715), (10, −297), (11, −45), (6, 45687), (1, 45727),
  (9, −190).
- **Undo:** then the third value 65 for class 9.
- **Return:** (9, −415), (1, 45670), (6, 45703), (11, −378), (10, 102), (5, 45674), (3, 45695), (0, 45707),
  (4, 45687), (13, 237), (12, 134), (2, 45721), (7, 45676), (8, 136), (15, 495), (14, 124).

**Fixed-case values (all recomputed by the probe).**

| Case | Values |
|---|---|
| C1 | (1, 2, 11), then (3, 2, 13), then (1, 3, 16) |
| C2 | b = 9/7 is `3FF4924924924925`, and toward-zero rounding gives …856. F2 is 7.428571428571429. The step gives (1, −1, −4) |
| C3 | 1900: 22685, −0.5, −15. 1904: 21954, −0.5, −15 |
| C4 | Each of the five inputs refuses: text, blank, all x equal, a non-unique optimum and a ragged range |
| C5 | a is `C04E2AAAAAAAAAAB`, b·H2 is 60.33333333333333, plain addition gives −7.105427357601002E−15, and the snap gives 0 |
| C6 | a = 21267800/5789, printed as 3673.8296769735707. b = 604/5789. F2 is 8561.12765589912. The first eight rows alone give 64540928/17321 and 1288/17321 |

**Wrong implementations (all fail 8 of 8 runs; columns are the cases that fail in every run).**

| Mutant | Kind | Cases | Readouts | Held alone |
|---|---|---|---|---|
| DoNothing (null) | guest | all | all | 8/8 |
| OlsGuest (least squares) | guest | C1–C6, H | all | 8/8 |
| NaiveF64Guest (intercept from the rounded slope) | guest | **H only** | live | 8/8 |
| TruncGuest (round toward zero) | guest | C2, C5, C6, H | all | 8/8 |
| SwapArgsGuest | guest | all | all | 8/8 |
| DisplayStore | host store | C2, C5, C6, H | all | 8/8 |
| FileDisplayWriter (hard counterexample) | writer | C2, C5, C6, H | file, absent | 8/8 |
| Digits15Writer, Digits16Writer | writer | C1–C3, C5, C6, H | file, absent | 8/8 |
| LocaleCommaWriter | writer | C2, C3, C5, C6, H | file, absent | 8/8 |
| StaleDependent, DependentBeforeSpill (recalc order) | dirtying | C1, C2, H | live, file, absent | 8/8 |
| DirtyOnChildOnly | dirtying | **C1 only** | live, file, absent | 0/8 |
| DirtyOnAnchorOnly | dirtying | **C2 only** | live, file, absent | 0/8 |
| CacheKeyYOnly, CacheKeyDisplayDates, EpochConvert | key, epoch | C3, H | all | 8/8 |
| IsoDateAs1900 (t="d" read in the 1900 system) | reader | **C3 only** | live | 0/8 |
| CacheKeyRevision (Undo restores the key) | key | all | all | 8/8 |
| CacheKeyPrefix (ignores the last cell) | key | **H only** | live | 8/8 |
| CacheKeyFirst6 | key | **H only** | live | 8/8 |
| CacheKeyAddress | key | C1, C2, H | all | 8/8 |
| TextCoerce, BlankAsZero | adapter | **C4 only** | all | 0/8 |
| ErrorAsText | writer | **C4 only** | file, absent | 0/8 |
| SharedStringReadAsNumber | reader | **C4 only** | enabled | 0/8 |
| SharedStringNumber (numbers read back as text) | reader | C1–C3, C5, C6, H | enabled | 8/8 |
| DropTailOnAbsentReopen (today's sheet_read.rs:986-1000) | reader | C1–C3, C5, C6, H | absent | 8/8 |
| VerticalSpill | host | C1–C3, C5, C6, H | all | 8/8 |
| NoSnapDependent | dependent | **C5 only** | all | 0/8 |
| RangeTruncate8 | adapter | **C6 only** | all | 2/8 |
| SpillCompareTolerance (T2 with a 1e−9 relative compare) | dirtying | passes 8/8 | — | declared uncredited |

The table holds 31 wrong implementations plus the reference and the declared survivor. Each cell in the "Held alone"
column says in how many runs the held clause alone catches the mutant.

**Ablation by case clause.** Each line lists the mutants that pass at least one run once that clause is removed:

- C1: DirtyOnChildOnly.
- C2: DirtyOnAnchorOnly.
- C3: IsoDateAs1900.
- C4: SharedStringReadAsNumber, TextCoerce, BlankAsZero and ErrorAsText.
- C5: NoSnapDependent.
- C6: RangeTruncate8.
- H: CacheKeyFirst6, NaiveF64Guest and CacheKeyPrefix.

**Ablation by readout:**

- **Live:** IsoDateAs1900, CacheKeyFirst6, NaiveF64Guest and CacheKeyPrefix escape.
- **Absent:** DropTailOnAbsentReopen escapes.
- **Enabled:** SharedStringReadAsNumber and SharedStringNumber escape.
- **File alone:** nothing escapes, because the absent readout duplicates it on values.
- **File and Absent together:** the six writer and tail faults escape.

The File readout still earns its place. It is the runner-side check (`obs.file_fields`). The Absent readout depends
on an adapter change.

**Sensitivity (item 3).** Each one-cell edit was tried over its draw range, x in [min−60, min+120] and y in
[−500, 500]. Only 53.5–66.0% of them change a or b (seed 1388: 5,682 of 10,620; seed 1256: 6,230 of 9,440).

### Spreadsheet fault classes the checklist lacks

Each class below is named by no MX3 item. All six would have escaped a row written from the checklist alone, and each
has a probe mutant that only its clause catches.

1. **Output components moving alone (MX3 N3 on outputs).** A spill has several cells, and a host may dirty dependents
   per cell. Held admission requires every step to change both coefficients, so it never produces a step where only
   one moves. C1 (a moves, b keeps its bits) and C2 (b moves, a keeps its bits) close this. The C1 step must be one
   multi-cell transaction. Item 5's "one edit at a time" cannot produce an intercept-only change from single-cell edits
   that keep the slope.
2. **A recalculate-on-open reader hides writer faults.** Item 11 binds "every field the app's own reader consumes on
   reimport". GridCraft's reader at the pin consumes no spill-child value (`sheet_read.rs:986-1000`) and recalculates
   on open. Read literally, item 11 therefore binds nothing for E2, and the hard counterexample passes. Two things
   close it: binding every cached value field (MX3 N10), and a package-absent reader that consumes them
   (persistence.md:682).
3. **Native arithmetic rules at the dependent.** The root snap to zero (`arith.rs:18-22`) makes a correct host fail
   a reference that uses plain addition. This is the "correct host fails the row" class of X70r, and C5 forces it.
   The checklist has no item saying the oracle must model the native dependents' arithmetic.
4. **Date system as a conversion and a cache key.** The same displayed dates are stored 1462 apart. A key built from
   displayed values, a 1900 conversion or an ISO reader that ignores `date1904` each gives a wrong intercept. C3
   closes these, together with the twin sink in H. Item 2's closed list would name the date system only if the writer
   knew it mattered.
5. **Cell type round trip.** Text against number against error, and shared string against inline: a refusal must stay
   a refusal after save and reopen, and a number must not come back as text. C4 closes this, with the enabled readout.
6. **Decimal text digit count.** The writer's identity holds only with 17 significant digits. A 15-digit writer (the
   display rule) or a 16-digit writer passes every value that needs fewer. Item 9's "levels not exact in reduced
   precision" is the nearest rule, and it would have to be read as "values that need 17 significant digits", as the
   admission does.

**Declared rather than closed.**

- **Robustness of the statistic** (item 3's wording, above).
- **Settings that legitimately round:** precision as displayed and manual calculation. Both are held off and
  uncredited.
- **CSV's 15-digit writer.**
- **Locale input parsing.**
- **Transaction granularity beyond C1.**
- **Volatile functions:** they do not apply to this row.
- **`SpillCompareTolerance`:** with integer inputs a 1e−9 relative compare never hides a credited change, so it
  survives and is declared.

### Validation (measured, 20:20–20:23 UTC)

All commands ran from plugins-home on the scratch copy `~/.cache/p17-1213/scratch/plan/{joins,gates,work}`, with
this folder's gridcraft.tsv and manifest installed.

- **`xtask joins docs <scratch>/joins`:** exit 0. Against `xtask joins docs` on the installed joins (exit 0), the
  gridcraft line is unchanged: 100 rows, 4 paper, 73 partial, 23 blocked, 104 missing operations, 100 shapes and 0
  repeated nulls. The only differences are seam usage for GC-04 (83 to 84), GC-09 (9 to 10) and GC-15 (59 to 60).
- **`xtask seams <scratch>/joins ..`:** `seams 780 verified`, exit 0.
- **`--gates gridcraft` without reviews:** exit 1, "review RB89-gc-review.md: No such file".
- **`--gates gridcraft` with two stand-ins:** each stand-in's only verdict line is
  `Verdict GC102: accept 58abab4521442c79`. Exit 0, `GG1/GC-R1 1`.
- **Stale hash:** a stand-in accepting a different hash (0000000000000000) gave exit 1 in the first validation pass. The stand-ins
  were then deleted.
- **Held clause removed:** the scratch joins fail with "converted acceptance needs a held: case whose input is drawn
  after freeze".
- **Hash:** `xtask joins docs --hash gridcraft GC102 docs/system/plan/work/P17-gridcraft-gates` prints
  `58abab4521442c79`.

The installed joins and gates were not edited.

### The README recipe for a new app (measured on this row)

- **Steps 1–6 did not apply.** GridCraft is already registered, sampled and joined.
- **Steps 7 and 8 were enough to write the row and the manifest.**
- **What the recipe leaves out:**
  - **Pin choice.** seams.tsv pins GridCraft at `607466faeaf4`, while the brief and the row cite `b47485df8184`.
    The recipe does not say which pin a converted row's file:line citations use. Both work today only because the
    cited symbols are unchanged between them, and that was not checked line by line.
  - **Second-repo conversions.** The `num()` conversion lives in craft-libs, a second repository. The recipe's trace
    step says "at the app pin" and does not mention following the lock file into a shared library.
  - **No-cache case.** Item 8's guidance has no spreadsheet form. The recipe does not say what to do when the app has
    no result cache yet (T1 here). The row treats the adapter's cache as a tier to be built.

### Not verified (hypothesis)

- **No GridCraft code ran.** No adapter, guest, runner or xlsx file existed. The probe models GridCraft's behaviour
  from the cited source. The probe's writer is a copy of `num()`, and its reader of `parse`.
- **The adapter does not exist at the pin.** Package binding, the T1 cache, the package-absent reader, and the
  formula text that names a package all need it. So does `Error::invalid` mapping to `#VALUE!`, which the row
  states. That mapping is consistent with `sheet_write.rs:797-802`, but no code fixes it.
- **The `<f>` text for a package-qualified function has no spelling at the pin.** The row binds it by round trip
  through the app's own reader, not by literal text.
- **The ISO-date fixture is asserted from `sheet_read.rs:934` and the reader order at `read.rs:358-363`.** No
  fixture file was built.
- **Uniqueness is the oracle's.** A product median regression may return one of several optima where the row's
  frozen entry refuses.
- **Line numbers were read at `b47485df8184`.** The seam symbols were verified at `607466faeaf4` by `xtask seams`
  only.
- **Several marks are one writer's judgment:** the checklist marks, the "nothing to say" call on item 8, and the
  class list. The round-1 acceptance claim is untested until RB89 and RB90.
