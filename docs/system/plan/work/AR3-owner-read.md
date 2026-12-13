# AR3 · Owner read of the P5 entry point candidate

Reviewer: AR3 (Claude Opus 5.5, medium effort). Subject: `docs/system/plan/work/RI2-README.md` (866 lines,
40.4 KB) at plugins-home `a34cae1`. Relative links resolve from `docs/system/plan/`. Started 21:21 UTC, written
about 21:45 UTC on 13 December 2026 (`date -u`).

Question: can the owner, reading only this page, tell in ten minutes what was decided, what waits on them, what
to approve first, and why the EffectCraft → FilmCraft writer proof comes first?

Short answer: **partly.** "At a glance" (lines 7–20) is a good one-minute summary. What was decided is clear
(decision log, lines 182–237). What waits on the owner is listed, but in three places that do not quite match. The
largest decision has no recommendation: how API 4 fits goals steps 1–5 (Before batch 1, item 2). The page states
the first-proof order but never says why it comes first. Two status lines are already stale. The page also
disagrees with ADR 0003 on the 21 December deadline.

## What I checked

| Check | Command or source | Result |
|---|---|---|
| Five gate exits on the "Gate rows today" table (lines 107–116) | `tools/xtask/target/debug/xtask joins docs --gates <study>` for effectcraft, filmcraft, soundcraft, materialcraft, texturecraft, 21:22 UTC | Last lines match the table exactly (`F5/FC-R1 1`, `SO1/SC-R1 1`, `MG2/MC-R1 1`, `TC-S1 1`, effectcraft: `review CV27-gates-confirm.md does not accept 1ec24ce3855d8b69`) |
| Every relative link target exists | `grep -o` of link targets in RI2-README.md, `test -e` from `docs/system/plan/` | 0 missing (anchors not checked) |
| Cited commits exist with the stated times | `git cat-file -e` on 9142d80, ffac4fd, 222a43b, ae8af40, 57f849c, 07978d0, 7d34edb, 2d5ac0d, c93d956, 37a6cf4 | All exist. ffac4fd committed 20:40 UTC, 222a43b 21:07 UTC and 2d5ac0d 19:30 UTC, as the page says (git shows IST, +05:30) |
| Clean EffectCraft pin has the Tier 2 workflow | `git --no-lazy-fetch ls-tree --name-only c365cc90aa69 .github/workflows/` in plugins-effectcraft | No `run-gate.yml` (18 upstream workflows, none of them `run-gate.yml`) |
| Ledger state after the page was written | LEDGER.md lines 905–909 | RB128 superseded by RB137; RB137 accepts AC116 round 6 (21:21); P16e dispatched at 21:17 |
| Owner scope decision | STATUS.md:274–285 | Steps 0 and 6 are out of scope until the owner reopens them |
| ADR 0003's owner list | docs/decisions/0003-api4-first-kit.md:55–67 | Still says "keep the separate serial 4 deadline of 21 December 2026" (line 58) |
| Reason for the pair order | M1-adoption.md:5, goals.md:9, ADR 0003 title, roadmap.md:1–6 | The only stated reason is in M1 line 5, one link away |

Not checked: anchor fragments, every figure in the decision log, the X67–X71 text against the ledger word by
word, and whether each first-level linked report supports its row. AR1 audits evidence; this review covers owner
readability and decisions.

## Owner decision table (falsifiable test)

"Decidable from the page" means a reader who knows goals.md can choose yes or no from the page and its first-level
links, and knows what follows from each choice.

| # | Decision | Where on the page | Recommendation? | Evidence link | Decidable from the page |
|---|---|---|---|---|---|
| B1 | Approve ADR 0003 (interfaces, file owners, tests, worktrees, format breaks, **File cap in bytes**, consent wording, exceptions) | 11–12, 450, 537–538, 564–565 | None stated. The ADR is "proposed, awaiting the owner" | [ADR 0003](../../decisions/0003-api4-first-kit.md) | **Fail.** No proposed byte value for the File cap anywhere on the page or in the ADR (ADR:61). W8 package 25 also leaves it owner-set (W8:119). No consent wording is shown |
| B2 | Reconcile API 4 with goals steps 0–9: change steps 2–5, allow early capability work and a second adapter, or wait | 11–12, 450, 566–570 | **None.** It lists options ("Authorize … or wait") | [goals](../../goals.md), [STATUS](../../../STATUS.md) | **Fail.** See the counterexample below |
| B2a | Keep "three consecutive green Tier 2 runs at exact revisions" | 567–568 | Implied: keep | none | **Fail.** Tier 2 is a tier of `run-gate.yml` (page line 51), and the clean pin `c365cc90aa69` has no `run-gate.yml` (ls-tree above; page line 668 says the same). The page asks the owner to keep a gate that cannot run until Q9's CI exists, and does not say so |
| Q2 | Narrow first SDK (D1) or hold for full capability | 13, 571, 624–627 | Yes, "subject to the milestone decision" | [D1](work/D1-core.md), [S2](work/S2-core-challenge.md) | **Fail.** It depends on B2, which has no recommendation |
| Q5 | Rule K for plugin panels | 13, 571, 639–646 | Yes | [C3](work/C3-ui-seams.md), [S3](work/S3-proposal-challenge.md), ui.md Open item 4 | Pass. Terms are defined (line 53). The undo trace is marked hypothesis |
| Q9 | Push scope for three forks, craft-libs scope, targeted CI gate | 13, 573–575, 667–676 | Yes, but "name the targeted CI" gives no candidate | [RW8](work/RW8-review.md) | **Partial.** Push scope is decidable. The CI gate is not: the page gives no proposed workflow or job, and the owner would have to design it |
| Q10 | Defer offline licence files (O13) for F5 | 13, 571, 677–681 | Yes ("ask the owner to defer", worded to a third party) | O13 in decisions.md, X57 | Pass, with a wording fix |
| X42 | Record at interface review | 571, 608 | Decided already (line 214) | [V42](work/V42-x42-check.md) | Pass; nothing to decide now |
| B5 | UI runs and publication need separate permission | 576 | None | none | Pass as a notice; it is not a decision now |
| Q1 | X36 network loss before affected retirements | 618–623 | Yes | source paths cited | Pass (needed later) |
| Q3 | Reopen web sessions (D48) | 628–631 | Yes | H1 | Pass (after F5) |
| Q4 | 1.10× cutover ceiling; E8 cold-start bound | 632–638 | Yes for the ceiling; **none for the E8 bound** (also 591–592) | BM1, N3, M2 | Partial (needed before cutover) |
| Q6 | Unblock and shipped deny lists | 647–655 | Yes | X60, N3 | Pass (before release) |
| Q7 | Support clock | 656–661 | Yes | N3, O2 | Pass (before release) |
| Q8 | craft-libs / kit split, RULES 3 | 662–666 | Yes | R11, PR11 | Pass (interface review) |
| Q11 | Stopped Job continues in a new undo group | 682–685 | Yes | D26 | Pass |
| Q12 | VC010 plug-in offset scales | 686–693 | Yes | P10 report | Pass |
| Q13 | FG062 instance overrides | 694–702 | Yes | — | Pass; the status line is stale (see edits) |
| Q14 | AC116 seed formula | 703–715 | Yes | P13 report | Pass; the status line is stale (see edits) |

Count: 19 decision items, 15 with a recommendation, 12 pass outright. All four failures are in the "now, before
batch 1" set: B1, B2, B2a and Q2. Q9 is partial.

## Hard counterexample

A reader who knows only goals.md gets "Decide now: questions 2, 5, 9 and 10" (line 13).

**They cannot decide question 2.** Its recommendation is to approve the three profiles "subject to the milestone
decision" (line 625). That milestone decision is Before batch 1, item 2 (lines 566–570). Item 2 has no
recommendation. The first-level links do not supply one either: ADR 0003 (lines 57–59) repeats the same open
choice, and goals.md argues against it. Goals bars "new SDK surface before what exists is proven in the app" and
"a second app's adapter before step 5" (goals.md:41–43). It also puts "freeze and publish API 3" at step 5
(goals.md:34). The page designs API 4 on a clean baseline that drops the 13 API 3 plugins step 3 would prove (line
26; ADR 0003:12–15). It never says whether steps 3 and 5 are replaced, moved or abandoned. So a reader holding
goals.md has three reasons to refuse Q2, and the page gives no case for accepting it.

They also cannot fully decide question 9: "name the targeted CI" (line 675) asks the owner to name a gate the page
never proposes.

## Why EffectCraft → FilmCraft comes first

The page states the order in four places (lines 501, 507–510, 528–529, 537) but gives no reason. The RV2 paragraph
(528–536) explains why a recount does not *change* the first proof, not why it was chosen. The reason exists one
link away:

- M1-adoption.md:5: "Adopt EffectCraft, then FilmCraft, then the text pair … keeps the first public claims tied to
  independent native picture writers."
- M1-adoption.md:79: E8/F5 "addresses X16/X24 and proves independent writers"; adding PhotoCraft early "costs a
  proof slot while the provider contract remains untested".
- goals.md:9 and RULES.md:13: "EffectCraft first, then the other apps."

This fails the brief's check "first-proof order not stated with its reason". It is fixable in two sentences
(edit 3).

## Readability

- **Order.** The owner's items (Before batch 1, lines 560–579; questions, 595–715) start at 63% of the page. They
  come after about 330 lines of gate-runner rules (239–427), including X67's 18 amendments. An owner reading top
  down reaches them only after the material least likely to change their decision. The "At a glance" bullets do
  link to them, which helps.
- **Three lists of "now".** Line 13 lists questions 2, 5, 9 and 10. Line 607 lists "Before-batch-1 items 1 and 2;
  questions 2, 5, 9 and 10". Lines 564–575 list ADR approval, reconciliation, questions 2, 5 and 10, then question 9.
  They agree in substance, but line 13 drops B1 and B2. Those two are the decisions everything else depends on.
- **Undefined terms an owner meets:** W8 (line 11, first linked at 540), ADR 0003 (line 11, first linked at 537),
  D179 (236), X2 (514), FC-R1, EC-R1, SC-R1 and MC-R1 (115, 141, 230), and "Astra High" (599), a model name. The
  rule "other codes name worker reports" (line 39) does not cover W8, D179, X2 or the `-R1` gate groups.
- **Size.** 866 lines and 40.4 KB. Ten minutes is enough for "At a glance" plus the two owner sections only if the
  owner jumps straight to them.

## Contradictions with goals.md and the linked ADR

1. **21 December deadline.** The page says "No date binds this plan while the 3 December decision holds" (line
   578), which matches STATUS.md:280–282. ADR 0003:58, the record the owner is asked to approve first, still says
   "keep the separate serial 4 deadline of 21 December 2026". An owner who approves the ADR as written re-imposes
   step 0. The page should flag this.
2. **New SDK surface before proof.** The page does not hide this conflict: lines 566–570 and the Blocked table at
   line 450 state it. But it gives no recommendation (B2 above).
3. **Tier 2 on a pin without it.** See B2a.

## Stale or overstated lines

1. Line 714–715: "Round 6 (`35da3956aac887f6`) is under review by RB127 and RB128 (ledger, 21:12 UTC)." The ledger
   says RB128 read a stale scratch report and was superseded by RB137 (LEDGER.md:905). RB137 accepts round 6
   (LEDGER.md:909; `work/RB137-ac-review.md:50`, `Verdict AC116: accept 35da3956aac887f6`). RB127 has no file yet.
2. Line 701–702: "Round 5 (P16e) is queued (ledger, 21:12 UTC)." P16e was dispatched at 21:17 (LEDGER.md:906).
3. Line 677: "ask the owner to defer O13". The page is addressed to the owner, so this reads as a note to a third
   party.

No figure I checked was false. The gate exits, commit existence and times, and link targets all reproduce.

Verdict P5-AR3: reject

1. **Line 571–572 and line 13 (Before batch 1 item 2, and At a glance).** Give B2 a recommendation and say what
   happens to goals steps 3 and 5. Replace lines 566–570 with: "Reconcile API 4 with [goals](../../goals.md) steps
   0–9. Goals bars new SDK surface before in-app proof and a second adapter before step 5 (goals.md:41–43), and
   step 5 freezes API 3. **Recommend:** <lead's recommendation: for example, replace steps 3–5 for this unit with
   the E0–F5 gates, which prove API 4 in EffectCraft and FilmCraft instead of API 3's 13 plugins, and keep step 2's
   file-hole tests as W8 package 25. Or state that the plan waits>. The [3 December 2026 owner
   decision](../../../STATUS.md) holds steps 0 and 6." Evidence: goals.md:34,41–43; ADR 0003:12–15,57–59; this
   review's counterexample. The lead must supply the actual recommendation; AR3 does not choose it.
2. **Line 567–568 (Tier 2).** Replace "Keep three consecutive green Tier 2 runs at exact revisions unless expressly
   changed" with: "Goals step 1 asks for three green Tier 2 runs. Tier 2 is a tier of `run-gate.yml`, which the
   clean EffectCraft pin `c365cc90aa69` does not have, so step 1 can only be met once question 9's targeted CI
   exists. Decide whether that CI's runs count as Tier 2." Evidence: `git --no-lazy-fetch ls-tree --name-only
   c365cc90aa69 .github/workflows/` (no run-gate.yml); page lines 51 and 668.
3. **Line 501 (Order).** After "The EffectCraft → FilmCraft writer proof comes first." add: "Why: goals and RULES 1
   put EffectCraft first. FilmCraft is the second host because the same frozen guest must then pass through a
   second, independent native picture writer, so the first public claim does not rest on one app's writer. E8 and
   F5 also carry X16 and X24 ([M1](work/M1-adoption.md), lines 5 and 79)." Evidence: M1-adoption.md:5,79;
   goals.md:9; RULES.md:13.
4. **Line 578 (dates).** Append: "ADR 0003 item 2 (`0003-api4-first-kit.md:58`) still says to keep the 21 December
   serial 4 deadline. The 3 December decision supersedes it, so amend the ADR before approving it." Evidence:
   ADR 0003:58; STATUS.md:280–282.
5. **Line 564–565 (B1).** Add the proposed File cap in bytes and point to the consent wording, or say: "The File
   cap and consent wording are not yet proposed; the owner sets them at interface review, before package 25."
   Evidence: ADR 0003:61; W8-implementation-order.md:119.
6. **Line 674–676 (Q9).** Name the proposed targeted CI gate (workflow and jobs) or say that none is drafted yet
   and which package drafts it. Evidence: page line 668; ls-tree above.
7. **Line 13.** Replace "questions 2, 5, 9 and 10" with "Before batch 1 items 1 and 2, then questions 2, 5, 9 and
   10", to match line 607. Evidence: lines 13, 607, 564–575.
8. **Line 714–715 (Q14).** Replace "Round 6 (`35da3956aac887f6`) is under review by RB127 and RB128" with "Round 6
   (`35da3956aac887f6`): RB137 (recomputation) accepts it; RB127 is pending. RB128 was withdrawn after reading a
   stale report". Evidence: LEDGER.md:905,909; work/RB137-ac-review.md:50.
9. **Line 701–702 (Q13).** Replace "Round 5 (P16e) is queued (ledger, 21:12 UTC)" with "P16e is writing round 5
   (ledger, 21:17 UTC)". Evidence: LEDGER.md:906.
10. **Line 677.** Replace "ask the owner to defer O13 for F5" with "defer O13 for F5". Evidence: line 597 says the
    questions are addressed to the owner.
11. **Terms table (lines 22–53).** Add W8 (45-package implementation order, link), ADR 0003 (link), D179, X2 and
    the `-R1` gate groups (FC-R1, EC-R1, SC-R1, MC-R1). Replace "Astra High" at line 599 with "a second model".
    Evidence: lines 11, 115, 141, 230, 236, 514, 599.
12. **Structure (optional, not required for accept).** Move "Before batch 1" and "Open questions for the owner"
    directly after "Terms", and move the X67–X71 full text into a work file linked from the decision log. That
    puts the owner's items in the first quarter of the page.
