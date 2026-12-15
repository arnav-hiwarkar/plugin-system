# Three-editor design queue

**15 Dec · Local implementation** — [Current build and ownership](BUILD-10H.md) · [Nine reference workflows](NINE.md). Earlier pins below record the design baseline.

**Closing state · 15 December 2026 · written 12:49 UTC · team changed by the owner at 12:43 UTC.** The team is now one
Fable 5.2 High lead (sole writer and integrator) and two Astra 6.3 High design slots started directly by the lead,
with no children. Both staffing managers and every worker under them were cancelled at 12:44; a listing at 12:46
showed no other design thread running on either machine. Completed reports are kept; partial ones are disregarded.
**This replaces every team size, seat count, model routing, manager, refill and reserve rule further down this
file** (the "Team size" paragraph, "Routing from 09:08 UTC", "How work moves now" item 3, "Live seats" and "Packet
backlog"); those sections are history. There are no more rolling reviews, vote batches or packet rounds. The
remaining output is one [developer start page](START.md). Work reopens only for a concrete blocker.

**Checkpoint 7 · 15 December 2026 · last verified 08:53 UTC · rolling packets · 22 workers sent: 12 on the Mac
and 10 on Archbox, plus one staffing manager on each and the integrator.** Integration branch `plugin-system` in
plugins-home. The frozen input for current briefs is home `1ac31f9` (local ref
`design/three-editor/verified6-1ac31f9`, read on both machines at 08:51) plus a flat snapshot of newer reports
with a digest manifest in the private work cache. Heads unchanged and clean when last read at 07:49: EffectCraft
`212e73e0a0af`, FilmCraft `9a5b06ca4b9f`, PhotoCraft `f488dbacd4bb`, kit snapshot `7c9c70be34e1`, craft-libs
`51a9d4eea55d`, SoundCraft `5497ed5a0b3b`, WordCraft `26fd9123a6e3`. Operating rules: [PARALLEL](PARALLEL.md) and
[QUALITY](QUALITY.md). Known limits: [LIMITS](LIMITS.md).

**Honest state.** Nothing has run in an installed host. **0 chapters are accepted.** 171 files are committed in
this folder. Every independent check returned so far says revise or block for most of what it read. The
contract revision 3 is a candidate, and its independent review says it is not ready for a vote. Coverage on
paper, from the crosswalk of 600 product rows: 30 routed, 83 need a named native change, 406 are gaps, 65 are
excluded by policy, 16 are unknown. The first Glow example is refused today in EffectCraft's default composition
and in 8-bit PhotoCraft documents; an amendment that would lift this is written and not yet reviewed.
"Delivered" means a draft was checked for form and sampled citations and committed. "Accepted" needs an
independent review and both leads' votes on the same revision.

**Team size (owner's own messages, each read in the starting thread).** 07:04: about 10 agents on Archbox in
addition to 10 to 15 on the Mac. 07:43 and 07:46: at most two Fable agents, Opus Medium, Astra Medium and Sol
Medium for the rest, and still 10 on Archbox and 10 to 15 on the Mac. 08:30: keep those numbers constantly. The
supervisor counts running workers only: a manager waiting on its workers is not counted. Work runs to at least
16 December 00:57 UTC. A supervisor in the starting thread reviews every 30 minutes, reports to the owner every
hour and runs a separate staffing check. Planning gates for integrated outputs: 09:00, 11:00, 13:00, 15:00,
17:00, 19:00, 21:00 UTC. From 22:00 UTC the seats turn to one whole-design challenge and the resumable hand-off.

Only Fable writes this checkout and updates projectash. Workers write to a private folder and return a summary.
Fable checks each artifact and commits it by named path. Nothing is pushed. No app code, builds or publication.

## Atlas

[Atlas.figcraft](Atlas.figcraft) has seven frames. Changed at checkpoint 5: **03 Design team** (two machines,
separate counts), **06 Where guest code runs** (the tenfold figure and the "unaffected" claim removed), and new
**07 First reviews** (what ten independent checks found). Unchanged, byte-identical exports: 01 System,
02 Workflows, 04 Request life cycle, 05 Where pixels leave. Frames 04 and 05 still carry the page mark "/ 06".

## First working path · owner 09:17 UTC

The owner asked for a simple, fast base designed quickly, then branching out. Design only; no new parallel spec.
The next integration puts a short first working path at the top of the [design entry](README.md): one author file,
one control (strength), one preview, one identical current-image Glow package in EffectCraft, FilmCraft and
PhotoCraft. It reuses PK-REL, PK-GUIDE, AU1 (AU2 when written), PK-PERF, PK-CHAIN-GLOW, [V07](V07-first-picture-rulings.md),
[R04c](R04c-contract-r3-review.md) and [R04d](R04d-contract-r4-review.md).

| Row | Owner | Output | State at 09:21 |
|---|---|---|---|
| FP1 · reduce to the first working path: steps, author file, smallest shared guarantees, per-editor native changes with pin, prerequisite, rollback and pass/fail check; three buckets (blocks the first private picture · design in parallel now · before a supporting release); optional families (temporal, edits, AI, audio, GPU) each with a real example and what would force a base change; removed-from-base list; stale and alpha guide tests | Astra Medium, Mac | `FP1-final.md` | Returned by 09:34: [FP1](FP1-first-working-path.md), sha256 `24418803ccf476f3…`. 9 steps, 6 shared guarantees, 13 lines (4 authored), native changes EC 4, FC 3, PC 3 (2 each block the first picture); A15 lines A 27, B 23, C 36; Astra countersigns all 16 V07 rulings. Summary at the top of the [design entry](README.md) |
| CP1 · every full-frame copy, conversion and sync, plugin path against the built-in path per editor; second plugin (box blur with padding) as challenge; independent parity, latency and memory gate before any speed claim | Sol Medium, Archbox | `CP1-final.md` | Returned by 09:34: [CP1](CP1-copy-map-and-gate.md), sha256 `8bb15c31d545c1f3…`. Withhold speed claims. The host-recipe path adds no guest copy and no CPU↔GPU transfer or wait; against native stand-ins it moves fewer bytes (EC −70 MB, FC −929 MB at 1080p; PC −312 MB at 12 MP) but the stand-ins use different algorithms, so a built-in entry of the same recipe is required before any comparison. Gate: exact stored pixels, display within 1 code; paired installed trials, faster only at p95 ≤ 0.95×; memory ≤ 1.10× native. CP1 used sigma 12 where FP1 fixes 24; it could not read V07 on Archbox (transferred by 09:34 through the cache) |
| Fresh review of FP1 | RV-FP1, Sol Medium (other family), Mac | [RV-FP1](RV-FP1-first-path-review.md), sha256 `0211281998dac981…` | Returned by 09:34: **revise with exact text**; 7 blocking, 5 non-blocking; all six guarantees kept. Removes a reusable Glow result cache, variable tiling and worker counts, sample setup and the filter versus smart-filter choice from the first lesson, and gates writers and reopen apart from the private picture. Strongest case: a FilmCraft provider that returns an already-halved checker passes FP1's `.5` check. Lead countersigned B7 (strength, sigma fixed at 24 px) by 09:34. FP1-r2 (Astra) applies the text; a fresh recheck follows |
| Fresh review of CP1 | RV-CP1, Astra Medium (other family), Archbox | [RV-CP1](RV-CP1-copy-map-review.md), sha256 `72f9b99c32fe2080…` | Returned by 09:34: **revise with exact text**; 2 blocking, 3 non-blocking; every byte figure reproduced. B1: CP1 used sigma 12 and scaled coverage at positive strength (alpha .25 where FP1 needs .5). B2: the gate must prove each timed pair was a fresh, full-demand evaluation, and reject a warm hit, a half-size upscale and a profiler readback. CP1-r2 (Sol, Archbox) applies the text from by 09:34 |
| Release check · EffectCraft export staging | PK-CHECK-EXPORTSTAGE, Sol Medium, Archbox (MGR-ARCH) | revoke after open, before final replace, existing movie: original bytes intact, no false success, cleanup only in staging ([L-035](LIMITS.md)) | Approved by 09:34; gate P5; does not block the private preview |
| Base pieces still missing (Mac, approved 09:35) | MGR-MAC, Astra/Sol Medium, reviewer from the other family | PK-KIT-RECIPE (the kit's recipe checker and three host operations; blocks the first picture), PK-SDK-REF (one-page public SDK; R04d change 3), PK-ADAPT-EC, PK-ADAPT-FC, PK-ADAPT-PC (the minimum adapter per editor for the six guarantees, with line estimates), PK-WASM-RUNG (guest pixel kernel under Wasmtime, the next rung) | Queued for the Mac manager |
| Older-reader carrier | PK-N1-CARRIER (Mac) and its review | Review says ready for a vote on the carrier choice: EffectCraft hidden string field, FilmCraft typed text, PhotoCraft native smart-filter parameters; PSD, PSB and TIFF writes stay closed. Durable placements stay blocked until an installed older reader qualifies | Returned by 09:35; in bucket B, so it does not block the first picture |
| FP1 revision 2 | Astra Medium, Mac | [FP1-r2](FP1-first-working-path-r2.md), sha256 `542ab5d27049b966…` | Returned by 09:36: all 12 review items applied, no objection, B7 countersigned by both leads; ballot A 30, B 21, C 35. Second review RV2-FP1 (Sol Medium) started 09:36 |
| CP1 revision 2 | Sol Medium, Archbox | [CP1-r2](CP1-copy-map-and-gate-r2.md), sha256 `ef57f9468c1a6596…` | Returned by 09:39: all five review items applied, no objection. Sigma 24: 145 taps per axis at full size, 73 at half; scratch unchanged (66,355,200 B at 1080p); tiled halo 2,560,000 B per 256² tile (lead checked these four). Second review RV2-CP1 (Astra Medium, Archbox) started 09:39 |
| FP1 second review and revision 3 | RV2-FP1 (Sol Medium); revision 3 by the lead; vote V09 (Astra) | [RV2-FP1](RV2-FP1-first-path-recheck.md) `800e2d04c5a7e486…`; [FP1-r3](FP1-first-working-path-r3.md) `c6513e29f6748a27…` | RV2 returned by 09:40: revise, 6 exact residuals; ballot recount A 30, B 21, C 35 confirmed; six native seams re-read at the pins. The lead applied the six residuals literally (r3). Astra checks the diff and votes in V09; the lead signs alongside. Residuals: native prerequisites in release order; Cancel and Apply on separate paths; EC crop witness probed before EC255 (a sigma-24 impulse peak is 1/D² ≈ .000278, below half a U8 code); both FC fetch arms tested; PC profile twins split between preview handoff and Apply; Halo coverage = source alpha + (1 − source alpha) × spread alpha for any positive strength |
| CP1 second review and revision 3 | RV2-CP1 (Astra Medium, Archbox); revision 3 by the lead; vote in V09 | [RV2-CP1](RV2-CP1-copy-map-recheck.md) (cache original `939fe8c0b9b29802…`, repo copy `a502f3aca1887e45…`); [CP1-r3](CP1-copy-map-and-gate-r3.md) `2b9a58b8384f8839…` | RV2 returned by 09:41: revise, 1 residual; every figure reproduced, including D = 60.00752258300781 at full size and 30.008975982666016 at half. R1: the private witness uses one worker and one partition against independent fixed-grid goldens, and has no warm hand-off; two splits and worker counts move to C. Applied literally (r3); added to Astra's V09 vote |
| Two-lead vote on the first working path | Astra (V09) and the lead | [V09](V09-first-path-vote.md) | **Signed by both leads by 09:42, no exceptions: FP1-r3 and CP1-r3 are joint design for the first private picture and its speed gate.** Paper only |
| Rolling Mac list (sent 10:00) | MGR-MAC, Astra/Sol Medium, pre-authorised with convergence rounds; "LIST LOW" when fewer than 5 remain | PK-GUIDE-r3 → blind walk PK-AU4; reviews of PK-INSTALLED-PLAN, PK-FS-DURABILITY, PK-FIXTURE-RULE, PK-ADAPT-SHARED; PK-ADAPT-FC-r3 (GPU submit and upload flush); PK-DEP-FP1; PK-REL-FIRST; PK-A11Y-FIRST; PK-REVOKE-FIRST; FAM-* revisions; PK-INSTALLED-PLAN decision sheet | At 10:00 the Mac had 1 running: its list had run out and the manager waited for the lead |
| Archbox additions (sent 10:00) | MGR-ARCH | PK-SUBMIT-SHARED (GPU submit and flush window in all three editors, one shared rule); open PK-SPLIT and GA rows; bucket-C residual rows | Archbox 9 running at 10:00; one seat to fill |
| Vote owed: permissions | Both leads | PK-PERM thread stopped ready for vote at Archbox (RV2-PK-PERM `a95ecbad7c16821e…`), text fixes only | Owed; see L-058 |
| Contract revision 5 | Astra Medium (co-lead), Mac | [D04-r5 candidate](D04-contract-r5-candidate.md), sha256 `035f85da602b618e…`, 259 lines | Returned by 10:06: six guarantee clauses covering all 30 bucket-A decisions; 68 later-phase rows, including all 21 B and 35 C ballot rows; carries the SDK failure-verdict fix. Open: OS recording and mirroring stay owner-held; the shared adapter reading awaits its review. Revision 2 stays in force. Independent review R05 (Sol Medium) started 10:06 R05 returned by 10:11: [revise with exact text](R05-contract-r5-review.md) (`b2bf2ecb09344983…`); 3 high, several medium; all 21 B and 35 C rows present once with a gate. Strongest: a FilmCraft preview that takes the viewport as the blur boundary returns a checked clear pixel where an opaque impulse one pixel outside should give 0x39917904 in all four channels (lead recomputed this and two other figures). Also: a stale deferred present after a checked submit; the threshold must be 0.8 only. Revision r5b (Astra) applies it from 10:11 [r5b](D04-contract-r5b-candidate.md) returned by 10:13 (`cd4903269f0af863…`, 280 lines): all R05 changes applied, no objection. Second review R05b (Sol Medium) started 10:13 R05b returned by 10:17: [revise, 7 residual edits](R05b-contract-r5b-recheck.md) (`eb476c3e2cca2ac8…`); the recount holds at 21 B and 35 C, and every number recomputes. Main gap: G6 no longer checks what the recipient actually reads before display. The lead applied the seven edits literally as [r5c](D04-contract-r5c-candidate.md) (`e461c227e64b79f4…`); Astra checks the diff and votes in V10 **Signed by both leads by 10:18 ([V10](V10-base-contract-vote.md)): r5c is contract revision 5 for bucket A; r2 governs everything else.** |
| **First-preview blockers and next decisive checks** (one entry; replaces the package identity chain row, by 11:57) | Kit owner (a–c), editor owners (d), both leads (e–f), owner (g); MGR-MAC runs the paper work | **Paper chain done:** r5c + [E01](E01-r5c-walkthrough-erratum.md) (V11) + GUIDE-r7c → blind walk AU8 (`eca98c2142beedda…`, Astra): usable, counts agree with AU7 (27/30 for all three with PC stroke), same-metadata Y refused before Enable including direct activation, zero extra actions; only label fixes. AU8-CHECKS (`6fe2735b958e46f7…`, Sol, every digest named): **first use stops before scaffold** because the kit pin has no Glow CLI or runtime and the editor routes and fixtures are unqualified; of AU6's 26 findings 23 stand, 2 are implementation gaps, 1 closed. GUIDE-r8 (Astra, running) folds the AU8 labels and the signed VB2 deltas. A blind walk AU9 runs only if r8 changes an author step or count; otherwise a diff check. | **Remaining blockers → next decisive check:** (a) kit author CLI, 5 verbs, absent at `7c9c70be34e1` (design signed VB2 row 1; RV2 `c3270a203810cfd7…` ready, label-only) → after authorisation: Pack refuses when the frozen inputs vanish; an earlier-tested swapped package fails manual Match. (b) SDK prelude absent (signed VB2 row 2, D2–D3) → compile the unchanged recipe from a separate dependent crate; a private macro path must fail (not yet done, see VB2 D3 correction). (c) Glow host operations and runtime absent (PK-KIT-RECIPE) → kit validates the recipe; independent Glow oracle (RV2-PK-GLOW-ORACLE-SPEC `86108455edb5adf6…`, ready: EC255 word 0x3efeff00). (d) editor Off import, Match, Enable, keyboard entry and return unqualified in EC/FC/PC; EC A/P1 held → installed A/Y swap with direct activation per editor, after the owner clears L-049 (PK-L049-INTAKE-GATE-r2 `1b355f6be19d5e8e…`; its first check is being split by 12:00 into a degraded-success control and a true trap, per PK-CACHE-FAULT-REACH `9eb1b373b998e637…` and L-049). (e) Glow1 container format for the strict twin (RV2-PK-GLOW1-FORMAT-OPTIONS `1842d64604c8bdb1…`, ready for leads) → 48 refusals per strict option. (f) #75 fixture branch (PK-75-FIXTURE-RECONCILE-r2 `b3575fd7863091bc…`, ready for leads). (g) owner choices below. **By 12:30, signed in [VB3](VB3-vote-batch-3.md):** (e) strict qualification stays held; only the option-3 private qualification annex is drafted (V3-3); (f) #75 targets the exhaustion-refusing writer and stays held (V3-6). (h) **new native gap:** EC and FC change the selection without a revision bump (EC `layer/select.rs:3–36`, FC `commands.rs:3511–3547`; PC has one at `doc_state.rs:443–458`), so A5 (VB3 B1) needs a native selection revision first [**corrected by 12:56:** PC's counter is the document revision and does not fit, and FC also selects from the playhead; all three editors need the native unit, see [L-004](LIMITS.md) and [START](START.md)] → check: A→B→A cancels the old Enable, focus alone does not, a fresh Enable succeeds once ([L-004](LIMITS.md), [L-058](LIMITS.md)) (i) **package format open (by 13:00):** the ordinary Glow package format and schema ID encoding are undecided, separate from the strict-twin question in (e); kit owner with the lead decide before the Read unit → check: a legal package round-trips unchanged; a corrupt frame and a different valid package under the expected identity are refused ([START](START.md) LD1, [L-046](LIMITS.md)) **Status by 13:29:** (b) the SDK facade exists locally and the external compile of the unchanged recipe, with the private-path negative, is reported passing at kit `963e59c` (supervisor's run; not installed proof; design pin stays `7c9c70be34e1`); (i) LD1 has a lead design default in [START](START.md) section 5, with kit confirmation and byte tests owed; (a) the CLI and (c) the Glow host are still absent, and (d) to (h) are unchanged, including explicit Enable and every installed check **13:54 local update.** Kit `5ba7437` covers the fixed recipe through Inspect, the two LD1 fixtures, twelve pre-finish CPU buffers and pure receipt comparison. Next per editor is (h) selection revision then (d) Off import, Match, explicit Enable and private preview. Recheck old receipts, selection changes and cancellation at the real adapter before credit. Keep O2, native finish, speed and strict-twin holds. See [START](START.md). |
| FilmCraft playback clock | PK-FC-AUDIO-CLOCK-r2 (Sol, Mac) | 128 requested, 96 available: 192 slots advanced, 32 frames padded, nothing fabricated; typed audio adapter check, FC desktop P9 ([L-012](LIMITS.md)) | RV2-PK-FC-AUDIO-CLOCK `7e2ccfeacd1af6fa…` ready for vote by 10:42; in [VB1](VB1-vote-batch-1.md) row 1 |
| Vote batch 2 (by 11:33) | The lead; Astra countersigns | [VB2](VB2-vote-batch-2.md): 21 ready reviews (first path 6, adapters 5, Archbox 10) and lead decisions D1–D4 (frozen-source replay at Pack; Image facade as a reading of r5c; ratify 11 SDK names; Match by manual paste) | **Signed by both leads by 11:36** ([VB2-astra-vote](VB2-astra-vote.md), 25/25). Paper only; installed proof owed on every row. GUIDE-r8 folds it after AU8 |
| Vote batch 1 (by 11:02) | The lead; Astra countersigns | [VB1](VB1-vote-batch-1.md): 13 ready-for-vote reviews from both machines, plus one export-stage decision (A `431d6759` governs, including the original SUBMIT packet) | **Signed by both leads by 11:05** (Astra [VB1-astra-vote](VB1-astra-vote.md), 13/13, 0 objections). Paper only; every installed proof stays owed. The `cur/` export-stage copy is now A; B kept beside it. N4's 15 edit pairs are next for the integrator |

Checked by the lead at 09:20: PhotoCraft `crates/engine-core/src/cmd/color_cmds.rs:508-523` at `f488dbacd4bb`
resolves an untagged RGB or Grayscale document in the working space and a tagged document by its embedded
profile, which matches PK-CHAIN-GLOW's tagged/untagged split and V07 ruling 1.

## Routing from 09:08 UTC (owner) · history, superseded 12:43 UTC

This replaces every earlier model rule in this file. The lead and sole integrator is **Opus 5.5 High** (Fable
handed over at 09:10). **Astra 6.3 Medium** stays the equal co-lead. No new Fable agents. Every new assignment,
including manager replacements, routine reviews, research and revisions, goes to Astra or Sol Medium, with the
reviewer from the other family. At most **two Opus Medium workers at once across both machines**, for hard
cross-checks only, besides the lead and the two managers. Seats: 10 workers running on Archbox and 10 to 15 on the
Mac, through integration. Running assignments finish under their old model. The managers apply this from 09:10.

**Reserve, ahead of the GAP1 fallback** (`PACKETS-3.md` in the private cache, sha256 begins `8eb3981c5d62281f`):
one packet per split line of the ballot reconciliation (export authorisation in EffectCraft, the FilmCraft K-13
edge, PhotoCraft's patch order, storage lines, PhotoCraft view lines, sound scope, ordinary duplicate, and the
rest), and five plain author journeys on paper: scaffold to `inspect` and preview; one permission; preview,
Apply, undo, save and reopen; errors; a version 2 update. Each prefers a simpler host-owned rule and flags any
hidden cost or authority.

## How work moves now · history, superseded 12:43 UTC

1. **Packets, not single tasks.** Until 08:40 a task was one question and took about 7 minutes (median of 61
   assignments, supervisor's count). Twenty seats then emptied faster than one integrator could refill them
   while also recording results ([LIMITS](LIMITS.md) row P-014). A packet now takes one thread, meaning a draft
   plus every review of it, and works four to six linked milestones to a closing set with a vote sheet. Each
   milestone is written to disk as it is finished.
2. **One shared worker file.** `.projectash/design-worker-1215.md` in the workspace root on both machines
   (sha256 `335546c4…b3d0`, installed by the supervisor) holds the rules, pins and evidence standards. A brief is
   then four lines: that file, the packet sheet and section, the output folder, the bans.
3. **Extra staffing work, marked as such.** Two staffing managers, MGR-MAC and MGR-ARCH (Opus Medium), each start
   and replace read-only workers on their own machine when a completion wakes them. Both confirmed at 08:47 that
   a delegate can start its own workers. Each keeps a ledger and a running note of where packets disagree. They
   do not integrate, vote or write this checkout. This is overhead bought to keep seats full; it is not design
   output. The integrator sends a manager one line when a directly started packet ends, because that completion
   does not wake the manager.
4. **A review follows each closing set.** RV-<packet>, by a different model family from the writer.
5. **Contract in force:** [D04 r2](D04-contract.md). Revision 3 is a candidate; see the upstream change below.
   Packets write against r2 and state their r3 delta.
6. **Small snapshots.** The integrator commits by named path between starts and no longer holds a checkpoint
   until a wave is fully recorded.

Private work cache, outside every repository, on both machines: `cur/` (flat snapshot and manifest), `w5/<id>/`
(one folder per task), `pk/` (packet sheets `PACKETS.md`, sha256 begins `0407f4e1315b6408`, and `PACKETS-2.md`,
begins `d05ccbc22a90eeaf`, and the two ledgers). The integrator copies between machines with a no-overwrite sync.

## Upstream change · D04 r2 to candidate r3

**State at 08:53: candidate, not in force.** [D04 r2](D04-contract.md) stays the contract until both leads vote
on one text. The candidate, its review and Astra's votes are in the private cache and are recorded at the next
snapshot.

| Item | Result | Next owner |
|---|---|---|
| Candidate r3 (Fable, 08:2x) | Base in seven lines; four steps (Freeze, Bound, Run, Hand off) and end-once; twelve removals; twelve fixtures; nine reversal conditions; six stated differences from Astra | A11 |
| Independent review R04c (Opus Medium) | **Not ready for a vote.** Coverage blocked; removals, votes and reversal conditions accepted; all else revise. Five required changes | A11, then Fable |
| Astra's votes A10 | 26 agree, 11 agree with a change, 9 disagree, 3 abstain. Accepts four steps with seven ordered gates. Twenty sentences ready to countersign | Fable countersigns or dissents in the vote record |
| Coverage claim | Candidate said 60 to 94 of 406 gap rows gain a named interface (estimate). R04c says 13 to 47 (estimate), and no row works until its chapter is rewritten and checked | A11 M4, PK-GAPMAP |

Checks on what the change touches, each with an owner:

| Affected | What the review found | Check and owner |
|---|---|---|
| SDK examples | Four listings name 8 things the candidate never defines; its Glow operations differ from [D41](D41-host-operations.md); extent, halo, pixel aspect and preview input missing; concept count 18 to 20 against a claimed 17 | A11 M2; PK-FIRST; PK-SURFACE |
| Runtime | Some rechecks and reasons have two homes, others none: job review generation, child scratch tickets, crash recovery of a half-written output set | A11 M1 |
| Hosts | Stale adapter statements: EffectCraft four, FilmCraft three, PhotoCraft four | A11 M3; PK-EC, PK-FC, PK-PC |
| Release gates | P0 hardening should not wait for the vote; P1 needs a guest entry above the first rung; saved reuse belongs to P5 to P7; edits at P8; live audio at P9 | A11 M5; PK-REL |
| Signal and operations | Seven conflicts between D41 and D42 settled on paper by AM1 (unreviewed) | PK-SIG-R |

No chapter is rewritten against r3 until the vote. Votes also owed by both leads, on the same revision each:
D25 V1 to V10, D33, D23, D27 with D19. Two reviews say hold the storage and validity votes (R19e, R40b); the
closing sets PK-STORE and PK-VAL answer them.

## Live seats · 08:53 UTC · history, superseded 12:43 UTC

Sent means the start call returned. Running counts are the supervisor's to verify. Every worker is Medium.

### Mac · 12 workers, the manager and the integrator

| ID | Model | Owns | Sent | Task suffix |
|---|---|---|---|---|
| F | Fable 5.2, lead and integrator | This queue, LIMITS, STATUS, the vote record, the repository atlas | 06:14 | — |
| A11 | Astra, equal lead | Amendment set for the contract candidate: one home per obligation, Glow and inspect rebased, sockets replaced, coverage restated, release mapping, the split questions | 08:47 | `0bdb47af-201a-4fdc-90b8-9dad800bd563` |
| MGR-MAC | Opus | Staffing and cross-packet notes for the Mac | 08:46 | `19b50946-7f3c-4bce-a644-afb1aee626bb` |
| PK-CASES-AE | Sol | Closure table, 100 EffectCraft-list cases | 08:47 | `10650c4f-e1b3-4c03-a67b-85edf77e565e` |
| PK-CASES-PC | Sol | Closure table, 100 PhotoCraft-list cases | 08:47 | `ab41d9e5-a892-4ee3-82af-8cb77f9341d5` |
| PK-GAPMAP | Sol | A package and an owner for each of 600 crosswalk rows | 08:47 | `5a18256c-f8d6-49ba-a14a-ff2ea7fa721b` |
| PK-REL | Astra | Release plan revision 2 | 08:47 | `b8a591d0-0519-4247-854d-6d2eb19712ac` |
| PK-FOUND | Astra | Common foundation revision 2 | 08:47 | `4f1c9cf2-0d8b-4b6b-9434-a1ce38d3c8e0` |
| PK-CONSIST | Sol | Cross-chapter consistency audit | 08:48 | `afad0add-0788-4945-8e94-a58ca80d2f0a` |
| PK-SIG-R | Opus | Review of the operations and signal amendment | 08:51 | `815499e4-1fac-4285-a2fa-e5d487fe4917` |
| PK-TOP-AE | Sol | Verdict and reason for each of the top 100 After Effects products | 08:51 | `f545c8eb-3b0c-4b00-a823-95a34b5dff9c` |
| PK-FIXTURES | Sol | One catalogue of fixtures and deciding experiments | 08:51 | `2e8d0e3e-ba25-4e92-90ea-feec07d86348` |
| PK-EC | Opus | Review of the EffectCraft adapter revision 3 | 08:47 | started by MGR-MAC; id in its ledger |
| PK-ATLAS | Opus | FigCraft boards redrawn in a private copy | 08:47 | started by MGR-MAC; id in its ledger |

### Archbox · 10 workers and the manager

Archbox agents cannot open web pages. Available memory was about 4 GiB of 7 at 08:44 with no workers running.

| ID | Model | Owns | Sent | Task suffix |
|---|---|---|---|---|
| MGR-ARCH | Opus | Staffing and cross-packet notes for Archbox | 08:46 | `efca91c0-0f60-4edb-9ae7-82c1715f93d7` |
| PK-VAL | Astra | Validity and output routes, closing set | 08:47 | `329098e2-8cf5-4a91-9131-8a1f0aeaf6c2` |
| PK-STORE | Astra | Placement record, closing set. **Returned 08:52** | 08:47 | `d4ffe404-4c1e-4253-9ad5-071cf61ff026` |
| PK-FC | Sol | FilmCraft adapter, closing set | 08:47 | `529646f0-7b36-4f78-bda1-1ab0d40327df` |
| PK-PC | Opus | PhotoCraft adapter, closing set | 08:47 | `423ea5f0-1a9c-49e9-ac5a-62b2779c7f03` |
| PK-FIRST | Sol | First picture in each editor's default document | 08:47 | `40554c4e-870f-46fc-9635-01ccb30aaaf6` |
| PK-SOUND | Astra | Sound: host gain and EQ first. **Returned 08:52** | 08:47 | `6eb677e8-29b9-40f9-9e91-a600819a7dd6` |
| PK-FOOT | Sol | Cross-editor footage, closing set | 08:51 | `722af118-70c2-4de6-9f5e-5aa68dc75b17` |
| PK-STROKE | Sol | Stroke protocol, closing set | 08:48 | started by MGR-ARCH; id in its ledger |
| PK-EDIT-R | Opus | Review of structured edits revision 2 | 08:48 | started by MGR-ARCH; id in its ledger |
| PK-RASTER | Sol | Whole-image raster work, revision 2 | 08:48 | started by MGR-ARCH; id in its ledger |

Task id prefix: `node:delegated-task:command%3Amcp%3A7cc3a425-44b6-49ff-b9ed-23136177ed58%3A`, then `delegate-task%3A` (Mac) or `remote-delegate%3A` (Archbox) and the suffix.
The seat tables of checkpoint 5 are in home commit `1ac31f9`.

**Accountable owners** ([QUALITY](QUALITY.md#put-people-on-outcomes)). Architecture: Fable and Astra (A11, the
vote record). SDK and developer experience: Fable, with PK-FIRST, PK-SURFACE and the guide packets. Runtime and
permissions: PK-PERM, PK-PERF. Testing and evidence: PK-VAL, PK-FIXTURES. App domains: PK-EC (EffectCraft), PK-FC
(FilmCraft), PK-PC (PhotoCraft). Persistence: PK-STORE. Release planning: PK-REL. Product and research: the
PK-TOP and PK-CASES packets. Other Craft apps: PK-FOUND. Integration: Fable. Factory: PI2 at the next gate.

## Threads · newest draft against newest check

A chapter is accepted only after its review and both leads' votes. No row below is accepted. Files marked †
have returned and are in the private cache; they are recorded here at the next snapshot.

| Thread | Newest draft | Newest check | What the check says | Closing work |
|---|---|---|---|---|
| Contract | r3 candidate † | R04c †, A10 votes † | Not ready for a vote; five required changes | A11, then the vote record |
| Host operations and signal | [D41](D41-host-operations.md), [D42](D42-signal-identity.md), AM1 † | [R41](R41-host-operations-review.md), [R42](R42-signal-identity-review.md) | D42 section 5 blocked; default refuses 151 of 300 cases. AM1 proposes 0 refusals with 151 confirmations; unreviewed | PK-SIG-R, PK-FIRST |
| Validity | [D40 r2](D40-validity-rule-r2.md) | R40b † | Revise fields and roots; emission and upgrade portability blocked | PK-VAL |
| Output routes | [D47](D47-output-routes.md) | R47 † | "What enforces it" blocked; 14 of 50 hand-offs are not terminal | PK-VAL |
| Placement record | D19 r4 † | R19e † | Hold the storage vote; sections 3 and 5 block | PK-STORE returned †; RV-PK-STORE |
| EffectCraft adapter | D06 r3 † | none yet | 7 routed, 17 native changes, 76 gaps of 100 (writer's count) | PK-EC |
| FilmCraft adapter | D07 r3 † | R07c † | Blocked for a vote; 15 of 27 sampled path citations wrong | PK-FC |
| PhotoCraft adapter | D08 r3 † | R08c † | Write-back blocked; 0 ordinary routes, 19 native, 81 gaps of 100 | PK-PC |
| Permissions | D13b r3 † | R13f † | Hold the vote; dispatch and revocation blocked | PK-PERM |
| Stroke protocol | [D15 r3](D15-stroke-protocol-r3.md) | R15c † | Numbers match; release qualification blocked | PK-STROKE |
| Gap resolutions | [D18 r2](D18-gap-resolutions-r2.md) | [R18b](R18b-gap-r2-recheck.md) | Crosswalk counts blocked; 372 of 487 unresolved rows are in no gap | PK-GAPMAP |
| Authoring ladder | D28 r2 † | R28b † | "Simple enough? No." Blind agreement 39 of 60 | PK-FIRST, PK-SURFACE |
| Text | D31 r3 † | R31c † | One break cannot close; case mapping refuses in a first release | PK-TEXT |
| Sound | D32 r3 † | R32c † | Numbers match; ship host gain and EQ first | PK-SOUND returned †; RV-PK-SOUND |
| Cross-editor footage | [D34 r2](D34-cross-editor-footage-r2.md) | R34b † | Revise before freezing; three working cells lose some support | PK-FOOT |
| Generated media | D43 r2 † | [R43](R43-generated-media-review.md) on r1 | r2 unreviewed | PK-GEN-R |
| Structured edits | D44 r2 † | R44 † on r1 | r2 unreviewed | PK-EDIT-R |
| Whole-image raster | [D45](D45-global-raster.md) | R45 † | 40 recomputed checks match; ledgers and reach conditions owed | PK-RASTER |
| Peer inputs | D46 r2 † | R46 † on r1 | r2 unreviewed | PK-PEER-R |
| Model custody | [D48](D48-model-custody.md) | R48 † | Sections 3, 5 and 9 block; 2 of 39 rows route | PK-MODEL |
| Common foundation | [D35](D35-common-foundation.md), [D37](D37-common-life-cycle.md) | [R35](R35-foundation-review.md), [R36](R36-probes-vs-foundation.md) | Revise | PK-FOUND |
| Release plan | [D11](D11-release-plan.md) | [R11](R11-release-review.md) | Phase cycles; route evidence insufficient | PK-REL |
| Owner decision sheet | [OD1](OD1-owner-decisions.md) | OD2 † | Keep 17, reword 12, merge 1, add 6 | PK-OWNER |
| Target lists | pass 3: [Premiere Pro](targets/pass3/pr-notes.md), [Photoshop](targets/pass3/ps-notes.md), After Effects † | [RT1](RT1-target-challenge.md) | After Effects tiers now 54, 26, 11, 9 | PK-TOP-AE, -PR, -PS |

Older rows (D05a, D13a, D13c, D14, D16, D17, D20 to D27, D29, D30, D33) are unchanged since checkpoint 5 and are
in home commit `1ac31f9`. PK-TIME, PK-PERF, PK-D30, PK-D33 and PK-D2022 take them up.

## Packet backlog · what the managers start next · history, superseded 12:43 UTC

| Holder | In order |
|---|---|
| MGR-ARCH | PK-MODEL, PK-TEXT, PK-PERM, PK-CASES-PR, PK-REG7a, PK-REG7b, PK-D30, PK-D33, PK-TIME, PK-PERF, PK-TOP-PR, PK-LIFE, PK-ERRORS; PK-D2022 after PK-VAL; PK-GUIDE after PK-FIRST; PK-P0-FC after PK-FC; PK-P0-PC after PK-PC |
| MGR-MAC | PK-OWNER, PK-REG7c, PK-PEER-R, PK-GEN-R, PK-SURFACE, PK-TOP-PS, PK-P0-EC; PK-COV after the three register packets; PK-AU2 after PK-GUIDE; PK-HONEST after the three case tables and PK-GAPMAP |
| Either | RV-<packet> on each closing set as it lands. Then ten ranked questions in [GAP1](GAP1-capability-packages.md#next-assignments-in-order): ranks 1 to 5 on Archbox, 6 to 10 on the Mac |
| Leads only | The contract vote record; this queue, LIMITS and STATUS; the repository atlas; anything that writes outside the private cache; any push |

What the less obvious packets are: PK-FIRST, a first picture in each editor's default document in five actions
or fewer. PK-SURFACE, every name an author must know, on one page, with the smallest set that keeps every routed
case. PK-TOP, a plain verdict and reason for each of the top 100 products per editor. PK-P0, hand-off
specifications for hardening patches that need no plugin code. PK-LIFE, install, consent, disable, upgrade and
remove for a local plugin. PK-ERRORS, one catalogue of refusals. PK-HONEST, two pages on what the system can and
cannot do, and why. PK-GUIDE then PK-AU2, the author guide and an unseen-plugin walk that uses only the guide.

## Same-revision chain · the first picture

Found at 09:00 by the supervisor and by the closing set's own review: the first-picture text assigned sRGB to an
untagged PhotoCraft document, which the editor reads in its working RGB, and treated the locked Background as a
refusal. Reviewed bytes of the closing set: sha256 `e3880673b484dd48…` (the ledger's `90fa4ffd…` was a
transcription error, [LIMITS](LIMITS.md) P-018). The chain below runs on one revision each, in order.

| Step | Owner | State at 09:13 |
|---|---|---|
| Closing set revision 2 | PK-FIRST-r2 (Sol, Archbox) | Returned 09:06, sha256 `5d79e3abf108d32c…`: PhotoCraft binds the resolved document profile; a stale preview is refused |
| Contract clause for PhotoCraft's default document | Astra, A13 (`A13-m2b`, sha256 `02b2907ed58e1348…`) | Returned: never assign sRGB; profile digest, working space and profile revision in the binding; locked Background keeps position and alpha |
| Second review on the revision 2 bytes | RV2-PK-FIRST (Opus Medium, Archbox) | Returned 09:10, sha256 `e65b9d0d0c3c75e8…`: **ready for a vote**; 6 walks, 0 wrong; preview, change of working space and Apply give STALE with zero writes; four wording changes. It ran before A13-m2b existed |
| Six rechecks on one revision: `inspect`, runtime stale handling, PhotoCraft adapter, EffectCraft and FilmCraft controls, guide fixture, release gate | PK-CHAIN-GLOW (Sol Medium, Mac) | Returned 09:18: **revise**; 16 findings, 5 blocking. The lead ruled on each in [V07](V07-first-picture-rulings.md). From 09:21 the V07 edits go into FP1 (first working path) rather than a separate revision; the comparison repeats on FP1's bytes |

## Contract · merged candidate r4

Astra's merged text (A13) returned: `D04-contract-r4-candidate.md`, 776 to 764 lines, sha256
`47edf7e1352fdc4a…`; no split left on the seven rows of [V04](V04-contract-r3-vote.md); R04c change 3 still open.
[Revision 2](D04-contract.md) stays in force. Sent 09:13: independent review **R04d** (Sol Medium) on those exact
bytes, and **A14** (Astra) to countersign the lead's changed texts in [V06](V06-reconciliation-answers.md) and list
any V06 line the candidate lacks. The candidate is recorded here after R04d. **R04d returned 09:20: hold the vote** ([R04d](R04d-contract-r4-review.md)); all 24 V04 clauses present and all eight withdrawals gone; V06 partly integrated; three required changes (one guarded publication action, apply V06 as one delta, finish the small SDK reference). Counterexample: EffectCraft's movie writer truncates an existing file at open (`crates/export/src/out.rs:26`). Revision 2 stays in force; FP1 buckets the three changes. **Lead check of section 8.3, 09:14:** the PhotoCraft row (line 471) matches A13-m2b word for word; the zero-alpha sentence from PK-SIG-R is at line 498 and its fixture F9 at line 662; EffectCraft and FilmCraft rows match the clause. Not yet checked by the lead: asynchronous publication in section 2 against PK-VAL (R04d covers it).

## Votes on the nine closing sets · settled at 09:16 UTC

Astra countersigned every changed or joined text of [V06](V06-reconciliation-answers.md) ([A14](A14-astra-countersign.md)).
Of the 67 V05 lines, **60 are decided by both leads** and **7 go to the owner**: PSD export of plugin layers,
the selection-edge mix in PhotoCraft, when nested layers are checked, what shows while they are unchecked,
flatten and pass-through for unknown dependencies, loss of GPU export in FilmCraft projects with a plugin, and
how compiled plugins are signed. Both leads abstain on an eighth: how long old plugin revisions must keep working.
The owner rows, in plain words with both recommendations, are in [A14 owner rows](A14-m2-owner.md). The contract
text these votes need is listed in [A14 contract deltas](A14-m3-contract.md) and is applied with R04d's changes
into the next contract candidate; the current candidate's bytes stay untouched while R04d reviews them.

## Stopped threads · 09:14 UTC

Seventeen packet threads ran closing set, review, revision 2 and second review, then stopped; they are recorded in
[packets](packets/README.md). Second reviews say **ready for vote** for the first picture and the signal amendment
(after a two-sentence delta), and give text-only residuals for most others: validity (9 of 11 lines ready),
storage, sound, footage, foundation, release plan, EffectCraft, structured edits, peer inputs, owner sheet.
Raster and FilmCraft are ready for vote on their first review with three text amendments each. Sent 09:14:
**A15** (Astra) turns every residual into exact vote text, so no thread needs another writer round; the lead
countersigns. Residuals that need a mechanism are marked "needs design" and go back to a reserve packet.

**A15 returned 09:22; countersigned by the lead 09:23 ([V08](V08-a15-countersign.md)).** 86 lines across 17 threads:
12 decided, 64 proposed (now joint design text), 8 owner, 2 needs design ([ballot](A15-astra-ballot.md),
[rulings](A15-m2-rulings.md)). Lead recomputed PR051 (matches) and the Glow denominator, which matches only with
binary32 exp summed left to right; the method goes into D28. Countersigning does not put a line in the base. FP1's
buckets decide that. Reserve: PK-N1-CARRIER (older-reader carrier for writable placements, design in parallel now)
and PK-MOV-TOL (parked behind the base). Strongest counterexample: FilmCraft's older reader silently drops a
placement when a sibling Blur changes, so durable placement writes stay withheld where an older reader can strip them.

## Ballot reconciliation · nine closing sets (VR1, 09:10 UTC)

A scribe (Sol Medium) set Fable's ballot [V05](V05-closing-set-votes.md) beside Astra's (A12, 137 votes) without
judging. Of 67 lines: **37 decided, 7 decided with one shared sentence, 20 split, 3 voted by one lead only.**
Astra's 70 further votes (seven sound lines, eleven EffectCraft lines, eight structured-edit lines, 32 on AM1) and
rulings on the twelve consistency conflicts wait for the lead's answer. Three cross-checks found the texts
inconsistent:

1. **EffectCraft export.** At `212e73e0a0af` the disk branch opens the target with `File::create`
   (`crates/export/src/out.rs:26`, reached from `crates/export/src/pipeline.rs:1006`), which empties an existing
   movie before any final check. A check at `finish` would refuse success only after yesterday's file is lost.
   Both leads already sign private staging and a guarded commit on the shared sheets. Checked by the lead.
2. **FilmCraft P5.** The FilmCraft closing set keeps K-13 in P7; the release plan makes K-13 a predecessor of
   FC.P4 in P5. Astra sides with the FilmCraft set; Fable abstained pending one patch graph.
3. **PhotoCraft order.** The PhotoCraft set lands F0 before A and V with E before B; the release plan uses a stand-in
   and separates V and E around B, which would form a cycle once V and E merge.

Each split goes to a reserve packet; product questions go to the owner sheet.

## Integration owed by the integrator

1. Done at 08:57: the files marked † above (except the packet closing sets) and the After Effects pass 3 files
   are recorded; stale LIMITS cells refreshed; the split-range verdict from R31c is under L-056.
2. Record the packet closing sets after their RV reviews: PK-VAL, PK-STORE, PK-SOUND, PK-FIRST, PK-FC, PK-PC,
   PK-FOOT, PK-FOUND, PK-REL, PK-CONSIST, PK-GAPMAP, PK-CASES-AE, PK-CASES-PC, PK-TOP-AE, PK-EC, PK-EDIT-R, PK-SIG-R,
   A11. All had returned by 08:57. Astra votes on nine of them in A12 (sent 08:56).
3. The two-lead vote record, after A11.
4. Atlas redraw from [ATL2](ATL2-board-specs.md), checked against PK-ATLAS's private copy.
5. The hourly owner update and the 09:00 planning gate.

## First freeze order

From Astra's task A5. It is dependency order, not a schedule. An earlier escape pulls its prerequisites forward.
The numbers are the "Phase" column of [LIMITS](LIMITS.md).

| Order | What binds, and when | Evidence needed first | Blocked by |
|---|---|---|---|
| 1 | Evidence domains, native controls and consumer identities, at the first accepted comparison | Independent stale, wrong-plane and missing-device controls | A3-O1 |
| 2 | Occurrence, read clocks, stages, layout and coverage, at the shared compositor proof | Nested, reversed, neighbouring and substituted samples compared | A1-O2, A2-O1, A2-O2 |
| 3 | Wire major, descriptor revision, registry floor, pin and typed ports, when separately built packages must work together | Archived reader, incompatible package, generated binding and canonical-vector tests | X3 independent reading |
| 4 | Slot constraint names and semantic profiles, when written to disk or published to authors | Endpoint reversal, masks, layout and unsupported bindings reviewed | A1-O1, A1-O2, A2-O1 |
| 5 | Ownership, state framing, asset closure, migration and recovery, at the **first escape from disposable storage** | Prior-reader refusal, interrupted replace, historical cleanup, clipboard and queue recovery | A4-O1, A4-O3 |
| 6 | Permission identifiers, shown purpose, remembered scope and revocation, at the first real consent | Accessibility, denial, changed package and stale-sheet review | D13b review, A3-O1 |
| 7 | Execution placement, budgets and retirement, at the first supported runtime profile | Signed four-arm experiment, D13f ledger, measured peaks and cancellation | F1-O2, A3-O2, A3-O3 |
| 8 | Receipt semantics at the compositor proof; durable schema and journal before the first recoverable output hand-off | Independent substitution, drain, sidecar and restart tests | A2-O2, A5-O1, A5-O2 |
| 9 | Rendition reuse, transferable projections and accepted generated pixels, when offered as recoverable results | Host-only dependency replay, layered reopen, adopt-once checks | A4-O2, A4-O3, A1-O1, A1-O3 |
| 10 | Public compatibility windows and retirement, at the first supported release or the removal of a predecessor | D05 coverage, independent replay, D10 replacement evidence, owner approval | Every open objection that applies |

## Open objections

Only the lead who raised an objection can withdraw it. Details are in the
[merge record](D03-merge.md#open-objections-after-r2), [D04](D04-contract.md#6-open-objections),
[D19](D19-placement-record.md) and [D21](D21-receipts.md).

| ID | Objection | Withdrawn when | Working on it |
|---|---|---|---|
| A1-O1 | Layered delivery of a two-layer result | A pair design or a refusal rule per format is reviewed | GR1 |
| A1-O2 | Named neighbourhood basis | Basis is typed and one cross-editor fixture agrees | RT13a ready |
| A1-O3 | Private choice custody | Candidate set, lease and one adoption are reviewed | RL1, RH3 |
| A2-O1 | Peer stage fidelity (fails at the EffectCraft pin per D06) | Stage markers survive off-time reads under stretch | RH1 |
| A2-O2 | Actual decoded identity | One wrong-picture rejection per editor | RH1, RH2, D23 |
| A3-O1 | Inputs fixed before declared needs; consumer identity incomplete | Three stale-result fixtures, then each listed consumer's own check | RH1, RH2, RH3 |
| A3-O2 | Memory subtotals | Peak ledger agrees with an independent count (12 or 18 planes) | PQ1 |
| A3-O3 | One comparison cannot settle runtime placement | Four-arm experiment designed and authorised | PQ1, owner decision 5 |
| A4-O1 | An older reader must not rewrite or prune a new carrier | Prior-reader refusal shown per carrier | PS1 |
| A4-O2 | A saved result's validity without the guest | Observation record reviewed; dynamic final delivery stays refused | D20 delivered, D23, RD20 ready |
| A4-O3 | Copying a historical cut must remap every placement, endpoint, key and peer | Transfer fixture with no accidental rebinding | PS1 |
| A5-O1 | Prepared-plane substitution at the encoder | Both direct routes reject substituted backing at codec acceptance, including pending retry and pass changes | D23, RH2 |
| A5-O2 | Incomplete publication | Failures and restart across member moves reconcile exact destinations with no false success | D23 |
| F1-O2 | Runtime placement on macOS | Owner decision 5 and the signed experiment | Owner |
| C3-O1 | Triggers cannot answer a canvas tool's per-frame feedback (raised by task C3, carried by Fable) | Declaration tier reviewed, or a trigger design passes the rapid-edit walk | RU1 ready, A6 vote |
| X3 | Delete `Op::LayerAtlas`: both leads agree; the independent reading (C2) says revise | Leads answer C2's reading | A6, Fable |
| GR1-O1 | D04's layered-delivery row is wrong on both halves: one-input effects are not safe and two-input results can be exact (raised by task GR1, carried by Fable) | R18's break attempts settle it | R18 |
| GR1-O2 | `io.codec` is listed at level L2 for all three editors, but none has a codec-level hook | Registration table confirms or corrects | R18 |
| GR1-O3 | EffectCraft's `engine.batch` and script sockets must not become a plugin path | Gate walk shows them closed | RC1, ST1 |
| GR1-O4 | Slowness and faults are counted the same by `call.overruns` | A separate degraded preview state is accepted or refused under the no-silent-quality-loss rule | R18, A6 |
| GR1-O5 | A raw clip with a sidecar needs two file pickers | A permissions ruling on sidecar sets | RC1, A6 |
| R19-O1 | D19 §4 blocks any durable write: older builds delete newer autosaves by name (raised by task PS1, carried by Fable; one passage confirmed by the integrator) | A recovery location older builds do not prune, shown at the pins | A6, PS2 |
| R10-O1 | The five-frame UHD schedule fits the device cap only under a counting rule the limits chapter does not state | A ruling by both leads, then the owner | A6 |

No candidate is frozen.

### Cross-stream objection protocol (Astra A4, accepted by Fable)

1. Any stream may raise a named objection against a specific claim and frozen revision.
2. It states the failing consumer, the predicted observation, the cheapest wrong implementation and the affected
   claims.
3. It blocks those claims and their dependent release gates only.
4. The responsible writer supplies a revision or contrary evidence.
5. Fable commissions a fresh independent check against the changed evidence.
6. Only the originator withdraws it, recording the deciding observation.
7. Both leads vote on the same revision. A split triggers targeted adjudication.
8. After two unproductive cycles, keep the gap and specify the missing experiment.

**Watch for two collisions (Astra).** C2 with H2: device scheduling can look right while FilmCraft's direct-byte
export bypasses the verified result, so both must use one receipt definition through encoder acceptance (D21,
task A5). J1 with H3: candidate custody, undo and editable selection coverage must describe the same adopted
layer.

**Decision changed by A4.** The first irreversible choice (M1) is not manual Save. It is the **first escape from
disposable storage**: a recoverable autosave, a queued snapshot or a reusable clipboard fragment can cross that
line earlier. Both leads agree. The freeze list is in [D19 section 7](D19-placement-record.md#7-falsifiers-and-freeze-gate).

## Delivered

"Delivered" is a checked draft on the branch, not an accepted design.

| Time (UTC) | Task | Voice | Output |
|---|---|---|---|
| waves 1–2 | F1, A1 | Fable, Astra | Independent positions: [Fable](D03-fable.md), [Astra](D03-astra.md) |
| waves 1–2 | S1, F2 | Sol, Fable | [Source map](D01-source-map.md) |
| waves 1–2 | F3, A2 | Fable, Astra | [Merge record r2](D03-merge.md), [D13a temporal resolver](D13a-temporal.md) |
| 06:45 | F4, A3 | Fable, Astra | [D04 r2](D04-contract.md), [D10 evidence standard](D10-evidence.md) |
| 06:55 | A4 | Astra | [D19 placement record](D19-placement-record.md), objection protocol |
| 06:46–06:54 | H1, H2, H3 | Sol, Sol, Opus | [D06](D06-effectcraft.md), [D07](D07-filmcraft.md), [D08](D08-photocraft.md) |
| 06:46–06:54 | C1, C2, C3 | Opus, Sol, Opus | [D13b](D13b-runtime-permissions.md), [D14](D14-gpu-memory.md), [D15](D15-ui-session.md) |
| 06:46–06:54 | J1, DM1, CA1 | Opus, Opus, Sol | [D13c](D13c-model-jobs.md), [D16](D16-discovery.md), [D17](D17-capability-audit.md) |
| 06:46–06:54 | T1, T2, T3 | Opus Medium | [First-pass target lists](targets/README.md), not accepted |
| 06:55 | D20 | Sol | [D20 saved results](D20-saved-results.md) |
| 06:55 | A5 | Astra | [D21 output receipts](D21-receipts.md), the freeze order above, votes on D04 r2 and D10 |
| 07:00 | PI1 | Opus | [P01 factory review](P01-factory-review.md) |
| 06:59 | D22 | Opus | [D22 derived data](D22-derived-data.md) |
| 07:01 | PQ1, PS1 | Opus, Opus | [R10 performance check](R10-performance-check.md), [R19 review of D19](R19-d19-review.md) |
| 07:02 | GR1 | Opus | [D18 gap resolutions](D18-gap-resolutions.md) |
| 07:04 | FR1, RH3 | Fable, Sol | [R03 simplification review](R03-simplification.md), [R08 review of D08](R08-d08-review.md) |
| 07:08 | D23 | Sol | [D23 lease evidence](D23-lease-evidence.md) |
| 07:10 | CA2, T2b | Opus, Opus Medium | [D05a partial audit](D05a-partial-audit.md), [Premiere second pass](targets/pass2/pr-notes.md) |
| 07:13 | RL1 | Opus Medium | [R13c licences and pack sizes](R13c-licences.md) |
| 07:14 | WB1 | Opus | [D26 plug-ins in the PhotoCraft web build](D26-web-runtime.md) |
| 07:16 | RH1 | Fable | [R06 review of D06](R06-d06-review.md) |

## Work rows

| ID | Work and independent question | State |
|---|---|---|
| D01 | Where does a user's output actually come from? | Delivered. The per-editor census continues in D06 to D08 and their reviews |
| D02 | What do professionals actually use, and what did the census overlook? | First pass failed its checks. Premiere second pass and long tail delivered; the other two running |
| D03 | Which abstraction can be removed? | Agreed r2. [R03](R03-simplification.md) says revise |
| D04 | Life cycle, capabilities, memory, execution, failure and recovery | r2. r3 owed after A6, D27, D28 |
| D05 | Map every case and target to app changes | [D05a](D05a-partial-audit.md) delivered. X5 ready after D28 |
| D06–D08 | The three host designs | Delivered. RH1 and RH2 running. D08 reviewed, revision 2 running |
| D09 | Can an unfamiliar developer solve a withheld workflow? | Fable drafting. GD1 after it |
| D10 | Performance and evidence requirements | Delivered. [R10](R10-performance-check.md) says revise. r2 in A6 |
| D11 | Releasable increments and dependency-ordered patches | Freeze order delivered. PH1 running |
| D12 | Reconstruct, audit and reconcile everything | From 22:00 UTC |
| D13a–f | Temporal resolver, runtime placement, model jobs, layered delivery, decoded identity, device budget | a, b, c delivered. d in GR1. e fails at both pins per D06 and D07, in review. f fits on paper only as a host kernel ([D14](D14-gpu-memory.md)) |
| D14–D17 | GPU and memory, UI and session, discovery, capability audit | Delivered. Reviews as in the backlog |
| D18 | Gap resolutions | GR1 running |
| D19–D21 | Placement record, saved results, output receipts | Delivered and reviewed once each. D19 r2 in A6 |
| D22 | Derived data as a result kind | Delivered. R22 running |
| D23 | Lease evidence at the writer hand-off | Delivered: split by route |
| D24 | One time map for pictures, audio and handles | Running |
| D25 | Cross-contract decisions after the first reviews | Running (A6) |
| D26 | Plug-ins in the PhotoCraft web build | Running (WB1) |
| D27 | Where parameter values live | Running |
| D28 | The authoring ladder against 300 cases | Running |
| D29 | Learned models against the inference contract | Running |
| D30 | PhotoCraft document surface | Running (PX1) |

Dependencies constrain closure. A new required primitive reopens the affected contract and its dependent reviews.

## Factory timeline

Times are UTC on 15 December 2026, from the machine clock, message stamps or file times.

| Time | Event |
|---|---|
| 06:14 | Run starts at home `94b0c679562d`. Wave 1: A1 (Astra), S1 (Sol), Fable |
| not recorded | A1 and S1 delivered. Wave 2: A2, T1. A2 delivered. A3 dispatched |
| 06:31 | Owner lifts the three-agent ceiling |
| 06:35–06:44 | A3 delivered. Wave 3 dispatched: 13 tasks, 3 on Archbox |
| 06:45 | Checkpoint 3, home `f39d383` |
| 06:46–06:54 | All 13 wave 3 results written (file times, from the factory review) |
| 06:46–06:58 | Wave 4 dispatched as seats freed: A5, PS1, D20, FR1, D22, T1b, T2b, T3b, CA2, PQ1, PI1, RH3, RH1 |
| 06:55 | D20 and A5 (D21) written. Checkpoint 3b, home `7c1762d`, at about 06:57 |
| 06:57 | Owner sets the 18-hour time box and allows up to 10 seats on Archbox |
| 07:00 | D23 dispatched. PI1 written |
| 07:01–07:04 | R10, R19, R03 written; GR1 (D18) written; R08 fetched from Archbox. Six seats free at once |
| 07:04 | Checkpoint 4, home `e837f7e`: nine wave 3 chapters, D20, D21, P01, LIMITS, first-pass lists. Owner sets separate targets: about 10 on Archbox plus 10 to 15 on the Mac |
| 07:06–07:07 | A6, D24, WB1, RL1, D27 sent on the Mac |
| 07:08 | D23 written. Snapshot ref `946c1c9` on both machines |
| 07:09 | RH2, RC1, RU1, RT13a, R22, R18 sent on Archbox. CA2 fetched 07:10. T2b written 07:10 |
| 07:11–07:12 | D08r2, D28, PH1, D29 sent on the Mac; PX1, PS2, RD20, ST1 on Archbox. 23 agents |
| 07:13 | RL1 written (7 minutes from dispatch) |
| 07:14–07:16 | WB1 (D26) and RH1 (R06) written |
| 07:17 | Checkpoint 5 (first stamped 07:20, three minutes ahead of the clock): D18, D22, D23, D26, D05a, R03, R06, R08, R10, R19, R13c, the Premiere second pass and three Atlas boards committed |
| 07:43–07:47 | Owner: at most two Fable agents, Medium for the rest, still 10 on Archbox and 10 to 15 on the Mac |
| 08:27–08:38 | Checkpoint 6, home `1ac31f9`: 118 files added, the findings table at 3,830 rows, LIMITS rows L-050 to L-061 and P-011 to P-017. Nothing was committed between 07:17 and 08:38 |
| 08:30 | Owner asks why seats keep dropping. At 08:30:30 only the integrator was running; nine jobs had ended within about five minutes (supervisor's count) |
| 08:40–08:42 | Packet sheet, flat snapshot and sync script made in the private cache. Archbox at 0 workers |
| 08:46–08:48 | Two managers and 13 packet workers sent. Both managers confirm at 08:47 that a delegate can start workers |
| 08:51 | Second packet sheet; four more workers; manager queues extended. 22 workers sent |
| 08:52 | PK-SOUND and PK-STORE return about five minutes after dispatch: packets from Astra Medium still finish fast, so refill stays with the managers |

**Measured by the factory review.** Assignment to a result voted by both leads: 13 to 18 minutes for D03 r2, the
only such decision. D04 has had no vote by both leads on one revision. Ten of fourteen wave 3 briefs carried an
unchecked input. Integration lagged delivery by 14 results at 06:56. No rework has been caused yet.

**Known waste.** One factual error in Fable's D04 r1 (entitlement files). The wrong kit commit in every wave 3
brief. Eight chapters written against D04 r1 while r2 was minutes away. Two scouts sent to a machine whose
agents could not open pages.

## Checkpoint format

Record one concise line per material change with ID, disposition (open, active, review, accepted design, blocked
or superseded), exact evidence, affected decisions, outstanding objection, actor and next action. A blocked row
needs the missing fact, safe fallback and next independent task. Record Fable and Astra votes separately. Only
evidence from an installed host can change delivery status.

## Owner decisions to prepare

### Design defaults and owner decisions · split by 11:57 UTC

**Design defaults (signed by both leads; the owner may override any of them):** Match on the Off import before every local Enable, by manual paste (E01/V11, VB2 D4); Pack rebuilds from frozen source and refuses on divergence (VB2 D1); the SDK Image names recipe nodes and the 11 SDK names (VB2 D2–D3); one host-only private picture per editor for the first path (FP1-r3, V09); no plugin network.

**Owner decisions open now (none assumed):**

| # | Question | Sheet | Lead recommendation |
|---|---|---|---|
| O1 | Keep manual paste, or add H′: a capture-once handoff from the passing test that carries A's original digest and schema (4 fewer actions for all three editors, 27 → 23), and whether an accepted Off review survives delivery expiry | PK-HPRIME-OWNER-SHEET-r2 `4970f0fcb5486a21…`; review RV2-PK-OPEN-TESTED-COMPARE `f4610023b792c1ea…` | Manual paste for the first picture; H′ later if the owner wants fewer steps |
| O2 | Clear the L-049 evidence hold: authorise scoped installed checks on named cleared builds (94 rows: 68 on specific holds, 14 ambiguous, 12 unobservable) | PK-L049-INTAKE-GATE-r2 `1b355f6be19d5e8e…` | Not yet. Split signed in VB3 B4 by 12:30 (RV-PK-CACHE-FAULT-REACH `a4525020ec2e295d…`): true trap held for a real fallible boundary; degraded-success control (FC Lumetri, EC LUT, PC Displace) traced through first admission and next warm lookup. Ask the owner once the instrumentation design and calibration exist ([L-049](LIMITS.md)) |
| O3 | OD-5: interim interpreter, signing authority and hardened build for X1a | PK-OD5-DECISION-SHEET-r2 `5ac07f6ea10e4f9d…` (RV2 ready) | Leave open until a signer is named |
| O4 | Questions from owner sheets R6 and R7: installed keyboard walks on cleared builds; keep EC native presentation evidence; SDK crate split; frozen-input recovery; network shares; Linux controls | PK-OWNER-SHEET-R6 `67fd68f2726f87fc…`, R7 `0ace9fced139e401…` | Per sheet |

Older owner questions follow.


1. Does the API 4 proof replace the older API 3 milestone steps 1, 3, 4 and 5 for this unit? Recommend yes for the
   private proof, preserve all retirement tests.
2. How should PhotoCraft fit after the second writer, relative to the planned pure text proof? Recommend full
   PhotoCraft design now, then a separate image qualification before a public three-editor promise.
3. Which permission wording, File size limit, UI input policy, data compatibility policy and support windows can
   be recommended with evidence? Record what remains unmeasured.
4. Reconcile ADR 0003, its proposed amendments, targeted CI, writable shared dependency destination, format
   reservation, review timing and any future publishing scope. Keep each as a later explicit decision. An
   architecture choice grants no authority to implement or push.
5. Runtime placement on macOS (L-007): a separately signed runner, an entitlement in each editor, or the
   interpreter. Both leads recommend the runner. The runner may need a broader entitlement than first assumed.
   Deciding needs a measurement on signed builds, which is its own authorisation.
6. The no-network rule keeps service-backed features blocked (L-017). The design records what a later decision
   would have to specify. It proposes no exception.
7. PhotoCraft's web build runs plug-ins today (L-024). No runtime option in D04 covers a browser. Choose between
   a browser guest tier, a reduced web offer, or no plug-ins on the web. Task WB1 prepares the options.
8. Local generative fill (L-018): which model licences are acceptable, and whether the 4 GiB pack cap and the
   quarter-of-RAM pool may be raised for it.
9. The device-visit limit (L-014): does a tap read from workgroup memory count as a visit? Under the limits chapter's
   present wording the five-frame UHD filter needs 373,248,000 to 1,907,712,000 visits against a cap of
   268,435,456. The leads give a ruling in D25; raising or redefining the cap is the owner's call.
10. Recovery (R19-O1): new builds must write plugin work where older builds will not prune it. The options and
    what the artist sees after a crash or a rollback are being compared in task PS2.
