# H8: consistency check of the plan

Run: 2026-12-13, 18:00–18:03 UTC (`date -u`). Reviewer: H8 (claude-haiku-5-5, medium). Report only. No ledger, README, manifest or joins file was edited. Nothing committed.

Repo state: plugins-home worktree. Checks 1, 3, 4, 5 ran at HEAD `7990489`. The lead committed `e425aaf` during the run. That commit only adds the H8 row (LEDGER.md:284) and a P3 checkpoint (LEDGER.md:579). Checks 2, 6, 7 were re-run at `e425aaf` and give the same results. Uncommitted edits in `work/P07-wordcraft-gates/wordcraft.tsv`, `work/P08-designcraft-gates/designcraft.tsv` and the untracked `work/RB22-sc-review.md` belong to other writers. I did not touch them.

Scratch output: `~/.cache/H8-1213/` (`links.txt`, `ids.txt`, `done_rows.tsv`, `check3.txt`, `joins.out`, `seams.out`, `products.out`, `last20.txt`).

## Results

| # | Check | Result | Evidence |
|---|---|---|---|
| 1 | Relative links in `plan/README.md` and `plan/joins/README.md` resolve; anchors exist | **PASS** | 117 link targets read, 0 missing (`~/.cache/H8-1213/links.txt`). Heading anchors checked by slug and present: `ui.md#open` (`docs/system/ui.md`), `permissions.md#11-plugin-to-plugin-commands` and `#licence-files`, `kinds.md#32-additions-and-the-extension-list`, `work/F1-acceptance.md#recurring-missing-operations`, `work/BM1-benchmarks.md#which-written-claims-break`, `LEDGER.md#priority-queue-lead-backlog` and `#evidence-tags`, `work/M1-adoption.md#repeat-for-another-host-or-another-100-products`. The links are heading anchors, not `#L` line anchors, so no line check applied. |
| 2 | Agent-table IDs unique | **PASS** | Agent table is `LEDGER.md:103–288` (Assignments). 183 ID rows, 0 duplicates. Cross-table reuse, not an agent-table duplicate: `P1` is a phase (`LEDGER.md:93`) and an agent (`:130`). `Q27`, `Q28`, `Q29` are agent rows (`:182`, `:188`, `:193`) and priority-queue rows (`:318–320`), which describe the same items. |
| 3 | Every `work/...` path cited by a `delivered`/`integrated` row exists | **FAIL (1)** | 171 rows checked, `LEDGER.md:103–288`. 170 paths exist, including brace expansions, globs and directories. Missing: **J13b, `LEDGER.md:237`**, cites `work/J13-rows/install/`. The directory is not in the working tree and not in HEAD (`git ls-tree -r HEAD` gives 0 matches; `git log HEAD -- …/install` is empty). The install landed in commit `34e679d` as `products/additions.tsv`, `products/reserves.tsv`, joins files and `work/J13-rows/rebalance.md`. |
| 4 | Gate manifest reviews exist or belong to a `running`/`planned` row | **PASS** | `gates/effectcraft.tsv` (4 lines, row AE029) and `gates/filmcraft.tsv` (4 lines, row PR071) both name `CV9-gates-confirm.md,CV10-gates-confirm.md`. Neither file exists in `work/`. CV9 is `planned` (`LEDGER.md:279`). CV10 is `running (17:56)` (`LEDGER.md:280`). |
| 5 | X67 names the same eight parts in all three places | **PASS** (soft note) | All eight parts appear in `README.md:64` (decision row), `joins/README.md:41` (status row) and `LEDGER.md:396` (X67 row): admission, per-sink restore, closed input list / cached input classes, recorded-value replay, band admission, first delivery after restore, Undo step, eight draws. Soft note: the first sentence of the row says the walk "covers every input class the row's operations read". Item (3) says it covers only the closed list of cached input classes. The joins row says "from every input class the row's operations read". The scope is stated two ways. See fix 2. |
| 6 | xtask validators run from plugins-home | **PASS** | `tools/xtask/target/debug/xtask joins docs` → exit 0. `… seams docs/system/plan/joins ..` → `seams 780 verified`. `… products docs` → exit 0. Nothing built. The binary is dated `Dec 13 22:38` and I did not check that it matches the source at HEAD (unverified). |
| 7 | Timestamps in the last 20 timeline rows non-decreasing | **PASS** | Last 20 timeline rows are `LEDGER.md:561–580` (after `e425aaf`), running 17:01 → 18:00. Non-decreasing. |

Summary: 6 of 7 checks pass. Check 3 fails on one row, J13b. Check 5 passes, with a wording gap to resolve.

## Exact fixes needed (for the lead; none applied here)

1. **Check 3, J13b.** `LEDGER.md:237`, Output cell: replace `work/J13-rows/install/` with paths that exist, for example `work/J13-rows/rebalance.md` plus `products/additions.tsv` and `products/reserves.tsv` (installed in `34e679d`). Or restore the folder if its contents are still needed. Then re-run check 3.
2. **Check 5, X67 scope.** Pick one scope statement and use it in `README.md:64`, `joins/README.md:41` and `LEDGER.md:396`. The current text says the walk covers "every input class the row's operations read", and item (3) says it covers the closed list of cached classes. These can differ. A suggested wording: "the walk covers the row's closed list of cached input classes, and that list must include every class the operations read". This is a decision for the owner or lead.
3. **Optional, outside check 3 scope.** `LEDGER.md:287` (coordinator row) cites `needs/`. That resolves to `docs/system/needs/`, not `docs/system/plan/needs/`. Write `docs/system/needs/` to remove the ambiguity.
4. **No fix needed.** The reuse of `P1`, `Q27`, `Q28` and `Q29` across tables is not an agent-table duplicate (see check 2). If you want strict uniqueness across the whole ledger, rename the phase `P1` at `LEDGER.md:93`.

## Not verified

- xtask binary freshness against source (check 6).
- Whether J13b's missing directory was ever meant to be committed. The git history shows no commit that added it.
- Check 5 is a text match, not a reading of the design. It shows the eight parts are present, not that the three texts mean the same thing.
