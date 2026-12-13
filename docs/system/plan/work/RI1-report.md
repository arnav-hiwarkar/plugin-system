# RI1 · Integration report for the P5 README candidate

**RI1, Opus High, 13 December 2026, 20:08–20:20 UTC.** Candidate: [RI1-README.md](RI1-README.md), 760 lines,
77,140 bytes, SHA-256 prefix `1eafc05e7195dbae`. Base: `docs/system/plan/README.md` as committed at
plugins-home `e726646` (285 lines, 55,068 bytes, SHA-256 prefix `5f83852ffbbe9c3b`). The README was unchanged
through HEAD `37a6cf4` (checked with `git diff e726646 HEAD -- docs/system/plan/README.md`, empty). Inputs:
[FR1](FR1-readme-review.md) (34 findings against `94590b9`), [FR2](FR2-readability.md) (readability, against the
`168ccb4` snapshot), [LEDGER.md](../LEDGER.md) read at 20:08 and again at 20:17 UTC. Line numbers below are
candidate lines. Nothing ran in any app, guest, codec or runner. Every claim here is paper or source unless marked
measured.

## Result

- **Probe exits 0.** No X id, owner question number or link target from the current README is lost. All 122 link
  targets in the candidate exist relative to `docs/system/plan/`, including heading anchors. The three inbound
  anchors other files use (`#decision-log`, `#blocked-capabilities`, `#benchmarks-and-rejection-criteria`) survive.
- **FR1:** 29 findings applied; the 5 already applied (2, 3, 10, 14, 21) are kept, and the remainders of 3 and 10
  were completed. 2 findings (23 and 24) were written from the current ledger because FR1's text had gone stale.
- **FR2:** every edit applied, 4 with corrections and 3 declined or varied, each with a reason below.
- **Three new correctness fixes** found while integrating (table "Found by RI1").
- **Sentences over 40 words:** 9 in the current README by the probe's splitter, 0 in the candidate.
- **Cost:** the page grows from 285 to 760 lines (+167%) and from 55,068 to 77,140 bytes (+40%). Most of the line
  growth is lists and the 28-row Terms table that replace long table cells.

## Probe

Dependency-free Rust, no comments, at `~/.cache/ri1-1213/probe/src/main.rs`. It compares two Markdown files and
fails on any lost X id, lost owner-question number (numbered items under "Open questions for the owner"), lost link
target, missing relative target or heading anchor, missing inbound anchor, or any drop in the count of 30 qualifier
words. It also reports other lost report codes (informational) and sentences over 40 words.

```sh
cd ~/.cache/ri1-1213/probe
TMPDIR=~/.cache/ri1-1213/tmp CARGO_TARGET_DIR=~/.cache/ri1-1213/target cargo build --offline -j 3 -q
cd /home/ash/Projects/artCraft/work/plugin-system/plugins-home/docs/system/plan
~/.cache/ri1-1213/target/debug/ri1probe README.md work/RI1-README.md .
```

Output of the final run (20:19 UTC), exit 0:

```text
decision ids X: old 43 new 64 lost [] added ["X15", "X16", "X17", "X19", "X2", "X20", "X21", "X25", "X27", "X29", "X30", "X32", "X34", "X35", "X37", "X50", "X51", "X52", "X56", "X59", "X6"]
owner questions: old {1, ..., 14} new {1, ..., 14} lost []
link targets: old 107 new 122 lost []
link targets added: ["#before-batch-1-owner", "#decision-log", "#gate-rows-today", "#gates-in-order", "#objections-carried-into-gates", "#when-each-question-is-needed", "#x67--seeded-edit-walk", "#x68--build-the-runner", "#x69--runner-observables", "#x70--close-each-fault-axis", "../adapter.md#8-levels-l0-to-l3", "../decisions.md", "LEDGER.md#outstanding-objections", "work/CT1-convergence-tracker.md", "work/M1-adoption.md#sequence-when-implementation-is-authorized"]
link targets checked: 122
other ids lost (informational): []
qualifier "paper" old 14 new 20 · "proposed" 8→27 · "hypothesis" 3→3 · "provisional" 4→6 · "estimated" 1→1
  · "about" 5→5 · "at most" 2→4 · "draft" 1→4 · "not evidence" 2→2 · "uncredited" 10→12 · "owed" 1→1
  · "open" 7→15 · "only" 52→62 · "not " 29→38 · "no " 37→50 · "never" 13→13 · "until" 21→26 · "pending" 0→2
  · "if " 12→15 · "scratch" 4→4 · "excerpt" 2→2 · "in-sample" 1→2 · "on paper" 1→3 · "one reviewer" 1→2
  · "specified" 0→3 · "trial" 4→9 (all ok)
sentences over 40 words: old 9 new 0
lines: old 285 new 760; bytes: old 55068 new 77140
RESULT: pass
```

The qualifier lines are condensed here; the raw output is `~/.cache/ri1-1213/probe-final.txt`. The same probe run
on the current README against itself also exits 0 (107 links, 43 X ids, 14 questions).

**Limits of the probe.** Qualifier counts are totals, not per sentence. A qualifier could move from one claim to
another and still pass. I therefore checked each rewritten claim by hand against the hard counterexample. Two
drops were caught that way and fixed: X64 lost "never" (restored: "a guest never starts, stops or moves the
project transport") and X46 lost "only the activation boundary … makes it Active" (restored, line 154). The
anchor slug follows GitHub's rule (lowercase, drop punctuation including `·`, spaces to hyphens) and was not
checked in a renderer. Ranges like "X27–X29" keep X28 only as a range.

## FR1 findings

"Applied" means the paste-ready text, re-anchored to the current page. Lines are candidate lines.

| # | Status | Line | Note |
|---|---|---|---|
| 1 | Applied | 52, 79–85 | Heading is "Validate the planning data". The runner sentence says "If built, … must record"; the manual oracle review is added |
| 2 | Kept (4552c12) | 72–75 | Verdict-line rule and the ae8af40 note kept; split into a list |
| 3 | Kept, completed | 88–94, 695–696 | 4552c12 fixed the gate paragraph; the Evidence quality copy still said "One row gates", now "two accepting reviews … not a delivery gate" |
| 4 | Applied | 92–93 | "two accepts in six rounds, with one review relaunched after a provider filter" |
| 5 | Applied | 166; 660–666 | X64 row rewritten; AP13 line now says recording state is needed and missing today |
| 6 | Applied | 167 | X65: validator checks `held:` structure; execution proof owes draw time and attempt |
| 7 | Applied | 168, 743–746 | X66 and recipe step 7 cite a joint replay witness; "constraints are meant to force" replaces "force" |
| 8 | Applied | 213–216 | X67 amendment (8): RB52's four survivors and the two-valued Undo witness replace "with high probability" |
| 9 | Applied | 251–270, 702 | X68 "MX2 expects … on paper"; Evidence quality says X68 "proposes moving" |
| 10 | Kept, completed | 114–118 | 4552c12 removed "replaces". The `obs.handoff` sentence was still missing; added |
| 11 | Applied | 154 | X46 fresh-unblocked rule, Blocked digest, synthetic decision; the "only … Active" qualifier kept |
| 12 | Applied | 174 | Q16 status "Specified, not built"; package 10 owes the carrier |
| 13 | Applied | 367–369 | LoopCraft 97 paper and 3 blocked, re-measured (below); `geometry@1` and the fourteen rows added to the 3D row |
| 14 | Kept (4552c12) | 416–420 | Pre-install preview blocker unchanged |
| 15 | Applied | 384–386 | New section "Objections carried into gates" |
| 16 | Applied | 387–389 | X30 and X32 |
| 17 | Applied | 390–392 | X56 |
| 18 | Applied | 371–373 | X50, X51, X52 as three Blocked rows |
| 19 | Applied | 420–429, 539 | "Successful F5 would qualify"; official Text gate after F5; X2 trial conditions; question 2 changed the same way |
| 20 | Applied | 459–464 | N2 commands are specifications; 1,398 and 1,502 packages; clean kit has ext-core and ext-store only |
| 21 | Kept (4552c12), extended | 481–486, 491–492 | Item 2 unchanged. Added: no date binds while the 3 December decision holds, and what the 2026-12-28 expiry does (STATUS.md, 3 December entry) |
| 22 | Applied | 505–507, 545–553 | Benchmarks and question 4 name the open E8 cold-start bound |
| 23 | Rewritten from ledger | 601–605 | FR1's text said round 5 was in progress. At 20:14 UTC RB78 accepted and RB77 rejected VC010 round 5 (`acba408cb638692a`) and round 6 (P10f) was dispatched (LEDGER checkpoint log). The "on" case stays uncredited (P10 report:213) |
| 24 | Applied, updated | 609–612 | Override-dependent cases provisional. Updated: RB69 accepted and RB68 rejected FG062 round 2; round 3 (P16c) is being written (LEDGER, 20:09) |
| 25 | Applied | 629–630 | Kit author loop vs later scripts and expressions |
| 26 | Applied | 645–662 | AP list rewritten as a list with FR1's counts; AP3 40 cases and the 20 REAPER cases are FR1's figures (not re-counted) |
| 27 | Applied | 667–669 | D123/D124/D125/D134 mapping verified at decisions.md:133–153 |
| 28 | Applied | 675–681, 683–690 | "zero exactly repeated null texts" re-measured (below); R10 7 vs R6 13, 14 agreements, kappa 0.45 |
| 29 | Applied, merged | 692–712 | Installed rows and the nine drafts listed. The 2d5ac0d "four proposals" sentence is kept as a dated snapshot, with later splits named |
| 30 | Applied | 747–760 | Retrospective sample at mixed revisions; MX3r 14 of 15; "paper marks by one reader" kept |
| 31 | Applied | 138–139 | X3 and X4: 5% budget, dirty-page failures, 14.79× and 7.09× (W09:97–98, measured by W09) |
| 32 | Applied | 620–623 | Two-placement reorder control for question 14; RB64/RB65 split and round 4 noted |
| 33 | Applied | 393–395 | X25, X27–X29, X34–X35 |
| 34 | Applied | 396–398 | X37 and X59 |

FR1's "Hard counterexamples" table maps to findings 1, 3, 5 and 19 above.

## FR2 edits

| FR2 item | Status | Line | Reason |
|---|---|---|---|
| Summary at the top (verdict cause 1) | Applied | 7–18 | "At a glance": built, waiting, decide now, gate rows, decisions |
| Status line on each decision row (Q1) | Applied | 122–127, 136 | Status column plus a status paragraph. Statuses follow the ledger's resolution column (checked per row at 20:10 UTC). FR2 listed X3 as decided; the ledger says "partly resolved", so it is "Decided in part". Q16 is "Specified, not built" (FR1 12) |
| Rows in id order (Q1) | Applied | 136–174 | X ids ascending, then D1 and Q16 |
| X67 cell cut (Q1 second edit) | Varied | 136 (row), 181–249 | X67, X68, X69 and X70 moved out of the table into "Gate-runner rules (proposed)" with a summary and lists. I kept the full text on the page rather than moving it to MX3 alone, because MX3's "without loss" is its own claim and the README text carries per-amendment reasons. MX3 is linked |
| Two Blocked rows, "Package C" (Q2) | Applied, corrected | 363–364, 367–368 | The AE029/PR071 row says "proposed X70 changes the method" and "a trial", not FR2's "X70 replaces" (FR1 10). Package C is "SDK, author tooling and UI work (Package C)" |
| Host groups and retirements (Q3) | Applied, corrected | 404–413, 430–435 | Checked against M1 §What each host changes. FR2's "the others have no guest loader" was wrong for CADCraft (extension autoload; arbitrary LISP is a retirement blocker), StencilCraft (embedded wasmi), VectorCraft (vectorcraft-js) and MaterialCraft (Plugin Manager placeholder); all four now named |
| Parallel pairs (Q4) | Applied | 440, 456–457 | Verified at W8:90, including "34 moved after 33 by RW8"; DeckCraft sentence split (436–439) |
| Gates in order (Q5) | Applied, corrected | 341–358 | Built from roadmap.md:60–86 and M1 §Sequence. FR2's list omitted E0, D-read, R, A and Draft, and put install-lands-Off under Trust; X46 puts it at Kit. The acceptance sentence is marked as a summary that adds no rule |
| Decide-now index (Q6) | Applied, varied | 514–527, 484–485 | Placed under Open questions, with item 3 of Before batch 1 linking to it. The timing is marked as the lead's proposal. **Declined part:** FR2's "catalogue serial 4 by 21 December 2026" deadline, because it contradicts the 3 December owner decision (FR1 21). The expiry date and its effect are stated instead (491–492) |
| Question 9 split (Q6, sentences) | Applied | 580–590 | Three grants as sub-bullets; question number 9 kept |
| Question 9 duplicates item 4 (Q6) | Declined | 486–489, 580 | Item 4 is the precondition and question 9 the recommendation; both are cited elsewhere by number |
| A study is not adoption (Q7) | Applied | 716–718 | |
| Recipe step 2 split; "100 products" vs workflow IDs (Q7) | Applied | 727–736 | Clarified from joins/README.md:13–14: the join covers exactly the 100 IDs `products docs --sample` selects |
| Ledger-only ids X1, X22, X36, X39, X41, X53 | Applied, corrected | 129–134 | X53 wording uses "local operations the chapters lack"; the count (at most 85, possibly 82) stays in the per-host section |
| 28 undefined terms | Applied, corrected | 20–50 | All 28 defined, some merged (receipt and cold receipt; L levels and L1 slice; Package C as Packages A–D). **Corrected:** O17 is "whether every new public operation needs the owner" (decisions.md:251), not "licence policy" as FR2 had it; O2 added. Kit and Trust follow roadmap.md and X46. The stop condition is X70's |
| Sentences over 40 words | Applied | whole page | 0 remain by the probe's splitter (which also splits at semicolons) |
| Round story at line 32 to the ledger | Varied | 87–118 | Kept on the page as a round table, so no count or review id is lost |
| Repeated X54 rates | Declined | 158, 683–690 | The X54 row keeps them as the decision's evidence; Evidence quality adds R9 and R10. Removing either loses a source location |
| Draft markers | Partly applied | 5, 510–512 | "added HH:MM UTC" stamps removed from questions 11–14 (the ledger keeps them). "Draft:" (line 5) kept: it is a qualifier, and the lead should drop it only when the page is final. "15:12 UTC" kept, reworded, because it tells the handover FR1 (FR1-handover-review.md) from the README FR1 (FR1-readme-review.md) |
| Stale "round 13" | Already fixed | — | Fixed in 94590b9 before RI1 |

## Found by RI1

| Where | Current README | Fix in candidate | Evidence |
|---|---|---|---|
| Gate paragraph, round attribution | "CV8 rejected round 6, CV7 and CV10 rejected round 7" | Round 6: CV7, CV8. Round 7: CV10 (lines 103–104) | Verdict lines: CV7 and CV8 both end `reject 3b207cb1d7e2e9d1` / `b21247b945ff9a0e`; CV10 ends `reject da69cf6136864e80` / `7bf3958da60c03da` (source, read 20:16 UTC). LEDGER 17:49 names 3b207cb1d7e2e9d1 as round 6 |
| Gate paragraph, round 3 | "CV2 rejected round 3 of both rows" | "CV1 accepted; CV2 rejected both rows" (line 100) | CV1 ends `accept 662b1913ffc0f1da` / `accept 6b36db4aa635abf7`; CV2 rejects the same hashes |
| Round 15 state | "PX15 writes round 15" | Installed, under review by CV24 and CV25 (lines 16, 112, 117, 364, 696–699) | `gates/effectcraft.tsv` AE029 `aeff5667df916de1` and `gates/filmcraft.tsv` PR071 `15aa484dcf0c99e2` at 37a6cf4 |

**Unresolved numbering.** [CT1](CT1-convergence-tracker.md) numbers pixel rounds by distinct hash, so its round 12
is the README's and ledger's round 14 (offset 2 throughout). The candidate keeps the ledger's numbering and says so
(lines 697–699). The lead should pick one numbering before P5.

## Measurements made here

- `tools/xtask/target/debug/xtask joins docs` (existing binary, mtime 20:00 UTC; not rebuilt), run 20:10 UTC, exit
  0. Output at `~/.cache/ri1-1213/joins.txt`. LoopCraft: 100 rows, 97 paper, 3 blocked. All 24 studies report
  `repeated_nulls` 0. **measured**
- Verdict lines of CV1, CV2, CV4–CV13, CV24 and CV25 read with grep (CV24 and CV25 had no verdict line at 20:16 UTC).
  **source**

## What I could not verify

- FR1's AP3 "40 cases across Obsidian and Logseq" and the RB52 survivor count are carried from FR1 without a
  recount.
- The proposed timing in the question index (lines 514–527) is my reading of the plan, marked for the owner to confirm.
- Heading-anchor slugs were computed with GitHub's rule in the probe, not checked in a renderer.
- I did not rebuild the validator, rerun nextest, seams or products, or run any app, guest, codec or runner.
- The ledger kept moving while I worked (eight commits from `e726646` to `37a6cf4`). Facts are as of 20:17 UTC for
  VC010, FG062, AC116 and round 15; later rounds will stale questions 12–14 and the round table.
