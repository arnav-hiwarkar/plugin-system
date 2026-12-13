# AR6 · P5 entry-point recheck after AR4

13 December 2026, 23:01–23:05 UTC (`date -u`). Reviewer: Opus, medium effort, second model to AR4 (Sol).
Repository state: plugins-home HEAD `e6ab911` (22:59 UTC). README.md was last changed at `2e28e4a`. README line
numbers below refer to `e6ab911`. While I worked the lead was editing LEDGER.md in the working tree, so its line
numbers moved. Ledger citations therefore name the timeline row by its UTC time. STATUS.md and docs/NEXT-WORK.md
were last changed at `ee83fbe` (22:29 UTC).

## Verdict

**Usable after the listed fixes.** Every gate claim on the page reproduces. All seven `--gates` commands exit 0
with the stated last lines, all 15 manifest entries carry the live row hash, and every cited review holds exactly
one accept of that hash. The dated verdict counts reproduce exactly. The hard counterexample does not occur.

The page is not usable as a status board. Five status passages lag the ledger by 30 minutes or more: the
new-app table, Q12, Q13, and the MN112 and TG174 bullets. Two of them contradict other lines on the same page.
STATUS.md's top section also contradicts the README on the strength reading that AR4 finding 1 corrected.

For batch 1, the owner can see what is missing (README:90–97) but gets no recommendation on how to close it.
Fix H1–H3 and M1–M4 first. The rest are wording.

## Findings, highest severity first

### High

**H1. The new-app table contradicts the page's own summary and is stale by 30 minutes or more.**
README:893–899 ("State (ledger)", no times). L894 says NC095 "RB162 pending" and L895 says CC125 "RB164 and RB165
reviewing". README:963–964 says RB162 and RB164 "returned after the swap" and each drew a new fault class.
Ledger rows 22:31 (RB164 rejects CC125 r1) and 22:33 (RB162 rejects NC095) support L963–964, not the table. The
other five rows also lag. At ledger 22:59 the state was as follows:
- DK001: round 2 split, RB182 accept and RB181 reject (ledger 22:54 and 22:56).
- NC095: round 2 delivered and RB199/RB200 dispatched (22:57).
- CC125: round 2 has RB194's accept with RB193 pending (22:57).
- PD034: round 5 split (RB180 accept 22:43, RB179 reject 22:48), and round 6 delivered with RB207 dispatched
  (22:58).
- MA119: round 5 split, RB190 accept and RB189 reject (22:51 and 22:56).
- SO121: round 5 split, RB178 accept and RB177 reject (22:40 and 22:48). P20f is writing round 6.
- GC102: round 3 split, RB169 accept and RB168 reject (22:37 and 22:44). Round 4 delivered with RB201/RB202
  (22:56).

**Fix.** Give each row its latest round, its split or pending reviews and the ledger time, or replace the State
column with "see ledger row <time>".

**H2. Q12 and Q13 give the owner the wrong round to decide on.** Question 12 has VC010 round 8 "under review by
RB166b and RB167 (ledger, 22:22 UTC)" (README:249–250). Question 13 has "P16g is writing round 7 (ledger,
22:21 UTC)" (README:259–260). AR4 finding 8 flagged both lines, and neither changed in `2e28e4a`. Ledger 22:39
records RB166b's reject of round 8 (`RB166-vc-review.md`), so round 8 split. Round 9 (`0618a8287af04f19`) was
delivered at 22:53 and RB198 accepted it at 22:58, with RB197 pending. FG062 round 7 split (RB175 reject 22:35,
RB176 accept 22:36). Round 8 (`401f920d26682523`) also split: RB196 accept at 22:51, RB195 reject at 22:56.
`grep ^Verdict` in RB195, RB196 and RB198 confirms these hashes. Both questions are gated on these rows ("Before
the gate credit that depends on them", README:160).

**Fix.** Update the last sentence of each to the current round, hash and split, with the ledger time.

**H3. STATUS.md keeps the strength reading that AR4 finding 1 removed from the README.** STATUS.md:13–15
says: "Round 18 of both rows (PX18b) states [0,1] … Until those rounds gain two accepts, read the first proof's
gate passes as covering only the strengths the rows actually run." README:366–369 now says "neither reading is
settled by the rows". README:24–25 says round 18 split, with CV31 rejecting both hashes (`CV31-gates-confirm.md`
holds `reject 3d018c179f650b19` and `reject 8e0ecea74329c403`) and round 19 in writing. STATUS therefore gives
the owner the reading AR4 called unsettled, and it waits on a round that will not be installed. NEXT-WORK.md:9–11
also points at "round 18" only.

**Fix.** Replace STATUS.md:13–15 with: "document validation passes; strength credit for [0,1] is not established;
round 18 split (CV30 accept, CV31 reject), round 19 (PX19) in writing." In NEXT-WORK.md:10–11, change "round 18"
to "round 19".

### Medium

**M1. "Gate rows today" contradicts itself on round 18.** README:363 says "PX18b is writing that round 18 for both
rows (ledger, 22:21 UTC)". The next sentence (L364) says round 18 split. Blocked capabilities (README:719) says
"PX18b writes round 18 … CV30 and CV31 then review it". Both are stale against ledger 22:42 (delivered), 22:50
(CV31 reject) and 22:51 (CV30 accept).

**Fix.** Use past tense in L363 ("PX18b wrote round 18, delivered 22:42"). In L719, write "round 18 split (CV30
accept, CV31 reject); PX19 writes round 19".

**M2. MN112 and TG174 bullets lag their own rounds (AR4 finding 8, rows 362 and 369, still open).**
- MN112 (README:376–380) says "remove it in the next round". The ledger shows round 5 delivered (P12e, 22:48),
  RB185 accept (`accept c8b61a3775d459bf`, 22:59), RB186 contested reject and AD1's ruling (22:57). RB186b was
  dispatched to replace RB186 (22:59). At the ledger's 22:59 row, round 5 could replace installed round 4 soon.
  The page does not mention it.
- TG174 (README:381–386) says round 6 is under review by RB146 and RB147. Round 6 split (RB146 reject, 22:29).
  Round 7 also split: RB187 reject at 22:48 and RB188 accept at 22:50, both on `23a23eb2c530396f`. Round 8 was
  delivered at 22:58 with RB209/RB210.

**Fix.** Name the latest round, its hash and its reviews in each bullet. Keep the installed hash explicit ("the
gate result is for round 4").

**M3. The round 19 citation and reviewer names are not in the ledger.** README:25–26 and L370 cite "ledger,
22:53 UTC" for PX19. The 22:53 row does not mention PX19. PX19 was dispatched in the second 22:51 row. The ledger
names no round 19 reviewers, yet README:432 lists "CV32, CV33 (pending)". `grep -n 'CV32\|CV33' LEDGER.md`
returns nothing, and no such files exist in `work/`.

**Fix.** Cite "ledger, 22:51 UTC". Write "reviews to be assigned" until the ledger names them.

**M4. The batch-1 box names the gap but recommends nothing (AR4 findings 2 and 3, partly fixed).** README:90–97
says batch 1 cannot start until the owner either decides four items now or amends ADR 0003. The page does not
say which path the lead recommends. The two sub-bullets still recommend "Set it at interface review, before
package 25" (L106) and "Approve the exact text at interface review" (L110). Those only work if the ADR is
amended, and the page does not say so there. The targeted CI is still "no recommendation on its content"
(L87, L229–231). So the owner still cannot approve a concrete gate.

**Fix.** Add one recommendation line to the box: either "amend ADR 0003 §'What the owner approves before batch
1' to move cap and wording to interface review" or "decide now". In L106 and L110, add "if ADR 0003 is amended".
Name a minimal CI content proposal, or say plainly that batch 1 waits on the owner naming one.

### Low

**L1. "Pass their gates" is still used without the qualifier** (AR4 finding 9, partly fixed). README:719: "AE029
round 17 and PR071 round 16 pass their gates". STATUS.md:27 says "Seven studies now pass their gates".
**Fix.** "pass the document validator".

**L2. PR071's install time still conflates installation with the first validator pass** (AR4 finding 10, open).
README:387: "installed 20:50 UTC, 7d34edb". Ledger 20:50 says filmcraft "fail[s] until CV26 and CV27 accept", and
ledger 21:12 records the first pass. **Fix.** "installed in joins 20:50 UTC (7d34edb); validator first passed 21:12
UTC".

**L3. The 23.9% figure lacks its scope** (AR4 finding 11, open). README:383. RB105:39 says "stored-word model …
over 200,000 unconditioned attempts". **Fix.** Add "(RB105 stored-word model, 200,000 attempts)".

**L4. CV28 counts lack their scope** (AR4 finding 14, open). README:396 says "72 catalogue lines over all 36
sources". CV28 samples 72 entries across 36 sources (AR4: 33 plate plus 39 host). The 3,123 are RGB words
(CV28:14), and the 8,793 are model replays. **Fix.** "3,123 RGB words checked, 8,793 model replays, 72 sampled
catalogue entries across 36 sources".

**L5. Validator provenance** (AR4 finding 13, open). README:338 says "validator built from 2d3742b (no source
newer)". The binary's mtime is 21:31 UTC (`ls -la`, 03:01 IST), before commit `2d3742b` at 21:32:37 UTC.
`git status tools/xtask` is clean. **Fix.** "binary from the worktree at 2d3742b's tree (mtime 21:31, commit
21:32)".

**L6. Attribution of the admission findings** (AR4 finding 6, open). README:354–358 still credits AX2 with
the pixel draw bands. AR4 says AX2 relied on AX1's quotes for those, and X70r:208 is not cited for the 0.95
alternative (L436). **Fix.** As in AR4 finding 6.

**L7. The first-round sentence uses two times.** README:963–964 says "had returned by 22:31 UTC" and "RB164 …
returned after the swap". RB164 returned at 22:31, so it falls under both phrases. **Fix.** "by the 22:27 swap"
in place of "by 22:31 UTC".

## Gate rows: hard counterexample check (all seven)

Ran from plugins-home at 23:01 UTC with `tools/xtask/target/debug/xtask`. The commands were
`joins docs --gates <study>` and `joins docs --hash <study> <row>`, plus `grep -E '^Verdict '` on each cited
file. `git diff 2765fab HEAD -- docs/system/plan/joins docs/system/plan/gates` is empty.

| Study | Exit, last line | Manifest entries | Live hash = manifest | Reviews and verdict lines | Counterexample |
|---|---|---:|---|---|---|
| soundcraft | 0, `SO1/SC-R1 1` | 1 | `ad79817586c4d2b6` yes | RB48 (rec), RB49 (corr): 1 line each, accept, last line | none |
| materialcraft | 0, `MG2/MC-R1 1` | 2 | `ce17b55c2be46448` yes | RB91 (corr), RB92 (rec): 1 each, accept, last line | none |
| texturecraft | 0, `TC-S1 1` | 1 | `68afe32bc9dc5a7c` yes | RB105 (corr), RB106 (rec): 1 each, accept, last line | none |
| filmcraft | 0, `F5/FC-R1 1` | 4 | `872123ef68256186` yes | CV26, CV27 (both corr): 2 lines each, PR071 accept then `AE029: reject 1ec24ce3855d8b69` last | none: the reject is for another row |
| anicraft | 0, `AG2/AC-T1 1` | 2 | `35da3956aac887f6` yes | RB127 (corr), RB137 (rec): 1 each, accept, last line | none |
| effectcraft | 0, `E8/EC-R1 1` | 4 | `3422376312644699` yes | CV28, CV29 (both corr): 1 each, accept, last line | none |
| photocraft | 0, `P5/PC-R1 1` | 1 | `058e9b93f51f9e7b` yes | RB154 (corr), RB174 (rec): 1 each, accept, last line | none |

That makes 15 manifest entries. The other validators also exit 0 at 23:01 UTC: `joins docs`, `products docs`
and `seams docs/system/plan/joins ..`, which ends `seams 780 verified`. README:336–347 reproduces. The README
gate bullets cite the same hashes, reviews and roles. PR071 and AE029 have no recomputation review, and the
page says so (L389, L401).

Newer candidates are not installed: MN112 r5 `c8b61a3775d459bf`, TG174 r7 `23a23eb2c530396f`, AE029/PR071 r18
`3d018c179f650b19`/`8e0ecea74329c403`, VC010 r9 and FG062 r8. None has two accepts on a hash in a manifest.
The installed rows therefore stand as stated.

## Number checks

I counted committed `RB*-review.md` and `CV*-gates-confirm.md` files directly under `work/`, using AR4's
regex `^Verdict (\S+): (accept|reject) ([0-9a-f]{16})[ \t]*$` read through `git show <rev>:<path>`.

| Revision | RB | CV | Files with verdicts | Accept | Reject | Lines | README claim |
|---|---:|---:|---:|---:|---:|---:|---|
| `21622b3` | 162 | 28 | 178 | 59 | 165 | 224 | L937–938: 162, 28, 224, 59, 165. Matches |
| `2765fab` | 164 | 28 | 180 | 61 | 165 | 226 | (AR4 table) matches |
| `e6ab911` | 195 | 30 | 213 | 78 | 185 | 263 | not claimed |

Other numbers checked:
- Seven installed rows.
- 15 manifest entries.
- Round numbers 4/4/6/8/16/17/6 match the ledger install rows 19:04, 20:41, 20:57, 20:50, 21:27, 21:40 and 22:15.
- The 28 legal ticks and the 0.332–0.398 range are as in AR4. I did not recompute them.

I did not recount AR4's other numbers (X70r, CV28 words, W8 arithmetic). README did not change those lines in
`2e28e4a`.

## AR4 status

| AR4 | Topic | Status | Where now |
|---|---|---|---|
| 1 | Full-range strength credit | Partly fixed | README:21–26 and 364–370 now give both readings. L719 still says "pass their gates", and STATUS.md:13–15 keeps the narrow reading (H3, L1) |
| 2 | Concrete CI gate | Partly fixed | README:94–97 states what is missing and that "CI owed" cannot land. Still no proposal (M4) |
| 3 | Batch-1 approval order | Partly fixed | README:90–94 box added. No recommended path, and L106 and L110 still defer to interface review (M4). Craft-libs timing is now explicit (L97) |
| 4 | Snapshot time | Fixed | README:5–7 |
| 5 | Off-grid rule history | Fixed | README:491 (X66 row) |
| 6 | X70/AX attribution | Open | README:354–358, L436 (L6) |
| 7 | First-round claim | Fixed, minor wording | README:963–964 (L7) |
| 8 | Live-status lag | Mostly open | Fixed for round 18 (L24–25, L431). Open for L249, L259, L376–380, L381–386 and L893–899 (H1, H2, M2) |
| 9 | Live-run wording | Partly fixed | "ever run" (L362) reads as a schedule claim and is acceptable. "Pass their gates" remains at L719 (L1) |
| 10 | FilmCraft install vs first pass | Open | README:387 (L2) |
| 11 | 23.9% scope | Open | README:383 (L3) |
| 12 | Review-role summary | Fixed | README:938–940 |
| 13 | Validator provenance | Open | README:338 (L5) |
| 14 | CV28 count scope | Open | README:396 (L4) |
| 15 | MX3 class count | Fixed | README:1029–1030 |

Totals: 5 fixed, 5 partly fixed, 5 open.

## Owner sections

| Required section | Heading (README line) | Current? |
|---|---|---|
| Decision log | `## Decision log` (442) | Yes. X71 is adopted and X67–X70 are proposed, matching the ledger. `grep X7[2-9]` finds no newer X ids |
| Blocked capabilities | `## Blocked capabilities` (714) | Partly. The strength row (719) is stale on round 18 (M1, L1). The other rows are unchanged and consistent |
| Per-app changes | `## Per-host changes, order and parallel work` (756), plus the new-app table (891–899) | Per-host plan is current. The new-app table is stale (H1) |
| Reuse examples | O1 bullet in the same section (826) | Present as a link with a one-line order. No worked example on the page itself |
| Implementation order | `## Gates in order` (695); W8 bullet (813) | Yes |
| Parallel assignments and gates | "Parallel pairs" (817), "Agents" (801), "Work split" (828) | Yes. Consistent with W8 and RW8 as cited |
| Benchmarks | `## Benchmarks and rejection criteria` (835) | Yes |
| Rejection criteria | Same section, verdict order 1–3 | Yes. The E8 cold-start bound is still owed and the page says so |
| Open questions | `## Open questions for the owner` (142), timing table (150–161) | Timing is current. Q12 and Q13 statuses are stale (H2) |
| Before batch 1 | `## Before batch 1 (owner)` (69) | Gap stated, path not recommended (M4) |

## Limits

- Read only. I wrote only this file and scratch under `~/.cache/AR6-1213/`.
- I did not rebuild the validator. I used the existing binary (L5).
- I did not re-derive AX4's lattice, CV31's escape or any pixel figure. I checked only that verdict lines and
  hashes match the claims.
- Ledger state is as of its 22:59 row. The ledger was being edited while I read it, and later rows may supersede
  H1, H2 and M2 further.
- I did not check the 215 relative links again.
