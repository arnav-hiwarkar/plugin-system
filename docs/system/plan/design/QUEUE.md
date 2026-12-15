# Three-editor design queue

**Checkpoint 5 · 15 December 2026 · last verified 07:20 UTC · rolling hand-offs · 20 agents running: 10 on the
Mac, 10 on Archbox; the Mac is being refilled to 13.** Integration branch `plugin-system` in plugins-home; frozen input for current briefs is home `946c1c9`
(local ref `design/three-editor/parallel-946c1c9` on both machines). Heads unchanged and clean: EffectCraft
`212e73e0a0af`, FilmCraft `9a5b06ca4b9f`, PhotoCraft `f488dbacd4bb`, kit snapshot `7c9c70be34e1` (a clean 40-file
tree), craft-libs `51a9d4eea55d`. The old kit and its known defects are at kit commit `68bd8c3e27f5`. Operating
rules: [PARALLEL](PARALLEL.md) and [QUALITY](QUALITY.md). Known limits: [LIMITS](LIMITS.md).

**Honest state.** Nothing has run in an installed host. **0 chapters are accepted.** 27 drafts and reviews are
committed. Ten independent checks have returned; every one says "revise" for most of what it read. "Delivered"
means a draft was checked for form and sampled citations and committed. "Accepted" needs an independent review and
both leads' votes on the same revision.

**Team size (owner, 07:04 UTC, checked against the owner's own message).** About 10 agents on Archbox in addition
to 10 to 15 on the Mac, counted per machine, more Fable and Opus High, Astra an equal lead, Sol on independent
checks, Opus Medium for bounded tasks only. Work runs to at least 16 December 00:57 UTC. A supervisor in the
starting thread reviews every 30 minutes and reports to the owner every hour. Planning gates for integrated
outputs: 09:00, 11:00, 13:00, 15:00, 17:00, 19:00, 21:00 UTC. From 22:00 UTC the seats turn to one whole-design
challenge and the resumable hand-off.

Only Fable writes this checkout, dispatches tasks and updates projectash. Workers write to a private scratch path
and return a summary. Fable checks each artifact, commits it by named path and keeps a local ref
`design/<stream>/<unit>` at the reviewed revision. Nothing is pushed. No app code, builds or publication.

## Atlas

[Atlas.figcraft](Atlas.figcraft) has seven frames. Changed at checkpoint 5: **03 Design team** (two machines,
separate counts), **06 Where guest code runs** (the tenfold figure and the "unaffected" claim removed), and new
**07 First reviews** (what ten independent checks found). Unchanged, byte-identical exports: 01 System,
02 Workflows, 04 Request life cycle, 05 Where pixels leave. Frames 04 and 05 still carry the page mark "/ 06".

## How work moves now

1. **Rolling, not waves.** A freed seat is refilled at once from the ready list. Reviews go before new drafts.
2. **Checked input block** (from the [factory review](P01-factory-review.md), adopted 07:05 UTC). Every brief
   starts with commits, paths and the contract revision in force, each checked by command at dispatch time.
3. **A reviewer is named before a draft is dispatched.** The reviewer is a different model or a fresh context.
4. **Contract in force:** [D04 r2](D04-contract.md). D08, D13b, D13c, D14 and D15 were written against r1 and owe
   a delta check before acceptance; each review brief asks for it.
5. **Slow tasks** report interim evidence or a blocker at a 30-minute checkpoint. Sound work is not cancelled for
   its age.

## Live seats

Times are UTC on 15 December, from the machine clock at dispatch. Every brief since 07:05 starts with a checked
input block. Archbox agents cannot open web pages, so they hold source reviews and traces.

### Mac · 10 at 07:20 (9 delegates and the integrator), refilling to 13

| ID | Owner | Owns | Exit | Reviewer | Depends on | Sent |
|---|---|---|---|---|---|---|
| F | Fable 5.2 High, lead and integrator | This queue, LIMITS, D04 r3, D09 author guide, Atlas, STATUS | Closure list in [README](README.md#what-permits-closure) | Final whole-design challenge | All | 06:14 |
| A6 | Astra 6.3 High, equal lead | D25 cross-contract decisions: answers to R19 with D19 r2 amendment text, answers to R10 with D10 r2, ten votes, an owner and recovery question for each of the 23 shallow or missing families, next portfolio | Every finding has a disposition; amendment text exact enough to apply | Fable votes; D27 and R22 test two of its choices | R19, R10, R03, D22, D18, R08 | 07:06 |
| D24 | Opus 5.5 High | One time map for pictures, sound, handles and transitions (L-008, L-009) | Three inventories, three worked disagreements, six fixtures with numbers | RT13a's reviewer, then Astra | D07, D13a, D22 | 07:06 |
| D27 | Fresh Fable 5.2 High | Where parameter values live: native lanes or the placement record. The storage choice both leads call irreversible | A cited census cell per type and editor, twelve events walked for both designs, verdict with amendment text | Sol skeptic, ready | D19, R19, R03, D22 | 07:07 |
| D28 | Fresh Fable 5.2 High | The authoring ladder (recipe, node, reducer, optional plan) against all 300 cases | Every case classified with its forcing feature, three effects written twice, verdict | Astra, then an unseen-plugin walk | R03, D04 r2, cases | 07:11 |
| D08r2 | Opus 5.5 High | D08 revision 2 against contract r2 and R08 | Zero known citation mismatches, complete writer table, a response per R08 finding | Sol recheck, ready | R08, R19, D05a | 07:11 |
| PH1 | Opus 5.5 High | D11 release plan: one patch graph, phases, three orderings, experiments, upgrade and rollback | Every host patch in the graph; each phase with entry evidence, exit test, rollback | Fable High, ready | D06 to D08, freeze order, R03, R19, R10 | 07:11 |
| D29 | Opus 5.5 High | Learned models: what the inference contract can host against what products need | 25 models with primary pages, operator table, ranked contract additions | RL-style licence check, ready | D13c, D05a | 07:11 |
| T1b | Opus 5.5 Medium | After Effects second pass: ranked 100 with at most 40 per source, plus long tail | Checks in [targets](targets/README.md) | RT1 breaker, ready | pass 1 | 06:46–06:58 |
| T3b | Opus 5.5 Medium | Photoshop second pass, same | Same | RT3 breaker, ready | pass 1 | 06:46–06:58 |

Open Mac seats are filled from the ready list below as this checkpoint is committed.

### Archbox · 10

Observed before the last four were sent (07:10 UTC): 4,875 MiB available of 7,784, swap 2,942 of 3,891 MiB in
use, about 200 to 270 MiB per agent process. Checked again at each checkpoint; if available memory falls under
1,500 MiB the newest tasks are held and re-queued here.

| ID | Owner | Owns | Exit | Depends on | Sent |
|---|---|---|---|---|---|
| RH2 | Opus 5.5 High | R07 second-writer and wrong-picture trace of [D07](D07-filmcraft.md), the encoder hand-off, the 387-path inventory by exact blob comparison | 45 citations, two writers, three verdicts with numbers | D07, D21 | 07:09 |
| RC1 | Sol 6.2 High | R13b state-model walk of [D13b](D13b-runtime-permissions.md) and the three gate defects (L-025) | Transition table with no empty enforcement cell, eleven sequences | D13b, R10 | 07:09 |
| RU1 | Opus 5.5 High | R15 keyboard-only and rapid-edit walk of [D15](D15-ui-session.md); verdict on C3-O1 | Seven interfaces walked, four rapid-edit cases for three designs | D15, R03 | 07:09 |
| RT13a | Sol 6.2 High | R13a review of the temporal resolver [D13a](D13a-temporal.md); five bases against three | Fourteen attack cases with numbers, identity traced in two editors | D13a, R03 | 07:09 |
| R22 | Sol 6.2 High | Skeptic on [D22](D22-derived-data.md): relink, survival in three formats, schemas, trim rule | Nine events per editor, two schemas field by field | D22, R19 | 07:09 |
| R18 | Opus 5.5 High | Recheck of [D18](D18-gap-resolutions.md): thirteen break attempts on recomposition, the registration table, twenty operations | A verdict per gap and per objection | D18 | 07:09 |
| PX1 | Opus 5.5 High | D30 PhotoCraft document surface: stored, readable, writable (from D05a) | Join with no empty cell, twenty cases walked, fifteen ranked additions | D05a, sdk | 07:12 |
| PS2 | Opus 5.5 High | R19b second, independent reading of autosave deletion, renumbering, duplicate; id spaces; four fixes | Three defects confirmed or corrected with code | R19, D19 | 07:12 |
| RD20 | Opus 5.5 High | R20 can the host capture every value a guest observes ([D20](D20-saved-results.md))? | 25 channels, a counterexample per missed channel, a ten-line rule | D20, kit | 07:12 |
| ST1 | Sol 6.2 High | S01 seven source traces: generated media, media-read gate, PhotoCraft clipboard, FilmCraft gate seam, gesture undo, shared-library pins, scheduling lanes | An answer, evidence and consequence per trace | pins | 07:12 |

Scratch paths: `~/.cache/craft-design/w4/<task>/` and `~/.cache/craft-design/d02b/` on the machine that runs the
task. Archbox reads design docs by commit `946c1c9` and private drafts from a copied folder; results are fetched by
a private copy.

**Accountable owners** ([QUALITY](QUALITY.md#put-people-on-outcomes)). Architecture: Fable and Astra, with D27
and D28. Product and research: Astra, with the three scouts, D29 and the family table in D25. SDK and developer
experience: Fable, with D28 and RU1. UX and accessibility: RU1. Runtime and permissions: RC1, WB1. Performance:
the R10 author's findings, answered by Astra. Testing and evidence: Astra (D10, D21), with RD20. App domains: RH1
(EffectCraft), RH2 and D24 (FilmCraft), D08r2 and PX1 (PhotoCraft). Persistence: PS2 and D27. Release planning:
PH1. Integration: Fable. Factory: the process reviewer of each gate.

### Task IDs for resumption

Prefix `node:delegated-task:command%3Amcp%3A7cc3a425-44b6-49ff-b9ed-23136177ed58%3A`, then `delegate-task%3A` (Mac) or `remote-delegate%3A` (Archbox) and:

| ID | Suffix | ID | Suffix |
|---|---|---|---|
| A6 | `ee81dc55-a392-465c-a0ed-cdb2063334ff` | RH2 | `15a3f82a-f924-4a83-bdfb-bb89f149a19f` |
| D24 | `75fdb030-b3c9-4ba7-84bd-73f8c10bb702` | RC1 | `82dba12d-c1b4-4abb-9bb9-1d0437272960` |
| D27 | `434c2525-3bd3-409f-8c83-9b967ffa2bf4` | RU1 | `7b208fea-532c-4f7b-99e7-06c31185ab89` |
| D28 | `2d7e1dd9-9425-436f-9c43-d9a9ff771ec8` | RT13a | `688a4b71-c634-4123-bd55-4f8baaaa3517` |
| WB1 | `07fc30f7-cd81-4d48-85bc-3f87f5ca15b5` | R22 | `575a9fd3-c1d5-4acc-9bc1-605e23cbe161` |
| D08r2 | `495c04f8-15f6-4abd-8b12-9f4944bdce0c` | R18 | `4655a895-8841-4e12-9dfc-908f5ebd0858` |
| PH1 | `0941fab8-47cb-4c81-9184-f83c657edb81` | PX1 | `b843f26c-d274-4a1e-b2b4-d4f9df817d44` |
| D29 | `290fbe8b-bae8-41fc-aba9-2424e61f7945` | PS2 | `b30b83fa-0df3-4799-a791-228bd77f174c` |
| RH1 | `f8992e91-f0b6-4867-8ac3-434db60a66e5` | RD20 | `97a4a8a8-82f4-4eb6-afcd-2fddab3eb7d4` |
| T1b | `10051e71-d3d9-4db0-ac12-99f28dc0fa74` | ST1 | `aec81371-94a8-4f22-8857-ae211aeda035` |
| T3b | `91fe9611-a82f-4c7e-b43b-d2c25f96c3ce` | | |

## Review backlog · delivered against accepted

A chapter is accepted only after its review and both leads' votes. Reviews are dispatched before new drafts.

| Chapter | Author | Delivered | Review | Result | Next | Accepted |
|---|---|---|---|---|---|---|
| [D03 merge r2](D03-merge.md) | F3, A2 | wave 2 | [R03](R03-simplification.md) 07:04 | Revise: nine of ten | Leads answer (A6, D04 r3); D27, D28 test the two largest changes | No |
| [D04 r2](D04-contract.md) | F4, A3 | 06:45 | [R03](R03-simplification.md), [R10](R10-performance-check.md) | Revise §1 to §4 | r3 by Fable after A6, D27, D28 | No |
| [D06 EffectCraft](D06-effectcraft.md) | H1 | 06:46–06:54 | [R06](R06-d06-review.md) 07:16 | Revise seven of nine sections; seven unlisted paths; cutover unsafe as written | **Ready: D06 revision 2** | No |
| [D07 FilmCraft](D07-filmcraft.md) | H2 | 06:46–06:54 | RH2 running | — | — | No |
| [D08 PhotoCraft](D08-photocraft.md) | H3 | 06:46–06:54 | [R08](R08-d08-review.md) 07:04 | Revise all; §9 blocked | D08r2 running; WB1 running | No |
| [D10 evidence](D10-evidence.md) | A3 | 06:45 | [R10](R10-performance-check.md) 07:01 | Revise | Astra answers in A6 | No |
| [D13a temporal](D13a-temporal.md) | A2 | wave 2 | RT13a running | — | — | No |
| [D13b runtime, permissions](D13b-runtime-permissions.md) | C1 | 06:46–06:54 | [R10](R10-performance-check.md) (numbers); RC1 running | Four numbers do not hold | r2 after RC1 | No |
| [D13c model jobs](D13c-model-jobs.md) | J1 | 06:46–06:54 | [R13c](R13c-licences.md) 07:13 | Four licence or size claims contradicted | r2 after D29 | No |
| [D14 GPU and memory](D14-gpu-memory.md) | C2 | 06:46–06:54 | [R10](R10-performance-check.md) | Revise: the five-frame fit depends on a counting rule | Ruling in A6, then owner | No |
| [D15 UI and session](D15-ui-session.md) | C3 | 06:46–06:54 | RU1 running | — | — | No |
| [D16 discovery](D16-discovery.md) | DM1 | 06:46–06:54 | A6 assigns the 23 families | — | — | No |
| [D17 capability audit](D17-capability-audit.md) | CA1 | 06:46–06:54 | Leads answer: [LIMITS](LIMITS.md#claims-withdrawn) | Fable accepts three withdrawals | Astra in A6 | No |
| [D05a partial audit](D05a-partial-audit.md) | CA2 | 07:10 | **Ready: Sol sample of ten** | — | — | No |
| [D18 gap resolutions](D18-gap-resolutions.md) | GR1 | 07:02 | R18 running; [R13c](R13c-licences.md) | Two codec statements contradicted | — | No |
| [D19 placement record](D19-placement-record.md) | A4 | 06:55 | [R19](R19-d19-review.md) 07:01 | Revise six of seven; §4 blocks any durable write | A6 answers; PS2 and D27 running | No |
| [D20 saved results](D20-saved-results.md) | D20 | 06:55 | [D23](D23-lease-evidence.md) (delivery); RD20 running | All three editors must withhold delivery today | — | No |
| [D21 receipts](D21-receipts.md) | A5 | 06:55 | [D23](D23-lease-evidence.md) 07:08 | Split by route | Astra answers; RH2 running | No |
| [D22 derived data](D22-derived-data.md) | D22 | 06:59 | R22 running | — | Astra votes in A6 | No |
| [D26 web build](D26-web-runtime.md) | WB1 | 07:14 | **Ready: primary-page check of its browser facts** | — | Owner decision 7 | No |
| [D23 lease evidence](D23-lease-evidence.md) | D23 | 07:08 | **Ready: fault-injection design check** | — | — | No |
| [P01 factory review](P01-factory-review.md) | PI1 | 07:00 | PI2 at the 09:00 gate | Change adopted 07:05 | — | — |
| [targets pass 1](targets/README.md) | T1–T3 | 06:46–06:54 | Integrator | Failed its checks | Second pass | No |
| [targets pass 2, Premiere Pro](targets/pass2/pr-notes.md) | T2b | 07:10 | **Ready: RT2 breaker** | 37 of 100 slots still lack evidence | — | No |

Open reviews with no reviewer running: D05a, D23, Premiere list. They take the next seats.

## Ready list · next seat takes the top row

| Order | ID | Work | Model and machine | Exit |
|---|---|---|---|---|
| 0 | D06r2 | EffectCraft chapter revised against R06 and contract r2: seven missing paths, a tighter P8, a safe cutover | Opus High, Mac | A response per R06 finding |
| 1 | RT2 | Breaker for the Premiere second pass: the cap applied in alphabetical order, Neat Video's tier, CINEPUNCH against PR023, AutoPod, Magic Bullet Looks | Sol High, Mac | Ten rows attacked on identity, host and tier |
| 2 | R05a | Sample of ten from the partial audit, and the 21 PhotoCraft evidence cells that cite an older commit, rechecked at the pin | Sol High, Mac or Archbox | Each row confirmed or corrected |
| 3 | R23 | Design check of the lease fault-injection fixture for FilmCraft H.264 | Opus High | The fixture rejects stale same-index planes and passes the valid control, on paper |
| 4 | R27, R26, R08b | Skeptics for D27, D26 and D08 r2 when each lands | Sol High | Cheapest wrong implementation per claim |
| 5 | B2–B6 | Discovery briefs: colour encoding on ports, placements on a source, analysis of final output, channel sets and deep samples, templates across editors. Re-scoped by A6's family table | Opus High | Each: a route or a gap with cause, owner and deciding test |
| 6 | LT-PR | The 23 new requirements from the Premiere long tail (growing files, IMF packages, insert-patching a master, live sync, deck control) mapped to routes or limits | Opus High | Each requirement has a route or a LIMITS row |
| 7 | X5 | D05 crosswalk of all 300 cases and the ranked targets to routes or gaps, by editor, after D28's classification | Opus Medium × 3, Archbox | Every case id has a route or a LIMITS row |
| 8 | DI1 | Architecture improver after A6, D27, D28: one simplification with its cost | Fable High | Checked against R03 |
| 9 | GD1 | Unseen-plugin walk through three adapters using only the author guide (after D09) | Fresh Fable High | The closure walk in the README |
| 10 | SU1 | Path to the other Craft apps | Opus Medium | Adapter obligations per app class |
| 11 | PI2 | Process reviewer for the 09:00 gate: did the checked input block work? | Sol High | Counts against the factory review's success and failure lines |
| 12 | AT1 | Atlas frame specifications (time map, saved-result reuse, writer hand-off, storage choice, phase graph) as text for the integrator to draw | Opus Medium | One specification per frame, every label sourced |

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
| 07:20 | Checkpoint 5: D18, D22, D23, D26, D05a, R03, R06, R08, R10, R19, R13c, the Premiere second pass and three Atlas boards committed |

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
