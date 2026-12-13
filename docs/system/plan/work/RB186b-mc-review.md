# RB186b · MaterialCraft MN112 round 5 · bounded recomputation

Reviewer RB186b, replacing RB186. Role: recomputation, not the correctness review. Session 2026-12-13, 22:59–23:06 UTC (`date -u`). Read-only on app checkouts. Scratch is `~/.cache/rb186b-1213/`. Nothing was committed.

Candidate: [MN112](P12-materialcraft-gates/materialcraft.tsv#L40), hash `c8b61a3775d459bf`, writer P12e, [report.md](P12-materialcraft-gates/report.md) section "Round 5". Source pin: plugins-materialcraft `66008fcf601f`.

## Answer

Every figure I checked reproduces. That is 57 of 57 witness-table cells, 2 of 8 draws end to end from the seed chain, the scalars and walk orders of all 8 draws, and 6 inherited figures. The one RB186 objection (case 6 D) comes down to how c2 is read. The pinned source supports the report's reading, and no credited pass or fail turns on it. I found two wording or spec gaps, listed under Notes. Neither makes the row wrong, unreplayable or infeasible.

## 1. Hash and diff (measured)

- From plugins-home, `tools/xtask/target/debug/xtask joins docs --hash materialcraft MN112 docs/system/plan/work/P12-materialcraft-gates` printed `c8b61a3775d459bf`.
- `diff docs/system/plan/joins/materialcraft.tsv docs/system/plan/work/P12-materialcraft-gates/materialcraft.tsv` shows one changed line: line 40, which is MN112.
- I split line 40 into sentences and diffed it against the installed row. Every change is one of the seven the report lists: the s132 band is removed, "base rules" becomes "base ranges", the redraw list changes, the nineteen-witness paragraph is added, the catalogue sentence and null line are extended, and an evidence entry is added. Nothing else in the row changed.
- `gates-materialcraft.tsv` binds `c8b61a3775d459bf` on MG1/MC-R1 and MG2/MC-R1.

## 2. New fixed rounding witnesses: expected outputs and ablation

**Probe.** `~/.cache/rb186b-1213/w/src/main.rs`, SHA-256 `22076c0e228e03c2e380ac8132524aaa6a12282e079a190b7408a62cd54a2434`. Output is in `~/.cache/rb186b-1213/wit.txt`, SHA-256 `f3326d29397d37edfe907ccd1676de809bfb8b3fb94bee0b5f690d618ebae7d9`.

The probe is dependency-free and was built with `-j 3 --offline`, with TMPDIR and the target under the scratch folder. It builds G2 independently from the row text, with no code from the writer's probe:

- genA and genB as T(a u + b v + p), with pixel-centre u and v, using the fixed control's f32 constants
- reserved cells for y < S/32 and x < 4·S/32, with the stated stamps
- M = (1−o)genA + o·g
- N = (1−t)A + tB, where t = wB/(wA+wB)
- D = (1−q)h + qN

The carriers are as the row states: o 1 for the g witnesses, g 0 for the o witnesses, q 0.25 for the h witnesses, and wA 0.25 with wB 1 for the wB witnesses.

Each guest replaces one input by its rounding. I ran three rules (the 0.005 grid, the 0.01 grid and binary16) in three modes (floor, ceiling and nearest-even). The gap is max(|ΔN|, |ΔD|) over the full square, at S = 64, 128 and 256.

Findings (measured):

- **Witness placement.** All nineteen witnesses lie in their draw range and in the binade they name. The input-to-binade counts are g 5, o 3, h 2, q 1, wA 4 and wB 4, which is every binade each draw range meets.
  - The f32 bits match the report.
  - The offset above a 0.005 multiple is 0.0015 to 0.0033.
  - The binary16 ulp fraction is 0.4576 to 0.4896.
- **Table values.** All 57 cells of the report table (19 witnesses × 3 rules, each the minimum over modes) reproduce to the printed digits. The minimum is taken at S = 64, which is the smaller value; S = 128 differs only in the 5th digit for o.
- **Smallest credited gap.** 2.281070e-5, for g 0.1033 under binary16 floor or nearest. It matches the report and is above 2e-5.
- **The 54 credited per-input guests.** All 54 (6 inputs × 3 rules × 3 modes, with g binary16 below 0.0625 excluded as the row declares) miss at their binade's witness by more than 2e-5 at every extent.
- **Hard counterexample.** q 0.6765 rounds to 0.67626953125 in binary16, and the gap is 2.304912e-4. This matches the report.
- **Ablation.** I checked three cells by hand from my figures. All agree with the report's classification.
  - **Base-control kills.** The base control kills q binary16 with gap 1.521425e-4, so the q witness is redundant. For h binary16 the base control moves D by only 1.090773e-5, which is inside the 1e-5 to 2e-5 band, so the h [0.5, 1) witness is the only credited kill.
  - **g binary16 in [0.0625, 0.125): necessary.** The base control's g is 0.13076054, in the next binade up. The case 9 values are exact in binary16 or move by under 4e-9. Draw 1 has no used g in that binade (0.744, 0.574, 0.177). So this guest passes with the witness removed and fails with it (2.281e-5).
  - **wA binary16 in [0.0625, 0.125): necessary, by the same argument.** Draw 1 uses wA 0.639, 0.821 and 0.194 and wB 0.282, none in that binade. The only case 9 values in the binade are f32 neighbours of powers of two, which move by about 4e-9.
  - **Not re-searched.** I did not repeat the search for an identity draw for all 57 cells (limit).

## 3. Draws: generator replay

**Probe.** `~/.cache/rb186b-1213/d/src/main.rs`, SHA-256 `e6e6decd99b44ed234d04051402ae65fc672f89196e56134a59b855a68b3c87e`. The printed words per attempt are in:

- `draw6.txt`, SHA-256 `19172710a4a38847d16d6f9495b1b61f8b9920bd45eae08f23da87460159e43b`, 254 attempts
- `draw7.txt`, SHA-256 `b520e8b06e4f2d24ca6562df0c19b2f8b1d60be88757d72b9cb766988ba68240`, 4 attempts

The probe implements the report's specification:

- SplitMix64 with unit = (next >> 11)/2^53 and range = f32(lo + (hi−lo)·unit), in the stated draw order
- Fisher–Yates shuffle with next mod (i+1) for i = 7 down to 1
- seed chain: root 0x5031326531323133 + i·0x1000000000000001, then the LCG 6364136223846793005·s + 1442695040888963407
- the row's range, separation and last-class rules, in f64 on the f32 values

Results (measured):

- **Draw 7 (i = 6).** Attempt 4 has seed `564422b91a6984a6`, equal to the report. Attempts 1–3 fail generator rules and print their words: attempt 1 fails pA, o and wA; attempt 2 fails wA−wB and q; attempt 3 fails wA−wB, q, wA and the last-class rule. Attempt 4 is the first legal tuple. So the count of 4 follows from legality alone. Every printed scalar matches, for example aA `4063f9b1`, g `3e57145f 3ee1871a 3ec0622d`, wB `3e2cfa41` and q `3f47504c 3f2bb22c 3f1ee03e`.
- **Draw 6 (i = 5).** Attempt 254 has seed `bdadc333e7b34943`, equal to the report. It is the only one of the 254 that passes the generator rules, so the count of 254 again follows from legality alone. Every printed scalar matches.
- **All eight accepted seeds, rerun directly.** Every aA, bA and pA triple and every printed scalar and walk order matches, and all eight pass the generator rules.
- **Admission reads only legality and the reference (amended X70(7)).** The row's draw sentence and redraw sentence name only range, separation, order, transition, endpoint and geometry. No grid or binary16 condition is left. In draws 6 and 7 every rejected attempt failed a legality rule. I saw no rejection that would need a mutant or band test to explain it.
- **Limits.**
  - I did not recompute the s83/s141 reference admission (1,024 transitions per sink, resamples, phase steps) for any draw. So "admitted" rests on the report, and the per-draw margins (for example the minimum lit-row column 2.203310e-5 for draw 8) are unchecked.
  - Draws 1–5 and 8 were checked from the accepted seed only, not through their seed chains.

## 4. Inherited figures said to be unchanged

**Probe.** `~/.cache/rb186b-1213/c/src/main.rs`, SHA-256 `27cdff232a969706c7321b118daea99b273261a58a7bc361346011f399b72e47`. All results below are measured.

- **Case 6.** The pinned `crates/core/src/value.rs:105` maps a JSON number by `v.as_f64().map(|x| x as f32)`, which is one rounding.
  - With c2 = f32(−1/6 + 2e-5), bits `be2aa56c`: N left is 1.499999962e-5 and D right is 1.500546932220e-5. Both equal the report.
  - With c2 formed by two f32 operations, bits `be2aa56d`: D right is 1.499429345131e-5. That is RB186's figure.
  - The two readings differ by 1.12e-8 in D. Both lie strictly inside (1e-5, 2e-5), and the difference is three orders of magnitude below the 1e-5 tolerance. **No credited pass or fail turns on it.** I agree with AD1, which I read after these checks.
- **Case 7.**
  - The first pair changes the opposite quadrants by 7.492353087e-5, which matches the row's 7.49235e-5. Both requests share the nearest-even 0.0005 key 501.
  - f32(0.2503) is `3e802752`, so the stated words 0x3e802753 and 0x3e802754 are its two successors.
  - The smallest ladder change is 4.467667047e-8 when B varies, which matches the report. When A varies it is 4.467667036e-8. The difference is in the 10th digit and is an f64 evaluation-order effect, not material.
- **Case 2.** I get 0.9296875 at (0,0) and 0.9453125 at (127,127). The first-input-only guest gives 0.71875 and the equal-weight guest gives 0.859375. At weights 0.3 and 0.7 the value is 0.915625, and binary16 staging gives 0.91552734375. All match the row.
- **Base control (cited in the round 5 ablation).** The q binary16 gap is 1.521425e-4 and the h binary16 D move is 1.0908e-5. Both match.

## Notes (not grounds to reject)

1. **The "at most 1.2e-5" figure holds only for nearest rounding.** The row says binary16 rounding of g below 0.0625 "moves N by at most 1.2e-5 here", and the report says "at most 1.1954e-5". At the g 0.0522 witness I measured:

   | Mode | ΔN |
   |---|---|
   | floor and nearest | 1.1954e-5 |
   | ceiling | 1.2459e-5 |

   So the report's figure is the minimum over modes, not the maximum. The row's 1.2e-5 holds only for nearest; across the binade, nearest is bounded by 0.8·2^-16 = 1.2207e-5.

   The report also says no legal carrier lifts this cell above 2e-5. That is true for nearest. For floor and ceiling, a witness placed near the bottom of a binary16 interval could reach about 0.8 ulp ≈ 2.4e-5, so this mode is uncredited by choice, not by necessity.

   The cell is declared uncredited either way, so no credited claim changes. A correction is optional wording: "nearest rounding moves N by at most 1.22e-5; floor and ceiling are uncredited here."
2. **The initial class order for the shuffle is not stated.** The report specifies the Fisher–Yates rule but not the initial order of the eight classes. With the row's class numbering [phiA, g, o, wA, reconnectB, swapAB, resolution, q], the printed orders do not reproduce: draw 7 gives a different order and fails the last-class rule.

   I inferred the order [phiA, g, o, wA, reconnectB, resolution, q, swapAB] from draw 7. It then reproduces all eight printed orders and all candidate counts I checked. The draws stay replayable, because the report prints every order and the held clause replays from recorded values. Still, the report's generator specification should state the initial order.

## Limits

- I did not recompute s83/s141 admission, the 34-entry catalogue run, the case 9 sweep, the case 11 bypass digests (which the report also marks unverified), or any host, GPU, EXR or runner behaviour.
- The witness model is my own f64 model of the pinned formulas. It does not run MaterialCraft.
- I checked the ablation by hand for three cells only.
- I did not read writer scratch.
- I read RB186 and AD1 only after checks 1–4.

Verdict MN112: accept c8b61a3775d459bf
