# P17 · GridCraft GC102 converted under X66, the MX3 checklist and amended X70

**13 December 2026, 20:04–20:26 UTC · writer P17 (Opus High) · proposal only, not committed.**
Only GC102 changed. [gridcraft.tsv](gridcraft.tsv) differs from the installed join in one row (2 diff lines). GC102's
seams, refusal, saved, acceptance, status and evidence cells changed. Its operations, scopes, ui, compute and
comparison cells did not. [gates-gridcraft.tsv](gates-gridcraft.tsv) proposes **GG1/GC-R1** at hash
**`58abab4521442c79`**, with reviews RB89-gc-review.md and RB90-gc-review.md.

## Answer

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

## Choice of row

GC102 is a `table.function` (median regression) that needs no grants. Its guest returns an exact, checkable pair, the
intercept and slope. GridCraft stores the pair as a 1×2 spill, feeds it to a native dependent, recalculates it after
every edit and after Undo, writes it to xlsx and reads it back on reopen. The other candidates, GC025, GC032, GC105,
GC110 and GC124, each add a job, a dialog or a connector sink. GC102 also keeps the study's original numbers (1, 2,
11 / 13 / 16) as case C1.

## Trace (checklist item 1)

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

## The checklist, item by item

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

## Hard counterexample: displays the right value, stores a different one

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

## Probe (measured)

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

## Spreadsheet fault classes the checklist lacks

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

## Validation (measured, 20:20–20:23 UTC)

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

## The README recipe for a new app (measured on this row)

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

## Not verified (hypothesis)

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
