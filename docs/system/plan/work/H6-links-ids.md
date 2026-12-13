# H6 · links, IDs and counts in the plan

Checked 2026-12-13 14:57 UTC against plugins-home `3f30748` (read-only). Scratch scripts and lists: `~/.cache/h6-1213/`.
Scope: `docs/system/plan/README.md`, `LEDGER.md`, `joins/README.md`, the 44 chapters in `docs/system/*.md` and
`docs/system/apps/*.md`.

## Summary

| Check | Result |
|---|---|
| 1. Relative links and anchors | 2,446 links checked, **0 broken** |
| 2. Ledger IDs (worker table, objections) | Worker table 108 rows, **0 duplicates**. Priority table **0 duplicates**. X1–X64: 64 rows, **0 duplicates, 0 gaps** |
| 3. README X-cites and decision status | 31 distinct X-numbers cited, **0 missing** from ledger. Status words: **2 mismatches** (X42, X43), 4 match, 17 rows have no status word, 1 status-sense question (D1) |
| 4. `work/` paths | **6 missing** in-plan targets (LEDGER.md); shorthand and external refs listed below |
| 5. Evidence figures | R6, R7, R8a, R8b, R9, R10: **0 mismatches** |

Decision-changing items: X42 and X43 read "Proposed" in the README but "open" in the ledger (check 3). Ledger rows
W5 and K2 cite joins folders that do not exist (check 4).

## Check 1: links and anchors

- Scope: 2,446 links with a relative path or `#anchor` (URL and `mailto:` links excluded; code blocks skipped).
- Anchors: 1,293 links carry `#`. Each target heading was resolved with a GitHub-style slug (lowercase; drop punctuation
  except hyphens and underscores; spaces to hyphens; `-1`, `-2` suffixes for repeated headings). Test cases:
  `§2.11 Hooks` gives `211-hooks`; `2.11 · Hooks` gives `211--hooks` (two hyphens, as GitHub does).
- Broken: **0 found**.

## Check 2: ledger IDs

- Worker table (LEDGER.md:99–214): 108 ID rows, no ID repeated within the table. Only ID-like cells counted; the
  header and the `Status values` line are excluded.
- Priority queue (LEDGER.md:215–251): no ID repeated within the table. Cross-table repeats (P1, Q27, D1) are by design and not reported.
- Objections (LEDGER.md:252–319): X1 through X64, each once. Duplicates: **0 found**. Gaps: **0 found**.

## Check 3: README decision log against ledger

README's decision log (README.md:26–50) has no status column. The status word sits at the start of the Decision text.
Ledger status is the State column (LEDGER.md:256–319).

| README row | README word | Ledger State | Verdict |
|---|---|---|---|
| X42 (README:36) | Proposed | `open, measured (type-check probe)` (LEDGER.md:297) | **Mismatch**: proposed vs open |
| X43 (README:35) | Proposed Rule K, narrowed by S3 | `open, source` (LEDGER.md:298) | **Mismatch**: proposed/narrowed vs open |
| D1 (README:37) | Proposed first kit | Worker row `integrated 13:26, amended by S2` (LEDGER.md:122); no X row, Priority row Q16 `done by Q1A` | **Question**: "integrated" is work status, "Proposed" is decision status. Say which one the README means |
| X46 (README:39) | Narrowed by S3 | `narrowed by S3` (LEDGER.md:301) | Match |
| X47 (README:40) | Redundant (S3) | `redundant (S3)` (LEDGER.md:302) | Match |
| X48 (README:41) | Rejected for the first kit (S3) | `rejected for the first kit (S3)` (LEDGER.md:303) | Match |
| X49 (README:42) | Redundant (S3) | `redundant (S3)` (LEDGER.md:304) | Match |
| X7 (README:38) | none | `narrowed by D1 and S2` (LEDGER.md:262) | No README word |
| X3, X4, X5, X9, X10, X12, X23, X33, X40 | none | partly resolved / supported / resolved / accepted (LEDGER.md:258–278, 289) | No README word |
| X54, X57, X58, X60, X61, X62 | none | `decided by the lead` or `decided 14:xx` (LEDGER.md:309–317) | No README word |
| X55 (README:44) | none ("X9 holds") | `resolved 14:25 by S4` (LEDGER.md:310) | No README word |
| Q16 (README:50) | none | priority row `done by Q1A` (LEDGER.md:249) | No README word |

Counts: 25 rows in the log (23 X-rows, D1, Q16). Among the 23 X-rows: 4 match, 2 mismatch (X42, X43), 17 have no
README status word. The ledger uses words outside the brief's six (`open`, `resolved`, `accepted`, `supported`,
`enforced`), so the two files do not share one vocabulary.

Cited X-numbers outside the log (X1, X22, X36, X39, X41, X45, X53, X64) all exist in the ledger: **0 missing**.

## Check 4: `work/` paths

Scanned 166 `work/…` strings in README, LEDGER and joins/README, relative to `docs/system/plan/`.

Missing in-plan targets (no file, no directory, no prefix match):

| Where | Cited | Reason |
|---|---|---|
| LEDGER.md:176 (W5 row) | `work/W5-joins/` | Directory absent. W5 output on disk is `work/W5-records.md` |
| LEDGER.md:177 (K2 row) | `work/K2-joins/` | Directory absent. K2 output on disk is `work/K2-applied.md` |
| LEDGER.md:208 (R11 row) | `work/R11-decision-audit.md` | Not written yet; row says `running (14:47)` |
| LEDGER.md:209 (W8 row) | `work/W8-implementation-order.md` | Not written yet |
| LEDGER.md:211 (PX63 row) | `work/PX63-varied-inputs.md` | Not written yet; row says running |
| LEDGER.md:212 (H6 row) | `work/H6-links-ids.md` | This file; not present at the first check |

Note: LEDGER.md:176–177 say "integrated", so the folders they name should exist. Rows 208–211 are still running.

Shorthand, not exact paths (each matches by prefix, so not broken, but ambiguous):
- LEDGER.md:116 `work/W12` (6 files) and LEDGER.md:123 `work/L1` (4 files).
- README.md:117–119 `work/G1`, `G2`, `G3`, `AP2`, `CP1`, `CP2`, `CP3`. These are wildcard references and match 1–2 files each.

External, not checked here (outside the plan folder, `../main` or `~/Projects/artCraft/work/main`):
README.md:148; LEDGER.md:105, 114, 129, 247, 352.

## Check 5: evidence figures

| Figure | Where it is stated | Work file | Found | Verdict |
|---|---|---|---|---|
| R6 58/100 | README.md:130; LEDGER.md:309 (X54) | `work/R6-rewrite-review.md:3` | "58 of 100 rows (58%) are wrong" | Match |
| R7 6/30 | README.md:130 | `work/R7-records-review.md:14` | "6 / 30" | Match |
| R8a 8/44 | README.md:130 | `work/R8a-review.md:12` | "8 / 44" | Match |
| R8b 13/40 | README.md:130 | `work/R8b-review.md:3` | "13/40 (32.5%)" | Match |
| R9 6/30 | README.md:130 | `work/R9-light-review.md:29–30` | DeckCraft 1/15 + PdfCraft 5/15 = 6/30 (no total line; derived) | Match |
| R10 kappa 0.45 | README.md:132 | `work/R10-calibration.md:7, :31` | "Cohen's kappa is 0.45" | Match |
| R10 14 of 20, 35%/65% | README.md:132 | `work/R10-calibration.md:7, :11` | 14/20; 35% and 65% | Match |

Mismatches: **0 found**. Figures outside this list (F1, W09, B2) were not checked.

## Unverified

- The external `work/main` references (check 4) were not opened.
- Check 3 treats `D1` as a decision-status question, not a mismatch, because the ledger row is a work status.
- The numbers in check 5 are read from the review files. I did not re-count the underlying samples.
