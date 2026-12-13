# H11 consistency check (plan entry docs)

Counted 13 Dec 2026, 19:28–19:30 UTC (`date -u`). Commits checked: 0741594, a46c49f, 4cc1c07, 98d496b (HEAD 6acd922 at start). Scope: `docs/system/plan/README.md`, `LEDGER.md`, `joins/README.md`, the 13 gate manifests, and the review files in `work/`.

Scratch files: `~/.cache/H11-1213/hash-check.txt` (one line per manifest row), `~/.cache/H11-1213/ledger-running.txt`, `~/.cache/H11-1213/task-ids.txt`.

## Checks

| # | Check | Result | Evidence |
|---|---|---|---|
| 1 | Relative Markdown links and heading anchors resolve | **PASS** | 128 relative links checked: README 122, LEDGER 1, joins/README 5. 0 missing files. 9 anchored links, all found (README 8, joins/README 1: `../../kinds.md#32-additions-and-the-extension-list`). Links written as code spans are not checked. |
| 2 | Manifest hash column equals `xtask joins docs --hash` | **PASS** | 13 manifests (3 installed in `gates/`, 10 in `work/P0x-*-gates/`), 25 rows, 0 mismatches. Installed rows used `docs/system/plan/joins`; work rows used their own folder. xtask binary `tools/xtask/target/debug/xtask`, mtime 2026-12-13 17:08 UTC, same minute as `src/joins.rs`. I did not rebuild it. |
| 3 | Converted-row IDs exist in the cited TSV; quoted hashes equal current hashes | **PASS** | LEDGER "Converted gating rows" quotes SC038 `ad79817586c4d2b6` (= `joins/soundcraft.tsv`), PR071 `f04a2ee7bcf28a9f` (= `joins/filmcraft.tsv`), AE029 `cca99cf8328988a5` (= `joins/effectcraft.tsv`). All three match xtask. Gate names match the manifests: `gates/effectcraft.tsv` has E4, E6, E7, E8 (ledger: E4, E6–E8); `gates/filmcraft.tsv` has F2–F5; `gates/soundcraft.tsv` has SO1. Proposed WC002 (`work/P07-wordcraft-gates/wordcraft.tsv:2`) and DC063 (`work/P08-designcraft-gates/designcraft.tsv:45`) exist. README "Evidence quality" row IDs AE029, PR071, SC038, AC116, PC035, MN112 all exist in a join or gate TSV. X66, X68, X69 and RN1r are decision or observable IDs, not join rows. |
| 4 | LEDGER "running" rows are in `tasks.txt`; last 20 task IDs are in LEDGER | **PASS** | 15 ledger rows have a status cell starting with "running": CV20, CV21, RB60, RB61, P13c, P07g, RN2, RB56, RB57, H11, P14, P15, RB54, RB55, P12c. All 15 appear in `tasks.txt` (151 lines, no duplicate IDs). All 20 IDs in the last 20 lines of `tasks.txt` appear in LEDGER. Note: P13c and P07g name reviews RB64, RB65, RB66 and RB67. None of these has a LEDGER row, a `tasks.txt` entry or a file in `work/` yet. They are not missing rows, only reviews not yet started. |
| 5a | 18 pixel confirmation files | **PASS** | `CV*-gates-confirm.md`: 18 files. |
| 5b | 86 verdict lines, 12 accept, 74 reject (README) | **FAIL** (working tree now 87 lines, 13 accept, 74 reject) | Regex `^Verdict [A-Z0-9]+: (accept\|reject)` over CV and RB files. Committed HEAD: 85 lines, 12 accept, 73 reject. Working tree at 19:29 UTC: 87 lines, 13 accept, 74 reject. The difference is two untracked files: RB55 line 49 `Verdict FG062: accept 5bcbf5e5ba63c1a3` (accept) and RB54 line 68 `Verdict FG062: reject 5bcbf5e5ba63c1a3` (reject). README's 86 = 12 + 74 matches neither snapshot. |
| 5c | 52 row reviews | **FAIL (not reproduced)** | Review files: 53 `RB*-review.md` in the working tree (51 committed plus RB54 and RB55, both untracked), 41 of them with at least one verdict line. 59 files in total hold a verdict line (18 CV plus 41 RB). I could not get 52 from any rule. The README term "row reviews" has no definition here. |

## Exact fixes

Both fixes are in `docs/system/plan/README.md`, in the "Evidence quality" paragraph (line 225–226 area, "On 13 December 18 pixel confirmation files and 52 row reviews in [work/](work/) carried 86 verdict lines: 12 accept and 74 reject").

1. Replace the count sentence with a recount taken after RB54 and RB55 are settled (committed or finished). Suggested text, if they stay as they are now:
   "On 13 December 18 pixel confirmation files and 41 review files with verdict lines in [work/](work/) carried 87 verdict lines: 13 accept and 74 reject (counted 19:29 UTC; RB54 and RB55 still in flight)."
   If RB54 and RB55 are excluded, the committed figures are 85 lines, 12 accept and 73 reject.
2. Drop "52 row reviews" unless the lead can define it. If kept, state the rule that produces 52, because this check cannot reproduce it.
3. Keep the figures on one snapshot, and recount in the same commit that adds or changes a review file. Otherwise the sentence goes stale again, as it did here.

No other fixes are needed from checks 1–4.

## Not verified

- I did not run `xtask joins docs --gates <study>`. The brief did not ask for it, and the ledger's "`--gates soundcraft` passes" is not re-checked here.
- I did not rebuild xtask, and I did not check whether the 17:08 UTC binary matches the committed `joins.rs`, beyond the mtime comparison.
- Counts in check 5 may change again while RB54, RB55, RB64–RB67 and the other running reviews finish.
- No web research and no app checkout was used. Nothing outside `plugins-home` was read.

## Changes made

Only this file was written. No commit, no ledger, STATUS, notes or joins edits, no wrap-up, no projectash note or learn.
