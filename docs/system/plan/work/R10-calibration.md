# R10 reviewer calibration against R6

R10, Claude Opus 5.5 (medium effort), 13 December 2026. I started at 14:22 UTC and froze the blind verdicts at 14:24:29 UTC. After that I read R6's verdicts. The rows and verdicts are in [R10-calibration.tsv](R10-calibration.tsv).

## Answer

**Two independent reviewers agree on 14 of 20 rows (70%) on wrong versus not wrong. Cohen's kappa is 0.45.** That is only just above 0.4. With 20 rows, the approximate 95% interval is 0.08 to 0.82, so these 20 rows cannot show that agreement is at least 0.4. A change of one row moves kappa to between 0.375 and 0.53.

**The disagreements are not random noise. All six go one way.** R6 called the row wrong and I called it ok. I never called a row wrong that R6 called ok. An exact McNemar test on the six-to-zero split gives p = 0.031. After the reveal, I think R6 was right on all six. So the blind gap shows that I was too lenient. It does not show that R6 was too strict.

**X54 holds, but its numbers need a stated spread.** On these 20 rows, the single-reviewer wrong rate is 35% for me (Wilson 95% interval 18–57%) and 65% for R6 (43–82%). Both are far above the reject limit of 1 wrong row in 10. Treating the acceptance cells as drafts survives either reviewer. The headline "58 of 100" should be stated as a single strict reviewer's count. A lenient blind reviewer would find about 7/13 of R6's wrong rows. That gives about 31 of 100, a hypothesis that scales this subsample to R6's whole sample.

## Sample

For each of R6's 100 rows, I hashed the UTF-8 bytes of `R10:<study>:<id>` with SHA-256, with no trailing newline. I sorted the digests in ascending order and took the lowest 20. Before choosing, I read only R6's `study` and `id` columns. The TSV lists each ID, its digest and its hash input, so a rerun picks the same rows.

I judged the rows installed at plugins-home `29a5f48`. `git blame` shows that each of the 20 rows was last changed at or before `5407c90062`. R6 also reviewed that revision (R6-rewrite-review.md:109). So both reviewers judged the same row text. The TSV keeps the status and acceptance cell that I judged. It also gives the line number and the joins file's blob ID.

The sample covers 10 studies: Craft Anything has 4 rows, SoundCraft 4, DesignCraft 3, LoopCraft 2, Pro Tools 2, and NoteCraft, CADCraft, SolidCraft, Fusion and WordCraft have 1 each.

## Statistics

| | R6 wrong | R6 not wrong (ok or doubtful) | Total |
|---|---|---|---|
| R10 wrong | 7 | 0 | 7 |
| R10 not wrong | 6 | 7 | 13 |
| Total | 13 | 7 | 20 |

- Observed agreement: 14/20 = 0.70.
- Chance agreement: 0.35 × 0.65 + 0.65 × 0.35 = 0.455.
- Kappa: (0.70 − 0.455) / (1 − 0.455) = **0.45**. The interval uses the large-sample standard error of about 0.19, which is rough at n = 20.
- **Classes on rows that both reviewers called wrong:** 6 of 7 match exactly and 7 of 7 overlap. On SC038, R6 gave `a,c` and I gave `c`.
- **Class b is stable:** both reviewers gave class b to the same 5 rows (NC006, DC089, CC130, CA039 and FU141). Both gave class c to LP143. Each class b row has a passing check that uses its own `missing:` feature.
- **Classes a and c are reviewer-sensitive:** R6 used class a on four disputed rows and class c on two.

## Disagreements

| ID | R10 blind | R6 | Who I now think is right |
|---|---|---|---|
| SO054 | ok, noted as weak | wrong a | R6. Four pins with no cavity pass. I used class a only for a plugin that does nothing, but joins/README.md:18 also names a wrong plugin. |
| CA102 | ok | wrong c | R6. kinds.md:1770 offers `workspace@1` to text and document providers, `command` and `job`, not to `ui.panel`. I missed this. |
| PT050 | ok | wrong c | Probably R6. A core effect's output matches the track (sdk.md:1833), so a chosen 8-channel bed needs `aux_output`, `multi-out@1` or `spatial@1`. Unverified: whether an 8-channel track alone would do. |
| PT018 | ok | wrong a | R6. With correlated stems, a plugin that returns one third of the mix on each branch reconstructs the mix and clears the 0.9 correlation. R6 measured 0.99947. I did not rerun this. |
| DC033 | ok, noted as weak | wrong a | R6. An empty EPUB with a fixed omission note passes. |
| SC127 | ok, noted as weak | wrong a | R6. The harmonic check ignores per-voice retrigger and release. It also needs a floor for a nonzero fundamental. |

I wrote "weak" in my blind notes for three of the six rows. I saw the problem but did not count it as a defect. My class a test was literal: it only asked whether a plugin that does nothing passes. R6 also counted a constant, scaled or shortcut plugin. Most of the disagreement comes from this difference in definition, not from reading the rows differently.

## Hard counterexample

R6 called five sampled rows ok: CA035, DC078, CA082, SC081 and SC063. **None of them passes a do-nothing plugin.** Each null outcome differs from the passing check:

- CA035: node C is missing.
- DC078: no override set is reported.
- CA082: 0 of 5 tests are listed.
- SC081: no noise is added.
- SC063: the output is silent.

The counterexample was not found in this sample.

## Review protocol needed

Kappa's lower bound is below 0.4, and the bias runs one way. So one blind reviewer cannot reject or pass a study on 10 rows when the count is near the limit. Use this protocol instead:

1. **Class a as an operational test.** For each row, the reviewer names the cheapest wrong plugin and says whether it passes. Cheap wrong plugins include a do-nothing, pass-through, constant, scaled-copy or single-path plugin. joins/README.md:18 already covers the "wrong plugin" case. The class list in the briefs should say the same.
2. **An extension check for class c.** Match each row's operations against the extension table in kinds.md:1756–1772. Examples are `sidechain@1`, `workspace@1`, `spatial@1` and `multi-out@1`. Two of my six misses were extensions that the row omitted or used in the wrong place.
3. **Two blind reviewers per study** on the same 10 rows, plus adjudication of every split. Reject a study when the adjudicated count is above 1. A single-reviewer count is enough only when it is 0 (pass) or at least 4 (reject). This threshold is a hypothesis: with 10 rows, a 30-point gap between reviewers of the kind seen here can still move a count of 2 or 3 past the limit.
4. **Class b needs only one reviewer.** Both reviewers agreed on all 5 class b rows.

## Effect on X54

- **The decision still holds.** Even under the lenient reading, 35% of rows are wrong, well above the 10% limit. Two independent reviewers called 7 of 20 rows wrong.
- **The corrected cells are supported.** I agree with R6's corrections on the 6 disputed rows. This supports K2 applying R6's corrected cells. I did not check the other 94 corrected cells.
- **State the numbers with their spread.** Write "58 of 100 by one strict reviewer; a blind second reviewer on 20 of those rows found 7 wrong against R6's 13, agreement 70%, kappa 0.45".
- **The class mix is soft.** The class a count of 21 depends on the reviewer. The class b count of 27 is the stable part.

## What I could not verify

- I did not rerun R6's PT018 correlation probe. I took 0.99947 from R6.
- PT050: I did not check whether an 8-channel track gives named bed positions without an extension.
- WC101: none of the cited seams carries a link from a heading to a note. Both reviewers left this unresolved (hypothesis).
- The kappa interval uses a large-sample approximation. It is indicative at n = 20.
- One citation fix came after the blind pass: in the DC078 reason I first cited `README.md:44`, and the correct line is `README.md:34`. The verdict did not change. The blind file is kept outside the repo at `~/.cache/R10-1213/blind.tsv`, sha256 `5de5a62b1cfe130b794090e7faf9573e4dad222f3883126e3e55fcd8083de34a`.
- 20 rows from 10 studies give no study-level result. No study has more than 4 sampled rows.
