# LC1 consistency check: plan entry point and ledger against disk

Read-only check run from plugins-home. Nothing was edited, committed or built. Question: do the plan's entry point (README.md) and ledger (LEDGER.md) agree with the files on disk?

## 1. Relative links

| File | Links counted | Broken | Result |
|---|---|---|---|
| docs/system/plan/README.md | 138 | 0 | All resolve (anchors stripped) |
| docs/system/plan/LEDGER.md | 2 | 0 | All resolve |

## 2. Delivered ledger rows that name a work/ file

Scope: ledger rows whose status cell starts "delivered" and whose output cell names `work/...`. 220 rows, 229 path tokens checked.

| Result | Count | Detail |
|---|---|---|
| Path exists | 228 | Brace forms such as `{md,tsv}` checked by prefix; all others checked exactly |
| Missing | 1 | Line 237, row J13b: `work/J13-rows/install/`. The row itself says the scratch folder was not kept, so this is a recorded absence, not drift |

## 3. Review files RB*-*.md and CV*-*.md

| Check | Count | Detail |
|---|---|---|
| Review files found | 131 | |
| Last non-empty line is `Verdict <ROW>: accept\|reject <16 hex>` | 119 | Verdict lines: 28 accept, 91 reject |
| Last line is not a verdict line | 12 | No `Verdict` line anywhere in these files (see table below) |
| Verdict hashes mentioned in LEDGER.md | 119 of 119 | Substring match on the 16-hex hash |
| Verdict hashes not in LEDGER.md | 0 | |

Files whose last line is not a verdict line:

| File | Last line (first ~120 characters) | Has any `Verdict` line |
|---|---|---|
| RB1-p04-review.md | `**Coverage.** All six gate names occur...` | No |
| RB2-p04-review.md | `Could not verify actual guest dispatch...` | No |
| RB3-p04-review.md | `**Classes a and c.** Replay can pass...` | No |
| RB4-p04-review.md | `**Measured · 13 Dec 2026 UTC.** Row FNV-1a...` | No |
| RB5-p04-review.md | `**Source.** No b–e finding...` | No |
| RB6-p04-review.md | `**Source · FilmCraft 05825bc05f5a**...` | No |
| RB7-p04-review.md | `**Classes and scope.** Class a for the stale guard...` | No |
| RB8-p04-review.md | `**Paper · class a.** No b–e finding...` | No |
| RB9-p06-review.md | `**Paper · class a.** No b–e finding...` | No |
| RB10-p06-review.md | `Residual (hypothesis): a guest that handles red only...` | No |
| RB11-p07-review.md | `sweep. The report's 802,827-assertion run...` | No |
| RB12-p07-review.md | `Read-only source checks at wordcraft@286aa1442625...` | No |

Verdict hashes per review file: 58 hashes appear in exactly two review files; 3 appear in one file only (`559c994cdc1ef01e` in RB33-ac-review.md, `7bf3958da60c03da` in CV10-gates-confirm.md, `b27ea5eeedc46c1a` in CV4-gates-confirm.md). All three are rejects.

Sample of the verdict table (first three of 119 rows; the other 116 were checked the same way and are not listed here):

| Review file | Row | Verdict | Hash | Ledger mentions |
|---|---|---|---|---|
| RB100-vc-review.md | VC010 | reject | `9ccf3f3ff1240cc2` | 2 |
| RB101-so-review.md | SO121 | reject | `ac269ec101c69216` | 2 |
| RB102-so-review.md | SO121 | reject | `ac269ec101c69216` | 2 |

Every one of the 119 hashes has a ledger mention count of at least 1.

## 4. Installed gate manifests

Command: `tools/xtask/target/debug/xtask joins docs --gates <study> docs/system/plan/joins`, run from plugins-home.

| Study | Expected | Exit code | Last output line |
|---|---|---|---|
| soundcraft | 0 | 0 | `SO1/SC-R1	1` |
| materialcraft | 0 | 0 | `MG2/MC-R1	1` |
| filmcraft | 1 | 1 | `.../gates/filmcraft.tsv:5: review CV27-gates-confirm.md: No such file or directory (os error 2)` |
| effectcraft | 1 | 1 | `.../gates/effectcraft.tsv:5: review CV27-gates-confirm.md: No such file or directory (os error 2)` |

Both failing studies stop at the same missing file, CV27. CV26-gates-confirm.md is also absent from work/, so the pending reviews for both studies are CV26 and CV27. Both exit codes match expectation. The `soundcraft` and `materialcraft` last lines are the tool's final output, which is a row reference and count, not a pass line; the exit code 0 is the result.

## 5. Timeline table order (LEDGER.md rows starting `| HH:MM |`)

| Rows checked | Out of order | Detail |
|---|---|---|
| 251 | 2 | Line 643 (13:53) follows line 642 (13:55) |
| | | Line 736 (15:43) follows line 735 (16:30) |

Both out-of-order rows are only timeline-order issues in the ledger text. They are not changes in any deliverable. Line 736's row (`P04b delivered`) is consistent with line 727 (`Launched P04b` at 15:37), so the 16:30 position of line 735 may be the misplaced row, not the 15:43 one. Not decided here.

## Summary

| Check | Findings |
|---|---|
| Broken links | 0 in README (138 links), 0 in LEDGER (2 links) |
| Delivered rows missing a work/ file | 1 (J13b folder, recorded as not kept) |
| Review files without a verdict line at the end | 12 (P04, P06, P07 reviews) |
| Verdict hashes missing from the ledger | 0 of 119 |
| Gate manifests | soundcraft 0 and materialcraft 0 as expected; filmcraft and effectcraft 1 as expected, both blocked on CV27 (CV26 also absent) |
| Timeline rows out of order | 2 |
