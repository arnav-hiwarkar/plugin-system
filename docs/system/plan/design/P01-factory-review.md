# P01 · Factory effectiveness review, waves 1 to 3

> **Integrator note (Fable, 15 December 2026).** Task PI1, Opus 5.5 High, last written 07:00 UTC, from a snapshot at 06:56
> UTC. An independent review of how the team works, not a lead position. Fable accepts its main finding: ten of
> fourteen wave 3 briefs went out with an input nobody had checked. The change is adopted from 07:05 UTC: every brief
> starts with an input block whose commits, paths and contract revision were checked by command at dispatch time.
> Fable produces the block with a check rather than a standing seat, to keep seats for design and review; if the next
> review counts more than two input defects, the seat PI1 proposed is added. The effect is checked by a different
> reviewer at the next two-hour gate ([queue](QUEUE.md)).

15 December 2026 · task PI1 · independent process review. Inspected: plugins-home branch `plugin-system` at HEAD
`7c1762d` (QUEUE, PARALLEL, QUALITY, PROMPTS, README, D03-merge and D04 headers, the git log since `94b0c67`), every
worker artifact in the private scratch tree (`scratch/w3/*`, `scratch/d02/*`, `scratch/w4/*`) with birth and
modification times, one read-only memory and load sample on Archbox and one on the Mac. Snapshot: **06:56 UTC**.
This reviews how the team works, not the design. Nothing was written outside this file.

## 0. Answer

- **Largest avoidable source of delay and rework: briefs dispatched with unchecked inputs.** 10 of the 14 worker
  tasks that ran in wave 3 report at least one wrong, stale or missing input, method gap or tool (section 3).
  Two of three product lists fail their own acceptance checks and must be redone. Eight of eleven wave-3 design
  chapters are built on D04 r1, which r2 replaced minutes after dispatch. Three workers re-derived the same kit ref.
- **Largest growing queue, not yet the largest cost: one integrator.** 13 wave-3 results and one wave-4 result
  (about 6,360 chapter lines plus three 100-row lists) wait on one integrator. One wave-3 artifact is committed.
  No independent check of a wave-3 chapter is visible.
- **One reversible change: a verified input block on every brief, prepared by a rotating dispatch-gate seat,
  with a step-0 tool probe in every research brief** (section 5). Success: at most 2 tasks in the next comparable
  wave report an input defect (wave 3: 10 of 14). Failure: 5 or more, or the gate adds more than 5 minutes of
  median dispatch delay.

## 1. Clocks and how far to trust them

| Key | Clock | Meaning | Trust |
|---|---|---|---|
| G | git committer time, Mac | Integration of a result | High; matches the machine clock |
| B | file or folder birth time, Mac scratch | First write by a worker | High on Mac; copy time for Archbox |
| M | file modification time, Mac scratch | Last write | High; a later rewrite moves it |
| P | commit cited inside an artifact | Lower bound on assignment | High |
| Q | QUEUE "Factory timeline", stated UTC | Coordinator's log | **Mixed, see below** |

Mac file times are IST (+05:30); this report converts them to UTC. The Mac clock read 06:53:26 UTC and Archbox
06:54:08 UTC during this review, in agreement.

**The queue log disagrees with the git clock in two of six entries.** QUEUE at `7c1762d` (committed 06:48:34 G)
records "~06:55 A4 delivered" and its header says "Checkpoint 3b · 07:00 UTC". D19 was last written at 06:45:57 M
and committed at 06:48:34 G. Both stated times are 6 to 12 minutes later than the commit that records them. Its
"about 15 minutes after dispatch" for A4 is also impossible: A4 cites `919f517` (06:35:03 G), so A4 took at most
10.9 minutes. The 06:14 run start (G 06:13:02) and 06:45 checkpoint 3 (G 06:45:39) agree. Unknown whether the two
wrong entries were estimates or came from another clock. Queue times are used only where G, B or M cannot be.

## 2. Timeline

Assignment is a window when no stamp exists. Durations are minutes, min to max over that window.
"none" means not happened at the snapshot. "unknown" means not recorded anywhere I can read.

### Waves 1 and 2 (results returned as messages, no scratch files)

| Task | Assigned | Result | Integrated (G) | Decision | A→I | A→D |
|---|---|---|---|---|---:|---:|
| F1 Fable D03 | 06:13:02–06:17:51 (G) | unknown | 06:17:51 | D03 r2 06:31:16 | ≤4.8 | 13.4–18.2 |
| A1 Astra D03 | 06:13:02–06:17:51 (G) | unknown | 06:22:51 | D03 r2, both votes | 5.0–9.8 | 13.4–18.2 |
| S1 Sol D01 FC | 06:13:02–06:17:51 (G) | unknown | 06:24:32 | none; A3 corrected it | 6.7–11.5 | none |
| A2 Astra votes, D13a | ≥06:22:51 (P) | unknown | 06:31:16 | D03 r2; D13a review owed | ≤8.4 | ≤8.4 |
| A3 Astra on D04 r1 | ≥06:28:40 (P) | unknown | 06:45:39 | none; vote moved to A5 | ≤17.0 | none |
| T1 AE scout (P1) | 06:22:51–06:24:14 | 06:46:52 M | none | none | — | — |

Assigned windows: setup commit `94b0c67` and checkpoint 1 `1bfa459` (G); A2 cites `f9e1566`, A3 cites `2b97b3d`,
T1 cites `f9e1566` and its scratch folder was born at 06:24:14. Q records no wave-1 or wave-2 delivery times.
T1's assignment to first result is 22.6–24.0 minutes, the longest in the run, with no intermediate return (Q).
D04 has had no two-lead vote on one revision in at least 30 minutes since r1 (06:25:46 G).

### Wave 3

Assignment window 06:35:03 (P: every brief pins `919f517`) to 06:44 (Q). C2, CA1 and GR1 saw HEAD `66db6e5`, so
their window starts at 06:38:35. Archbox rows carry Mac copy times, so their durations are upper bounds.

| Task | Machine | First write (B) | Last write (M) | A→last write | Integrated | Waiting at 06:56 |
|---|---|---|---|---:|---|---:|
| A4 Astra D19 | Mac | 06:45:57 | 06:45:57 | 1.9–10.9 | 06:48:34 | — |
| H1 EffectCraft | Mac | 06:47:46 | 06:47:46 | 3.8–12.7 | none | 8.2 |
| C1 runtime | Mac | 06:48:15 | 06:48:15 | 4.2–13.2 | none | 7.8 |
| H2 FilmCraft | Mac | 06:45:52 | 06:49:08 | 5.1–14.1 | none | 6.9 |
| H3 PhotoCraft | Mac | 06:45:44 dir | 06:49:31 | 5.5–14.5 | none | 6.5 |
| CA1 audit | Mac | 06:46:38 | 06:49:38 | 5.6–11.1 | none | 6.4 |
| C2 GPU, memory | Mac | 06:48:24 | 06:50:58 | 7.0–12.4 | none | 5.0 |
| J1 model jobs | Mac | 06:44:43 dir | 06:51:06 | 7.1–16.1 | none | 4.9 |
| C3 UI | Mac | 06:47:38 dir | 06:54:32 (rewrite) | 8.9–19.5 | none | 1.5 |
| GR1 gaps | Mac | 06:50:59 dir | 06:53:59 | 10.0–15.4 | none | 2.0 |
| DM1 discovery | Archbox | 06:50:26 copy | 06:50:27 | ≤6.4–15.4 | none | 5.6 |
| T2 Premiere | Archbox | 06:52:03 copy | 06:52:03 | ≤8.1–17.0 | none | 4.0 |
| T3 Photoshop | Archbox | 06:52:03 copy | 06:52:04 | ≤8.1–17.0 | none | 4.0 |
| T1 AE (cont.) | Mac | see above | 06:48:25 notes | 22.6–25.6 | none | 9.1 |

A4 was committed 2.6 minutes after its last write. C3 first finished at 06:52:52 and rewrote at 06:54:32.

### Wave 4 so far

- **A5** (Astra: D21, vote on D04 r2): assigned 06:45:57–06:48:34 (A4 delivered; listed active in `7c1762d`).
  First write 06:51:44, last 06:55:20 and still changing. Not integrated.
- **D20** (saved results): assignment unknown; queued, not active, in `7c1762d` at 06:48:34. Written 06:55:37.
- **PI1** (this review): assignment unknown.

No other wave-4 scratch folder exists. Checkers write at the end, so this does not prove the other seats are idle.

### What the numbers say

- **Production is fast and decisions are slow.** Ten Mac results took a median of roughly 6 to 14 minutes from
  assignment to last write. The only two-lead decision in the run (D03 r2) took 13.4–18.2 minutes from assignment
  with two items in flight. Wave 3 has no decision yet.
- **Arrival is bunched.** All 13 wave-3 results landed between 06:45:57 and 06:53:59, 8 minutes 2 seconds.
- **Not integrated and not reviewed at 06:56:** 13 wave-3 task results plus D20, about 6,360 chapter lines
  (H1 599, H2 597, H3 499, C1 538, C2 494, C3 663, CA1 614, DM1 535, J1 631, GR1 795, D20 399) and three
  100-row lists with 266 lines of notes. Integrated: 1 (A4). Independently checked: 0 visible.
- **A4 integration took 2 minutes 37 seconds** from last write to a commit that also redrew Atlas and changed 46
  queue lines. I cannot tell how much of D19's 431 lines were checked in that time.

## 3. Waste with evidence

### 3.1 Stale or wrong inputs in briefs

- **Old kit pin.** `7c9c70be34e1` is a 40-file clean snapshot (ext-core and ext-store only). The defects the briefs
  describe live at `68bd8c3e27f5`. Reported by C1 (§0), C2 (provenance) and C3 (§1.2), each naming the other ref
  on its own. The QUEUE head line still lists only `7c9c70be34e1`, so wave-4 briefs inherit the defect.
- **Contract revision.** Wave 3 pinned home `919f517` (06:35:03) while A3's D04 revisions were delivered in the
  dispatch window and committed at 06:45:39 (`f39d383`, 202 changed lines in D04). Only H1 and A5 cite `f39d383`.
  H2 uses r1 plus "Astra's A3 lead disposition". H3, C1, C2, C3, J1, GR1 and DM1 use r1. Three host chapters rest
  on three different contract inputs; CA1 and A4 deliberately work on the frozen `919f517`.
- **Labels.** The case table has no "advanced" or "edge" labels the brief asked CA1 to use. CA1 substituted its own
  variant labels. Low cost.
- **Method gap.** The ranking method did not forbid a single source family. All 100 `ae.tsv` T1 rows come from one
  store; the order of 64 slots across sub-lists is inferred. The notes put Mocha Pro, Continuum, Silhouette, RSMB
  and others under "T4 or no in-window independent source found".
- **Rules mid-dispatch.** The owner's quality rules (`66db6e5`, 06:38:35) landed during dispatch. GR1, C2 and CA1
  saw that HEAD but cite `919f517`. Effect unknown.

### 3.2 Tools: the page-reader gap is per delegate, not per machine

The relayed finding says Archbox agents lacked a page reader. The artifacts show a wider and different pattern:

| Task | Machine | Reported access |
|---|---|---|
| T2 Premiere | Archbox | "no direct page fetcher"; README checks 1 and 2 not met; 72 of 100 slots T4 |
| T3 Photoshop | Archbox | About 20 searches and **5 page fetches**; script shells and HTTP 403 on stores; 60 T4 |
| DM1 discovery | Archbox | Every source read as a search excerpt, none opened in full |
| J1 model jobs | **Mac** | "web search but no page reader"; licences marked excerpt or unverified |
| C3 UI | **Mac** | Sources "accessed as search excerpts, pages not opened in full" |

Two Mac delegates had the same limit, and one Archbox delegate could fetch some pages. Routing research by machine
would not have fixed this. A probe of the delegate's tools at step 0 would have.

### 3.3 Duplicate or overlapping investigations

- **Kit ref re-derivation, three times** (C1, C2, C3), from one brief defect.
- **Output receipts designed in parallel before the shared definition exists.** Mentions of "receipt": A5 17,
  H1 15, CA1 10, H2 7, C2 7, D20 5. D21 (A5) was commissioned after Astra flagged the C2 and H2 collision, but H1
  and H2 had already written their own. Term counts are a proxy; content overlap is not verified here.
- **Sealed choices and custody** appear in J1, A5, H3, C3, CA1, DM1 and H1. Astra flagged J1 with H3. No check is
  queued for that collision.
- Most other overlap is by design: one owner, others cite it ("runner" 70 times in C1, at most 7 elsewhere). GR1
  states its bounds against C1, C2, H1, H2 and J1 at the top, which kept it clear of them.

### 3.4 Work that will need redoing

| Item | Why | Size |
|---|---|---|
| `pr.tsv` | Acceptance checks 1 (host, edition) and 2 (T1 figure opens) not met | Fetch pass, 100 rows |
| `ps.tsv` | Excerpt-only rows fail check 2 | Fetch pass, most rows |
| `ae.tsv` | One source family; demanding products left outside the ranked rows | Second source, re-rank 37–100 |
| H2, H3, C1, C2, C3, J1, GR1, DM1 | Built on D04 r1; r2 took every A3 change | One reconciliation each, size unknown |
| DM1, J1, C3 citations | Excerpts only | Open pages before relying on quotes |
| C3 | Rewritten 1.7 minutes after first delivery (43,986 → 40,451 bytes) | Reason unknown |

### 3.5 Review backlog and checks with no seat

- One integrator for 13 pending wave-3 results and one wave-4 result (section 2).
- PROMPTS has the skeptic review "{exact revision and item}", so checks wait for a commit: **integration gates
  checking.**
- The live team table plans an independent check for every task, but the ready queue has **no row** for the C1
  state-model walk, the C3 keyboard-only walk, the J1 licence and fixture recheck, the skeptic on D21, or GR1's
  five requested rechecks R1–R5. C2 lists four requested investigations and DM1 ten deeper questions; neither is
  ranked in the queue yet.
- Every "starts when" trigger in the ready queue is now satisfied: at least 18 rows (PS1, FR1, PQ1, CA2, DI1,
  LT1–3, RT1–3, R-H1–3, X5a–c, PH1) are startable.

### 3.6 Seats and machines

| Sample | Mac (06:57 UTC) | Archbox (06:54 UTC) |
|---|---|---|
| Wave-3 seats | 11 workers plus Fable | 3 workers (T2, T3, DM1) |
| Load average 1/5/15 | 2.69 / 2.47 / 2.46 on 10 CPUs | 0.99 / 0.51 / 0.41 |
| Memory | 24 GiB, 47% free | 7,784 MiB, 4,740 available; swap 2,987 of 3,891 MiB used |

One sample each; history unknown. Neither machine looked CPU-bound. Archbox's swap use says memory was short at
some earlier time; when and why is unknown. Output quality was limited by the delegates' tools and inputs, not by
machine capacity. Archbox suits work that reads by commit and needs no page opens: second-writer traces (R-H1–3),
GR1's R1 and R3 source rechecks, Sol recomputations. Page research goes wherever a step-0 probe passes.

### 3.7 Questions asked too early or too late

- **Too early:** wave 3's six contract and host designers were dispatched on D04 r1 between 06:35 and 06:44 while
  A3's revision was already in hand; r2 was committed at 06:45:39. Waiting about 10 minutes, or naming A3's output
  in the brief, would have avoided the r1 reconciliation. The owner's lifting of the ceiling at 06:31 (Q) preceded
  the burst.
- **Too late:** T1 ran 22.6–24 minutes with no intermediate return; a check after the first source pass would have
  caught the single-store method before 100 rows were filled. Astra's vote on D04 r2 was folded into A5 rather
  than taken before wave 3 consumed D04.

## 4. Candidates tested

- **Briefs written from memory, not a checked template with verified pins: supported, largest.** 10 of 14 wave-3
  tasks report an input, method or tool defect (sections 3.1 and 3.2). Avoidable at a cost of minutes.
- **One integrator for fifteen producers: supported, growing.** 1 of 14 results integrated; checks are gated on
  commits. Cost so far 2 to 9 minutes per result and no rework caused. One integrator is also an explicit owner
  rule, so it is less avoidable.
- **Research sent to a machine without a page reader: partly, and misattributed.** Two Mac delegates had the same
  gap; one Archbox delegate fetched pages.
- **No intermediate check-in on long tasks: supported for T1 only.** Every other task finished within 20 minutes.
- **Checkers dispatched only after authors finish: true structurally, small effect.** With 6 to 14 minute
  production an early output check gains little; an early **input** check gains a lot.

**Why input defects rank first.** They have already caused rework (two of three lists fail acceptance; eight
chapters need reconciliation). They create the reopened findings and missed evidence the next checker will count.
Each one also lands on the single integrator, who must notice which base every chapter used. The integration queue
so far costs minutes and has invalidated nothing.

## 5. One reversible change: the verified input block

**What.** Every brief starts with an input block that is produced by commands, not written from memory, and
checked before dispatch:

1. Each named ref with its `git rev-parse --verify` result and one line on what it contains (for example: kit
   `7c9c70be34e1` = ext-core and ext-store only; legacy defects at `68bd8c3e27f5`).
2. The contract revision in force, and any lead result delivered but not yet integrated that the task depends on.
   If one exists, name its scratch path and SHA-256 in the brief, or hold the brief until it is committed.
3. Every label, column, file or ID the brief tells the worker to use, confirmed to exist by a read-only grep.
4. For research tasks, a **step 0**: open one fixed public page and quote its title. If that fails, return
   "no page reader" within two minutes instead of producing a list, and the seat is re-routed.

**Who.** Fable keeps dispatch and the queue. A rotating **dispatch gate seat (DG1), Opus 5.5 Medium**, prepares and
checks items 1 to 3 for each brief in under three minutes and returns pass or the defect. Item 4 is a fixed line
in the template. Astra, as owner of research allocation, decides re-routing after a failed probe.

**What stops to make room.** Fable stops hand-writing pin and input lines. DG1 takes the seat of LT3 (Photoshop
long tail), deferred one wave. The total stays within 15.

**How to reverse.** Drop the template block and return DG1's seat to LT3. Nothing in the design depends on it.

**Measurement in the next comparable wave** (eight or more briefs dispatched within 15 minutes), counted by a
checker who is neither PI1, DG1 nor Fable:

| Measure | Wave 3 | Success | Failure |
|---|---|---|---|
| Tasks reporting a wrong, stale or missing input, method gap or tool | 10 of 14 | ≤ 2 | ≥ 5 |
| Research outputs failing their own acceptance checks because of tooling | 2 of 3 lists | 0 | ≥ 1 |
| Design chapters built on a superseded contract revision at delivery | 8 of 11 | 0 | ≥ 2 |
| Added dispatch delay, median brief-ready to dispatch | not recorded | ≤ 3 min | > 5 min |

Between the thresholds: adjust, for example keep only the step-0 probe and the ref check. The checker also reports
the owner's three comparisons (decision time, reopened findings, missed evidence) against section 2, noting that
wave 3 has no decision yet to compare against.

### Smaller suggestions

- Let checkers read a delivered scratch artifact by SHA-256 at once, so checks stop waiting for commits.
- Add ready-queue rows for planned checks with no seat: C1 walk, C3 keyboard walk, J1 licences, D21, GR1 R1–R5.
- Log every factory time from `date -u` when it happens; two entries at `7c1762d` post-date their own commit.

## 6. What to record from now on

Five fields per task row in the queue, all UTC from the Mac clock (`date -u`), never estimated:

| Field | Content |
|---|---|
| `dispatched` | Time the brief was sent, and the home revision it pins |
| `first result` | Birth time of the scratch artifact, or message time for message-only results |
| `integrated` | Commit hash |
| `decided` | Revision, both leads' votes and time; or `none` |
| `reopened by` | ID of the input defect, objection or check that sent it back; or `—` |

From these five, assignment-to-result, queueing, rework and decision time can be computed later without anyone
writing a report.

## 7. What I could not determine

- Brief texts and per-task dispatch times. Wave-3 assignment is known only as the window 06:35:03–06:44.
- First-result times for A1, S1, A2 and A3: they returned as messages and the queue did not record delivery.
- Production times on Archbox: the Mac files for T2, T3 and DM1 carry copy times only.
- Whether a worker had finished when its file was written. C3 rewrote its chapter; A5 was still writing.
- Which seats are idle now. I have no task status, and a checker may be running without a scratch folder yet.
- Each delegate's actual tool set. Sections 3.2 and 4 rely on the workers' own reports.
- Whether T3's 60 evidence-less slots reflect tooling or a real absence of public evidence.
- How much of each artifact the integrator has read, and how long Fable spends per integration.
- The origin of the two queue times that post-date their commit.
- Who produced `scratch/audit-919f517/partial-without-missing.tsv` (06:36:12) and whether CA2 will reuse it.
- Archbox memory history behind its swap use, and Mac load beyond one sample.
- Token use, cost and model activity: not visible to me and not estimated.
