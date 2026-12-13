# RB193 · CC125 Double Offset correctness review, round 2

**13 December 2026, 22:50–23:01 UTC · reviewer RB193 · Reject.** C1 now closes RB164's MREDO fault, and C5 closes the
elevation exponent-switch fault. C6 closes RB164's exact witness for fault 3, but not the fault class. A guest that
drops the inner copy at off-diagonal centres in the decades C6 skips passes every case, held clause, walk step and
null with probability **1.00** over eight draws. The C6 coverage sentence on the hashed line is false for those
decades. Two smaller escapes and one undeclared limit are listed below.

Candidate hash, printed from plugins-home with `tools/xtask/target/debug/xtask joins docs --hash cadcraft CC125
docs/system/plan/work/P23-cadcraft-gates`: `22b00e43f5ce4bfa` (measured, 22:50 UTC). Plugins-home HEAD `280d7ba`.
CadCraft source read only with `git --no-lazy-fetch show 8273ef22d617:<path>` (checkout HEAD
`8273ef22d6170d81c2aeec8bcf5d53d9f8c02ff0`). craft-dxf read at craft-libs `85856141f162`
`crates/dxf/src/lib.rs:754-787`. No cargo ran in any app checkout.

**Order of reading.** I read the row (`cadcraft.tsv:73`) and RB164 first, then P23's "Round 2" section. I wrote no
separate pre-report notes. I grepped the report once early, for the per-entity wording that CHECK FIRST 2 names.

**Minor, row text.** The `status` field reads `partial+converted`. The brief calls the candidate `paper+converted`.
The acceptance field also lacks a space in "post-command store.After every command". Neither affects the verdict.

## Findings

### F1 · C6 skips five decades of centre, and a two-class fault lives there (deciding)

**Fault OffDiagMid.** The guest uses the reference operation, except that it places no inner copy when
`cx·cy < 0`, `10 ≤ min(|cx|,|cy|)`, `max(|cx|,|cy|) < 1000`, and `0.65 ≤ d/r ≤ 0.85`. It is RB164's fault 3 moved from
`|cx−cy| ≥ 1e4` to the middle decades.

**Result: passes every clause, P₈ = 1.00 (measured on the input support, hypothesis for the native twin).**

- **C6.** The grid values {−1e5, −1e4, −1e3, −1, 0, 1, 1e3, 1e4, 1e5} have `|cx|` and `|cy|` decades {0, 3, 4, 5}
  only (probe Q3). Decades 10^−3 to 10^−1, 10^1 and 10^2 never occur. `|cx−cy|` covers decades {0, 2, 3, 4, 5}, so
  10^1 and the sub-unit decades are missing there too.
- **C2.** P23 states C2 has 174 drawings (report.md:390). Its nets therefore vary one factor at a time. The centre
  net sits on `cx = cy`, so `cx·cy > 0`, at d/r 0.2. The ratio net sits at c = (12.5, −7.25), where `|cy| = 7.25 < 10`.
  The small steps move the centre by at most 0.1.
- **C1, C3, C4, C5.** The centres are (0, 0), (12.5, −7.25), or C5's (v−5, v), which share a sign whenever
  `|v| ≥ 10`. Every d/r there is 0.2, or C4's refused distances.
- **H1.** Distance is `q·r` with q U[0.05, 0.5]. With the radius factor 0.9, the ratio is at most 0.5556 (RB164
  computed the same bound). H1 never reaches 0.65, whatever the centre.
- **Null.** The fault does not change the do-nothing null.
- **Probe.** It fed 2,228 fixed centre × ratio inputs from C1–C6 through the fault predicate, with 0 hits. The
  sub-unit variant OffDiagSub (`1e-3 ≤ min`, `max < 1`) also had 0 hits.

**Not declared.** The row withdraws "centre bands narrower than one decade and ratio bands narrower than one pitch"
(C6). H1 withdraws "bands narrower than C2's nets". OffDiagMid spans two full decades of centre and four 0.05
pitches of ratio. C2's centre net has one point per decade, so neither withdrawal applies. The row itself claims:
"no pair of a centre cell (either sign and decade of cx, cy and cx−cy) with a ratio level is computed differently
from the twin". At decades 10^1 and 10^2 that claim is false.

**Fix.** Use every decade from 10^−3 to 10^5 in C6's cx and cy grid, both signs plus 0. That gives 19 × 19 × 21 × 2 =
15,162 drawings. A smaller alternative is a strength-2 covering array over (sign·decade of cx, sign·decade of cy,
ratio level) with a stated proof. Either way, the decade set must match the claim.

### F2 · The per-entity limit for groups 10 and 20 is in the report, not on the hashed line (CHECK FIRST 2)

The report says: "A writer that spells a group differently per entity is uncredited" (report.md:164). The row does
not say this. The C5 text claims that every group 38, 39, 43, 10 and 20 equals the twin's, "so each sign on both
sides of the 1e-10 and 1e16 exponent switches and of every decade boundary between them is spelled as format_real
spells it". RB164 already noted that report-only declarations cannot close the gate.

**Fault CopyX10Early.** The host writes group 10 of the copies (the entities inserted by the command) with the lower
switch at 1e-8 instead of 1e-10. Every other spelling matches the pin. In C5's vertex fixtures, the copies'
group 10 values are v−1, v+1, v−9 and v−11. Measured on the paper model, 0 of 408 copy group-10 values fall in
[1e-10, 1e-8). By contrast, 48 of 408 copy group-20 values fall there, because θ = 0 keeps the y coordinate at v.

In C1–C4 and C6, copy x coordinates have magnitudes of at least about 0.04 drawing units. That is a hypothesis from
the fixture values, not enumerated bit for bit. H1 draws uniform centres up to 1e5, so a copy coordinate below 1e-8
has negligible chance. P₈ ≈ 1.00. The same holds for a vertex-index variant: source vertex 2 has group 10 = v−10,
which is never a net value.

**Width of the limit.** The withdrawal needs to cover only group 10 on the copies and on vertex index 1 at the switch
values. Group 20 on all three paths and group 10 on the source's first vertex are already tested. A wider "per
entity" withdrawal gives up group 38, 39 and 43 credit that C5 actually earns, because those values are the same on
2B, 2E and 2F. A tighter fix keeps the credit: add a C5 fixture with θ = π/2, so the copies' first-vertex x equals
v as well. Alternatively, put the narrow withdrawal on the hashed line.

### F3 · Groups 10 and 20 have no net point between 1e5 and the credited coordinate maximum (CHECK FIRST 1)

**Single moved switch (all groups).** C5 catches every single moved switch on group 38. I tested 336 writers, with
the lower or upper switch moved to m·10^j for m in {1.5, 2, 3, 5, 7, 9.5} and j = −12..17. All 336 fail C5 (probe Q1).

- **Writer at 3e15.** A writer switching at 3e15 fails at the lower neighbour of 1e16: the reference writes
  `9999999999999998.0`, and the wrong writer writes `9.999999999999998E+15`.
- **Writer at more than 15 significant digits.** A writer that uses exponent form above 15 significant digits fails at
  1.0000000000000002e-10. 112 of the 168 net values have 16 or more digits.

**The gap.** The vertex net stops at k = 5, so its largest value is the upper neighbour of 1e5. H1 still credits
c in [−1e5, 1e5]², r up to 1e4 and d/r up to 0.5, so outer vertices reach about 1.15e5. Its walk allows a radius
factor of 1.3, which goes further.

**Fault Vertex10Hi.** The host spells groups 10 and 20 in exponent form from T = 1.0001e5 upward. It passes C5
(net maximum 100000.00000000001) and C6 (maximum about 100006). It also passes C2, whose centre net uses r = 5 and
whose r net sits at c = (12.5, −7.25).

H1 catches it only when a vertex passes T. A Monte Carlo upper bound for that reach uses the drawn centre, radius,
ratio, move and radius factor, with 400,000 trials per T. P₈ to pass:

| T | P₈ to pass |
|---|---|
| 1.0001e5 | ≥ 0.78 |
| 1.02e5 | ≥ 0.86 |
| 1.05e5 | ≥ 0.92 |
| 1.1e5 | ≥ 0.98 |

These figures are measured on the model, not the native runner.

A reader can argue that this falls under H1's "bands narrower than C2's nets" withdrawal. I count it as a finding,
because C5's argument is that the neighbour triple makes band width irrelevant to switch faults. That argument
needs a net point at the top of the credited vertex range.

**Fix.** Add vertex fixtures at the credited maximum, for example c = (±1e5, ±1e5), r = 1e4, d/r 0.5 and 0.9.
Alternatively, credit vertex spelling only up to 1e5 on the hashed line.

### Hard counterexample · near-tie 16-digit writer for group 38

- **As stated: not a wrong writer.** The predicate "a binary64 neighbour closer than 1e-16 relative" is never true. The
  smallest relative gap from a normal binary64 to a neighbour is 2^−53 = 1.1102e-16 (measured: minimum over 2 × 10^6
  random normals plus N). The writer is the reference on every input. It passes C5 trivially and is not an escape.
- **Strengthened: still escapes.** I modelled a writer that prints 16 significant digits, trimmed, only when the value
  has a neighbour closer than τ relative.
  - **C5.** The binary64 neighbours in C5 catch it for τ ≥ 1.1373e-16 (scan step 5e-20). At τ = 1.2e-16 the witness is
    1000.0000000000001, which the wrong writer spells `1000.0`. For τ in (2^−53, 1.1373e-16) it passes C5. At
    τ = 1.12e-16, 4 net values trigger, and none changes spelling.
  - **Fixed elevations.** All 17 fixed elevations in C1–C4 and C6 are unchanged.
  - **H1.** For z U[0.5, 100], 0.50% of values change spelling, and the reopen fails on the same values. With 16 to 32
    elevation values over eight draws, P₈ is 0.92 to 0.85.
- **Declared?** Its trigger set is a thin mantissa band near the top of each binade. That falls under H1's "bands
  narrower than C2's nets". So I do not count it toward the verdict.
- **Wording to fix.** The row should still state that C5 credits spelling at the net values and the switch positions,
  not the shortest-digit choice between them.

### C1 history surface (CHECK FIRST 4): closed

At the pin, `crates/engine/src/cmd/edit.rs` exposes these history forms:

- U (lines 16, 238–240).
- UNDO count (129–158, interactive 316–331 with default 1).
- Mark, Back with a mark, and Back with no mark answered Yes or No (159–163, 208–235, BackAll prompt).
- BEgin (alias `group`) and End, Auto ON/OFF, and Control All/None/One/Combine/Layer (164–201, 276–305).
- REDO and REDO n (399–401).
- MREDO n, MREDO All and the interactive Last, which maps to `{count: 1}` (403–437).

C1 issues U, UNDO 2, Mark, Back with a mark, Back with no mark answered No and Yes, REDO, REDO 2, MREDO All, MREDO
Last and MREDO 2, each as one command. The row's hashed line declares BEgin/End, Auto, Control None, One, Combine and
Layer, and OFFSET's in-command Undo (offset.rs:491–506), uncredited. Control All is issued in setup.

I traced the expected states through `undo_back`. The first Back pops the only mark, so the later Back finds no mark.
Yes then sets target depth 0, which is the empty drawing before setup. No returns "Nothing undone". They match the
row. RB164 fault 1 (MredoCountBroken) fails C1's MREDO 2 and MREDO Last.

## RB164 findings: status

| RB164 item | Status |
|---|---|
| 1 · MREDO count and Last | **Closed.** Every form at the pin is either issued as one command or declared on the hashed line. |
| 2 · Early group 38 exponent switch | **Closed.** All 336 single moved-switch writers fail C5, both signs (probe Q1). |
| 3 · Inner copy lost at off-diagonal centres and high ratios | **Witness closed, class open.** C6 catches abs(cx−cy) ≥ 1e4, but F1's OffDiagMid escapes in the decades C6 skips. |
| Save As version and hook, proxy record envelope across reopen | **Open, unverified by me.** The pin's `dxf_write::write` emits R2000 (`crates/io/src/dxf_write.rs:151-154`). P23 still owes the native positive control. Until it runs, the row's "proxy's tags byte-identical" clause may fail the reference itself, so seed feasibility is not shown. |
| Non-unit source bulges, reflex joints, other segment counts | **Open and still undeclared** on the hashed line. A guest wrong only for \|bulge\| ≠ 1 passes every fixture. |
| Post-edit envelope wording; unitless × rotated UCS on reopen; OFFSETDIST | **Open**, as P23 lists (report.md:151-160). |

## Falsifiable tests and the deciding clause

| Wrong implementation | Result | Deciding clause |
|---|---|---|
| Upper switch at 3e15, group 38 | fail | C5, lower neighbour of 1e16 |
| Any single moved switch m·10^j, group 38 (336 writers) | fail, 336 of 336 | C5 |
| Exponent form above 15 significant digits | fail | C5, 1.0000000000000002e-10 |
| Near-tie 16 digits, τ = 1e-16 (as stated) | identical to the reference | none needed |
| Near-tie 16 digits, τ = 1.12e-16, group 38 only | pass, P₈ ≈ 0.85–0.92 | none; withdrawn by H1's narrow-band clause |
| MredoCountBroken (RB164 1) | fail | C1, MREDO Last and MREDO 2 |
| OffDiagRatio (RB164 3) | fail | C6 |
| **OffDiagMid** (F1) | **pass, P₈ = 1.00** | none; not declared |
| OffDiagSub (F1 variant) | pass, P₈ = 1.00 | none; not declared |
| **CopyX10Early** (F2) | **pass, P₈ ≈ 1.00** | none; declared only in the report |
| **Vertex10Hi** at 1.0001e5 (F3) | **pass, P₈ ≥ 0.78** | none on a strict reading |

## Probe

The probe is at `~/.cache/rb193-1213/probe`. It has no dependencies and no comments. I built it with `cargo run -j 3
--offline --release`, with TMPDIR and target inside the folder. It ports `push_real` from craft-dxf `85856141f162`.
It builds N exactly as the row defines it, then models the wrong writers, the copy coordinates of C5's vertex
fixtures, the C6 grid decades, all fixed centre × ratio inputs, and the H1 value supports.

The geometry is the closed form c + ρ(cos, sin), not the pinned `offset_polyline`. The only conclusions drawn from
it are magnitude bands far from any rounding edge.

| File | SHA-256 |
|---|---|
| `src/main.rs` | `755d70e1443f12f822d0278e92f25a27d231ffafb19a12e958d1d2900a898815` |
| `Cargo.toml` | `0314b27d603c9e5b8ce880f63b4215bf30f5dd58a45b8b1116c94c48a99e466d` |
| `out.txt` | `31155cf61fca4d31a5857667ba5d7ad10bff1fc8580470ff08e8cb73760616a4` |

**Not verified.**

- The native twin, guest, writer, reader, plotter and runner were never run.
- I did not replay the eight draws: the P₈ figures use the value supports, not the printed draws.
- I did not re-run P23's probe or read its scratch.
- I did not check the Save As or R2018 proxy feasibility beyond the cited `write` function.
- The C1–C4 and C6 copy-coordinate magnitudes in F2 are a hypothesis from the fixture values.

Verdict CC125: reject 22b00e43f5ce4bfa
