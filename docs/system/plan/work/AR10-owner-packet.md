# AR10 · Owner-packet test of the entry page (P5)

Reviewer: Opus 5.5, medium effort (second model). Paper review of planning documents only.

**Scope.** `docs/system/plan/README.md` at plugins-home `cd11150` (later than `007253b`; the only README change since
`007253b` adds the W8 reviewer rotation and the 2,485-line target, lines 835–836 and 845). Sources read: ADR 0003
(`docs/decisions/0003-api4-first-kit.md`), W8 lines 1–30 and 100–125, `docs/goals.md`, `STATUS.md` (3 and 12
December entries), `docs/system/limits.md:189–192`, `docs/system/decisions.md` O16, O1 lines 81–104, AR8 §4. Not
read: BM1, N3, P10/P13/P16 reports, so the rows that rest on them are marked "not checked". No validator, cargo or
app ran. README line numbers below are at `cd11150`.

**Question.** Reading only the entry page and its links, can the owner give every approval batch 1 needs in one
sitting?

**Short answer.** No. The order (item 2, then item 1, then questions 2, 5, 9, 10) is consistent, and 12 of the 14
open questions carry a recommendation and a timing that agree with their sources. But three things block a
one-sitting approval: (1) the page asks the owner to approve "exact interfaces" and defers the File cap and consent
text to an "interface review" that no document holds and no package, gate or date schedules (W8:23 requires the
architect's interface, path and test plan before implementation); (2) the targeted CI gate has no recommendation
and no writer, yet the page says batch 1 waits on it; (3) question 8 / rule exceptions and format breaks are asked
"now" in one place and later in another, and the craft-libs push timing is left to the owner with no
recommendation, although line 15 says every decision carries one.

## 1. Decision table

Deadline vocabulary: before batch 1, interface review, batch 5, later (named event).

| # | Decision (README line) | Recommendation | Deadline on the page | Depends on | Source agrees? |
|---|---|---|---|---|---|
| D1 | Item 2a: API 4 through F5 replaces goals steps 1, 3, 4, 5; FilmCraft as second adapter (80, 119–132) | Yes; marked as the lead's reading, "no single document states it" | Before batch 1, first | Nothing | Yes. ADR 0003:59–61 asks for explicit reconciliation; W8:23 "older API 3 sequence"; goals.md:41–43 bars the second adapter before step 5, which this decision overrides explicitly |
| D2 | Item 2b: targeted CI runs count as Tier 2 (81, 133–138) | Yes, for this unit | Before batch 1 | D1; D12 (a CI must exist) | Yes. W8:22, W8:29 ("three exact-SHA green Tier 2 runs as a landing requirement unless superseded"), W8:119; ADR 0003:60 |
| D3 | Item 1: approve ADR 0003 (82, 107) | Yes, after item 2 | Before batch 1 | D1; and ADR item 2's "exact interfaces, file owners, tests, worktrees and destinations" | **No.** ADR 0003:59 and W8:23 require an approved interface, path and test plan; no such document exists (`docs/decisions/` holds 0000–0003 only; ADR 0003:81–84 defers tasks to W8, whose commands are "proposed, not run"). See H1 |
| D4 | Item 1: File-param cap in bytes (83, 111–115) | None, with reason (owner product call; no document proposes a value) | Before batch 1 per ADR; "interface review, before package 25" if ADR amended | Amendment D8; interface review (unscheduled) | Partly. ADR 0003:62 says before batch 1; W8:119 and limits.md:191 agree that it is owner-set and distinct from the 4 MiB range limit |
| D5 | Item 1: consent wording (84, 116–118) | Use permissions §7 separate lines (O16) | Same split as D4 | D8 | Yes on substance (decisions.md:250 O16). Timing as D4 |
| D6 | Item 1: format breaks (85, 104) | **None** ("hypothesis, to test against prior readers first") | Line 104: "decide … now" | W8 packages 14/16/28/39 prior-reader tests | **No.** W8:117 tests prior readers "before reserving" EC 3 / FC 23; package 14 is batch 7 (W8:57). Asking for a decision now, with no recommendation, contradicts the test-first order. See H3 |
| D7 | Item 1: rule exceptions (= question 8) (86, 104, 164, 223–227) | None needed; the split needs no RULES 3 exception | **Now** (86, 104) and **at interface review** (164) | Q16 / R11, PR11 | Internal conflict. ADR 0003:62 says before batch 1. See H3 |
| D8 | Amend ADR 0003 to move cap and exact wording to interface review (103–105) | Yes | Before batch 1 | D3 | Not yet applied: ADR 0003:62 still lists both before batch 1 (72b9d55 amended only the strength clause, ADR 0003:8–9, 42) |
| D9 | Question 2: three profiles as private proof candidate (87, 180–186) | Approve, conditional on D1 | Before batch 1 | D1 | Yes. ADR 0003:18–21, 65; W8:23 |
| D10 | Question 5: Rule K (88, 200–207) | Adopt | Before batch 1 | Nothing | Yes with ADR 0003:65. W8:23 says "before Kit", which is later; the earlier date is compatible |
| D11 | Question 9a: scoped pushes for kit, EffectCraft, FilmCraft forks (89, 228–237) | Grant | Before batch 1 | Nothing | Yes. ADR 0003:66; W8:22 |
| D12 | Question 9b: targeted CI gate (90, 238–241) | **None** ("no document drafts the workflow") | Before batch 1 (105: "batch 1 then waits only on" it) | A workflow that no package writes | Partly. ADR 0003:66–67 wants it before batch 1; W8:22 lets work proceed with "CI owed" until it exists and W8:27 requires it only "before landing". See H2 |
| D13 | Question 9c: craft-libs push scope (89, 100–101, 141–143, 148–149, 231–237) | "Grant craft-libs scope explicitly" without a date; lines 100–101 ask the owner to "settle which governs" with no recommendation | Before batch 1 (W8:22) or only fork and base before batch 5 (ADR 0003:67–68) | Package 10 (batch 5), 13, 14 (batch 7) | Sources disagree (AR8 M3, still open). See M1 |
| D14 | Question 10: defer O13 for F5 (91, 242–246) | Defer | Before batch 1 | Nothing | Yes. ADR 0003:49–50, 65 |
| D15 | Record X42 (139, 164) | Record (X42 decided, line 508) | Interface review | Interface review | Yes. ADR 0003:63–64 |
| D16 | Item 5: UI runs and publication permission; contract changes (144) | None stated | UI runs and publication: unspecified; contract changes before freeze | — | Yes. ADR 0003:62–64; W8:23 |
| D17 | Question 1, X36 network (174–179) | Keep closed; block affected retirements | Before any affected retirement | O12 for any broker | Yes. ADR 0003:49 |
| D18 | Question 3, X22 web sessions (187–191) | Keep closed through F5 | After F5 | — | Yes. ADR 0003:49–50 |
| D19 | Question 4, BM1 1.10× ceiling (192–199) | Trial ≤1.10×; E8 cold-start bound has none, with reason | Before cutover | BM1, N3 | ADR 0003:75–76 defers to approved thresholds. BM1/N3 not checked |
| D20 | Question 6, X60 unblock and deny lists (208–216) | Local block now, no shipped deny list in F5 | Before release | — | Yes. ADR 0003:40 ("this rollout has no unblock") |
| D21 | Question 7, support clock (217–222) | 24 months per kind major; SDK window provisional under O2 | Before release | O2 | Not checked (N3) |
| D22 | Question 11, X26 Job stop (247–250) | Stop, as decided | Before EffectCraft Jobs | — | Yes. ADR 0003:44 |
| D23 | Question 12, VC010 (251–261) | Yes, scale like Offset Path | Before VC010 gate credit | — | Not checked (P10 report) |
| D24 | Question 13, FG062 (262–274) | Yes, in the instance override set | Before FG062 gate credit | — | Not checked (P16) |
| D25 | Question 14, AC116 seed formula (275–289) | Adopt as a kit rule for every host | Before AC116 gate credit | — | Not checked (P13) |
| D26 | Question 8, Q16 split (223–227) | Split as written, no exception | See D7 | — | Same as D7 |
| D27 | E8 cold-start bound (196–197, 890) | None, with reason | Before cutover | — | Consistent between lines 196 and 890 |

All 14 open questions have a recommendation; question 9's CI half and question 4's cold-start bound say why they
have none. Question 8 is the only question with two deadlines.

## 2. Section table

| Required section | README lines | Present | Current at `cd11150` | Usable without the ledger |
|---|---|---|---|---|
| Decision log | 475–531 | Yes | Yes (X71 adopted, X67–X70 proposed, matches lines 29–31) | Yes; full histories link to reports |
| Blocked capabilities | 747–767 | Yes | Yes (packages 02, 22 landed; others wait) | Yes |
| Per-app changes | 789–803 (retirements), 913–947 (more apps) | Yes | Yes | Yes for retirements; sizes need M1 |
| Reuse examples | 861–862 | **Pointer only** | — | **No.** The page names no follow-on product. O1:81–104 names them (Reveal Rhythm: FilmCraft, EffectCraft, DeckCraft; Exposure Ticket: LightCraft, EffectCraft, FilmCraft; Plane Carry; Source Ledger) and the capability each reuses. See M3 |
| Implementation order | 844–854 | Yes | Yes (45 packages, 30 batches, critical path) | Yes |
| Parallel assignments and gates | 728–745, 834–836, 852–867 | Yes | Yes (cd11150 adds the W8:24 rotation, AR8 M4 closed) | Yes |
| Benchmarks | 870–891 | Yes | Yes | Yes |
| Rejection criteria | 870–891 | Yes | ADR cite off by one line (L1) | Yes, with ADR 0003:70–77 |
| Open questions | 151–289 | Yes | Yes (14 questions, index at 161–170) | Yes |

## 3. Findings

### High

**H1 · Hard counterexample: an approval the page treats as sufficient still leaves batch 1 blocked by an unwritten,
unrequested interface plan.**
README:107–108 asks the owner to "Approve ADR 0003 … exact interfaces, file owners, tests, worktrees and
destinations", and lines 103–105, 114–115, 118, 139 and 164 defer the File cap, the consent text, question 8 and
X42 to an "interface review". Neither the term nor the event is defined (Terms, lines 35–70, has no entry) and no W8
package, gate or date schedules it (grep for "interface review" finds it only in README and ADR 0003:63).
W8:23 requires, before implementation: "Approve the architect's interface, path and test plan in H
`docs/decisions`, authorized worktrees and destinations including L". `docs/decisions/` holds only 0000–0003, and
ADR 0003:81–84 hands its tasks to W8's package table with "commands … proposed, not run". So once the owner grants
everything the page asks, package 01 (batch 1, writer A, Opus high, W8:44) still lacks the approved interface plan
W8 requires, and the page neither asks for it nor says who writes it.
Fix: add a row "Interface, path and test plan (W8:23; ADR 0003 item 2): not yet written. Recommend: accept W8's
package table as the path and test plan for batches 1–N, and schedule the interface review as a named step
(writer, reviewer, due before package 11/13) that also sets the File cap and consent text and records X42."

**H2 · The targeted CI decision cannot be made in one sitting, and line 105 overstates what batch 1 waits on.**
README:105 "Batch 1 then waits only on the owner naming the targeted CI workflow, which no document drafts" and
238–241 "No recommendation on its content". The owner cannot name a workflow that does not exist, and no W8 package
writes one (README:239). W8:22 already gives the interim ("until then each exit names the local command and records
'CI owed'") and W8:27 makes the gate a landing requirement ("before landing"), so batch 1 need not wait. ADR 0003:66
says "a named targeted CI gate before batch 1", which is the stricter reading. The page shows both but recommends
neither path. "Only" is also false given H1, H3 and M1.
Fix: replace line 105's sentence with "Recommend: start batch 1 under W8:22's interim (each exit records 'CI owed'; nothing lands); add one package (or an owner task) that writes the targeted workflow on the forks before the first landing, and amend ADR 0003 item 5 to say so."

**H3 · Question 8 / rule exceptions and format breaks carry two deadlines, and format breaks has none of the
recommendation the page promises.**
- Rule exceptions: table line 86 and line 104 ("decide format breaks and rule exceptions now") put question 8
  before batch 1; the index at line 164 puts question 8 "At interface review"; line 14 "Decide now" omits it.
  ADR 0003:62 puts it before batch 1.
- Format breaks: line 85 gives no recommendation; line 104 asks for a decision now; W8:117 tests prior readers
  "before reserving proposed EC 3 or FC 23", which happens in packages 14/16/28/39 (package 14 is batch 7, W8:57).
Fix: line 164 "At interface review | record X42" and line 163 "…; questions 2, 5, 8, 9 and 10"; line 14 add
question 8. Line 85 and 104: "Recommend: approve the policy now (no format version is reserved until package 14's
prior-reader test passes against the merged pins, W8:117); approve the exact version numbers at that package."

### Medium

**M1 · Craft-libs push timing: still no recommendation (AR8 M3 open).** README:100–101 "The owner should settle
which governs"; 141–143 and 235–237 recommend granting scope "explicitly" with no date; 148–149 restates the
conflict. W8:22 asks for push authorization for "K, EC, FC and L forks" before batch 1, and W8:23 for destinations
"including L" before implementation; ADR 0003:67–68 asks only for the fork and base before batch 5. Line 15 claims
every decision "carries a recommendation or says why it has none"; this one does neither.
Fix: "Recommend: grant craft-libs push scope with the three forks before batch 1 (W8:22; package 10 writes L in
batch 5 and must not wait on a second sitting), and name its fork and base before batch 5; amend ADR 0003 item 5 to
match."

**M2 · D8 is recommended but ADR 0003 still says otherwise.** README:103 recommends amending ADR 0003; ADR 0003:62
still lists cap and wording before batch 1, and 72b9d55 changed only the strength clause (ADR 0003:8–9, 42). The
page is accurate ("If ADR 0003 is amended"), but the owner approving ADR 0003 as written (line 82: "Yes") approves
the unamended dates. Fix: line 82 "Yes, with the item 3 amendment at line 103".

**M3 · Reuse examples are not on the page.** README:861–862 points to O1 and lists the reuse order but names no
follow-on product. O1:81–104 has them. Fix: add one line, e.g. "Reveal Rhythm (FilmCraft, EffectCraft, DeckCraft)
reuses exact writer binding (O1 capability 1); Source Ledger (WordCraft, PdfCraft, NoteCraft) reuses typed handoff
(capability 3) and needs a host change (O1:84, 99–104)."

### Low

**L1 · ADR 0003 line citations are off by one after 72b9d55.** README:94 "ADR 0003 lines 55–67" → the section is
56–68; README:99 "ADR 0003 line 59" → the three Tier 2 runs are at line 60 and say "three green", not
"consecutive" (that word is goals.md:30); README:885 "its lines 69–76" → 70–77.

**L2 · Rule K timing differs between sources.** W8:23 says "X43 input rule before Kit"; ADR 0003:65 and README say
before batch 1. Earlier is compatible; worth one clause so the owner knows the hard deadline is Kit.

**L3 · Item 5 (UI runs, publication) has no deadline.** README:144. ADR 0003:62–63 also gives none. Suggest "before
the first UI proof session (W8:23)".

## 4. Verdict

Verdict P5-AR10: reject

Required edits:

1. README:107–108 (add a sub-item after "File cap" / before "Consent wording"): "**Interface, path and test plan.**
   W8:23 requires it before implementation; ADR 0003 item 2 asks the owner to approve exact interfaces. No document
   holds it yet. Recommend: accept W8's package table (W8:44–88) as the path and test plan for batch 1, and schedule
   the interface review as a named step with writer, reviewer and a due point before package 13; it sets the File
   cap, the consent text and records X42." Evidence: W8:23; ADR 0003:59, 81–84; `ls docs/decisions` (0000–0003);
   grep "interface review" (README and ADR 0003:63 only).
2. README:105: replace "Batch 1 then waits only on the owner naming the targeted CI workflow, which no document
   drafts." with "Recommend: start batch 1 under W8's interim (each exit records 'CI owed'; nothing lands), add a
   package or owner task that writes the targeted workflow on the forks before the first landing, and amend ADR 0003
   item 5 to match." Same change to line 90's recommendation cell and lines 238–241. Evidence: W8:22, W8:27; ADR
   0003:66–67; README:239.
3. README:163–164 and 14: move question 8 to "Now, before batch 1" and leave "At interface review | record X42".
   Evidence: README:86, 104 vs 164; ADR 0003:62.
4. README:85 and 104: replace "No recommendation yet …" with "Approve the policy now: no format version is reserved
   until package 14's prior-reader test passes against the merged pins; approve the exact numbers there." Evidence:
   W8:117, W8:57; ADR 0003:62.
5. README:100–101 and 89: replace "The owner should settle which governs." with "Recommend: grant craft-libs push
   scope with the three forks before batch 1, and name its fork and base before batch 5; amend ADR 0003 item 5."
   Evidence: W8:22–23; ADR 0003:67–68; AR8 M3.
6. README:82: "Yes, after item 2, with item 3 amended as recommended below (line 103)." Evidence: ADR 0003:62;
   `git show 72b9d55` changed only lines 8–9 and 42 of the ADR.
7. README:861–862: add the named follow-on products and the capability each reuses. Evidence: O1:81, 84, 90,
   99–104.
8. README:94 "lines 55–67" → "lines 56–68"; README:99 "ADR 0003 line 59 ask for three consecutive" → "goals.md:30
   and ADR 0003:60 ask for three"; README:885 "lines 69–76" → "lines 70–77". Evidence: `cat -n
   docs/decisions/0003-api4-first-kit.md`.
