# MX3r · Second-reader recount of MX3

**14 December 2026 UTC · bounded paper review.** I read `RULES.md` and `AGENTS.md`, the X67 checklist and amendment mapping, the cited reviews, and X67 in `LEDGER.md`. The checklist defines A as named and evident from the row, B as named but requiring an app-source fact, C as unlisted and source-dependent, and D as unlisted and not source-dependent ([MX3-x67-checklist.md](MX3-x67-checklist.md#L18), class definitions in Table 2).

**Protocol deviation:** my initial read printed the whole checklist, including Table 2's marks, before I classified the sample. I then classified the specified rows from the review text and checklist, but this was not a blind replication. Treat the comparison as a reproducible recount with a material contamination risk, not independent blind evidence.

## Sample and comparison

I sampled Table 2 rows 1, 4, 7, 10, 13, 16, 19, 22, 25, 28, 31, 34, 37, 40 and 43. My classifications are based on the finding text at the cited review lines and X67 items 1–11 ([checklist](MX3-x67-checklist.md#L49)).

| Table 2 row | Review evidence | My mark | MX3 mark | Reason for my mark |
|---:|---|:---:|:---:|---|
| 1 | RB50:16–18 | D | D | No item requires presenting interior values near zero; the omission is visible from the row and needs no host-source fact. |
| 4 | RB52:12 | D | D | The checklist does not require varying RGB components independently; this is a row-design gap. |
| 7 | RB52:34 | A | A | Item 8 expressly requires a witness one sample before an interior tile corner. |
| 10 | RB54:9–15 | C | C | No item requires concurrent conflicting edits; deciding the needed ordering and pending-view behavior depends on the app's collaboration path. |
| 13 | RB54:27–31 | B | B | Item 11 requires checking reader-consumed reimport fields, but determining that pHYs affects placed size requires the app reader's behavior. |
| 16 | RB54:45 | A | A | Item 2 requires fixed values for all other inputs and credited ranges. |
| 19 | RB54:51–53 | A | A | Item 9 requires out-of-range witnesses admitted by their effect after storage; the three-of-four sample gap is a missing value witness. |
| 22 | RB41:17–23 | A | A | Item 9 expressly requires a near-tolerance witness for each output tolerance. |
| 25 | RB41:43 | D | D | No item requires a case to name an earlier case that creates its prerequisite artifact; this is a row sequencing gap. |
| 28 | RB33:79–95 | A | A | Item 10 explicitly requires comparison after reopen; the review says no case does so. |
| 31 | RB33:125–143 | B | A | The reduced-precision witness in item 9 is relevant, but recognizing that fractional fps representation changes the receipt tick requires the app's timing arithmetic. |
| 34 | RB33:198–199 | C | C | No item explicitly checks the APNG background default; establishing the native export default requires app-source evidence. |
| 37 | RB34:24–28 | C | C | The checklist does not require clock-controlled skipped-frame or look-ahead witnesses; these depend on the app's playback and stage paths. |
| 40 | RB34:36 | C | C | The checklist does not require checking the final APNG delay or the rate-dependent millisecond branch; identifying the branch requires app-source evidence. |
| 43 | RB34:48–50 | D | D | No X67 item requires the oracle's integer scale to be stated; this row-design omission needs no app-source fact. |

**Agreement:** 14 of 15 (93.3%). The only disagreement is row 31. My counts are A=5, B=2, C=4, D=4. MX3's sampled counts are A=6, B=1, C=4, D=4. Using those marginals, expected agreement is `(5×6 + 2×1 + 4×4 + 4×4) / 15² = 64/225`; Cohen's κ is `(14/15 − 64/225) / (1 − 64/225) = 146/161 = 0.907`.

## Amendment coverage

All amendments (1)–(18) appear in at least one checklist item in Table 1: (1)–(8) map across items 2–7; (9) maps to items 7–9; (10) to items 2 and 8; (11) to items 2 and 9; (12) to items 3 and 7; (13) to item 9; (14) to items 2, 9 and 10; (15) to items 3, 8 and 10; (16) to item 11; (17) to items 8 and 10; and (18) to items 8–10. I found no missing amendment. The mappings are also itemized in [MX3-x67-checklist.md](MX3-x67-checklist.md#L76) and the amendments themselves are in [LEDGER.md](../LEDGER.md#L491).

## Hard counterexample: Undo direction

MX3's causal claim is right. Amendment (12) requires redrawing the walk order until its last class has a third value. RB52 finding 1 says direction has only two values, so direction cannot be the class selected for the single Undo required by amendment (7). The cited review describes the resulting gap: the ordinary reverse return is not a native Undo, so the stale-gutter restore can pass ([RB52:11](RB52-tc-review.md#L11)).

**What I could not verify:** this was a paper classification only; I ran no probe or app. The exposure of MX3's marks before classification prevents treating the agreement as a blind second-model replication.
