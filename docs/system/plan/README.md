# API 4 plan · entry point

Design and planning record for the 13–14 December 2026 engagement, from plugins-home `9142d80`. Nothing here is
built or proven in an app. **No host delivery gate has passed.** The live state, owners and objections are in
[LEDGER.md](LEDGER.md). This page is the map. Status lines quote the ledger timeline row they rest on. Swapped in
at 22:27 UTC (2765fab) and corrected after the [AR4](work/AR4-entry-audit.md) entry audit; review states are as of
the ledger row each line cites.

## At a glance

- **Built:** nothing in any app. Every converted row is paper evidence. No converted row ran through an app,
  guest, writer, reader, codec or gate runner.
  Separate runtime and decoder benchmarks ran outside the apps ([W09](work/W09-runtime.md), [M2](work/M2-runtime.md)).
- **Decide now:** [Before batch 1](#before-batch-1-owner) items 1 and 2, then questions 2, 5, 8, 9 and 10
  ([index](#when-each-question-is-needed)). Each carries a recommendation or says why it has none.
- **Approve first:** item 2, how API 4 relates to the goals milestone. ADR 0003 (item 1) and question 2 both depend
  on it. The recommendation: API 4 through gate F5 replaces goals steps 1, 3, 4 and 5 for this unit.
- **Why EffectCraft → FilmCraft first:** goals and RULES 1 put EffectCraft first. In the planned proof FilmCraft
  will run the same frozen guest through a second, independent native picture writer. So the first public claim
  does not rest on one app's writer ([M1](work/M1-adoption.md), lines 5 and 79).
- **Gate rows:** at the 23:16 UTC checkpoint all eight installed converted rows pass the document validator: SC038, MN112,
  TG174, PR071, AC116, AE029, PC035 and SO121. Each has two accepts of its current hash, at least one for correctness.
  Both sides of the planned EffectCraft → FilmCraft proof have paper rows among them, but neither row states which strengths it
  credits, and under the product's full range a strength-capping guest passes ([AX4](work/AX4-escape-confirm.md)).
  Round 18 credits [0,1] and split: CV30 accepted, CV31 rejected (a cache keyed on strength rounded to 0.001
  passes). Round 19 (PX19, dispatched 22:51 UTC) adds within-cell warm strength edits; CV32 and CV33 rejected it (a key rounding strength to 0.0001; a history
  storing strength at 0.001, because no within-cell edit is undone; a key flat on a 0.01-wide band). No round 20
  runs under P5. This is a document check, not a delivery gate ([Gate rows today](#gate-rows-today)).
- **Decisions:** the [decision log](#decision-log) groups rows as Decided, Decided in part, Specified, Proposed,
  Open, Rejected or Redundant. The gate-runner rules X67–X70 are proposed. X71 (history operations and interacting
  axes) was adopted at 20:40 UTC (ffac4fd).

## Terms

| Term | Meaning on this page |
|---|---|
| API 4 | The next plugin interface this plan designs. API 3 is the archived kit's wire API; goals step 5 freezes it ([goals](../../goals.md)) |
| ADR 0003 | The proposed decision record for the first API 4 build, through gate F5 ([ADR 0003](../../decisions/0003-api4-first-kit.md)). The owner approves it before batch 1 |
| W8 | The implementation order: 45 packages in 30 batches, each with writer, reviewer, files and exit test ([W8](work/W8-implementation-order.md)) |
| Batch | One step of W8's 30-step build order, with at most two writers and one reviewer |
| Host delivery gate | A roadmap checkpoint (Base, E0–E8, F0–F5, Text and later) with its own exit test, run in the real app. Base and native controls precede guest execution ([Gates in order](#gates-in-order)) |
| Study, join | One host's table that maps 100 sampled products to SDK operations, seams, permissions and a test ([joins/README.md](joins/README.md)) |
| Null outcome | What a do-nothing plugin leaves, so a test can tell it from a working one |
| Seam | A named place in an app's code, at a pinned commit, where the adapter connects |
| Converted row | A join row whose test is rewritten as cases with exact inputs and outputs and a held draw. Its status ends `+converted` |
| Gate manifest | `gates/<study>.tsv`: the converted rows a gate needs, each with its line hash and at least two review files, each named with its role |
| Gate label | A manifest line's first field, such as `F5/FC-R1`: the delivery gate before the slash, the manifest group after it (FC-R1, EC-R1, SC-R1, MC-R1, AC-T1, PC-R1, SO-R1). TextureCraft's label is a bare
group, `TC-S1`. The validator prints the labels it checked |
| Review role | `correctness` (oracle, feasibility, applicable X70 and X71 closures, declared residuals) or `recomputation` (figures checked and replay limits). The lead records the role after reading the review ([AR2](work/AR2-gate-method.md)) |
| Oracle | The independent reference that computes the correct output for a case |
| Held case, post-freeze draw | An input drawn after the row is frozen, to challenge a plugin tuned to the known fixtures. A finite family can still be recognized ([MX1](work/MX1-finding-classes.md); X65) |
| Receipt, cold receipt | A hashed record of an input and output that the verifier recomputes. A cold receipt would also show that the result came from a fresh dispatch, bound to placement, tick and parameters (X65). No runner exists yet |
| Round, stop condition | One rewrite of a converted row and its paired reviews. The stop condition is the proposed X70 test for when rewriting ends (see X70 below) |
| Observable (`obs.*`) | A fact the proposed gate runner itself would record in the app, such as which compositor drew a plane or which file fields were written (RN1, X69) |
| X, D, Q, O ids | X: decisions and objections in the ledger. D: design decisions in [decisions.md](../decisions.md). Q: ledger work queue items. O: owner items in decisions.md. Other codes name worker reports (CV pixel confirmation, RB row review) |
| D179 | A decisions.md entry: how a proposal becomes portable. D1 keeps its package-wide registry check for the first release |
| X2 | A ledger objection: the text checker as a pure call, so a private text trial could start after E3. The official Text gate stays after F5 |
| Profile; `raster.effect`, `asset.preset`, `text.checker` | The three plugin kinds proposed for the first kit. A profile is the qualified subset one host offers |
| L0–L3, L1 slice | Adapter levels: L0 asset slots and the Plugins window, L1 processors and sinks, L2 document and commands, L3 elements ([adapter §8](../adapter.md#8-levels-l0-to-l3)). An L1 slice is one L1 workflow proven in one host pair |
| E8, F5 | The last EffectCraft gate (replay and freeze) and the last FilmCraft gate (both hosts again on clean installed builds) |
| Kit, Trust | Kit: the kit's own gate after Base; it also checks that a file install lands Off (X46). Trust: the consent surface with exclusive input ([roadmap](../roadmap.md)) |
| O2, O12, O13, O17 | Owner items in decisions.md: O2 SDK and kind support windows, O12 when to open network, local-service and device phases, O13 offline licence files, O17 whether every new public operation needs the owner |
| Sink | Every place a plugin's output ends up: viewport, preview, export, saved file |
| Gate runner | The proposed program that would drive the app, draw held inputs and record observables in place of row text (X68, X69) |
| Packages A–D | The ledger's four work packages: A host capabilities and coverage, B runtime and measurement, C SDK, author tooling and UI, D adversarial integration and permissions |
| Writer proof | One plugin's output written through each app's native file writers and read back |
| Text pair | WordCraft, then DesignCraft: the second host pair, for the text checker |
| Tier 2 | The full tier of the archived EffectCraft `run-gate.yml` CI, named in goals step 1. None of the three clean pins has that workflow ([RW8](work/RW8-review.md)) |
| D48, JSPI | D48: on the web, session entries that make host calls need a worker that can block; otherwise they bind as not hosted ([decisions.md](../decisions.md)). JSPI is a browser feature for suspending Wasm |
| Rule K | Proposed: plugin panels get no direct key, text or IME input (X43, owner question 5) |

## Before batch 1 (owner)

ADR 0003 and W8 make these preconditions; none is granted here ([RW1](work/RW1-readme-review.md) finding 1). Decide
item 2 first. The table lists every decision due now. Each recommendation cites the plan chapter or ADR that
supports it. Where none does, the row says so.

| Decision due now | Recommendation | Support |
|---|---|---|
| Item 2: does API 4 through F5 replace goals steps 1, 3, 4 and 5 for this unit, with FilmCraft as the second adapter? | Yes (the lead's reading: no single document states it; it follows from the sources here, and W8 line 23 calls the goals sequence "the older API 3 sequence") | STATUS.md 12 December restart; spine §12; ADR 0003 decisions 1–4; W8 line 23 |
| Item 2: do the targeted CI's runs count as Tier 2? | Yes, for this unit | W8 lines 22, 27 and 119 |
| Item 1: approve ADR 0003 | Yes, after item 2, with the amendments recommended below (interface review as a named step; CI owed until a workflow exists; craft-libs push scope with the forks) | ADR 0003 |
| Item 1: File-param cap in bytes | No recommendation: no plan document proposes a value | W8 line 119; limits.md:191 |
| Item 1: consent wording | Use permissions §7's separate consent lines | decisions.md O16 |
| Item 1: format breaks | Approve the policy now: no format version is reserved until package 14's prior-reader test passes against the merged pins; approve the exact numbers there | W8 lines 57 and 117 |
| Item 1: rule exceptions | None needed: question 8's split needs no RULES 3 exception | Question 8; R11, PR11 |
| Question 2: narrow first SDK | Approve the three profiles as a private proof candidate | D1, S2, ADR 0003 decision 2 |
| Question 5: Rule K | Adopt | C3, S3 |
| Question 9: pushes | Grant scoped pushes for the three forks and craft-libs push scope before batch 1; name the craft-libs fork and base before batch 5 | W8 lines 22–23, RW8 |
| Question 9: targeted CI | Start batch 1 under W8's interim: each exit records "CI owed" and nothing lands; add an owner task or package that writes the targeted workflow on the forks before the first landing. No recommendation on the workflow's content: no document drafts it | W8 lines 22 and 27 |
| Question 10: licence files | Defer O13 for F5 | FR1 |

**What this table does not yet let the owner approve ([AR4](work/AR4-entry-audit.md) findings 2 and 3).** ADR 0003
lists the File cap, consent wording, format breaks and rule exceptions before batch 1 (ADR 0003 lines 56–68); the
recommendations above defer the cap and the exact wording to interface review, and W8 line 117 wants format versions
tested against prior readers before they are reserved. So batch 1 cannot start on this table alone: the owner must
either decide those four now or amend ADR 0003 to move them to interface review. Likewise the targeted CI gate is
not named: W8 lines 20–29 need a named workflow or replacement before batch 1, goals.md:30 and ADR 0003 line 60
ask for three consecutive exact-SHA Tier 2 greens before landing, and no clean pin has `.github/workflows/run-gate.yml`. "CI owed" lets an exit be recorded,
not landed. W8 line 22 asks for craft-libs push scope before batch 1; ADR 0003 item 5 asks only for its fork and base, before
batch 5. **Recommend:** grant craft-libs push scope with the three forks before batch 1, name its fork and base
before batch 5, and amend ADR 0003 item 5 to match.

**Recommend:** amend ADR 0003 so the File cap and the exact consent wording are set at interface review, before
package 25, and decide the format-break policy and rule exceptions (question 8) now. Batch 1 may start with
"CI owed" only after the owner approves that change to ADR 0003 and W8, schedules the deferred decisions (the
interface review below), grants the scoped push authority and settles the other batch-1 decisions. The targeted
workflow and the applicable exact-SHA Tier 2 results stay required before any landing; add the workflow as an owner
task before the first landing. The ADR text itself still carries the old dates
(line 62) until amended, so approve it with these amendments, not as written.

**Interface review is not yet scheduled.** W8 line 23 requires "the architect's interface, path and test plan" in
`docs/decisions` before implementation, and ADR 0003 item 2 asks the owner to approve exact interfaces; no such
document exists (`docs/decisions` holds 0000–0003). **Recommend:** accept W8's package table as the path and test
plan for batch 1, and schedule the interface review as a named step, with a writer and a reviewer, due before
package 13; it writes the interface record, sets the File cap and the consent text, and records X42.

1. **Approve ADR 0003** once item 2 is decided: exact interfaces, file owners, tests, worktrees and destinations,
   format breaks, the File cap in bytes, consent wording and exceptions.
   - ADR 0003 item 2 sets no date. Its 21 December serial 4 clause was dropped on 13 December to match the
     3 December decision below.
   - **File cap.** No plan document proposes a byte value. W8 package 25 leaves the File-param cap to the owner. It
     keeps that cap distinct from the 4 MiB per-read range limit, with no general whole-file cap
     ([W8](work/W8-implementation-order.md) line 119; [limits](../limits.md) line 191). No recommendation: a data
     cap is the owner's product call. If ADR 0003 is amended as recommended, set it at interface review, before
     package 25.
   - **Consent wording.** **Recommend:** use the separate consent lines of
     [permissions §7](../permissions.md#7-consent-and-review), the recommended default of owner item O16 in
     [decisions.md](../decisions.md). Approve the exact text at interface review if ADR 0003 is amended as recommended.
2. **Reconcile API 4 with [goals](../../goals.md) steps 0–9.** Goals bars new SDK surface before in-app proof and
   a second app's adapter before step 5 (goals.md:41–43). Step 5 freezes API 3 (goals.md:34).
   - Steps 1, 3, 4 and 5 concern API 3 on the archived line: its Tier 2 CI, its 13 packaged plugins, its Phase 1
     entries and its freeze (goals.md:30–34).
   - The clean pins ADR 0003 builds on hold none of them. EffectCraft `c365cc90aa69` has no `plugins/` folder and
     no `run-gate.yml`. The clean kit `7c9c70be34e1` has only ext-core and ext-store (`git ls-tree`).
   - **Recommend:** approve API 4 through F5 as this unit's replacement for goals steps 1, 3, 4 and 5. Authorize
     the FilmCraft adapter as part of the writer proof. Gates E0–F5 take the place of step 3's 13 API 3 proofs.
   - Step 2's file-hole closure carries forward as W8 package 25, an invariant of ADR 0003. The
     [3 December 2026 owner decision](../../../STATUS.md) holds steps 0 and 6 (re-signing and publication).
   - Grounds: the owner asked for the fresh design on 12 December (STATUS.md, "Design restart"). Spine §12 builds
     API 4 on the clean baseline ([spine](../00-spine.md#12-what-changes-from-the-existing-kit-and-from-adr-0002)).
     W8 line 23 calls goals' sequence "the older API 3 sequence".
   - Waiting means returning to the archived API 3 line, which the 12 December restart left.
   - **Tier 2.** Goals step 1 asks for three consecutive green Tier 2 runs at exact revisions. Tier 2 is a tier of
     `run-gate.yml`, which none of the three clean pins has. So step 1 can be met only once question 9's targeted
     CI exists. Decide whether that CI's runs count as Tier 2.
   - **Recommend:** yes, for this unit. W8 package 25 already names its closing tests as Tier 2 tests (line 119).
     W8 accepts an authorized equivalent of the old gate (line 22; line 27 says where artifacts run). Until it exists, each exit records "CI owed"
     (line 22).
3. Decide questions 2, 5, 8 and 10 below now (question 9 is above); record X42 at interface review. The
   [index](#when-each-question-is-needed) gives the timing of every question.
4. Question 9: scoped push authority for the kit and both app forks, and a named targeted CI gate. Ask separately
   about craft-libs push scope: package 10 already writes craft-libs. Confirm its writable fork and base before
   batch 5, and land it before packages 13 and 14 pin the same revision.
5. UI runs and publication need separate permission. Settle contract changes before freeze.

No date binds this plan while the 3 December decision holds. If the catalogue index expires on 2026-12-28,
catalogue browse and install fail in every app, and installed plugins keep running (STATUS.md, 3 December entry).
ADR 0003 names craft-libs in its header, but its push request covers only the kit and two app forks. W8 asks for
craft-libs push scope before batch 1 and its fork and base before batch 5 (W8 lines 22–23).

## Open questions for the owner

Each question carries the lead's recommendation and the evidence it rests on. Recommendations marked "amended by
FR1" come from the handover review [FR1](work/FR1-handover-review.md), dated 15:24 UTC and written by a second
model. The lead integrated them at 15:28 UTC, where FR1 found the evidence or reasoning short. None is decided here.

### When each question is needed

The timing below is the lead's proposal for the owner to confirm.

| When | Questions |
|---|---|
| Now, before batch 1 | Before-batch-1 items 1 and 2; questions 2, 5, 8, 9 and 10 |
| At interface review (before package 13) | File cap and consent text; record X42 |
| Before any affected retirement | Question 1 |
| Before cutover | Question 4 |
| Before release | Questions 6 and 7 |
| After F5 | Question 3 (X22 recommends web sessions stay closed through F5) |
| Before the gate credit that depends on them | Questions 12 (VC010), 13 (FG062) and 14 (AC116) |
| Before EffectCraft Jobs are built | Question 11 (the current rule stands until then) |

### Questions

1. X36: keep the no-network rule and accept losing the network-enabled behaviour of existing EffectCraft scripts
   and FigCraft plugins, or define a brokered exception?
   **Recommend (amended by FR1):** keep guest networking closed and preserve ordinary automation. Block affected
   retirements until equivalent workflows pass, or until the owner explicitly changes the parity rule and goals for
   named losses. A broker could preserve gated TCP and HTTP (EffectCraft `crates/script/src/socket.rs`, FigCraft
   `crates/plugin/src/sandbox.rs`); decide any broker separately under O12.
2. X1 with D1: ship a narrow first SDK while keeping every replacement gate, or hold the SDK until full capability?
   **Recommend (amended by FR1):** approve the three profiles as a private proof candidate, if the owner accepts
   [Before batch 1](#before-batch-1-owner) item 2. Keep every replacement gate. Successful F5 would qualify the video
   pair; the checker is qualified at Text afterwards.
   Against goals.md:41–43 and step 5: the profiles are new SDK surface on the clean kit, where no API 3 surface
   remains to prove first. If the owner rejects item 2, hold question 2 with it ([D1](work/D1-core.md),
   [S2](work/S2-core-challenge.md)).
3. X22: browser listings show JSPI in all three engines; open web session entries that make host calls? D48
   requires a worker that can block for them.
   **Recommend:** keep web sessions closed through F5. Reconsider only after deployed Chromium, Firefox and WebKit pass session wait
   and suspension tests; listed support is not a deployed session test (H1). No milestone step before 8 needs the
   web.
4. BM1: trial ≤1.10× of matched native time per case as the cutover ceiling, while keeping separate startup,
   regression and retirement gates (N3)?
   **Recommend (amended by FR1):** trial ≤1.10× matched native elapsed time per cold, warm-miss, hit and edit case,
   including interactive p95. Keep separate previous-build noise checks, startup budgets and the required win over
   the retired path. The owner still needs to set the E8 cold-start bound. No recommendation on its value: N3 asks
   for one bound covering native, the previous release and cold start, and proposes no number. Measure both qualified decoder
   classes (`SafeRust`, `Confined`) end to end. M2's 1.39–2.14× includes copies outside the apps and keeps Wasm
   eligible. Withhold unqualified readers.
5. X43, before the first kit: adopt Rule K as narrowed by S3 (no direct key, text or IME input for plugin panels;
   typed text only through bound property rows, command text questions and a host Filter)? This also decides the
   first-view input policy.
   **Recommend (amended by FR1):** adopt Rule K for panels: no direct key, text or IME events or shortcuts; bound
   rows, one-shot command questions and host Filters, with filter queries kept local. The history-clearing
   behaviour is in craft-libs `823197fcff9e` `crates/ui-contract/src/contract/text.rs:212–225,1077–1082`; the plugin
   undo trace is a hypothesis (S3). Gate direct input on each host's undo test, decide canvas and tool scope
   explicitly, and count lost search workflows before retirement.
6. X60 and N3: the chapters give this rollout no unblock. May a later release add one (the entry returns to Off and
   needs fresh consent; a reinstall of a blocked digest stays Blocked), and may an app build ship a deny list of
   digests?
   **Recommend (amended by FR1):** keep local "Block this build" now and leave shipped deny lists out of F5. A warned
   user selects the exact digest in Versions. After durable closure, new work and warm delivery are rejected across
   this OS user's shared store, even after offline restart and reinstall, with prior receipts and other digests
   preserved. There is no automatic fleet protection; decide app and catalogue distribution of withdrawals
   separately. A later durable unblock returns only to Off, with data intact, old authority invalidated and fresh
   Enable and consent where required.
7. N3: what support clock do plugins get (the 24-month window for old plugins is backed by public cases; the SDK
   window of two minor versions and 12 months rests only on O2), and does a platform's end date shorten it?
   **Recommend (amended by FR1):** propose 24 months per kind major and target, counted from a working successor.
   Show any earlier unavoidable platform cutoff for an affected route, Wasm included (a lost browser worker can
   remove the only qualified route). Preserve saved placements. Keep two SDK minors and 12 months, with removal only
   in a major, provisional under O2.
8. Q16 and RULES 3: generic opaque frames and ownership checks stay in craft-libs with no kit dependency, typed
   payloads stay in the kit, and the native key and namespace are supplied at the format boundary. If craft-libs must
   own shared plugin grammar, approve that exact exception to RULES 3, or put the grammar in the kit (R11, PR11).
   **Recommend:** the split as written, which needs no exception: craft-libs carries opaque bytes, the kit owns
   plugin grammar.
9. W8 owner gates before implementation. ADR 0003 names only the three forks; package 10 writes craft-libs. None of
   the three clean pins has `run-gate.yml` (RW8). Three grants are needed:
   - a standing authorization to push this unit's project branches of the kit, EffectCraft and FilmCraft forks;
   - separately, push scope for the craft-libs fork, and which writable fork and base revision packages 10 and 13
     use;
   - a targeted CI gate on the forks.

   **Recommend (amended by FR1, RW1):** approve scoped pushes for the three forks before batch 1. Grant craft-libs
   scope explicitly. Confirm its writable fork and base before batch 5 (package 10), and pin both consumers to the
   same landed revision in packages 13 and 14.
   **Targeted CI:** start batch 1 under W8's interim (exits record "CI owed"; nothing lands) and add an owner task
   that writes the targeted workflow on the forks before the first landing. No recommendation on its content: no
   plan document drafts the workflow or its jobs, and no W8 package writes it. W8 asks the owner to restore a targeted gate workflow on the forks or name its replacement.
   Until then each exit names its local command and records "CI owed"
   ([W8](work/W8-implementation-order.md) lines 22 and 27). The owner decides whether to run and pay for that CI.
10. O13 (provisional): adopt offline licence files now, or leave licensing out of the first kit?
    **Recommend (amended by FR1):** defer O13 for F5. Keep X57 at Kit and E2, and digest blocking
    unconditional. Condition every licensed fixture, including block versus expiry in both orders, on adoption. If
    adopted, test named features, free runs and dependent handoff at E3. Revisit O13 independently of store
    publication.
11. X26: when a user edits during an EffectCraft Job, the run stops and its folded units stay one undo step. Should a
    stopped Job instead continue in a new undo group?
    **Recommend:** stop, as decided. Continuing adds a second group per interruption and a resume rule. Revisit only
    if a tracking workflow shows that stopping loses work the user expects to keep.
12. VC010: VectorCraft's Scale Strokes & Effects scales native Offset Path, but today it skips plug-in effects
    (plugins-vectorcraft 98524ed58d7e, params.rs:344-347). Should a plug-in's offset scale with it?
    **Recommend:** yes, scale it the same way as native Offset Path when Scale Strokes & Effects is on, so a plug-in
    effect behaves like the built-in one. The on case remains uncredited pending this decision
    ([P10 report](work/P10-vectorcraft-gates/report.md)). VC010 round 4 drew one accept (RB57) and one reject
    (RB56). Round 5 (`acba408cb638692a`) split the same way: RB78 accepted and RB77 rejected it. RB99 and RB100
    rejected round 6 (`9ccf3f3ff1240cc2`). Round 7 (P10h) split: RB120 accepted it and RB119 rejected it (a
    count-keyed deletion cache). Round 8 (`8fa5e4b8dfb67f56`, P10i) split: RB167 accepted it and RB166b rejected
    it (a cache keyed on "scaled or not"). Round 9 (`0618a8287af04f19`, P10j) split too: RB198 accepted it and RB197
    rejected it (an interval scale key placing 1.100, 1.101 and 1.102 in distinct cells; adding 1.103 closes it).
    No round 10 runs under P5.
13. FG062: may a FigCraft instance override a plugin placement's parameters, as it can override native properties?
    FigCraft rebuilds instances from the main and re-applies overrides (plugins-figcraft 3edf3755897f,
    components.rs:1–34), but plugin parameters have no override group today. FG062 assumes yes.
    **Recommend:** yes, with the override stored in the instance's override set, so a main-component edit still
    reaches every parameter the instance did not override. Treat the FG062 override-dependent cases as provisional
    until this question is decided. No live collaboration or app ran. FG062 round 2 split: RB69 accepted and RB68
    rejected it. RB93 and RB94 rejected round 3; RB94 found no fault, because its brief lacked the recomputation
    verdict rule. Round 4 (`4bd2d49b244b4af9`) split again: RB111 rejected it and RB112 accepted it. Rounds 5 and 6 split as well; round 6
    (`c801b6593306a2fd`) drew RB153's accept and RB152's reject (a PNG decoder coupling red and green). Rounds 7 to
    9 split as well. Round 7 (`69579fc92ac67c67`): RB176 accepted, RB175 rejected (each cube value at one fixed
    pixel position). Round 9 (`510bf6679ef7fd3d`, P16i): RB216 accepted, RB215 rejected (the pinned decoder offers
    no way to observe the straight bytes at the required call, and ordinary PNG reimport uses a different call
    site). No round 10 runs under P5.
14. AC116: how is a placement's random seed derived when the user does not set one? compute.md bans wall-clock seeds
    but gives no formula, and a relation test cannot reject a coarse clock (two runs in the same second agree).
    AC116 round 3 pins the low u64 of SHA-256 over `anicraft.placement.v1`, the element ID and the placement
    ordinal.
    **Recommend:** adopt that formula as a kit rule for every host, with the host's own namespace and stable
    placement ID in place of the ordinal, so seeds repeat across processes and survive reorder. AC116's
    ordinary-placement case earns no gate credit until you decide ([P13 report](work/P13-anicraft-gates/report.md)).
    If approved, create two ordinary placements with distinct saved seeds, reorder them, save and reopen in a fresh
    process. Compare each stable placement ID and its exact seed before reorder and after reopen. A host that hashes
    the current stack index must fail. RB64 rejected round 3 on that swap and RB65 accepted it. Rounds 4 and 5
    split too: RB81 rejected and RB82 accepted round 4; RB109 rejected round 5 (a variation clamp at 999 and an
    index-derived restoration seed) and RB110 accepted it. Round 6 (`35da3956aac887f6`) passes the document
    check: RB127 (correctness) and RB137 (recomputation) accept it, installed at 21:27 UTC. RB128 was withdrawn
    after reading a stale scratch report (ledger, 21:16 and 21:27 UTC). The ordinary-placement case still waits on
    this question.

## Validate the planning data

From plugins-home:

```sh
cargo build --offline --manifest-path tools/xtask/Cargo.toml -j 3
tools/xtask/target/debug/xtask joins docs
tools/xtask/target/debug/xtask seams docs/system/plan/joins ..
tools/xtask/target/debug/xtask joins docs --gates effectcraft
tools/xtask/target/debug/xtask joins docs --gates filmcraft
tools/xtask/target/debug/xtask joins docs --gates soundcraft
tools/xtask/target/debug/xtask joins docs --gates materialcraft
tools/xtask/target/debug/xtask joins docs --gates texturecraft
tools/xtask/target/debug/xtask joins docs --gates anicraft
tools/xtask/target/debug/xtask joins docs --gates photocraft
tools/xtask/target/debug/xtask joins docs --gates solidcraft
tools/xtask/target/debug/xtask products docs
cargo nextest run --offline --manifest-path tools/xtask/Cargo.toml --build-jobs 3 --test-threads 3
```

What each command checks:

- `joins` checks every study table against the 100-case sample, the seam inventory, chapter vocabulary, permission
  families and null outcomes ([joins/README.md](joins/README.md)).
- `seams` checks each cited symbol at its pinned revision without fetching.
- `--gates <study>` checks that every converted row is named in [gates/](gates/) with the FNV-1a hash of its
  current line. A manifest lists candidate rows, hashes and review files with roles.
- A pass needs at least two distinct review names per entry, at least one labelled `correctness`. Every cited file
  must hold exactly one line `Verdict <row>: accept <hash>`. So an edited row fails until two reviews accept the new
  hash.
- Before ae8af40 a substring match let `I do not accept <hash>` pass ([FR1](work/FR1-readme-review.md)).
- Each review is named `<file>=correctness` or `<file>=recomputation`. A missing, unknown or conflicting role
  fails. Before this rule (222a43b, 21:07 UTC) two figure-only recomputations could install a row a correctness
  reviewer had rejected. [AR2](work/AR2-gate-method.md) reproduced that on scratch copies of TG174 and of
  SoundCraft SC038 round 2: both exited 0.
- Since 2d3742b (21:32 UTC) each review name must be a bare file name in `work/` (ASCII letters, digits, `-`, `_`
  and `.`, ending `.md`), distinct ignoring case. Before it, `a/r.md` and `a/./r.md` counted one file twice
  ([AR1](work/AR1-evidence-audit.md) measured exit 0). The lead reports that AR1's reproduction now fails (ledger,
  21:31 UTC); this page did not rerun it.
- `products` checks the 24 samples and the [corrections overlay](../products/corrections.tsv).
- Run nextest after any data edit: `tests/products.rs` pins counts from the live docs.

What they do not check. These commands check names, offers, clause structure, membership, hashes, verdict lines
and recorded roles. The lead records each role after reading the review. The validator checks that a role is
recorded, not that the review did its job, and it does not read the reviews' reasoning. Two distinct file names
can still hold copies of one review. It cannot certify an oracle, prove that a gate list is complete or show a
post-freeze draw. A listed row can still pass after one of its gate entries is removed
([RW1](work/RW1-readme-review.md); AR2 measured MaterialCraft with MG2 removed: exit 0). If built, the runner must
record the post-freeze draw and bind each cold attempt to the operand actually consumed. Even then a cold receipt
cannot show that the oracle is right or the gate list complete. Compare each manifest's gate list with the proof
plan by hand, and review the oracle independently.

Before installing a row, require two acceptances of the same revision from reviews that worked independently, at
least one of them a correctness review. Correctness acceptance covers the oracle, feasibility, applicable X70 and
X71 closures and declared residuals. Recomputation acceptance lists the figures checked and the replay limits. AR2
asked for one of each role. The validator enforces only the correctness half (222a43b), so two correctness reviews
can pass without a recomputation review. Neither reviewer independence nor numerical replay follows from role
labels. Read both reviews for their actual scope, and resolve every blocking correctness finding on that revision
before installation.

## Gate rows today

Exits of the eight gate commands at the 23:16 UTC checkpoint, run from plugins-home. The existing xtask executable
is timestamped 21:31:55 UTC and the latest committed xtask source change is `2d3742b` at 21:32:37 UTC (`tools/xtask`
clean):

| Command | Exit | Last line |
|---|---:|---|
| `--gates soundcraft` | 0 | `SO1/SC-R1 1` |
| `--gates materialcraft` | 0 | `MG2/MC-R1 1` |
| `--gates texturecraft` | 0 | `TC-S1 1` |
| `--gates filmcraft` | 0 | `F5/FC-R1 1` |
| `--gates anicraft` | 0 | `AG2/AC-T1 1` |
| `--gates effectcraft` | 0 | `E8/EC-R1 1` |
| `--gates photocraft` | 0 | `P5/PC-R1 1` |
| `--gates solidcraft` | 0 | `SG1/SO-R1 1` |

Every pass below is a document check, not a delivery gate. No app, guest, codec, writer, reader or runner ran for
any of these rows. No host delivery gate has passed.

**Method defect carried by installed rows.** Amended X70, as worded in [X70r](work/X70r-convergence.md) §4
(line 208), item (7), says "admission never conditions the draw on the catalogue"; the ledger's X70 row condenses
this to "never an admission filter". AX1 and AX2 read it to mean admission reads only the reference on legal inputs
and the draw domain excludes no neighbourhood chosen to expose a fault; that reading is theirs, not the rule's text. Two admission audits by different
models ([AX1](work/AX1-admission-audit.md), [AX2](work/AX2-admission-confirm.md)) agree on ten fault-conditioned
clauses. AX1 identified the pixel draw bands (the 0.005 grid and binary16 values) in AE029 and PR071; AX2 confirmed ten
classifications in its sample and identified MN112's separate band. The lead applied their interpretation.
[AX3](work/AX3-carveout-check.md) claimed a passing escape in each. [AX4](work/AX4-escape-confirm.md), the second
model, refuted the MN112 claim (the pinned Switch has no snap and the row does not credit its arithmetic). For
AE029 and PR071 AX4 found the claim turns on a sentence neither row has: which strengths are credited. Read
broadly (the reference's [0,1]), a guest capping strength at 0.5 also passes with probability 1, because no
strength above 0.5 or in (0.398, 0.5) is ever run. Lead ruling: credit [0,1], delete the bands and add fixed
strength samples at 0 and 1 and a strength net. PX18b wrote that round 18 for both rows.
Round 18 split ([CV30](work/CV30-gates-confirm.md) accept; [CV31](work/CV31-gates-confirm.md) reject: the 1001-point
net runs once per route and every walk strength sits on the 0.001 grid, so a cache keyed on strength rounded to
0.001 passes with probability 1). The installed rows still state no strength domain, and AX4 found three readings the text does
not exclude. (a) Lattice: credit only the 28 legal ticks from 0.332 to 0.398 (residues 2 and 3 mod 5 on the 0.001
grid) plus 0.25 and 0.50; the rows hold under it. (b) Interval [0.33,0.40] plus 0.25 and 0.50: AX3's near-grid
snapping guest passes. (c) The reference's [0,1]: a guest capping strength at 0.5 also passes. Installed strength credit is
unstated; (a) is a provisional reading, not the rows' text. Round 19 (PX19, dispatched 22:51 UTC) adds a within-cell strength edit on a warm cache on every
sink and tier. [CV32](work/CV32-gates-confirm.md) rejected it: the fixed edit catches CV31's 0.001 and binary16
keys, but a key rounding strength to 0.0001 passes eight draws about 58.8% of the time.
[CV33](work/CV33-gates-confirm.md) rejected it too: no within-cell edit is undone or redone, so a history storing
strength at round(1000·s) passes with probability 1, and the "exposure only" clause has no width bound, so a key
flat on (0.3, 0.31) passes at least 84% of runs. Its fixes: Undo and Redo after each within-cell pair, and bound the
clause to merges under δ = 0.0011. No round 20 runs under P5. A candidate after P5 needs the declared [0,1]
domain and an explicit disposition of CV32's warm keys and CV33's history and band findings before it can replace
either installed hash.

- **SoundCraft SC038.** Round 6 (`ad79817586c4d2b6`, installed 19:04 UTC) was the first installed row with two
  accepting reviews of its current hash: [RB48](work/RB48-sc-review.md) (recomputation: synthesized writer-layout files
  with source-derived expectations) and [RB49](work/RB49-sc-review.md) (correctness, every field the reader consumes on
  reimport). Six rounds. No SoundCraft bounce, guest or reader ran.
- **MaterialCraft MN112.** Round 5 (`c8b61a3775d459bf`, installed 23:06 UTC, 3c2672e):
  [RB185](work/RB185-mc-review.md) (correctness) and [RB186b](work/RB186b-mc-review.md) (recomputation). Five
  rounds. Round 4 was the accepted X70 enumeration at 20:41 UTC (57f849c, RB91 and RB92); round 5 removed the s132
  draw band and replaced it at 23:06 UTC. AX4 refuted the one
  escape claimed for it (a pinned Switch snapping opacity, outside the credited arithmetic); AX2 reported no known
  escape within its text-audit limits. RB186 rejected round 5 on a case-6 figure computed as two f32 operations; AD1 showed
  the pinned value.rs:105 rounds once, so RB186b replaced it. No MaterialCraft cook, guest, GPU, EXR file or runner
  ran.
- **TextureCraft TG174.** Round 4 (`68afe32bc9dc5a7c`, installed 20:57 UTC, 07978d0):
  [RB105](work/RB105-tc-review.md) (correctness) and [RB106](work/RB106-tc-review.md) (recomputation). Its
  admission still conditions on reduced-precision faults, which X70(7) bars (RB105 measured 23.9% rejection in its stored-word model over 200,000 attempts; see
  [AR2](work/AR2-gate-method.md)). Every later round split, one reject and one accept: round 5 (RB131 reject: a dab
  drop on row y = 44 px), round 6 (RB146 reject: an E writer mixing bytes from two roundings), round 7 (RB187
  reject: a PNG16 quantizer wrong one binary32 step below a fixed tie) and round 8 (`86720260e7117aff`;
  [RB209](work/RB209-tc-review.md) reject: its single-operand exclusion withdraws credit for 253 PNG ties per colour
  lane and 12 Height ties the plate compares exactly; [RB210](work/RB210-tc-review.md) accept). The gate result is
  for round 4. No TextureCraft bake, guest or runner ran.
- **FilmCraft PR071.** Round 16 (`872123ef68256186`, PX16, installed in joins 20:50 UTC, 7d34edb; validator first passed 21:12 UTC): two correctness
  reviews, [CV26](work/CV26-gates-confirm.md) and [CV27](work/CV27-gates-confirm.md). Fourteen reviewed rounds (3
  to 16). No recomputation review, which AR2's two-role rule still asks for. Strength credit is ambiguous (above).
  No FilmCraft preview, ProRes export, guest or runner ran.
- **AniCraft AC116.** Round 6 (`35da3956aac887f6`, installed 21:27 UTC, 27e92f9):
  [RB127](work/RB127-ac-review.md) (correctness) and [RB137](work/RB137-ac-review.md) (recomputation; it replaced
  [RB128](work/RB128-ac-review.md), which read a stale scratch copy). Six rounds. Its ordinary-placement seed policy
  still needs question 14. No AniCraft guest, runner, renderer or exporter ran.
- **EffectCraft AE029.** Round 17 (`3422376312644699`, PX17, installed 21:40 UTC, 0dcbf3b):
  [CV28](work/CV28-gates-confirm.md) (3,123 RGB words checked, 8,793 modelled history replays per input set and 72 sampled
  catalogue entries across 36 sources) and [CV29](work/CV29-gates-confirm.md) (CV27's five hosts fail; two new history-cache hosts pass only
  inside declared residuals; the amended X70 stop condition is met), both correctness. Round 16 had failed both
  confirmations: the pinned interpretation turns stored 10.0 into 10.000000954, so the row's own admission failed
  the reference (CV26), and a host keying history on (parent state, edit label) passed (CV27). The words are
  measured on x86_64 GNU/Linux glibc 2.44; other targets must regenerate them (CV28). No recomputation review.
  Strength credit is ambiguous (above). No EffectCraft render, export, guest, runner or cache tier ran.
- **PhotoCraft PC035.** Round 8 (`058e9b93f51f9e7b`, installed 22:15 UTC, f55044d):
  [RB154](work/RB154-pc-review.md) (correctness) and [RB174](work/RB174-pc-review.md) (recomputation). RB174
  replaced [RB155](work/RB155-pc-review.md), whose reject rested on its own generator: it shuffled once per plate
  (33 words per attempt) where the report specifies 23. The lead's independent probe reproduced the report's salts
  before RB174 ran. Eight rounds. No PhotoCraft guest, runner, renderer or exporter ran.
- **SolidCraft SO121.** Round 6 (`42b429b8db1486c6`, installed in the worktree 23:09 UTC, first committed 23:11 UTC,
  c1097f0): [RB205](work/RB205-so-review.md)
  (correctness) and [RB206](work/RB206-so-review.md) (recomputation). Six rounds. Round 6 compares kernel and merged
  face, edge and vertex counts with the native control, which closes RB170's internal cavity and RB177's
  two-region split. RB205 notes the declared uncredited residual admits a one-edit host (a seam edge with swapped
  ends) that a proposed runner observation, `obs.native_state@1`, would close; that observation is still due. No SolidCraft session, SMLib build,
  mesher, guest or runner ran.

So both sides of the planned EffectCraft → FilmCraft writer proof have gating paper rows, with the strength caveat above. That
is the first proof's document gate only; the in-app proof is still owed.

Every pixel round of the two rows before round 16 was rejected, and AE029 round 16 too:

| Round | Reviews | What they found |
|---|---|---|
| 3 | CV1, [CV2](work/CV2-gates-confirm.md) | CV1 accepted; CV2 rejected both rows |
| 4 | CV4 | Rejected |
| 5 | CV5, CV6 | Rejected |
| 6 | CV7, CV8 | Rejected |
| 7 | CV10 | Rejected |
| 8 | CV9, CV11 | Rejected |
| 9 | CV12, CV13 | Rejected; CV13 found only one-sentence faults |
| 10 | CV14, CV15 | Rejected. CV15 found three faults outside the declared uncredited classes, each with a one-sentence fix, and nothing else; CV14 gave two tested fixes |
| 11 | CV16, CV17 | Rejected. Vertical reflection at the frame border passes both rows, and the faint witness never crosses a tile seam. Two faults can be named in text but proven only by a runner that observes them: which compositor delivered the FilmCraft preview, and EffectCraft's binary16 preview frames ([RN1](work/RN1-runner-observables.md) specifies those observations) |
| 12 | CV18, CV19 | Rejected, each with one-sentence fixes. CV19 judged the stop condition unmet: FilmCraft's preview delivers 8-bit sRGB, not a linear plane, and a tile witness on one axis misses a guest wrong on the other |
| 13 | CV20, CV21 | Rejected; both judged the stop condition unmet. Four distinct findings between them; both identified the tile-direction gap |
| 14 | CV22, CV23 | Installed, then rejected. CV22: a right-edge padding fault under an 8 px crop, and a one-ULP capture that flips binary16 tie bits. CV23: mirror-image padding faults, a disk-cache tier the host may never write, and binary16 packers wrong outside [0.5,1) |
| 15 | CV24, CV25 | Installed under the amended X70 (PR071 `15aa484dcf0c99e2`, AE029 `aeff5667df916de1`, commit 37a6cf4), then rejected. CV24: two pinned-host positive controls fail (ProRes float input; EXR channel RAM unreachable). CV25: Redo is never issued |
| 16 | CV26, CV27 | Installed under X71 (commit 7d34edb). Both accept PR071 and reject AE029 (above) |
| 17 | CV28, CV29 | AE029 only (PR071 unchanged). Both accept; installed 21:40 UTC (0dcbf3b) |
| 18 | CV30, CV31 | PX18b: credited strength domain [0,1], draw bands deleted, a 1001-point strength net and two free strengths per draw (AX3, AX4). CV30 accepted both; CV31 rejected both: a warm cache keyed on strength rounded to 0.001 passes |
| 19 | CV32, CV33 | PX19: within-cell warm strength edits on every sink and tier. Both rejected both rows. CV33: history at 0.001 passes (no Undo or Redo of a within-cell edit) and a 0.01-wide band key passes at least 84% of runs. CV32: a cache key rounding strength to 0.0001 passes eight draws about 58.8% of the time; the fixed edit catches CV31's 0.001 and binary16 keys |

CV23 judged that one sentence per fault will not reach the stop condition. So X70 (proposed, amended after
[X70r](work/X70r-convergence.md)) closes each fault axis by enumeration or declares it uncredited. Fixed witnesses
must catch each plate mutant, unless eight unconditioned draws catch it with probability at least 0.95 (the
alternative is in X70r line 208, not in the ledger's condensed X70 row). Host
mutants become historical runner controls. Admission never filters on the catalogue. PX15 wrote round 15 that
way, steered with the amendment. CV25's Redo finding led to X71, and PX16 wrote round 16 under it. A disk listing
can confirm that a cache entry was written. Proving that the reopened sink consumed that entry still needs
`obs.handoff`. The ledger tracks them.

## Decision log

Status at a glance. The log groups accepted design choices as **Decided:** X4, X5, X9, X10, X12, X13, X18, X23,
X26, X31, X33, X40, X42, X46, X54, X55, X58, X60, X61, X62, X63, X64, X65, X66, X71 (adopted with changes, 20:40
UTC). The ledger's own resolution words differ: supported, narrowed, resolved and others. **Decided in part:** X3,
and X57 (installed data only). **Specified, not built:** Q16. **Proposed, not decided:** D1 (owner question 2), X43
(question 5), X67, X68, X69 and X70 (the gate-runner rules). **Open:** X7 (until the L2 recount). **Rejected or
redundant:** X47, X48, X49. Each row's evidence and amendment history is in its linked report and in
[LEDGER.md](LEDGER.md).

Ids cited on this page but kept only in the ledger ([outstanding objections](LEDGER.md#outstanding-objections)):
X1 (the first SDK was specified at full size; D1 proposes a minimal core), X22 (browsers now list JSPI; X22 recommends
keeping web sessions closed through F5 pending deployed wait and suspension tests), X36 (EffectCraft scripts and FigCraft already reach the network), X39 (`scene@1` withheld),
X41 (live audio missed a 100 µs block, 2.870 ms maximum), X53 (DeckCraft and PdfCraft need local operations the
chapters lack). The objections carried into gates (X6 to X59) are listed under
[Objections carried into gates](#objections-carried-into-gates).

| # | Status | Decision | Evidence | Source |
|---|---|---|---|---|
| X3 | Decided in part | Tile, time and channel are work within one identical admitted scope, not separate grants. Pooling met the 5% lifecycle budget for the small 4K tiled probe (3.59% pooled, 7.01% on demand). Both dirty-page stress cases missed it, so per-tile fresh instances are allowed only with the pooling allocator and never with dirty memory. W09 leaves light interactive workloads open | measured | [W09](work/W09-runtime.md), [D1](work/D1-core.md) |
| X4 | Decided | Replay uses Wasmtime with fuel and a fixed, recorded copy-on-write setting. In W09, unfueled wasmi took 14.79× native time for glow and 7.09× for biquad. Keep it off those measured interactive paths and qualify other workloads separately | measured | [W09](work/W09-runtime.md), [B2](work/B2-runtime.md) |
| X5 | Decided | "One package, many hosts" means unchanged entries under equivalent projections, qualified per entry and profile | source | [O1](work/O1-originals.md) |
| X7 | Open | Adapter cap: EffectCraft about 2,260 lines, FilmCraft about 2,515, just over 2,500. AL1 measured six seam mappings at 35.5 lines per M and 43.25 per L. FilmCraft fits only if L seams average 54.6 lines or less. At E8 and F5 run `xtask adapter-budget <app-root>` with declared hook ranges. The formal and the conservative count (adapter plus external wiring) must each be ≤2,500 handwritten lines; a 2,400-line adapter with 301 external lines fails at 2,701 ([P22](work/P22-adapter-budget.md)). Open until the L2 recount | paper arithmetic; measured seam samples (AL1) | [S2](work/S2-core-challenge.md), [AL1](work/AL1-adapter-lines.md) |
| X9 | Decided | The per-request compute `Plan` is not the author IR. Host-native editable graphs first; a shared Recipe only if the Mosaic test (Q17) needs it | source, symbolic probe | [C2](work/C2-authoring.md), [S1](work/S1-ir-challenge.md), [probe](probes/c2-recipe/) |
| X10 | Decided | Bit equality is promised for finite outputs only. NaN payloads are unspecified (canonicalization costs +126.6%) | measured | [B2](work/B2-runtime.md) |
| X12 | Decided | 22 hosts; ArtCraft deferred | source | [W01](work/W01-census.md) |
| X13 | Decided | Sample breadth: out of 10 public cases from other ecosystems, NoteCraft maps 6–7 and StencilCraft 6, so both keep their samples and add rows for the missing operations. Craft Anything maps 5, so it needs replacement rows for its own job (visual evidence, accessibility checks, caret edits). Network and process-launch cases are refused rows. The two readers agreed on mapped versus unmapped for 18 of 30 cases, counting refusals as unmapped. They chose the same existing row ID in two cases, so treat the maps as leads. Installed: 3 NoteCraft, 4 StencilCraft and 11 Craft Anything rows added; all 18 displaced cases stay in reserves ([J13](work/J13-rows/rebalance.md)) | public, excerpt; two models | [S13](work/S13-samples.md), [S13V](work/S13V-blind-map.md) |
| X18 | Decided | FilmCraft `layers@1` reads only a host-picked clip (occurrence, track ID, `ClipId` at a pinned revision) at the current sequence tick. No track-position selector and no guest-chosen time, enforced at plan admission. Withheld until the F3 peer cases pass; native Track Matte Key keeps following the track | source, paper (pair-checked) | [D18](work/D18-layers-scope.md), [D18V](work/D18V-layers-check.md) |
| X23 | Decided | A host graph must fuse kernels or allow a custom kernel. Tiling alone leaves it at 1.71× native fused. Halos are derived, never authored | measured | [W09](work/W09-runtime.md), [B2](work/B2-runtime.md) |
| X26 | Decided | EffectCraft Jobs: tag undo entries by run and fold only the run's contiguous entries. A user edit during a run closes the group and stops the run; a trimmed baseline is an error. No rebase across user edits | source, paper (pair-checked) | [D26](work/D26-ec-negatives.md), [D26V](work/D26V-ec-check.md) |
| X31 | Decided | EffectCraft queue rows pin snapshot and presets at enqueue. Viewer and queue share one Source/Masked resolver with stage in cache identity. Live sampled lights stay withheld until both routes carry every light | source, paper (pair-checked) | [D26](work/D26-ec-negatives.md), [D26V](work/D26V-ec-check.md) |
| X33 | Decided | Consent renders on a host-owned decision surface with exclusive input. No guest layer may overlap it | source | [P1](work/P1-authority.md), [W11](work/W11-runtimes.md) |
| X40 | Decided | A join may only name operations the SDK chapters define; anything else is `missing:`. The validator checks normalized terms extracted from backticks and extension offers. A textual match establishes no API definition, so reviewers confirm meaning | partly checked by `xtask joins` | [R1](work/R1-w12-review.md) |
| X42 | Decided | `apply_preset` carries `E::Access: Has<common::OwnData, I>`, and a read-only invocation gets `Denied`. `pick_save` returns a move-only `Destination` with only `name()`, consumed by `create`. A replay after the action, session or revocation gets `StaleHandle`. `FileRef` stays the live read handle. No registry generator is needed for this | measured: 4 compile-fail and 3 positive doctests, each failure checked by rustc error code (E0277, E0599, E0382) | [V42](work/V42-x42-check.md), [probe](probes/x42-typed-files/src/lib.rs), [K1](work/K1-permissions.md) |
| X43 | Proposed | Awaiting owner question 5; current panel input stays until the owner decides. Rule K, narrowed by S3: plugin panels get no direct key, text or IME input and own no shortcut. Typed text reaches plugins only through bound property rows, one-shot command text questions (both already in ui.md and sdk.md) and a host Filter ([ui.md Open](../ui.md#open), item 4). Every affected control is listed, including collection rename and token search | source | [C3](work/C3-ui-seams.md), [S3](work/S3-proposal-challenge.md) |
| X46 | Decided (narrowed) | Narrowed by S3: the chapters already require installs to land off (permissions.md:14–35). The clean kit at 7c9c70be34e1 enables the entry for every app it names (`crates/ext-store/src/store.rs:200–202`, H5). At Kit, require a fresh unblocked file install to land Off in every named app. A blocked digest stays Blocked after reinstall. In the new host store only the activation boundary, or an isolated test host's synthetic decision, makes an entry Active. Trust and E2 still owe real approval and refusal evidence (R11 F6, PR11) | source | [G3](work/G3-author-loop.md), [S3](work/S3-proposal-challenge.md) |
| X47 | Redundant | Redundant (S3): document-api.md:81–106 and persistence.md:546–589 already require stable identity for saved references. Carried as acceptance tests (renamed target, removed parameter) for macros and expressions. S4 upheld X9 (X55); the runtime Mosaic test (Q17) remains open | source, scratch probe | [G1](work/G1-authoring-ways.md), [S3](work/S3-proposal-challenge.md) |
| X48 | Rejected | Rejected for the first kit (S3): the FilmCraft adapter can rebuild both clocks from native fields (four scratch tests). An editable EffectCraft shot returned from FilmCraft is qualified later with the existing fragment contract | source, scratch tests | [CP3](work/CP3-shared-features.md), [S3](work/S3-proposal-challenge.md) |
| X49 | Redundant | Redundant (S3): [permissions §11](../permissions.md#11-plugin-to-plugin-commands) already requires a typed bounded reply. The SDK binding completes it when plugin-to-plugin commands are offered | source | [CP3](work/CP3-shared-features.md), [S3](work/S3-proposal-challenge.md) |
| X54 | Decided | Join acceptance cells are drafts; joins are a coverage map (operations, scopes, seams, offers, statuses are machine-checked). Reviews found 58/100, 6/30, 8/44 and 13/40 sampled cells wrong after rewrites. Only VectorCraft (R8a) and DeckCraft (R9) passed, and MailCraft later (RA). Reviewers' corrected cells are applied. A host's gating tests are converted under review when its work package starts; focused review goes to FilmCraft first | review samples | [R6](work/R6-rewrite-review.md), [R7](work/R7-records-review.md), [R8a](work/R8a-review.md), [R8b](work/R8b-review.md), [R10](work/R10-calibration.md) |
| X55 | Decided | X9 holds for Mosaic (S4, second model). Q17P's source gaps are real: TextureCraft starts a fresh MaterialCraft export per linked request and loses output identity at the fill boundary. They close natively with a retained, bounded MaterialCraft worker, explicit typed port bindings and ID-based fill (estimated 540–870 changed lines, hypothesis). S4's Rust acceptance test decides at runtime (Q17) | source, 10 checks | [Q17P](work/Q17P-mosaic-paper.md), [G1](work/G1-authoring-ways.md), [S4](work/S4-x9-adjudication.md) |
| X57 | Decided in part (installed data; licence policy provisional) | No expiry (licence term, catalogue index, publisher key, platform signing certificate) disables an installed, approved package, changes its grant or makes its saved data unreadable. Licence expiry withdraws only named features. An out-of-date catalogue stops only refresh and catalogue installs. E2 tests the installed-data part (advance UTC, reopen offline, same decision, grant and slot bytes). Kit checks that the activation path has no catalogue or expiring trust dependency. Named-feature expiry is tested at E3 with an entitlement-reading guest only if the owner adopts O13. Licence policy itself is provisional under owner items O13 and O17. A free run continues across expiry; a dependent run's lease ends at the signed cutoff (R11, PR11). The clean kit at 7c9c70be34e1 already confines index expiry to `ext-core/src/index.rs:123` | source; public case in the failure check | [permissions](../permissions.md#licence-files), [roadmap E2](../roadmap.md), needs/checks/ecosystem-failures.md |
| X58 | Decided | Editable graph assets are tested at the MaterialCraft `material.node@1` gate (L1), not in EffectCraft's first kit, which has no saved editable graph (C4, second model). The test: save, reopen and rewire one graph asset. Nuke gizmos are 1,373 of 2,604 deduplicated listings; functional graphs are 73 of 100 in the graph-rich Designer sample; Photoshop's sampled catalogue is mostly recorded actions. The stored form stays with Q17 and S4 (X55) | public counts | [G2](work/G2-authoring-evidence.md), [C4](work/C4-graph-asset-cost.md) |
| X60 | Decided | Local withdrawal: a host-owned "Block this build" by digest survives remove and reinstall. It is checked at bind, admission, cache fill and sink handoff (E2). Now carried by the Blocked state (permissions.md §10) | source | [N3](work/N3-needs-integration.md) |
| X61 | Decided | Every host decoder of package or plugin bytes (fonts, presets, images, model packs) is classified and tested against engine §3.4. `SafeRust`: no unsafe in the decoder or its non-stdlib dependencies; strict manifest and preset JSON may use a reviewed, pinned pure-Rust closure whose internal unsafe sits behind safe slice APIs. Or `Confined`: Wasm under the existing runtime. Anything else is withheld (Kit, E1). R11 found the literal rule excluded the kit's own serde_json parsing; PR11 agreed and wrote the narrower rule. Measured: a 4K PNG decodes in Wasm at 1.39–2.14× native with identical pixels (M2) | source, measured | [N3](work/N3-needs-integration.md), [M2](work/M2-runtime.md), [R11](work/R11-decision-audit.md), [PR11](work/PR11-pair.md) |
| X62 | Decided | AniCraft adds host-owned `rig.bake`, `rig.restore` and `rig.capture-drawing` at L2 as single-host `app.anicraft` operations a plugin command may call (S6), not a new SDK kind. A plugin cannot read the evaluated rig. Evidence: two tools by two authors plus one stated workflow (S6). Sample every frame on one pinned revision, then write all keys in one publication | public, source | [AP7](work/AP7-design-anim/summary.md), [S6](work/S6-x62-check.md) |
| X63 | Decided | A converted gating row states two or more `case: input => output` clauses with distinct inputs and outputs and a `null:` outcome. `xtask joins` enforces the structure on rows whose status ends in `+converted`; reviewers still judge meaning | measured (validator tests) | [PX63](work/PX63-varied-inputs.md) |
| X64 | Decided | X64 keeps transport control host-owned: a guest never starts, stops or moves the project transport, including during recording. At a marker crossing, a guest transport request must leave the playhead and recording unchanged (three later host-owned routes). The native per-block recording flag exists. Recording-aware entries need read-only `missing:transport-recording@1` with permission `none`, for parity with that flag. Refuse their admission until the field and event are implemented | public, source | [AP13](work/AP13-reaper/summary.md), [PX64](work/PX64-transport-pair.md) |
| X65 | Decided | Each converted gating row adds a `held:` case whose input is drawn after freeze (recorded seed, or chosen by the reviewer), because a plugin keyed by the known inputs passes any fixed list. F4 and F5 also need a cold attempt receipt bound to placement, tick and parameters. The validator (`xtask joins`) checks the `held:` clause structure. The execution proof must establish when the input was drawn and which attempt used it | two blind reviews | [RB1](work/RB1-p04-review.md), [RB2](work/RB2-p04-review.md) |
| X66 | Decided | A converted pixel row carries a held whole-plane comparison against a cited reference model, over seeded plates whose constraints are meant to force every discriminator. Its receipts bind byte-exact SHA-256 hashes that the verifier recomputes. Held strengths were drawn on a 0.001 grid at least 0.002 from any multiple of 0.005, so unconditional rounding to 0.01 or 0.005 fails; AX3 and AX4 show that rounding only inside the excluded band passes both installed rows, and amended X70(7) now bars such bands (round 18 deletes them). Kernel plates put an impulse on each of the four borders. For each current row hash, cite a joint replay witness containing every fixed or drawn value and its order seed ([RV9](work/RV9-r3-check.md) found AE029's first count infeasible). CV22 provides round-14 fixtures and order seeds for both rows. Those witnesses establish paper feasibility for the named comparisons, and both round-14 rows were rejected. The report states its oracle, draw and receipts inline, because the manifest hash binds only the row ([RB12](work/RB12-p07-review.md)). Applied to FilmCraft PR071 (F2–F5 under FC-R1) and EffectCraft AE029 (E4, E6–E8 under EC-R1). Receipts prove custody only for planes the kit labels itself | ten reviews for PR071, six for AE029 (RB9, RB10, RV7, RV8 found the rounding, border and post-rewrite writer gaps) | [P04 report](work/P04-filmcraft-gates/report.md), [P06 report](work/P06-effectcraft-gates/report.md), [gates/](gates/) |
| X67 | Proposed | A caching row ends its held run with a seeded edit walk on each sink, with 18 amendments. Entered trial at round 5; round 14 of PR071 and AE029 carried amendments 1–18. Full rule: [X67 below](#x67--seeded-edit-walk) | CV2, CV4 found three omissions in three rounds; CV5 and CV6 found blind draws and unwalked inputs; CV8 partial invalidation; RB15 Undo-restored revisions; CV10 one-direction steps and never-issued triggers | [CV4](work/CV4-gates-confirm.md), [ledger](LEDGER.md) |
| X68 | Proposed | Build the gate runner rather than adding more row text. Full rule: [X68 below](#x68--build-the-runner) | MX2's in-sample paper scoring; see below | [MX1](work/MX1-finding-classes.md), [MX2](work/MX2-mx1-challenge.md) |
| X69 | Proposed | Runner-owned mediation of the actual operand through its consumer, with destination custody (RN2r). Full rule: [X69 below](#x69--runner-observables) | Of 27 RN1 claims, 11 hold on paper as written; no live passes | [RN2](work/RN2-runner-contract.md), [RN1r](work/RN1r-review.md), [RN1](work/RN1-runner-observables.md), [RN2r](work/RN2r-review.md) |
| X70 | Proposed | Close each fault axis by enumeration or declare it uncredited, instead of adding witnesses one review at a time. Full rule: [X70 below](#x70--close-each-fault-axis) | X70r's classification of 27 distinct findings; probe of twelve binary16 plates | [X70r](work/X70r-convergence.md), [CV23](work/CV23-gates-confirm.md), [CV20](work/CV20-gates-confirm.md)–[CV22](work/CV22-gates-confirm.md), [MX3](work/MX3-x67-checklist.md), [RB74](work/RB74-tc-review.md); trials PX15 (rejected by CV24, CV25) and PX16 (PR071 accepted, AE029 rejected by CV26, CV27) |
| X71 | Decided (adopted with changes, 20:40 UTC, ffac4fd) | History operations and interacting axes become X70 axes: issue every applicable one-command history operation and cover every pair of enumerated axes, or declare the gap uncredited. Full rule: [X71 below](#x71--history-operations-and-interacting-axes) | CV25 (Redo never issued), RB83, RB87 (an enumerated colour and strength never combined); X71r checked seven pinned history surfaces | [X71r](work/X71r-review.md), [CV25](work/CV25-gates-confirm.md), [LEDGER](LEDGER.md#outstanding-objections) |
| D1 | Proposed | Proposed first kit: one API 4 kit with qualified profiles; `raster.effect`, `asset.preset`, pure `text.checker` first; full replacement gates unchanged. Keep D179's package-wide registry check for the first release | stub, 20 tests; S2 found one staging defect | [D1](work/D1-core.md), [S2](work/S2-core-challenge.md) |
| Q16 | Specified, not built | Q16 specifies bounded, versioned opaque bytes in the native slot and a persistent placement ID. Package 10 must implement the craft-libs carrier (codec and checks in craft-libs). Preserve must prove those bytes and IDs survive edit, save, reopen and recovery with the entry absent | measured probe | [Q1A](work/Q1A-preservation.md) |

## Gate-runner rules

X67 to X70 are proposed, not decided. X71 was adopted at 20:40 UTC and applies to rounds dispatched from 20:30
UTC. Each rule tries to stop the review rounds from finding new faults one sentence at a time. Until a mechanism
runs, rows keep inline obligations and two reviews.

### X67 · seeded edit walk

**Summary.** Proposed. A converted row whose host caches or reuses results ends its held run with a seeded edit
walk. On each sink independently, after a primed and receipted warm hit, the walk applies one edit at a time. It
covers every input class in the row's closed list of cached inputs, in a seeded random order, and each edit is
kept. The row states that list. Inputs outside it are held at stated values and are uncredited. After every step
the whole output is compared with the reference for the current inputs. Every walk edit is valid and in range, so
a refusal or a missing output fails the step. Every reuse binds the SHA-256 of the full current input bytes, which
the verifier recomputes. It entered trial at round 5 ([P04 report](work/P04-filmcraft-gates/report.md)); round 14
of PR071 and AE029 carried amendments 1–18. The [MX3 checklist](work/MX3-x67-checklist.md)
and the ledger row restate it.

**Reason.** CV2 and CV4 each found a cache that omitted one input, and no enumerated edit exercised that input.
The omissions were mask opacity, the upstream plane, the mask edge, and a reduced copy of the input. Enumerating
omissions one review at a time does not converge.

**Amendments.**

- After CV5 and CV6:
  1. A draw is admitted only if every reachable one-edit transition changes the independent reference by more than
     twice the tolerance; otherwise it is redrawn.
  2. Before each sink, the pre-walk inputs are restored. Receipts name their sink, and no other sink's hit counts.
  3. The row states a closed list of cached input classes, which the walk covers. Every other input is held at a
     stated value and is uncredited for cache coverage.
  4. The held draw is replayed from the runner's recorded values (every drawn value and input hash), not from a
     seed alone. The report's witness lists every drawn value (RB18, RB20).
- After CV8 and RB15:
  5. A geometric edit is admitted only if every band it crosses changes the reference. For example, an isolated
     3 px edge step must change each crossed column.
  6. The first delivery after each restore is compared.
  7. After the last step, Undo once, then apply a different value of that class, because a revision counter
     restored by Undo can collide.
  8. The runner executes eight independently admitted draws, and all must pass. Each fault's detection depends on
     which states the walk can reach. RB52 gave four wrong implementations that pass all eight admitted draws,
     including a missed Undo restore for a class with two values. Give a two-valued class its own native Undo
     witness when it cannot enter the final Undo fork.
- After CV10:
  9. Draws cannot catch a fault whose trigger is never issued, so the walk also carries fixed witnesses. These are
     a dense lit row that every geometric edit crosses, isolated geometric steps of each small size in both
     directions, continuous levels not exact in reduced precision, and a reverse-order return pass.
- After CV9, CV11 and MX2:
  10. Repeat the isolated steps from baseline and five additional states. Together these six states cover all four
      level pairs for every pair of the six other binary classes; without baseline six pairs lack one. Faults that depend on three or more classes, or on edit adjacency, are uncredited.
  11. Plates present out-of-range input, and the row states its credited range.
  12. The order is redrawn until its last class has a third value, and the return pass skips classes already at
      baseline.
- After CV12 and CV13:
  13. Out-of-range witnesses are admitted by their effect after storage, and range endpoints are fixed samples. A
      sink whose writer floors or clamps compares against the reference transformed the same way.
- After CV14 and CV15:
  14. Every credited range endpoint is a fixed sample in each channel. Any output tolerance has one fixed witness
      whose correct output lands just inside the band a flush or rounding guest would alter. Errors that never
      exceed the tolerance are declared uncredited. The row names the compositor of every plane it compares.
- After CV16 and CV17:
  15. A draw is admitted only if each frame side's padding is distinguishable from edge repeat and from
      reflection. Every near-tolerance witness also runs across a tile boundary. The runner itself observes which
      compositor produced each compared plane and the stored format of the delivered frame. It binds both to the
      same sink, frame and attempt.
- After RN1:
  16. Every field of a written file that the app's own reader consumes on reimport is bound by a clause, checked by
      the runner on the closed file (`obs.file_fields`).
- After CV18 and CV19:
  17. Every delivered frame is compared at two named points, cache hits included and across reopen. A
      pre-conversion capture is compared against the reference. The delivered bytes are compared against that
      capture's pinned conversion (rounding mode stated). Tile witnesses sit one sample before an interior tile
      corner. Border checks also run on an input whose leading column is transparent.
- After CV20 and CV21:
  18. A byte comparison names the pinned conversion function and its settings, never "its conversion". Every
      one-sided witness (padding strip, tile seam) runs on both sides and at every width the credited range
      allows. Every rounding rule a row states has a fixed sample that forces its tie.

### X68 · build the runner

Proposed, amended after MX2. Build the gate runner rather than adding more row text.

- **Build now:** the admission check against the independent reference. Every reachable transition, plus every
  isolated, Undo and return step, must change the reference by more than 2ε, and every crossed band must change.
  Also build validator witness binding with exact replay, and typed comparators with decoded artifacts.
- **Build once app adapters run:** the per-sink and reversible-branch driver, and read capture with per-handoff
  substitution.
- The kit entry cache that binds request and return digests is an acceptance requirement of W8 package 31, not a
  runner step.
- Once a mechanism runs, rows may drop the clause it automates and cite a versioned rule. Until then they keep
  inline obligations and two reviews.
- Freeze the mechanism specs by hash and score later rejections blind before quoting a block rate.

**Evidence.** MX1 sorted 127 findings from 36 reports into 19 classes. MX2 expects these mechanisms to block 9 of
10 sampled rejections and cover 2 of 10 fully, in-sample and on paper. One later rejection, RB24, is also judged
blocked. Faults in host-owned caches still need adapter-named geometry, and only people can judge which result is
correct. Keep human review, inline clauses and versioned evidence until each mechanism passes its control and
rejects the historical fault. CV23 still requires stronger fixtures even if runner instrumentation exists.

### X69 · runner observables

Proposed after RN1, RN1r, RN2 and RN2r (both reviews: adopt with changes; supersedes the RN1 wording, see git
history before this commit).

- Require runner-owned mediation of the actual operand through its consumer.
- Freeze and verify recorder, call sites, read paths and tested build. Refuse recorder dependencies and unaudited
  unsafe changes in the candidate.
- Host labels are diagnostic.
- GPU claims require the runner's device and queue through completion and use.
- Reopen only the frozen artifact in an empty profile.
- Use the eight versioned predicates in RN2. Add `obs.guest_work@1` only for scoped Wasm work.
- Build order: admission, replay and typed files first (RIFF first). Then consumer custody with CPU/Wasm dispatch,
  native guards and publication. Then the AniCraft presentation barrier, then GPU binding.
- Keep inline obligations and two reviews until the actual mechanism passes the control and rejects the historical
  fault.
- RN2r (second model) adds destination custody. Bind each claimed sink to a runner-owned destination and
  observation interval; for a viewport that is the window, surface and acquired frame. Record every presentation in
  it. Refuse a second path to that destination even when the first path's record is correct.
- For `obs.guest_work@1`, declare the target and metering profile, disable copy-on-write initialisation,
  canonicalise NaNs and treat epoch cancellation as outside any exact-consumption comparison.

**Evidence.** Of 27 RN1 claims, 11 have a deciding operand as written, 2 need a new anchor and 14 need a missing
seam. RN2 counted 11/3/13; RN2r corrected it after checking 14 against pinned source (#1 holds, #6 is blocked). No
live passes. Fresh instances exclude private carry-over under isolation. Fuel alone proves neither private reuse nor
stopping at finding 129.

### X70 · close each fault axis

Proposed after CV23; amended after X70r (adopt with changes; supersedes the 19:49 wording, whose
catalogue-as-admission-filter rule is withdrawn because filtering biases the held draw). A converted row closes
each fault axis by enumeration or declares it uncredited; it does not add witnesses one review at a time.

1. **Geometry.** Every geometric witness runs under the frame's four symmetries (identity, x-flip, y-flip,
   half-turn) and an explicitly constructed transposed witness (a lit column beside the lit row). Cover every
   translation in the full credited set (PR071: all 288 nonzero (dx,dy) in [−8,8]²). Cover every credited tile grid
   (AE029: all 25 odd u,v in [23,31]) with both corner placements. Each witness is admitted on each input after
   crop and never pooled across plates.
2. **Values.** Monotone faults are closed by fixed endpoint witnesses. Interior faults are closed by a fixed δ-net:
   isolated impulses at pitch 3 spanning each credited channel range, one plate per legal strength. A fault
   confined to an input band narrower than the row's stated δ is uncredited.
3. **Conversions.** Every value conversion the comparison crosses gets bypassed plates. Per channel they hold every
   representable value in the credited range, with the value one f32 ulp below its upper tie, the tie and one ulp
   above (binary16: 143,198 samples, 12 plates; FilmCraft LUT: 4,095 boundaries, 1 plate). Add one plate of
   uniformly random f32 samples. Delivered bits are compared with the pinned conversion of the plate's input bits,
   never of the host's capture. Wherever the reference is exact the comparison is bit-exact.
4. **Cache tiers.** The row lists the tiers found in the pinned host source. Each is forced deterministically and
   confirmed by a runner observation outside the host. A tier not listed, or a host path conditioned on wall-clock
   time that the runner cannot force, is uncredited.
5. **Provenance.** Provenance clauses (compositor, capture, first delivery, handoff) stay uncredited or under two
   reviews until the X69 mechanism passes its control.
6. **Positive control.** The pinned host with the reference guest must pass the row (a paper model of each pinned
   conversion until the runner runs).
7. **Catalogue.** The cumulative catalogue is typed. Every plate mutant must be killed by the fixed witnesses alone,
   or be killed in eight unconditioned draws with probability at least 0.95. Host mutants become runner
   historical-fault controls. Admission never conditions the draw on the catalogue.

**Stop condition.** A confirmation review rejects only for a wrong implementation that escapes an enumerated
closure, or whose eight-draw pass probability under the unconditioned draw exceeds 0.05 outside the declared
residuals. A required positive control must also pass for a confirmation to accept. Its other new mutants are
added to the catalogue without a new round.

**Evidence.** X70r classified 31 findings (27 distinct) from CV12–CV23: spatial 9, value 7, a correct host failing
the row 5, conversion 3, cache tier 1, provenance 1, cache key 1. 12 of 27 are mirror or next-step images of earlier
fixes (4 of 5 in round 14). New kinds per round: 3, 3, 4, 2, 2, 1. Value range found nothing after round 10 once
endpoints were fixed and a residual declared. Probe: twelve binary16 plates (143,198 samples) kill all nine
structural packer mutants. CV22's host is caught at 10,112 of 20,224 ties only against the plate's input. Assuming
independent kills at the estimated rates, X70r projects about 1,470 attempts per admission; no joint rate was
measured. RB74 shows a forced tie is feasible only when the
conversion is pinned bit for bit.

### X71 · history operations and interacting axes

Adopted with changes at 20:40 UTC (commit ffac4fd) after [X71r](work/X71r-review.md) (second model, adopt with
changes; supersedes the lead's 20:30 wording). It applies to rounds dispatched from 20:30 UTC. The rule, verbatim
from the ledger:

> For each credited cached or history class, issue every applicable history operation the pinned host exposes as
> one command: single-step Undo, single-step Redo, and a multi-step Undo or Redo only where the host provides that
> operation in one command. Compare the first delivery after each command. Name unavailable operations uncredited
> and withdraw the closure claim for any affected class. For every pair of enumerated axes, either test the full
> product or a strength-2 covering array containing every level-pair, or give a row-specific, checkable invariant
> proving the pair factorises. Unproved pairs and faults requiring three or more axes are uncredited.

- **Pins with a one-command multi-step history:** X71r found it in the EffectCraft (`edit.history` steps and
  redo, `edit.history.goto`) and GridCraft (`edit.undo` and `edit.redo` with steps) command registries. The other
  five registry checks (FilmCraft, MaterialCraft, AniCraft, PDFCraft, MailCraft) found single-step commands. These
  seven registry results are X71r's sample; separately, RB105 identified counted TextureCraft Undo and Redo.
- AniCraft also has a History panel click that can move several steps (P13 report; AniCraft `3466648aa806`
  `src/panels.rs:832–837` calling `crates/engine/src/lib.rs:1181–1196`).
- **Limit:** pairwise coverage alone cannot guarantee coverage of three-axis faults. X71r's example array 000, 011,
  101, 110 misses 111; adding 111 keeps pair coverage and catches that fault.
- **Estimated cost:** PR071 +14 comparisons per sink walk per draw, and 0 for its class pairs, because its 448
  transitions already cover them. LC082 +204 comparisons per draw.
- **Evidence:** CV25 (Redo never issued), RB83 and RB87.
- **First trial:** pixel round 16. CV27 found PR071 closed under it; AE029 escaped through a same-class sibling
  that its goto commands can reach. AE029 round 17 enumerates sibling class pairs, command start position, Redo
  length and branch switches; CV28 and CV29 accept it.

## Gates in order

From [roadmap.md](../roadmap.md) (the gate table) and [M1 §Sequence](work/M1-adoption.md#sequence-when-implementation-is-authorized).
None has passed.

| Stage | Gates | What each checks (short form) |
|---|---|---|
| Base | Base | Clean and archived references matched; every workspace, lock, feature, loader, writer and sink recorded; a native control saved |
| First controls | E0, D-read, R, A | E0: native save, close and reopen with a fresh result. D-read: readers and recovery traced. R: every FilmCraft stack consumer found. A: one private Rust operation through an EffectCraft layer, FilmCraft clip and adjustment |
| Shared | Kit, Preserve, Trust, Draft | Kit: the kit's own checks, including install-lands-Off (X46) and no expiring trust dependency (X57). Preserve: old saved data survives. Trust: consent and exclusive input. Draft: typed writers and history |
| EffectCraft | E1–E8 | E1 package, E2 off and code-free, E3 guarded, E4 compute, E5 placement, E6 stack and cache, E7 every claimed writer, E8 replay and freeze |
| FilmCraft | F0–F5 | F0 off install and separate grant, F1 save and history, F2 clocks, scale and order, F3 adjustment, mask and sentinel below, F4 every writer, F5 both hosts again on clean installed builds |
| Text, Suite | Text, then Suite | Text: WordCraft, then DesignCraft. Suite: each later host, one workflow at a time |

A host is ready for cutover only when its gates pass in the app, its converted rows pass `--gates` with two
accepting reviews (at least one for correctness), and BM1's verdicts hold. Those verdicts are: correct, then
complete with an adapter of at most 2,500 lines, then fast enough against its own native control. This combines
roadmap delivery gates, BM1 cutover criteria and the plan's converted-row review rule (222a43b; ledger, 21:07 UTC).

## Blocked capabilities

| Capability | Why | Owner |
|---|---|---|
| Kit and app implementation (W8 batch 1 onward) | Home-only tools have landed in plugins-home: package 02's `--gates` validator (5c92776) and package 22's `xtask adapter-budget` (ledger P22, code row). No kit, app or launcher package has started: the owner has not approved ADR 0003, reconciled API 4 with goals steps 0–9, or granted push and CI scope ([Before batch 1](#before-batch-1-owner)) | Owner |
| EffectCraft and FilmCraft strength credit | AE029 round 17 and PR071 round 16 pass the document validator (`--gates`, not a delivery gate), but neither row names its credited strength domain. Under the reference's [0,1], a guest snapping strength to the 0.005 grid inside the draw bands, or capping it at 0.5, passes with probability 1 (AX3, [AX4](work/AX4-escape-confirm.md)). Round 18 ([0,1] stated, bands deleted, fixed strength samples) split: CV30 accept, CV31 reject. Round 19 (PX19) adds a warm within-cell strength edit; CV32 and CV33 reject it (a 0.0001 key; history stored at 0.001; a 0.01-wide band key). No round 20 runs under P5. Installed strength credit is unstated and the lattice is a provisional reading; a later candidate needs the declared [0,1] domain and a disposition of CV32's and CV33's findings | Lead |
| Guest network, local services, devices | RULES and goals: plugins get no network. Existing EffectCraft and FigCraft systems already reach the network (X36), so removing them loses a capability | Owner decision |
| Hard real-time live audio | Guarded Wasm with epochs reached a 2.870 ms maximum against a 100 µs block limit on this desktop (X41) | Measure on a real-time host |
| 3D scene reads (camera, lights) | `scene@1` withheld (`sdk.md:421`); 12 EffectCraft rows ([F1](work/F1-acceptance.md), [RV2](work/RV2-app-plans.md)) and Element-class products need it (X39). EffectCraft also withholds `geometry@1`; fourteen rows need one of those two reads, including 12 that need camera or light (RV2) | SDK, author tooling and UI work (Package C) |
| EffectCraft capability backlog | F1 counts 74 missing-operation occurrences across 50 rows and 47 distinct tags. Row families: live camera or light (12); sampled masks, contours, guides, glyphs, painted bounds or tracking points (11); user programs (7); generated media as assets (3); larger output extent (3); click order (2); timed peers (2). [F1](work/F1-acceptance.md#recurring-missing-operations) | SDK, author tooling and UI work (Package C) |
| Hosts without a local checkout | LoopCraft has no checked-out source seam. Its join has 97 paper rows and 3 blocked rows (`xtask joins docs`) | Clone, then seams |
| Direct key, text and IME input in plugin panels (proposed); unregistered decoders | Rule K would withhold direct input only if the owner adopts it (question 5; current panel input stays until then). X61 (engine §3.4) already withholds unqualified decoders; a host Filter cannot express guest-computed search (S3). BM1 says a lost capability blocks retirement: count the affected rows in each host's join before its retirement, as for X36 | Owner (question 5) and each host package |
| Theme assets beyond seven hosts | UI colour tokens in `asset.theme` are scoped to the seven linked hosts ([kinds](../kinds.md)); document themes follow each app plan. Trusted surfaces keep built-in themes, and no guest report is rendered as a decision (X50) | Each linked host |
| ArtCraft adapter | Deferred pending a live camera and keyed-frustum round trip (X51) | Before any ArtCraft adapter |
| Sample libraries, impulse responses, large packs | API 4 has no sample-library or impulse-response asset kind. Large packs need a later content-root contract (X52) | Later package |

Two technical objections stay open. **X24:** at `c365cc90aa69` EffectCraft filters out enabled effects whose
definition is unresolved (`crates/render/src/pipeline.rs:906–916`). A failed render returns the prior buffer
(`crates/effects/src/plugin.rs:725–732`). At E6, with two enabled
placements, remove the first definition and let the second succeed. Require refusal, with failure recorded before
the fix and success after it ([N2](work/N2-writer-path.md)). **X41:** live audio needs a real-time host measurement.

## Objections carried into gates

These ledger objections are not open questions: each is carried as a test at a named gate. No gate has run.

- **First FilmCraft proof.** The L1 supported-device or explicit-refusal case (X6). F3 missing-definition refusal
  (X16). F4 caption order, missing-media refusal, whole-set publication and actual encoded specimen checks (X15,
  X17, X19 and X21). FilmCraft L2 also owes the locked-track and revoke cases for reviewed ripple (X20).
- **Cache and action authority.** X30 partitions caches by authority generation and rechecks it at fill and
  delivery. Test revoke after lookup at an unchanged revision. X32 binds each displayed action to its transaction
  base. It invalidates the single-use action independently when its view or selection becomes stale.
- **Kit compatibility.** X56 pins the API 4 span stride and permits append-only growth only on the open wire
  records at the stated byte boundary. At Kit freeze the reader, registry, offers and fixtures by digest. Refuse
  each unapproved lost entry, app, target or slot against that snapshot.
- **Broader EffectCraft qualification.** Run the singular-parent all-or-nothing check, key-ID survival, checked
  recovery and persistent placement identity checks (X25, X27–X29). Count stable plugin panel placement and
  missing-panel recovery as new adapter work (X34–X35).
- **Later hosts.** Craft Anything L2 must refuse to report Passed when the plugin check errors, is absent or used a
  stale input (X37). At LightCraft LC060 verify fresh placement IDs, kept blobs, visibly missing external links and
  an unchanged Library store after cross-catalogue copy (X59).

## Per-host changes, order and parallel work

- Per-host removal, data to keep, adapter size and first falsifiable test: [M1](work/M1-adoption.md). Sizes come
  from [joins/seams.tsv](joins/seams.tsv).
- **What each host retires** (M1 §What each host changes). EffectCraft, PhotoCraft, AniCraft and FigCraft drop
  their wasmi loaders. VectorCraft drops its wasmi and vectorcraft-js package loaders. SolidCraft and Craft Anything
  drop their Wasmtime WIT loaders. SoundCraft retires CLAP, VST3 and AUv2 scanning only after an approved
  replacement for live and offline work. LoopCraft's reported CLAP and VST3 loaders wait on source qualification.
  CADCraft replaces extension autoload, and arbitrary LISP execution stays a retirement blocker. StencilCraft must
  audit its embedded pin and remove any reachable old registry once its replacement is qualified. A transitive
  wasmi dependency does not by itself show reachability. MaterialCraft replaces its unsupported Plugin Manager
  placeholder. PdfCraft keeps standards-format form evaluation under document trust. M1 found no independent guest
  loader in the remaining hosts it searched; check custom dispatch before retirement. Native macros, CLI batches
  and command replay stay.
  Every host passes M1's preservation test before old code goes: open a saved fixture with the entry absent, edit,
  save, reopen, and show zero starts of retired code.
- **Order.** The EffectCraft → FilmCraft writer proof comes first. Why: goals and RULES 1 put EffectCraft first.
  FilmCraft is the second host because the same frozen guest must then pass through a second, independent native
  picture writer. So the first public claim does not rest on one app's writer. E8 and F5 also carry X16 and X24
  ([M1](work/M1-adoption.md), lines 5 and 79). Start with native controls in both hosts.
  Replace EffectCraft's loader and Library under the retirement gates, preserving ordered placements and unknown
  data. Keep EffectCraft retirement blocked until an independently authorized pre-install preview proves fresh
  output from two exact digests with the same label, with no package installation or registration
  ([delivery review](../research/delivery-review.md#which-old-behavior-needs-a-new-test)). Until then, installed
  writer receipts qualify only the scope they exercise.
- **Freeze and pair.** Freeze one kit and guest at E8; FilmCraft binds that same guest independently to clips and
  adjustments. At F5 repeat E8 and F0–F4 on clean installed builds. Decode both the baked and live segments at two
  strengths. Reject bypass of either segment, stale output and a wrong plane, with cold dispatch and authorized warm
  replay. Successful F5 would qualify one video L1 slice; neither writer receipt exists yet.
- **Text pair.** Through F5 the checker gets typing tests only. Keep the official Text gate after F5. The text pair
  (WordCraft, then DesignCraft after local drafts and DesignCraft L1) follows on a writable WordCraft fork. Its
  converted rows (WC002, DC063) are paper drafts, not started work; round 13 split ([RB204](work/RB204-tp-review.md)
  accept, [RB203](work/RB203-tp-review.md) reject: a fold of only lowercase fullwidth letters passes, and folds to
  non-ASCII scalars such as halfwidth katakana are undeclared). Any earlier private X2 trial needs
  separate approval plus the writable WordCraft target, private drafts and DesignCraft L1. Use admitted paragraph
  slices for the pure checker and final writer output for PDF tag-tree cases.
- **Later hosts** go in four groups after the text pair (M1 §Sequence; lanes in
  [M1](work/M1-adoption.md#sequence-when-implementation-is-authorized)):
  - image and motion: PhotoCraft and AniCraft first, then LightCraft, VectorCraft and FigCraft;
  - surfaces and fabrication: MaterialCraft before TextureCraft, then CADCraft, SolidCraft and StencilCraft;
  - records, layout and workbench: GridCraft, DeckCraft, PdfCraft with DesignCraft, MailCraft, NoteCraft and
    Craft Anything;
  - audio: SoundCraft, then LoopCraft.
- **DeckCraft and PdfCraft** keep their checker subsets with the text pair but move later for full workflow
  delivery. At most 85 (possibly 82) of their 200 rows need local operations or output bindings the chapters lack
  (X53, [T3b](work/T3b-repair.md)). R9 found 6 of T3b's 91 covered by existing chapter operations, 3 more likely.
  Imposition is a PdfCraft writer binding owed ([R9](work/R9-light-review.md)).
- **Agents.** At most three agents per batch: two writers in separate worktrees and one independent reviewer.
  For joins, authority, unsafe boundaries, recovery and real-time work a second independent high-effort model
  reviews after the first leaves; an operator takes the review slot during a run (W8 line 24).
- RV2 recount ([RV2](work/RV2-app-plans.md)): the first proof does not change, because the coverage glow is a
  `paper` join row in both hosts and the writer path uses rows that stay buildable. What it proves does.
  EffectCraft's 100-case claim fell from 89 attachable to 41 buildable with a null outcome, FilmCraft's from 85 to
  42 and AniCraft's from 90 to 35. Current paper totals per 100 are 41, 42 and 35; older attachment counts used
  different cases and criteria. Only the fixed-radius subsets of AE029 and PR071 are converted; neither host has
  passed a delivery gate. Cite join counts, not adapter levels, for coverage. These counts come from acceptance
  cells X54 calls drafts, so they are upper bounds until each host's tests are converted under review. EffectCraft
  no longer offers `scene@1` or `geometry@1` (X39). FilmCraft's adapter estimate is about 2,515 lines, 15 over the
  cap (X7); W8 sets 2,485 as a target to reach by extraction, not a measured saving (W8 line 3).
- Decision record for the owner to approve before batch 1: [ADR 0003](../../decisions/0003-api4-first-kit.md)
  (where, what, order, invariants, exclusions, owner gates).
- Packages 02 and 22 (home tools: the `--gates` validator and `xtask adapter-budget`) have landed in plugins-home;
  the other 43 wait on the owner.
- Implementation order, 45 packages with writer, reviewer, files and exit test, critical path 30, parallel pairs:
  [W8](work/W8-implementation-order.md). [RW8](work/RW8-review.md) reviewed it: no cycle, no shared kit manifest in
  any batch; amended for six findings. Before batch 1 the owner grants standing push authorization for the project
  forks and a targeted CI gate; before batch 5, names the writable craft-libs fork.
- **Parallel pairs** (W8 §Critical path and batches): 01+02, 03+04, 05+06, 07+08, 09+10, 11+12, 13+14, 15+16,
  17+18, 19+20, 21+22, 25+26, 31+32, 34+35 (34 moved after 33 by RW8) and 43+44. Every other package runs alone,
  so 45 packages take 30 batches.
- First proof fixture and the first failing command proposed for each gate E0–F5: [N2](work/N2-writer-path.md).
  Treat N2's `$DRIVER` commands as specifications for packages 01 and 03; no proof driver exists yet. Dependency
  half of Base resolved: [LEAD-base-resolution](work/LEAD-base-resolution.md). Locked metadata resolved 1,398
  EffectCraft and 1,502 FilmCraft packages on Linux x86-64. Base still needs the canonical kit consumer check,
  native controls and the proof driver. The clean kit pin contains only ext-core and ext-store; the `craft-ext` CLI
  is only in the read-only archive.
- Reuse beyond parity and the three host capabilities that unlock it: [O1](work/O1-originals.md). Reuse exact writer
  bindings first, then scoped native edits, then typed handoffs with independent destination approval. Named
  follow-ons from O1: Voice Match (one `audio.effect` soft-clip kernel in SoundCraft and FilmCraft), Surface Recipe
  (one `material.node` in MaterialCraft and TextureCraft, inspected in SolidCraft), Exposure Ticket (calibrated
  patches and a `color.transform` across LightCraft, EffectCraft and FilmCraft) and Ink Handoff (one preflight rule
  across VectorCraft, DesignCraft and PdfCraft).
- Work split: start from the clean kit `7c9c70be34e1`, EffectCraft `c365cc90aa69` and FilmCraft `05825bc05f5a` at
  reviewed full revisions, and follow W8's 30 batches. Writer A owns kit manifests and locks, generated files, the
  EffectCraft pin and integration. Writer B takes disjoint work including craft-libs. Resolve file paths for
  packages 15+16 and 43+44 before they overlap ([RW8](work/RW8-review.md)). Review independently and rerun both
  checks on the merged tree. M1's per-host sizes mix canonical, worker and nine provisional estimates.


## Benchmarks and rejection criteria

[BM1](work/BM1-benchmarks.md) is the benchmark and rejection set. Order of verdicts:

1. Correct and installed first: 100% of applicable positive, denial, recovery and deliberate-failure cases give
   their expected observations, with zero unexpected outcomes; missing evidence leaves the cell open. Every
   positive must also fail on a no-op (K1's 22 permission tests are the worked example, not the whole set).
2. Then complete and simple: compare separate old and removal binaries for every trigger, capability, saved
   artifact, recovery path and author workflow; zero lost capabilities, no surviving old dispatch, adapter ≤ 2,500
   lines.
3. Then fast enough, with three comparisons in distinct roles: the same host's native control (H), the previous
   accepted build of the same path (R) and, before retirement, the old binary.

BM1 separates four outcomes: wrong, incomplete, a design proposal, and an inconclusive measurement. A failure
blocks the affected claim and its dependent gates. Apply the native, previous-build and retirement checks where
required, and keep inconclusive required evidence open: the claim waits. Then return to design, or serialize and
re-review, under ADR 0003's right-red and file-ownership rules (its lines 70–77).

No host qualifies for cutover today. Measurements: [W09](work/W09-runtime.md), [B2](work/B2-runtime.md). Three
older thresholds in `research/engine-perf.md` are contradicted by the chapters
([BM1](work/BM1-benchmarks.md#which-written-claims-break)). Trial the per-case native ceiling in question 4. The
owner still needs to set the E8 cold-start bound; no plan document proposes a value. Keep the separate previous-release noise check and the required
improvement over the retired path before cutover.

## Code, chains and graphs (P4)

No shared author IR: each way keeps its host's stored form and only the requested evaluation is lowered to `Plan`
(X9, held by S4). Rust code and value recipes go in the first kit; native graph assets at the MaterialCraft gate;
macros before the PhotoCraft and GridCraft cutovers. Prove the edit, reload and rerun author loop in the Kit using
an admitted first-kit profile. Qualify source scripts and expressions later, with their saved targets and refusals.
Table, change conditions and rejection criteria: [LEAD-p4-authoring](work/LEAD-p4-authoring.md).

## Second track: authoring ways, more apps, more things

Added by owner steering at 13:52 UTC. Each package traces source evidence to workflow, SDK operation, app seam,
permission and a test with a null outcome.

| Area | Package | Output |
|---|---|---|
| How people make plugins | G1 shared representation across six authoring ways; G2 public evidence of methods; G3 author loop | `work/G1-*`, `work/G2-*`, `work/G3-*` |
| More apps | See the list below | `work/AP1-artcraft/`, `work/AP2-*`, `work/AP3-notes-files/` … `work/AP13-reaper/` |
| More things | CP1 UI and app features; CP3 plugin services, hand-offs, importers, collaboration, diagnostics; CP2 content packs; N3 failure and API-evolution lessons | `work/CP1-*`, `work/CP2-*`, `work/CP3-*` |
| Hand-over | Revision 2 alignment (RV1) and app plans (RV2); recounts of self-graded results (H4, Q21–Q23); decision register carry-overs below | [LEDGER](LEDGER.md#priority-queue-lead-backlog) |

More apps. Secondary-source coverage now reaches all 22 hosts. Most samples are purposive; AP11 is seeded.

- AP1: ArtCraft study (research and seams, adapter deferred).
- AP2: host verdicts and second sources.
- AP3: NoteCraft, 40 cases across Obsidian and Logseq.
- AP4: EffectCraft (node compositor) and FilmCraft (OpenFX).
- W4: SoundCraft (Pro Tools). SoundCraft keeps the two existing 100-case Logic and Pro Tools studies.
- AP5: PhotoCraft (GIMP) and VectorCraft (Inkscape).
- AP6: LoopCraft (Ableton) and LightCraft (Capture One).
- AP7: FigCraft (Penpot) and AniCraft (Moho: reopened for rig baking, X62).
- AP8: MaterialCraft and TextureCraft (Blender).
- AP9: MailCraft, GridCraft, WordCraft (Thunderbird, LibreOffice).
- AP10: CADCraft (FreeCAD) and SolidCraft (Onshape).
- AP11: DesignCraft (Scribus), DeckCraft (Slides add-ons), PdfCraft (PDF-XChange).
- AP12: Craft Anything and StencilCraft.
- AP13: SoundCraft third source, 20 REAPER cases (X64, paired by PX64: transport stays guest-refused; recording
  state is needed for parity and is missing today).
- The rest of the AP follow-up studies add 20 cases per host.

First converted rows for more apps (owner steering 3). Each was written from the [MX3 checklist](work/MX3-x67-checklist.md)
and amended X70, and each report lists the fault classes the checklist lacks for its domain:

| App | Row | What one action must do | State (ledger) |
|---|---|---|---|
| DeckCraft | DK001 | Show state per visit, group versus slide space, thumbnail after a grouped edit | Round 2 split (RB182 accept, RB181 reject: a guard reading only target 13's lock; a closed target kept in the open list); round 3 not started under P5 |
| NoteCraft | NC095 | Checking a task changes the flag and a dated suffix; one Undo restores both | Round 2 split (RB200 accept, RB199 reject: a fold of same-task typing only at gaps of 200–700 ms) |
| CadCraft | CC125 | Double Offset places two entities as exactly one undo step | Round 2 split (RB194 accept, RB193 reject: inner copy dropped for opposite-sign centres in decades the C6 grid skips) |
| PDFCraft | PD034 | Annotation geometry under inherited page attributes | Round 6 split (RB208 accept, RB207 reject: a host sorting /Annots top-down) |
| MailCraft | MA119 | Reply greeting chosen from the address book | Round 6 split (RB212 accept, RB211 reject: a guest dropping TITLE or ORG before the first FN or EMAIL passes, since every held card starts with FN) |
| SolidCraft | SO121 | Mesh export and reload | Round 6 first committed 23:11 UTC, c1097f0 (RB205, RB206; [Gate rows today](#gate-rows-today)) |
| GridCraft | GC102 | Spreadsheet edit through the guest | Round 4 split (RB202 accept, RB201 reject: Redo keeping a stale spill tail; a parity-keyed tail) |

Two app plans changed. AniCraft adds host rig operations at L2 (X62). SoundCraft refuses guest transport control and
needs read-only `missing:transport-recording@1` for parity, refusing entries that require it until implemented
(X64).

Decision register carry-overs: see Q21–Q23 for revision 2 and the recounts. In the decision register, D123 refines
inference (D114), D124 applies vector expansion (D111), D125 applies CAD and manufacture (D113), and D134 refines
shared widget records (D112).

## Evidence quality

Tags: `paper`, `source`, `probe-old`, `measured`, `public`, `excerpt`, `hypothesis` ([LEDGER](LEDGER.md#evidence-tags)).

**Joins.** Before rewrites, independent meaning reviews found 8 of 40 sampled rows wrong (R1), 7 of 40 (R3) and 20
of 40 (R4). R2 found 9 of 19 rows with any wrong check, including 7 of 19 with pass-through acceptance failures. R5 found
62.5–70% of sampled text rows still wrong after the first rewrite (X45). The validator now reports
`distinct_shapes` and `repeated_nulls`: a study filled from a template scores few shapes and many repeated null
outcomes. All 24 installed joins carry a null outcome on every unblocked row and have zero exactly repeated null
texts. `xtask joins` rejects a missing null or more than 10 repeated nulls (c93d956). It checks presence and exact
repeats only, so semantics still require review. Treat a join that passes the validator as well-formed, not true.

After the second rewrites, reviews still found 58 of 100 (R6), 6 of 30 (R7), 8 of 44 (R8a), 13 of 40 (R8b) and 6
of 30 (R9) sampled cells wrong. Only VectorCraft and DeckCraft passed, and MailCraft after its rewrite (RA). So
acceptance cells are drafts (X54). Reviewers' corrected cells are applied (K2), and FilmCraft gets a full
row-by-row pass (W6). On the same 20 rows, R10 found 7 wrong and R6 found 13, with 14 agreements and kappa 0.45.
Each rate is one reviewer's judgment of its own sample. Both marked the same five class-b rows (a passing check
that relies on a missing feature). Reviews now name the cheapest wrong plugin and use two blind reviewers on 10 rows
([joins/README.md](joins/README.md)). Product name, kind and source fixes are applied through the checked
[corrections overlay](../products/corrections.tsv).

**Converted rows.** Converted gating rows (X66–X69) are a second, stricter evidence tier. At commit 2d5ac0d
(13 December, committed 19:30 UTC) the 18 pixel confirmation files (`CV*-gates-confirm.md`) and 53 row review files
(`RB*-review.md`) in [work/](work/) held 87 verdict lines in 59 files: 13 accept and 74 reject. Reviews still
running will add more. Later, at 20:12 UTC, [CT1](work/CT1-convergence-tracker.md) counted 120 verdict lines in
86 files, with 19 accepts and a single matching accepting pair (SC038) at its snapshot; the first committed
snapshot that reproduces those counts is 07c98d0 (20:14 UTC, AR5). CT1 numbers the pixel
rounds by distinct hash, so its round 12 is this page's round 14.

At 22:25 UTC (commit 21622b3) the committed review files (162 `RB*-review.md` and 28 `CV*-gates-confirm.md`)
held 224 verdict lines: 59 accept and 165 reject. At f06a38b (23:15 UTC) the 214 RB and 32 CV review files hold
288 verdict lines, 89 accept and 199 reject, and 74 row and hash pairs have both an accept and a reject (counted
with `grep` over `^Verdict <row>: accept|reject <hash>` lines). All eight installed converted rows pass the
document validator: SC038, MN112, TG174, PR071, AC116, AE029, PC035 and SO121 ([Gate rows today](#gate-rows-today)). AE029 and PR071 carry
the strength-credit ambiguity AX4 found. No host delivery gate has passed. The validator accepts two correctness
reviews as well as one of each role (lines above); AR2 proposes requiring one of each. The split decisions below
show why a correctness review matters even when recomputation passes.

**Replay.** Evidence tied to a scratch probe is local. A source digest identifies a probe if its bytes are still
available; it cannot reconstruct them. Give quantitative credit only to checks replayable from the repository, with
the generator, ordered admission rules, all admitted values and the exact probe or an executable equivalent. Bind
the replay artifact's digest to the reviewed row. Keep the other figures provisional (AR2). RB96 shows the failure:
PDFCraft PD034 round 1's two checked seeds reproduced with the scratch generator, but the report gave only the
seeds and one example ([RB96](work/RB96-pd-review.md)). TG174 round 4 keeps its generator and all eight admitted
records in the repository, while its executable model and control logs live in scratch.

X70r counts 5, 5, 5, 3, 4 and 5 distinct findings in pixel rounds 9–14, including repeats of earlier mechanisms.
Round 15 added two positive-control failures and an untested Redo path. So row prose was not converging. Round 16
gave PR071 its first two CV accepts; both confirmations still rejected AE029, and round 17 gained both.
X68, proposed at 18:15 UTC and amended at 18:25, before rounds 15–17 added further evidence about the remaining
runner obligations, proposes moving the remaining checks to a gate runner, and X69 names its observables. RN1r then found
that 7 of those 8 observables rest on in-host hooks that do not exist at any pin. The RN2 recheck, corrected by
RN2r, found only 11 of the 27 runner closures hold even on paper (2 need new anchors, 14 are blocked). So the
runner is a design, not evidence.

Eight rows are installed as converted rows: SC038, MN112, TG174, AE029, PR071, AC116, PC035 and SolidCraft
SO121, the first installed row for an app added under owner steering 3. Paper drafts cover WC002 and DC063 (the
text pair), VC010, LC082 and FG062, and the first rows of six more apps: PDFCraft PD034, MailCraft MA119, GridCraft
GC102, DeckCraft DK001, NoteCraft NC095 and CadCraft CC125. At the 23:16 UTC checkpoint the latest round of each is
split, one accept and one reject (the text pair and MA119 splits settled after it, at 23:14 and 23:15 UTC). The
seven first-round new-app correctness reviews (RB150, RB162, RB164, RB95, RB97, RB89, RB101) each reported a
domain-specific finding by 22:33 UTC.

**Method checks on the method.** Two admission audits by different models (AX1, AX2) found ten admission clauses
conditioned on faults, which amended X70(7) bars, and draw-domain bands that exclude fault-exposing
neighbourhoods. AX3 and AX4 then tested whether those bands hide escapes: one claim was refuted, two turned on an
unstated credit domain. Recomputation reviews have twice rejected on their own replay errors (RB128 read a stale
scratch copy; RB155's generator drew 33 words per attempt instead of 23); both were caught because the lead or a
replacement reviewer replayed independently. Provider content filters stopped three benign runs (P10g, PX18,
RB166); each was restarted on another provider without loss of repository state.

At 2d5ac0d eleven row and hash pairs had both a rejection and an acceptance ([AR1](work/AR1-evidence-audit.md)).
They were two pixel pairs, three SC038 pairs, one each for AC116, PC035, MN112 and FG062 round 1, and both text
rows. Review scopes differed. Later splits include FigCraft FG062, VectorCraft VC010, LightCraft LC082, AniCraft
AC116, PhotoCraft PC035, TextureCraft TG174 round 3 and PDFCraft PD034 round 2. Check the ledger for the current
pair and hash. Every converted row is paper evidence. No converted row ran through an app, guest, writer, reader,
codec or gate runner.

## Add another host or another 100 products

This adds a planning study: a 100-row join of the app's products to SDK operations, its seams and its gating rows.
It does not adopt the app. Adoption adds an M1 row (retire, keep, first test), picks an adapter level (L0–L3,
[adapter §8](../adapter.md#8-levels-l0-to-l3)) and passes the [gates](#gates-in-order).

The steps are in [M1 §Repeat](work/M1-adoption.md#repeat-for-another-host-or-another-100-products) and
[joins/README.md](joins/README.md). A dry run on ArtCraft ([RC1](work/RC1-recipe-dryrun/report.md)) showed what they
leave out:

1. Register the study once: add `("<study>", "<CODE>")` to `STUDIES` in `tools/xtask/src/lib.rs` (the joins
   validator now derives host codes from it). Map a second study of an existing host to that host. Check every
   kinds.md §3.2 offer: add the host code to the applicable explicit lists, and audit universal ("All 22") lists
   separately, because they include every registered host code. Withheld and reserved entries stay unavailable.
   Until registration the validator reports `unknown study`.
2. Supply a nonempty report and 100 sequential workflow IDs in `docs/redesign/apps/<study>.{md,tsv}`.
   - Cover each ID once in the matching `docs/redesign/pair/{studio,documents}.md` plan table. A second study of an
     existing host maps to it in `joins.rs::host`. Rebuild, then `xtask plan docs/redesign` must pass.
   - Use `docs/system/products/additions.tsv` and `reserves.tsv` to reach 100 selected products with zero
     shortfall (`xtask products docs`). The join must then cover exactly the 100 IDs that `products docs --sample`
     selects (joins/README.md).
   - Registration alone fails. RW1 measured `products` exit 1 without the inventory files, `plan` exit 1 without a
     plan group, and a 50-row shortfall when only half the fixtures had eligible kinds.
   - The join must match the exact exported sample even on a scratch copy.
3. Run `xtask seams` with a root that holds checkouts under the exact repo names in `seams.tsv` (ArtCraft's live in
   `~/Projects/artCraft/work/main`).
4. The native control goes in the join's `comparison` column.
5. A withheld or unoffered extension is written `missing:`; a native product feature is not evidence of plugin
   support.
6. Review with two blind reviewers on the same 10 hashed rows (joins/README.md), and check that each reviewer's
   sample reproduces from its hash inputs (RG1's did not).
7. Converting a gating row follows X66: oracle, draw and receipts inline in the row. For each current row hash,
   cite a joint replay witness containing every fixed or drawn value and its order seed. Add a manifest in
   `gates/<study>.tsv` naming two accepting reviews of the current hash, each as `<file>=correctness` or
   `<file>=recomputation` with at least one correctness review, and run
   `xtask joins docs --gates <study>`. Then run `cargo nextest` in `tools/xtask`.
8. Before converting a caching row on a new app, apply the [X67 checklist](work/MX3-x67-checklist.md#the-checklist).
   Its first step is a trace. With a file:line at the app pin, list:
   - every route that can change each cached input;
   - every cache and its key;
   - the producer and pinned conversion of every compared plane;
   - every history and reopen path;
   - every field each written file carries.

   Items 2–11 restate X67 (1)–(18) without loss (MX3's claim). In a retrospective sample of 45 findings at mixed
   draft revisions (44 unique), MX3 marked 24 as covered by the checklist: 17 from the row alone and 7 only with a
   source read (20 of 45 if four borderline marks are excluded). The trace adds 8 more that depend on app code the
   row never named. These are paper marks by one reader. MX3r agreed on 14 of 15 sampled marks after seeing the
   original classifications, and confirmed the two-valued Undo gap. The other 13 findings (12 unique) fall into 11
   distinct new classes, so a checklist does not replace two blind row reviews.
