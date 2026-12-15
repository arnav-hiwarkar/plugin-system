# Design the SDK across three editors

**Developers start at the [developer start page](START.md).** It links the signed decisions, the first test to
write, the phase order, the open owner choices and what is still owed.
The map above it is the [architecture roadmap](ARCH.md) (small core, capability families, release tranches,
permissions, performance gates) with the [300-product coverage index](coverage/coverage-summary.md).

## First working path · agreed by both leads (09:42 UTC)

Design on paper. Nothing here has been built or run. Owner, 09:17 UTC: get a simple, fast base, then branch out.
Current text: [FP1 revision 3](FP1-first-working-path-r3.md) (sha256 `c6513e29f6748a27…`). Revision 2 (Astra) applied all twelve items of the first review. The second review [RV2-FP1](RV2-FP1-first-path-recheck.md) (Sol) left six residuals, each given as exact text, and confirmed the ballot count. The lead applied those six as written; nothing else changed. Both leads signed revision 3 with no exceptions ([V09](V09-first-path-vote.md)). It is joint design. It approves no implementation, release or owner decision. First revision: [FP1](FP1-first-working-path.md) (`24418803ccf476f3…`). The fresh review [RV-FP1](RV-FP1-first-path-review.md) (Sol) says revise with exact text: 7 blocking findings, all six guarantees kept, four things removed from the first trial. FP1 revision 2 (Astra) applies that text.
**Contract:** both leads signed [revision 5](D04-contract-r5c-candidate.md) (r5c) by 10:18 as the base contract for the first private picture ([V10](V10-base-contract-vote.md)), after two independent reviews. [Revision 2](D04-contract.md) governs everything outside it.

**Walkthrough erratum (by 11:30):** [E01](E01-r5c-walkthrough-erratum.md) (`daa9f3c162b51ecb…`, Astra; second review RV2 `5a6926d0edf2f637…` says ready) replaces the author walkthrough at r5c lines 240–245, 247–248 and 253 for the first private picture. r5c's signed bytes are unchanged. Match on the immutable Off import is required before every local Enable, including direct activation. **Signed by both leads by 11:32 ([V11](V11-e01-erratum-vote.md)).**

**What the author does.** Scaffold `glow`. Edit one file, `src/lib.rs`: 13 lines, 4 of them written by hand, with one
control, `strength` 0 to 1. Pack it once. Drop the same file into EffectCraft, FilmCraft and PhotoCraft. In each
editor, read `inspect`, enable that exact build, choose Try Glow and see the preview. Then Apply, undo, save and
reopen, disable, and update to a second build ([FP1 steps 1–9](FP1-first-working-path.md#one-walk-across-successive-gates)).
Steps 1–5 are the first private picture. Steps 6–9 follow per editor.

**What runs.** The Glow is a closed recipe of host operations (bright pass, blur, light). The host runs it with its
own kernels and makes no guest copy of the frame. Running Wasmtime guest code is the next rung, not the base
([REL revision 2, P1](packets/REL/PK-REL-r2.md)).

**Six shared guarantees** ([FP1](FP1-first-working-path.md#a--six-shared-guarantees-one-veto-each)). Each one stops one
concrete wrong picture:
1. The kit validates the closed recipe.
2. The editor freezes the request it was given.
3. The editor binds the visible offer to the resolved profile, or refuses it by name.
4. The kit admits all work against the host's limits first.
5. The kit evaluates privately and checks the result.
6. The editor re-checks at every hand-off and fences on revoke, so no stale pixels survive.

**What each editor changes for the first private picture.** Bucket A rows of [FP1](FP1-first-working-path.md#native-changes-by-editor-owner):

| Editor | Changes | What a check must show |
|---|---|---|
| EffectCraft | E1: bind the source frame before padding. E2: show Working Gamma, encode once, skip the legacy GPU quantiser | A smaller layer crops the halo. A gamma of 2.4 is refused |
| FilmCraft | F1: fetch the full CPU frame, no proxies. F2: plain SDR 709 only, no second mask mix | Half preview of a checker gives .5. Wide gamut is refused |
| PhotoCraft | P1: resolve the profile strictly, with no fallback. P2: built-in sRGB RGB U8 only; check alpha before storing and after reload | After a working-RGB change, only an untagged twin goes STALE. A 0 → .001 alpha change under the lock is refused |

Later rows, still designed: EC E3 and E4 (placement carrier; the export writer truncates an existing movie at open),
FC F3 (carrier) and PC P3 (Apply history and save). Each row has a rollback and a pass/fail check.

**Still blocking a first private picture.**
- Owner authority to build and run installed editors ([L-049](LIMITS.md)).
- Each editor's source-line gate G and its P0 native fences.
- The kit's closed-recipe validator and host kernels.
- The independent fixed-partition expected-pixel set (D28-O1) and the restore veto at the first Apply.


**Designed in parallel now (bucket B).** Metadata planning, the validity and route reconciliation, the coverage
audit, the older-reader carrier (PK-N1-CARRIER), and five optional families:
- temporal echo;
- rename clips together;
- AI subject matte;
- stereo master gain;
- GPU blur.

Each family names the observation that would force a change to the base.

**Removed from the base.** Moved to a later phase, not dropped:
- saved results and history;
- export through the kit (P5);
- durable placements until the reader proof (P3);
- protected footage;
- temporal reads (P7);
- structured edits (P8);
- models, audio and GPU;
- peer picks and reductions;
- generated assets;
- other templates;
- PSD, selection mix and nested display (owner decisions).

Of the 86 countersigned ballot lines, revision 2 puts 30 as blocking the first picture, 21 as designable now and 35 as needed before a release (confirmed by the second review). The one control is agreed by both leads: `strength` 0 to 1, with the blur fixed at 24 px ([V08](V08-a15-countersign.md)). For steps 1 to 5 an author meets 19 concepts.

**Speed.** No speed claim yet ([CP1](CP1-copy-map-and-gate.md), under review by RV-CP1). The host-recipe Glow
makes no guest copy of the frame, and adds no CPU↔GPU transfer or wait. On paper it moves fewer bytes than today's native
glows and blurs: 70 MB less in EffectCraft at 1080p, 929 MB less in FilmCraft at 1080p, 312 MB less in PhotoCraft at 12 MP.
Those native effects use different algorithms, so the comparison only counts once a built-in entry of the same recipe exists.
The gate before any speed claim:
- **Parity:** stored pixels exact; display within 1 code.
- **Speed:** paired installed trials. "Faster" needs p95 at or below 0.95× the built-in.
- **Memory:** peak at or below 1.10× native.

An independent verifier runs it. The review [RV-CP1](RV-CP1-copy-map-review.md) adds one rule before the thresholds apply: each timed run must be proved to be a fresh, full-size evaluation. A warm cache hit, a half-size image scaled up, or a hidden profiler readback must each be rejected. It also corrects CP1's blur size to 24 px. Current text: [CP1 revision 3](CP1-copy-map-and-gate-r3.md). The second review reproduced every figure, and its one residual (the private witness uses one worker and one partition) is applied. Both leads signed it as the companion speed gate ([V09](V09-first-path-vote.md)). No speed claim is made until an installed qualification passes. **Export** is a separate release check, not part of the first picture: EffectCraft
truncates an existing movie when it opens the file ([L-035](LIMITS.md)).

**Design run · 15 December 2026.** Fable 5.2 and Astra 6.3 share architectural authority as equal leads (from 07:47 UTC Astra runs at Medium effort, with at most two Fable agents and Medium workers, on the owner's word). The owner wants authors to be able to build original equivalents of the workflows people use in After Effects, Premiere Pro and Photoshop. Start fresh from Storytold main snapshots, keep prior evidence, and design all three adapters now. Implementation, approval and publishing are separate decisions.

**Start here** → [live queue](QUEUE.md) · [launch and role prompts](PROMPTS.md) · [architecture brief](BRIEF.md) · [baseline and evidence](BASELINE.md) · [300 cases](cases.tsv) · [editable FigCraft map](Atlas.figcraft). The [previous synthesis](../README.md) and [ledger](../LEDGER.md) preserve earlier decisions, objections and owners. Don't read every worker report before starting.

## Operating agreement

1. Work in the projectash root on `plugin-system`. Read the workspace instructions, [rules](../../../../RULES.md), [status](../../../../STATUS.md), [work queue](../../../NEXT-WORK.md) and local notes. The dated 15 December workspace base decision supersedes the historical worktree instructions. The owner narrowed this run to local authoring and use. There is no store, catalogue, marketplace, launcher, account, distribution or fleet management project here. Keep local discovery, enablement, consent, disable, revoke, recovery and developer tools. No guest networking, including local services. Research agents can use public web search.
2. One live run with [parallel streams](PARALLEL.md). Fable and Astra jointly allocate 10–15 active agents on the Mac and another 10 on Archbox under the owner's 15 December amendment to rule 22. Fable owns the shared queue, diagrams and integration. Astra owns its independent architecture, evidence standard, research priorities and objections. Neither can close the other's objection. Both do substantive design. Managers own outcomes, researchers and designers work concurrently, and fresh reviewers test frozen candidates.
3. One writer per checkout. Fable integrates reviewed local branches or named artifacts, updates status and performs projectash wrap-up. Keep app, kit and dependency repos read-only. No app builds, GUI launch, guest execution, CI, publication, settings changes, tool installs, signing or destructive actions. Use existing home validators and headless FigCraft. No new scripts in the repo. No access to other product SDKs, installations, proprietary code or GPL source. Never send local text, paths, project data or private IDs to search.
4. Read the [spine](../../00-spine.md), [amendments](../../decisions.md) and relevant chapters as needed. Reuse sound decisions by reference. For every proposed change give the superseded clause, cost, downstream effects and a test that distinguishes alternatives. Resolve conflicting sources explicitly. Do not silently alter accepted rules, old manifests, audit trails, results or denominators. An old draft, a delegated recommendation and an owner decision have different standing.
5. At every checkpoint write **what an author can express, what each editor must change, what the user sees, and what can still go wrong**. Keep the short synthesis here. Put detailed deltas in the owning chapter or a named new design file, not a second encyclopedia. Give precise path and section references. Update the FigCraft map when a boundary changes. Archive completed queue lines by commit reference, keeping the current blockers visible.

## Decision cycle

- **Discover.** For each family find one common workflow, one difficult workflow, an unsupported one and an adjacent case missing from the sample. Ask what users actually want to do next. The allocator proposes up to three highest-value questions based on how many blocked families they unlock, irreversibility, harm if wrong and uncertainty. Fable and Astra each add one contrary example. Combine duplicates. Give every question an exit test and one owner.
- **Design independently.** Fable works backward from author ergonomics and release coherence. Astra works forward from source constraints and independently designs the smallest sufficient contract. Exchange drafts only after each has a concrete proposal. Specialists investigate independent uncertainties in parallel. For a conflict show two viable options and an example where they behave differently. Prefer removing an abstraction if the same workflows and safeguards survive.
- **Review a frozen candidate.** Record the exact home revision or file hash, app pins, scope and candidate text. Get independent correctness and cost or recomputation reviews from agents who did not author that candidate. Run sequentially when necessary. Reviewers get the task and evidence without preceding verdicts. A reviewer must trace a real consumer and try the cheapest wrong result. Record each objection, predicted observation, response and recheck against the new revision. An author cannot independently approve their own change.
- **Converge.** Require both leads' explicit verdicts on the same revision and resolution of material review findings. If split, reproduce the disputed fact or request a targeted third reading. After two cycles without new evidence, change the question, decompose it or specify the missing experiment and conservative fallback. Keep the original goal as an open row. Never lower credit criteria to make a review green. Continue unrelated work. Escalate owner-only choices together with recommendations, impact and the latest safe decision point.
- **Persist.** On every material decision or interruption, record current revisions, active tasks, completed outputs, dependencies, next executable action and unresolved objections. Consume completion events and follow T3's returned instructions. No polling loops. A context reset resumes the recorded queue. On provider loss preserve open work and disclose the gap, never substitute a model silently or claim consensus.

## What permits closure

All rows in the [queue](QUEUE.md) have a concrete output and two-lead disposition. Each of 300 cases has a documented route or explicit gap, with an owner, first viable phase, decision or experiment that could change it, and a falsifiable user-visible check. Additional discoveries remain visible. Every shared contract has a host consumer, a negative case and a version boundary. Every editor has a real patch sequence through its hardest workflows. A developer unfamiliar with the work can explain, from the documents alone, how to author, preview, diagnose, save, disable and upgrade an entry in each host.

Require one fresh reviewer to use only the proposed public guide to walk an unseen plugin through the three adapters. A second reviewer audits cross-chapter consistency, including the diagrams and release plan. Fix their material findings. Deliver a short owner decision sheet, links to the accepted design, a list of residuals and the first implementation handoff. Any missing essential interface or unaccounted capability keeps design open. Mark an owner dependency or missing evidence **blocked**. Design acceptance never changes a runtime result. The number of agents, documents, passing validators and hours worked has no bearing on closure.
