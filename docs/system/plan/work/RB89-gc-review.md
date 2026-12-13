# RB89 · GridCraft GC102 round 1 · correctness review

- **Reviewer:** RB89 (claude-opus-5-5 high), independent correctness review.
- **Window:** 20:35 to 20:52 UTC on 2026-12-13 (`date -u`).
- **Row:** `GC102` in `plan/work/P17-gridcraft-gates/gridcraft.tsv`, hash `58abab4521442c79`. The hash was printed by
  `tools/xtask/target/debug/xtask joins docs --hash gridcraft GC102 docs/system/plan/work/P17-gridcraft-gates`.
- **Gate:** GG1/GC-R1 (`gates-gridcraft.tsv`).
- **Method:** I read the row, the pinned GridCraft source and the rules first. I wrote findings F1 to F7 from my own
  probe before I read the writer's `report.md`. I read the writer's probe output only through the report.
- **Pins:** gridcraft `b47485df8184`, read with `git --no-lazy-fetch show`. Nothing was built in any app checkout.

## Verdict in one paragraph

All 17 fixed values in the row reproduce bit for bit. The narrow hard-counterexample claim holds: a per-cell 1e−9
relative compare cannot hide a credited change, because the smallest one is 2.0332e−9 (proved below and achieved
at 2.038e−9). The defence still fails, for two reasons:

- A spill shortcut with any per-cell relative tolerance from 2.04e−9 to 1e−4 passes every case and every simulated
  walk. Its eight-draw pass probability is 1.0 over 1,000 simulated draws. It also hides a credited edit that I
  constructed.
- A 1e−9 compare read as absolute, or relative to the spill's largest cell, also hides that edit.

The row also never issues Redo or a multi-step Undo (X71(a)), and never moves a fit into or out of an error.
Verdict: reject.

## Recomputation (measured)

Probe: `~/.cache/rb89-1213/probe/src/main.rs`, SHA-256
`b7b1063e4b7b8142b59201d6facb6f9b08eb9d106d80a2d0b7b02cafccc597dd`. It is dependency-free Rust with no comments.
Built with `TMPDIR=~/.cache/rb89-1213/tmp CARGO_TARGET_DIR=~/.cache/rb89-1213/target cargo build --release -j 3
--offline`.

The probe was built three times. Each rebuild only added a mode, so earlier modes keep the code they ran with.

| Case | Row says | Probe (`run2.txt`) |
|---|---|---|
| C1 | 1, 2, 11 → 3, 2, 13 → 1, 3, 16 | same |
| C2 | E2 `3FF4924924924925`, toward zero …924, F2 `401DB6DB6DB6DB6E`; then 1, −1, −4 | same |
| C3 | A 22685, −0.5, −15. B 21954, −0.5, −15 | same (635180/28 and 614712/28) |
| C4 (c), (d) | #VALUE! | both refuse (all x equal, tied optimum) |
| C5 | a `C04E2AAAAAAAAAAB`, b `3FD5555555555555`, b·H2 60.33333333333333, plain add −7.105427357601002e−15, F2 0 | same |
| C6 | a `40ACB3A8CB6B9776` (21267800/5789), b `3FBAB5C068B79BE2`, F2 `40C0B89057074BEE`; first eight rows give 64540928/17321 and 1288/17321 | same (the probe prints these fractions unreduced: 106339000/28945, 3020/28945, 129081856/34642 and 2576/34642) |

**Cited lines.** I diffed every cited GridCraft file between `607466faeaf4` (the commit xtask seams checks) and the pin
`b47485df8184`:

- Files: `calc/src/eval.rs`, `calc/src/recalc.rs`, `calc/src/recalc/pass_host.rs`, `core/src/arith.rs`,
  `core/src/value.rs`, `engine/src/cmd.rs`, `engine/src/cmd/edit.rs`, `engine/src/cmd/edit/cell.rs`,
  `engine/src/cmd/file.rs`, `engine/src/lib.rs`, `model/src/workbook.rs`, `numfmt/src/lib.rs`,
  `xlsx/src/read.rs`, `xlsx/src/sheet_read.rs`, `xlsx/src/sheet_write.rs` and `xlsx/src/write.rs`.
- Result: all are identical between the two commits, so no cited line differs.

**Spot checks.**

- `spills_as_before` is at pass_host.rs:204 and is called at recalc.rs:684.
- `snap_add` is at arith.rs:18-22.
- `date1904="1"` is written at write.rs:513-514, and `fullCalcOnLoad` at write.rs:562-563.
- `fn undo` is at edit.rs:195 and `fn redo` at edit.rs:220.

## Hard counterexample: a 1e−9 tolerance on "did the result change"

**Claim (row).** A spill shortcut with a 1e−9 relative tolerance changes an output by less than any credited edit can.
It is therefore uncredited.

**Bound (paper, checked numerically by `bound_check`).** Credited inputs are integers with x in [0, 46842] and y in
[−500, 10000].

- **Slope.** Two fits with different slopes p1/q1 and p2/q2 satisfy |Δb|/|b| ≥ 1/(q·|p|) ≥ 1/(46842·10500) =
  **2.0332e−9**.
- **Intercept with the slope unchanged.** Let the shared slope be p/q, reduced. Then Δa is a multiple of 1/q. The
  lower-x basis point gives |a| ≤ 10000 + 10500·(46842−Q)/Q. Over Q, the relative change is ≥ **2.0332e−9**.

**Achieved (measured).** Witness C7, slope only:

- Before: x = 0,0,0,0,46757,46815,59 (n 7), y = −500,−500,−500,−500,9980,9993,−500 and H2 46842.
- Edit: only A8 changes, from 59 to 57.
- Why it moves the slope: four copies of (0,−500) pin the line through that point. The slope is the x-weighted
  median of the slopes from it, and the edit moves the median from 10480/46757 to 10493/46815. These two fractions
  are Farey neighbours.

| Cell | Before | After |
|---|---|---|
| D2 | −500 | −500, same bits |
| E2 | 0.22413756229013837 (`3FCCB08A25EBAFF4`) | 0.2241375627469828 (`3FCCB08A26E6D717`) |
| F2 | 9999.051692794661 (`40C387869DDE9741`) | 9999.051714194167 (`40C387869E921A58`) |

- The relative change of b is 2.0382e−9.
- A shortcut that skips F2 leaves it wrong by 2.14e−5.

**Achieved (measured).** Witness C8, intercept only:

- Before: x = 0,0,0,0,46841,100,200, y = 10000,10000,10000,10000,10001,9999,10002 and H2 46842.
- Edit: every x is raised by 1 in one transaction, which C1 already does for y.

| Cell | Before | After |
|---|---|---|
| D2 | 10000 | 9999.999978651182 (`40C387FFFF4CE9C3`) |
| E2 | 1/46841 (`3EF662C7A01DE7F7`) | same bits |
| F2 | 10001.000021348818 (`40C3888000B3163D`) | 10001 (`40C3888000000000`) |

- The relative change of a is 2.135e−9.

**Ruling.**

| Reading of "1e−9 relative" | Hides a credited edit? | Witness |
|---|---|---|
| Per cell, \|Δ\| ≤ 1e−9·max(\|old\|,\|new\|) | No. The bound is 2.0332e−9, so the row's claim holds, with a 2.03× margin | — |
| Absolute, \|Δ\| ≤ 1e−9 | Yes. In C7, Δb = 4.57e−10 | C7 |
| Relative to the largest spill cell | Yes. In C7, Δb/\|a\| = 9.1e−13 | C7 |

The claim is proved for the per-cell reading and refuted for the other two. The row does not say which reading it
means.

## Findings

### F1 (important, escapes): any spill-compare tolerance from 2.04e−9 to 1e−4 passes the row

**The fault.**

- A host whose T2 compare (`spills_as_before`, pass_host.rs:204-214, reached from recalc.rs:684) or anchor compare
  (`cell.value != value`, recalc.rs:670) treats values within a per-cell relative τ as unchanged.
- The same fault with an absolute τ, or with τ relative to the largest spill cell, as in the ruling above.

**Why it passes.**

- Every walk step must change a, b and F2.
- Every return step must change something.
- In 1,000 completed simulated walks, no return step changed exactly one of a or b.
- The smallest per-cell relative change of any step in S1 or S2 over those 1,000 draws is **1.068e−4**.
- C1 and C2 move single coefficients, but by 0.67 and 1.78 relative.
- Simulated pass probability over eight draws (`run2.txt`, seed 0x524238391213):

| τ | 1e−9 | 3e−9 | 1e−8 | 1e−7 | 1e−6 | 1e−5 | 1e−4 | 1e−3 |
|---|---|---|---|---|---|---|---|---|
| Draws that catch it (of 1,000) | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 36 |
| Pass probability, 8 draws | 1.000 | 1.000 | 1.000 | 1.000 | 1.000 | 1.000 | 1.000 | 0.746 |

**Why it is credited.** C7 and C8 are credited edits: n 7, integer x in [0, 46842] and y in [−500, 10000], and an
edit of x cells in one transaction. They change an output by about 2e−9 relative. So a τ = 1e−6 shortcut does not
"change an output by less than any credited edit can". It escapes an enumerated closure, which is X70's stop
condition.

**MX1 class:** "Wrong arithmetic passes a tolerance".

**Fix (one sentence).** Add C7 and C8 as fixed cases, each saved and reopened and read four ways, with the values
above. Each kills every per-cell τ ≥ 2.04e−9 on its coefficient, and both kill the absolute and spill-relative
1e−9 readings. Then change the uncredited sentence to "a compare tolerance below 2.03e−9 relative per cell".

### F2 (important, X71(a)): Redo and multi-step Undo are never issued

- **Pinned host.** It exposes `redo` (edit.rs:220-240) and a `steps` parameter on both `undo` (edit.rs:196) and
  `redo` (edit.rs:221).
- **Shared path.** Both restore a workbook snapshot and call `calc.rebuild` without evaluating.
- **What the row does.** It credits T3 but forces it only with one single-step Undo. The word Redo appears nowhere in
  the row. The ledger's X71 entry already lists GC102 among the rows with no Redo.

**The fault.** A host whose Redo restores the cells but keeps the Undo state's T1 key or cached F2. Another variant is
an adapter side table, like `host.python`, that Undo restores and Redo does not. Either passes the row.

**Precedent.** CV25 measured this class as passing 10,000 of 10,000 walks on PR071 and AE029.

**Fix.** After the walk's Undo, issue Redo, then Undo with `steps` 2 and Redo with `steps` 2. Compare the first
delivery after each, then continue with the third value.

### F3 (important, escapes): no fit ever moves into or out of #VALUE!

- **Fresh books only.** C4's five books are built and saved as single states.
- **The walk never errors.** It redraws until the optimum stays unique.
- **No other case errors.** C1 to C3, C5 and C6 never produce an error.

So no state goes from a fit to an error or back.

**The fault.** A host that leaves the old spill tail (E2 = old slope) in place when the anchor turns into #VALUE!.
Concretely, this skips the old-range removal at recalc.rs:688-693 when `new` is not an array. A host that does not
re-dirty F2 when the anchor goes from #VALUE! back to a fit has the same effect. Either passes every case. The
refusal column credits "no spill tail".

**Fix.** Start C4(a) and C4(b) from a fitted state, and add two transitions:

1. x 0,1,2,3,4 and y 1,3,7,7,9 give 1, 2, 11. Then B4 becomes the text '7, giving #VALUE! with E2 empty. Then B4
   becomes 7 again, giving 1, 2, 11.
2. B4 = 0 (y 1,3,0,7,9, which fits 1, 2, 11) is cleared to blank, then restored.

Both are four-way readouts.

### F4 (medium): a T1 key that ignores type tags passes on outputs

**The fault.** A result cache keyed on coerced values, where text '7 hashes as 7 or a blank hashes as 0. It returns a
cached numeric fit for a refused input.

**Why it passes.** C4 never follows a numeric state with an equal-valued text or blank state in the same enabled
process. The receipt check ("binds SHA-256 of … each cell's type tag") would catch it, but it is a provenance
clause and stays uncredited until X69.

**Runner observable.** X69's recomputed argument hash at each T1 hit.

**Row fix.** F3's two transitions catch it on outputs alone.

**MX1 class:** "Key omits a dependency".

### F5 (low): the formula binding is a listed cached input class, but nothing varies it

**The gap.** The closed list names "the formula binding", but every step uses one frozen MEDREG version.

**The fault.** A T1 key without the binding ID passes every output check. Only the X69 receipt hash would see it.

**Fix (either).**

- Declare the binding uncredited for cache coverage.
- Or bind a second frozen entry with different results, for example the least-squares guest under another function
  name, on S1's baseline in the same process.

### F6 (low, replayability): the walk's "drawing … until" has no bound

**What the row says.** Each walk cell draws new values "until" the optimum stays unique, the outputs stay
non-dyadic with a 17-digit value, and a, b and F2 all change.

**Measured (`run3.txt`).**

- In 441 of 500 admitted baselines, some cell has no value among 4,000 draws (x has only 61 possible values) that
  meets the condition.
- A literal runner loops forever.

**Measured (`run2.txt`, admission plus walk).**

- 1,000 of 11,492 admitted draws complete the walk (8.7%).
- Admitted draws are 11,492 of 28,953 candidates.
- Completed walks are skewed toward smaller n: 388, 401 and 211 for n = 7, 8 and 9, although n is drawn uniformly.
  I did not record the n split before the walk.

**Fix.** Enumerate each cell's finite candidate set (61 x or 1,001 y values) in seeded order. If none qualifies, the
draw fails and is redrawn.

### F7 (low, rule): admission and walk filters condition the draw

**Admission.** It requires a 17-digit value, non-dyadic outputs and values that differ from their 0.00 display.
Those filters target catalogue mutants: the 15- and 16-digit writers and the display writer. X70(7) says "admission
never conditions the draw on the catalogue".

**Walk.** Its change filters remove whole credited edit classes from the draw:

- Single-coefficient steps.
- Small-change steps (F1).
- Result-preserving edits. These are 39.9% of random single-cell edits on admitted baselines (3,159 of 7,916,
  `run3.txt`; the writer measured 53.5–66.0% changing).

No fixed case issues a result-preserving edit. I found no concrete wrong host that only that class exposes, so this is
a rule note, not an escape.

**Cheap fix.** Add one result-preserving step to C1: y at B4 goes 40 → 41 and the outputs stay 1, 2, 11.

### Nits

- **C4 inputs.** C4(a), (b) and (e) never state y ("x 0,1,2,3,4 and H2 5 unless stated"), so those books cannot be
  replayed from the row.
- **Equal x.** The refusal column says "equal x values … give #VALUE!", while the oracle refuses only when all x are
  equal. Draws with repeated x are common: a guest that refuses any repeated x is killed by draws, so this is wording
  only.
- **Numeric type attribute.** The file clause does not say that a numeric `v` carries no `t` (or `t="n"`). An E2
  written `t="str"` with the right digits meets "E2 carries only a v element" literally. The absent readout probably
  catches it as text, but I did not check craft-libs' reader for `t="str"` (unverified).
- **Intercept-from-rounded-slope guest.** No fixed case catches it (C1, C2, C3, C5 and C6 all give oracle bits). It
  dies in 985 of 1,000 simulated draws, so the eight-draw pass probability is about 0. That holds under the
  conditioned draw. Under X70(7)'s unconditioned draw the rate is unmeasured. The writer's table agrees ("H only").

## Brief items: pass or fail and the deciding clause

| # | Wrong implementation | Result | Deciding clause |
|---|---|---|---|
| 1a | Intercept updated, slope stale (or the reverse) | fails | C2 (anchor same, tail changes), C1 state 2 (tail same) |
| 1b | Multi-cell edit in one transaction mishandled | fails | C1 states 2 and 3 |
| 1c | Recalc reads the old intercept for F2 | fails | C1 and C2 F2, "evaluates F2 before the spill" |
| 2a | Writer with 15 or 16 significant digits | fails | C2 E2 (17 digits), held admission |
| 2b | Right digits, E2 written as a string | probably fails (absent readout); see the nit on `t` | file clause leaves `t` implicit |
| 2c | 1904 workbook | fails | C3 B and the fixture, S2 |
| 2d | #VALUE! saved as text | fails | C4 `t="e"` |
| 3 | Redo, or multi-step Undo, restores cells but not F2 | **passes** | none (F2) |
| 4a | Fault keyed to slope-only or intercept-only edits | fails if large, **passes if small** | C1 and C2 only, magnitudes 0.67 and 1.78 (F1) |
| 4b | Fault keyed to edits at the median position | fails | the walk edits every cell; "redraw on any failure" |
| 5 | Guest computing the exact median fit in another exact order | no false fail | one rounding of an exact rational does not depend on order; −0 → +0 and the snap are host-side |
| HC | 1e−9 relative tolerance compare | per cell: unreachable (2.0332e−9); absolute or spill-relative: **passes** | C7 needed (F1) |

## Probe runs

| Run | Command | What it covered |
|---|---|---|
| run1 | `rb89probe 200` | first build; fixed cases, bound, C7 and 200 walks |
| run2 | `rb89probe 1000` | first build, seed 0x524238391213; the same plus 1,000 walks |
| run3 | `rb89probe noop` | second build, seed 0x4E4F4F50; result-preserving share and walk failure kinds |
| run4 | `rb89probe aonly` | third build; C8 |

All outputs are in `~/.cache/rb89-1213/`.

**Simulated draw.** n is uniform in [7,9], D uniform in [45292,46752], x = D + u[0,60], y = u[−500,500] and
H2 = D + u[0,90]. The random generator is splitmix64.

**Admission.** Exactly as the row states, including the 1904 twin with a different a.

**Walk.**

- A seeded permutation of the 2n cells, with up to 4,000 tries per cell.
- One Undo, then a third value.
- A reverse return, where each step must change a, b or F2.
- S2 is evaluated with the same edits. Relative change is |Δ|/max(|old|,|new|), per cell.

**The tolerance mutant is modelled as "skip F2 when every changed coefficient is within τ".** It is analytic: no
host ran.

## Limits

- No GridCraft build, adapter, guest, runner or xlsx file ran.
- The host mutants are paper models of the pinned code paths.
- My draw generator is my own (splitmix64), not the runner's. Probabilities are estimates from 1,000 walks, and the
  4,000-try cap is my choice.
- Not checked:
  - craft-libs `842aedc3b7fd` `num()` and the sheet reader (I relied on the row and the writer's self-checks).
  - Other GridCraft cache tiers beyond T1 to T4.
  - The writer's `~/.cache/p17-1213` probe source.
- The bound in "Hard counterexample" assumes that the y spread is at most 10,500 and that the reduced slope
  denominator is at most 46,842. Both follow from the credited ranges.

Verdict GC102: reject 58abab4521442c79
