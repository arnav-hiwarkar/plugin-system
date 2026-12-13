# RB185 · MaterialCraft MN112 round 5 · correctness review

Reviewer RB185, 13 December 2026, 22:47–23:00 UTC. Role: correctness.
Candidate: [MN112](P12-materialcraft-gates/materialcraft.tsv#L40), hash `c8b61a3775d459bf`. I printed it from
plugins-home with `tools/xtask/target/debug/xtask joins docs --hash materialcraft MN112
docs/system/plan/work/P12-materialcraft-gates`, at commit cb1c8f4, before and after the lead committed the round.
Report: [report.md "Round 5"](P12-materialcraft-gates/report.md) (P12e). I read the row first and then the report. I
did not read the writer's scratch.

## Answer

No rejecting finding. I found no wrong host or guest that passes every case, held clause, walk step and null
with probability above 0.05 over eight admitted draws, outside what the row declares uncredited. The previous
round's rejecting finding is closed: the s132 draw band is gone. The brief's hard counterexample is caught by fixed
checks.

Two residuals are covered only by the row's general uncredited clauses. They are not named one by one (findings
F1 and F2). I recommend a one-line wording fix for each. Neither one blocks the row.

## Probe

Probe: `~/.cache/rb185-1213/probe` (dependency-free Rust, no comments). It was built with `cargo build --release
--offline -j 3`, with TMPDIR and the target directory inside `~/.cache/rb185-1213/`. It runs in about 2 s.

| File | SHA-256 |
|---|---|
| `probe/src/main.rs` | `d1c7609a2515584548a1054260bbea8f4c10365dedc94f4515b49af4fb3f5fbb` |
| `probe/Cargo.toml` | `7a5ac0c2676a5b5d3491f5a4f4225ca8c830beae3c188875e574dc722470142c` |
| `out.txt` | `51b484a3d2f9ee3069ff2092e0a94d33d334d3253a48123a64850426690a4f9c` |

The probe builds the G2 planes in f64 from the f32 constants: genA, genB, the reserved cells and stamps, M, N and
D. It does this at 64 and 128 px for each of the 19 witness states. It rounds one input at a time under three
rules (0.005 grid, 0.01 grid, binary16) and five modes (nearest ties-even, nearest ties-away, floor, ceiling,
toward zero). It reports min over S of max over pixels of max(|ΔN|, |ΔD|). It then checks joint two-input guests
against the fixed weight samples: 6,693 samples, made of case 9 pairs and reversals, power-of-two neighbours,
case 7 pairs, (0.3, 0.7), case 2 and 3 pairs, the base control and the 19 witness states.

I model the unconditioned draw with the row's ranges and separations and the last-class rule. The model uses
SplitMix64 with root 0x5242313835 and 20,000 trials of eight draws. It ignores the geometry and transition
admission (limit L2). A state kills a guest when |ΔN| > 1e-5. The comparison tolerance is 1e-5. The weight test
uses |Y − X| = 2 in reserved cells 2 and 3.

## Check first

### 1. Witness margins and carriers: confirmed

- All 19 witnesses reproduce the report's f32 bits, positions above a 0.005 multiple, binary16 ulp fractions and
  gaps. Every cell in the report table matches the probe to the printed digits. One example: g 0.1033 is
  `3dd38ef3`, 0.4672 ulp, with binary16 gap 2.2811e-5.
- The smallest credited gap over all **five** modes is **2.281070e-5**, for g 0.1033 under binary16 nearest or
  floor. That is the same as the writer's three-mode minimum. It is 2.28 times the 1e-5 tolerance. The reference
  error the writer measured is at most 2.38e-6, which leaves 2.04e-5 (paper). It also clears the row's 2e-5 credit
  bar.
- Carriers: the probe takes 0, 0.25, 0.5, 0.75 and 1 through 3 rules × 5 modes, and the maximum change is 0. Every
  carrier is exact on both grids and in binary16, as claimed.
- Coverage counts hold. One witness per binary16 binade is met by each draw range: g [0.05, 0.95] has 5, o
  [0.2, 0.8] has 3, h [0.4, 0.6] has 2, q [0.55, 0.8] has 1, wA and wB [0.1, 0.9] have 4 each. That makes 19.
- Nit N1: the row says binary16 rounding of g below 0.0625 "moves N by at most 1.2e-5 here". For nearest and
  floor that is right: 1.1954e-5. Ceiling moves N by **1.2460e-5** (D 9.3453e-6). The cell is uncredited anyway, so
  nothing changes. "At most 1.25e-5" would be exact.

### 2. Coverage of one-input rounding inside a binade or sub-interval with no witness: declared

- The hashed line says: "Binary16 rounding of g below 0.0625 … is uncredited, and so is rounding confined to an
  interval that holds no witness." That is in column 10 of line 40, under hash `c8b61a3775d459bf`.
- That clause is wide on paper, so I measured how much it gives away inside the draw ranges. Take a binary16
  nearest guest for each of g, o, h, q, wA and wB that rounds everywhere **except** within 1e-3 of every witness
  of that input. That is the widest interval class that holds no witness. Each such guest passes eight fresh draws
  with probability **0.0000** (4,000 trials each). The draws catch it even though no fixed check does. So inside
  the draw ranges the declared class costs nothing.
- Outside the draw ranges but inside the credited weight range [0, 1], the clause does matter. A guest that rounds
  wA to binary16 (nearest) only on [2^-14, 1/16) passes all 345 fixed samples there (max |ΔN| 5.96e-8). It also
  never fires on a draw. It is declared by the clause above, but case 9's sentence "credit bands wider than the
  maximum gaps of … 1/64 per weight" reads as if it credits it (finding F2). Floor and ceiling versions of the same
  guest are killed by the case 9 power-of-two neighbours (2.44e-4 and 4.88e-4).

### 3. Ties-away and directed rounding: all killed and credited

- At every credited witness, all five modes give a gap above 2e-5: nearest ties-even, nearest ties-away, floor
  (= toward zero for these positive values) and ceiling (= toward +inf). Minimum by mode: nearest 2.2811e-5, floor
  2.2811e-5, toward zero 2.2811e-5, ties-away 2.2811e-5, ceiling 2.6017e-5 (all at g 0.1033).
- Ties-away equals ties-even at every witness, because no witness sits on a binary16 tie (0.4576–0.4896 ulp).
  The wA/wB 0.6975 witness is within 1e-8 of a 0.005-grid tie. Both tie rules still move the weight by 0.0025 there
  (gap 1.3960e-3; ceiling 1.3887e-3). The writer's "ties-away not modelled" is therefore conservative. The row's
  "by floor, ceiling or nearest" covers both tie rules at these witnesses. Stochastic rounding is not deterministic
  and the row does not claim it.

### 4. Admission (X70(7)): no remaining rule reads a rounding outcome

- `0.0005 from every multiple` and `not exact in binary16` no longer appear in the row (grep count 0). The row now
  says "No draw is conditioned on a value's distance from a grid or on binary16 exactness."
- The redraw rule is: "Redraw the whole tuple only for the stated range, separation, order, transition, endpoint
  or geometry requirements computed from the independent reference … Do not filter draws by any mutant." Walk
  and third values inherit "base ranges" only.
- Two remaining admission terms touch other mutants, but neither is a rounding outcome:
  - The class-7 old-size resample tail is a stale-resample comparison. AX2 classed it b, allowed.
  - The reserved-cell bounds are taken "after storage". That is the pinned correct F32 store, which is part of the
    reference and not a fault.
- The fixed case 10 "admit only if" applies to fixed constants, not to draws.
- So the AX1/AX2 class-c finding is closed.

## Hard counterexample: two inputs rounded to binary16 only when both lie in the same binade

**Weights (wA, wB), any shared binade: fails, deterministically.**
- The wA witness 0.3778 has carrier wB 0.25, and both are in [1/4, 1/2). The guest fires there and moves N by
  1.4521e-4 (nearest and floor) or 1.6450e-4 (ceiling). The wB witness 0.3778 with carrier wA 0.25 does the same
  thing mirrored.
- Case 9 also kills it: in the power-of-two pairs (a, a) at subnormal a, both weights round to binary16 zero. The
  zero total then refuses, so the step fails.
- On the draws alone it passes with probability 0.008.

**Plane inputs (X, Y) per pixel, any shared binade: fails.**
- At the fixed G2 base control (64 px), it fires on 1,190 pixels and moves N by up to 2.3844e-4.
- Restricted to one binade: [1/2,1) 2.3844e-4, [1/4,1/2) 1.1566e-4, [1/8,1/4) 5.9001e-5 and [1/16,1/8)
  2.2088e-5. All are killed.
- [1/32,1/16) gives 1.2e-6 (one pixel), which is below tolerance. The row does not credit it ("errors that never
  exceed 1e-5").

So the single-input witnesses alone would not catch the weight version. One carrier state does hold two inputs in
one binade ([1/4,1/2): 0.3778 with 0.25), and that state catches the any-binade guest. It covers only that one
binade pair, which leads to F1.

## Findings

**F1 (residual, not rejecting): joint weight rounding confined to one binade pair other than [1/4,1/2)².** These
guests round both wA and wB to binary16 only when both lie in one named binade.

| Joint binade | Fixed checks | Pass probability, eight draws | Notes |
|---|---|---|---|
| [1/8,1/4)² | max ΔN 0 | **0.953** (all three modes) | |
| [1/16,1/8)² | max ΔN 0 | 1.000 | Draw separation \|wA − wB\| ≥ 0.1 makes this unreachable in draws, but it is inside the credited weight range |
| [1/2,1)² | max ΔN 0 | 0.033 | Below 0.05, but my draw model ignores admission (L2) |

A host joint (g, o) rounding in [1/8,1/4)² passes with about 0.75. That figure uses an approximate share model,
and g and o sit on two different host nodes.

All of these are two-axis conditional faults. They fall under X71 ("unproved pairs … are uncredited") and the
row's "No credit for unsampled conditional combinations beyond these controls". They are inside the declared
residuals, so the stop condition does not reject. The row names "faults that depend on three or more classes"
explicitly, which can suggest that pairs are credited. Suggested sentence: "Rounding conditioned jointly on two
inputs' binades is uncredited, except wA or wB with the other weight at the carrier 0.25 in [1/4,1/2)."

**F2 (residual, not rejecting, pre-existing since round 4): reduced arithmetic that is exact on the case 9 grid.**
- Every guest input outside [0, 1] is an exact code in every case and draw. Above 1 the only values are 1.5 and
  the k/128 grid. Below 0 they are −0.5, the k/128 grid and case 6's c2 and (z − 0.125)/0.75 near −0.1667.
- k/128 needs 8 significant bits, so every grid value is binary16-exact (paper arithmetic).
- So a guest that rounds X and Y to binary16 (or to any 1/128-aligned grid) only when the input is above 1, or in
  [−0.5, −0.25), passes every check with probability 1.
- The same holds for weight rounding confined to [2^-14, 1/16) (section 2).
- The row's "open equal-gap bands … uncredited" (case 9) and "rounding confined to an interval that holds no
  witness" both cover these. But case 9's "credit bands wider than the maximum gaps of 1/128 grey and 1/64 per
  weight" reads as crediting them.
- Suggested sentence: "Band credit on the case 9 grid covers only faults that change some grid sample. Binary16
  or 1/128-aligned rounding of port values outside [0, 1] and of weights below 1/16 is uncredited."
- The other fix is to offset the case 9 grey and weight grids off binary16-exact codes. That adds rows to the
  plate and is not needed for this verdict.

**N1 (nit):** the 1.2e-5 figure in section 1.

## Earlier findings

- AX1/AX2 class c (s132 grid and binary16 band in admission): closed (section 4).
- RB62 and RB63 findings stay closed as in round 4: the case 7 ladder, near-tolerance plates, small totals,
  route control and printed draws. Only the seven listed phrases changed. RB91 and RB92 accepted the rest. I did
  not re-derive them.
- AX4 (Switch snap): refuted at `nodes/src/ops.rs:369-387`, plugins-materialcraft `66008fcf601f`. It is not in
  scope here.

## Feasibility

The report prints eight admitted draws. Each has its seed, every value, the order and the margins, with 4 to
1,782 candidates per draw (5,322 in total). Every draw's last class is in {pA, g, o, wA, q}, as required. I
spot-checked the walk ranges and separations of the printed weights and q values against the row; they hold. I did
not replay the admission (that is RB186's job). On paper the seed is feasible.

## Limits

- L1: this is a paper and f64 model. No MaterialCraft host, guest, GPU, EXR writer or runner ran. ΔN and ΔD are
  reference differences.
- L2: my draw model applies the ranges, separations and last-class rule only. It does not apply the
  geometry/transition admission, which rejects most candidates (report: 665 per admitted draw for draw 1). If
  admission correlates with weights, the 0.033 figure for [1/2,1)² could move. F1 is uncredited either way.
- L3: the (g, o) joint model uses the share wA/(wA + wB) at the state's wA and genA swept over [0, 1]. It does not
  use the actual plane.
- L4: I did not recompute the 34-entry catalogue or the 54-guest ablation. I checked only the 19 witness rows
  and the five-mode extension.
- Times are UTC from `date -u`.

Verdict MN112: accept c8b61a3775d459bf
