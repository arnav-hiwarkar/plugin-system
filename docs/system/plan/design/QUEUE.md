# Three-editor design queue

**Checkpoint 3b · 15 December 2026, 07:00 UTC · wave 3 running, 15 agents.** Integration branch `plugin-system` in
plugins-home. Inputs for wave 3 are home `919f5175d62d`; quality rules arrived at `66db6e5`. Heads unchanged and
clean: EffectCraft `212e73e0a0af`, FilmCraft `9a5b06ca4b9f`, PhotoCraft `f488dbacd4bb`, old kit `7c9c70be34e1`,
craft-libs `51a9d4eea55d`. Operating rules: [PARALLEL](PARALLEL.md) and [QUALITY](QUALITY.md). The owner's
15 December steering (more agents, both machines, three standing challenge roles, improvers and checkers, research
beyond the 100) was checked against the owner's own messages before it was applied.

One live row per ID. Only Fable writes this checkout, dispatches tasks and updates projectash. Workers write to a
private scratch path and return a summary. Fable checks each artifact, commits it by named path on `plugin-system`
and keeps a local ref `design/<stream>/<unit>` at the reviewed revision. Nothing is pushed.

## Live team · wave 3

Dispatched between 06:35 and 06:44 UTC. Count includes Fable. Upper bound 15.

| Task | Owner role | Model | Machine | Owns (exclusive output) | Independent check planned | Exit |
|---|---|---|---|---|---|---|
| F | Lead, integration, author experience, patch order | Fable 5.2 High | Mac | This queue, [D04](D04-contract.md), D09 author guide, Atlas, STATUS | Fresh Fable High reviewer (FR1) | Closure list in [README](README.md#what-permits-closure) |
| A5 | Lead, feasibility, research allocation | Astra 6.3 High | Mac | D21 output receipts and writer evidence, D11 freeze order, vote on D04 r2 and D10 as recorded | Independent skeptic on D21 | Types, competing design, one negative fixture per editor |
| H1 | EffectCraft host designer | Sol 6.2 High | Mac | D06 adapter, removals, patch order. Verdicts on A2-O1 and D13e-EC | Second-writer trace by another model | Each patch step names files and a failing check |
| H2 | FilmCraft host designer | Sol 6.2 High | Mac | D07 adapter from nothing, `FromTo`, speed ramps, D13e-FC, F-01, F-42, audio | Second-writer trace | Same, plus verdicts on ramps and decoded identity |
| H3 | PhotoCraft host designer | Opus 5.5 High | Mac | D08 adapter, smart filters, cached-surface provenance, jobs, 15 unread seam files | Second-writer trace | Same, plus verdict on A1-O3 |
| T1 | After Effects scout (was P1) | Opus 5.5 Medium | Mac | `targets/ae.tsv` and notes | Ten-row break attempt by a different scout | 100 distinct products, tiers, three workflows each |
| T2 | Premiere Pro scout | Opus 5.5 Medium | Archbox | `targets/pr.tsv` and notes | Same | Same |
| T3 | Photoshop scout | Opus 5.5 Medium | Archbox | `targets/ps.tsv` and notes | Same | Same |
| C1 | Runtime, permissions, lifecycle | Opus 5.5 High | Mac | D13b contract: runner, enforcement points, local install and consent | State-model walk (disable, deny, cancel, reopen) | One enforcement point and one failing case per permission family |
| C2 | GPU, memory, performance | Sol 6.2 High | Mac | D14 routes and memory schedule, D13f, independent reading of X3 | Performance and QA checker (PQ1) | Reproducible numbers, D13f schedule or unsupported profile, X3 verdict |
| C3 | UI, accessibility, SDK ergonomics | Opus 5.5 High | Mac | D15 contract, two complete author sources | Keyboard-only and rapid-edit walk | Seven interfaces each routed or gapped |
| J1 | Local model jobs (flexible slot) | Opus 5.5 High | Mac | D13c: inference host, weights, licences, job contract | Licence and fixture recheck | One fill traced from selection to reopened document |
| DM1 | Discovery manager | Opus 5.5 High | Archbox | D16: 28+ families, six deep briefs, ten deeper questions | Leads rank the briefs | No family credited without case IDs |
| CA1 | Independent capability auditor | Sol 6.2 High | Mac | D17: 18 behaviours walked through real hosts, limits register | Leads answer each rejected claim | 15 ranked limits, three claims to withdraw |
| GR1 | Gap resolution architect | Opus 5.5 High | Mac | D18: G1 two-layer and layered delivery, G2 format and codec plugins, G3 script and automation, G4 service-backed features | Fresh recheck per closure | Each gap closed on paper, open with an experiment, or blocked and preserved |

Scratch paths: Mac and Archbox `~/.cache/craft-design/w3/<task>/` and `~/.cache/craft-design/d02/`. Archbox
workers read every input by commit, never from that machine's older working tree.

**Accountable owners** ([QUALITY](QUALITY.md#put-people-on-outcomes)). Architecture: Fable and Astra. Product and
research: Astra, with T1 to T3 and DM1. SDK and developer experience: Fable, with C3. Runtime and permissions: C1,
answering to Astra. Native editors: H1, H2, H3, answering to Fable for patch order. UI and accessibility: C3.
Performance and graphics: C2, against [D10](D10-evidence.md). Testing and honest limits: CA1, then PQ1. Gap
closure: GR1. Integration and quality: Fable.

### Task IDs for resumption

All share the prefix `node:delegated-task:command%3Amcp%3A7cc3a425-44b6-49ff-b9ed-23136177ed58%3A`. Mac tasks
continue `delegate-task%3A<id>`, Archbox tasks `remote-delegate%3A<id>`.

| Task | ID |
|---|---|
| A5 | `a24b8844-8598-4f85-98e6-f9329f4c7878` (A4 `1167006a-534c-4a9b-8858-89795c7c6b82` delivered) |
| H1 | `c1aff395-a8ed-4566-968b-ab7be8be7abc` |
| H2 | `29e1e7a1-36e9-4cc2-b61f-b02193a206a4` |
| H3 | `9e16c403-979a-4755-95c2-99b59e15796f` |
| T1 | `40f887dd-2963-4de6-a198-c253dafbca6d` |
| T2 | `0eaa21b0-7688-44c9-bb1d-590f1885747e` (Archbox) |
| T3 | `57de23a1-1858-4a60-b9b4-bab90f738406` (Archbox) |
| C1 | `6a7a314d-2593-4af8-9195-de9e4f71ce8a` |
| C2 | `3c7ac35a-1a2b-46dd-aecb-31f3047dc970` |
| C3 | `731aed38-49a6-4dbf-ac91-815a30e91bb2` |
| J1 | `de6f43d9-4f7f-47b0-a297-6f9b74a52246` |
| DM1 | `ad3b59fc-5d6a-4b13-94ff-3aafecb29e73` (Archbox) |
| CA1 | `6d2a1c5b-2dc7-478b-b429-3ad896adfec6` |
| GR1 | `5b671401-78db-402c-89fa-ff509ac427a6` |

## Ready queue · fill each freed slot from the top

Rotation keeps the total at 10 to 15. An author is never their own checker. Order agreed with Astra in A4: the
D19 skeptic, then D13d split out of GR1 when its inventory arrives, then the D05 crosswalk, then D11. The owner's
standing improvers and checkers ([QUALITY](QUALITY.md)) interleave with those. Stop ranking a target once its
identity, workflow and evidence tier are adequate; spend that capacity on unsupported advanced workflows.

| Next | Role | Model | Question | Starts when |
|---|---|---|---|---|
| PS1 | Independent persistence and recovery skeptic | Opus 5.5 High | Attack [D19](D19-placement-record.md) against all three pinned formats: alternate readers, checkpoint cleanup, historical extraction, cross-document remapping (A4-O1, A4-O3). Astra's first pick | First slot |
| D20 | Fresh investigator: saved results with the guest gone | Sol 6.2 High | Smallest host-readable dependency description that lets the host decide whether a saved rendition still answers the request, a counterexample that defeats it, native consumers in three editors, cost (A4-O2). Dynamic fallback delivery stays blocked until this reports | Second slot |
| PI1 | Process improver | Opus 5.5 High | Waves 1 to 3: time from assignment to first useful result and to accepted decision, duplicated work, blocked time, review backlog, rework, stale evidence, machine use. One reversible change and how to tell if it helped | First slot |
| FR1 | Fresh architecture and simplification reviewer | Fable 5.2 High | Challenge the major cross-host decisions in [D03 merge r2](D03-merge.md) and [D04 r2](D04-contract.md) without the leads' reasoning | First slot |
| PQ1 | Independent performance and QA checker | Sol 6.2 High | Recompute [D10](D10-evidence.md) and D14: bytes, copies, synchronisation, tail assumptions, matched native controls, targets against evidence | C2 delivered |
| CA2 | Capability auditor, second pass | Opus 5.5 High | The 33 partial cases with no `missing:` operation (EffectCraft 9, FilmCraft 3, PhotoCraft 21, reproduced from the [joins](../joins/README.md)). Find the real limit or evidence gap in each. Keep the old grade until reviewed | First slot |
| DI1 | Design improver | Fable 5.2 High or Opus 5.5 High | One hard workflow, a simpler or faster competing route, concepts and copies counted, one case where it loses. Sol reconstructs the cost | CA1 or C3 delivered |
| LT1–LT3 | Long-tail researchers, one per source app | Opus 5.5 Medium | Real plugins outside the ranked 100 that expose a new requirement. No size cap. Aliases mapped, overlap with the sample kept explicit | Each scout delivered |
| RT1–RT3 | Ranked-list breakers | Opus 5.5 Medium | Ten rows per list: break identity, host edition and tier | Each scout delivered |
| X5a–c | D05 crosswalk, three batches | Opus 5.5 High and Medium | Each of the 300 cases and each new target: route or gap, owner, phase, deciding experiment, falsifiable check | Host chapters delivered |
| R-H1–3 | Second-writer traces | A model other than the author's | Trace a writer or path the host chapter's proposed test misses | Each host chapter delivered |
| PH1 | D11 phase and dependency graph | Opus 5.5 High | Freeze order, shared dependencies that block otherwise independent patches, rollback | Host and contract chapters delivered |
| SU1 | Path to the other Craft apps | Sol 6.2 High | Which shared boundary breaks first in VectorCraft, AniCraft, SoundCraft and DesignCraft | PH1 started |
| GD1 | Unseen-plugin walk | Opus 5.5 High | An unfamiliar author builds an unseen workflow in all three hosts using only the D09 guide | D09 drafted |
| GR2, DM2 | Next gap and discovery passes | Rotate models | Fed by CA1, DM1 and each chapter's requested investigations | Previous pass delivered |

## Limits and next actions

Honest state on 15 December 2026: **nothing in this design has run in an installed host. The best grade any
capability holds is "expressible on paper".** Each limit keeps its original claim until evidence and an
independent review change it. Cause classes: SDK operation, host change, policy, hardware, licensing, external
dependency, missing information.

| ID | Limit today | Artist-visible effect | Cause | Owner | Next action |
|---|---|---|---|---|---|
| L-01 | FilmCraft `source_time_at` ignores time-remap keyframes (`crates/project/src/track.rs:193`) | A temporal effect on a speed-ramped clip reads the wrong neighbours | Host change | H2 | Smallest and general native change, verdict in D07 |
| L-02 | A requested timestamp does not prove which picture was decoded (A2-O2) | Wrong frame under variable frame rate, proxy swap or direct export, with no error | Host change | H1, H2 | D13e trace and one wrong-picture rejection per editor |
| L-03 | EffectCraft collapses source and masked stages on off-time peer reads (A2-O1) | A two-input effect sees the wrong version of the other layer | Host change | H1 | Trace `layer_input` and `layer_at`, verdict |
| L-04 | No compiled guest code on signed macOS builds as packaged today (F1-O2) | Custom kernels run about ten times slower, or not at all | External dependency, owner policy on signing | C1 | Runner contract; experiment D13b needs its own authorisation |
| L-05 | Five-frame 3 × 3 at UHD is 373,248,000 device visits against a cap of 268,435,456 | An advanced temporal filter is refused at UHD | Policy (budget), SDK operation | C2 | D13f: a legal schedule or a precise unsupported profile |
| L-06 | A whole-frame 32F custom kernel at UHD needs 1,392 to 1,519 MiB of named planes | Refused by default | Hardware, policy | C2 | Memory schedule, tiling or host-service route |
| L-07 | A result that depends on two layers cannot be delivered as separate layers (A1-O1) | Layered export refuses or bakes | Host change | GR1 | Native pair occurrence design, D13d |
| L-08 | Service-backed generation and other online features (PC097, PC098) | Not available | Policy: no guest network | GR1, J1 | Stays blocked. State what a future policy decision would have to cover |
| L-09 | Local generative fill has no chosen inference host, weights route or checked licences | No generative fill yet | External dependency, licensing | J1 | D13c and the smallest proving experiment |
| L-10 | No proven kind for third-party format and codec plugins | No importer or exporter plugins | SDK operation, licensing | GR1 | G2 |
| L-11 | Session context depth for script and automation plugins is unproven | Large script family not hostable | SDK operation, host change | GR1 | G3: first twenty document operations per editor |
| L-12 | Both shipping hosts pass through unchanged pixels when a plugin fails | A missing or failed effect looks like a finished frame | Host change | H1, H3 | State per occurrence × generation × route; export blocks |
| L-13 | PhotoCraft composes from a cached smart surface whose key has no package or grant generation | A revoked or changed filter can still show | Host change | H3 | Provenance through surfaces, stages, prefixes and textures |
| L-14 | 33 of 140 partial cases name no missing operation | Coverage looks better than the evidence | Missing information | CA2 | Audit each, starting with PC002, PR014, AE037 |
| L-15 | The consumer census is a positive list (A3-O1) | An unlisted path can show or write a stale result | Missing information | H1, H2, H3 | Complete per editor with a stale-result fixture each |
| L-16 | No ranked target list exists yet, and no public install counts were found | "Top 100" may be a prioritised shortlist | Missing information | T1, T2, T3 | Lists with slots lacking evidence counted |

CA1's register will replace or extend this table with ranked L-numbers.

## Open objections

Only the lead who raised an objection can withdraw it. Details are in the [merge record](D03-merge.md#open-objections-after-r2)
and [D04](D04-contract.md#6-open-objections).

A1-O1 layered delivery of a two-layer result. A1-O2 named neighbourhood basis. A1-O3 private choice custody.
A2-O1 peer stage fidelity. A2-O2 actual decoded identity. A3-O1 inputs fixed before declared needs and incomplete
consumer identity. A3-O2 memory subtotals. A3-O3 one comparison cannot settle runtime placement. A4-O1 recovery completeness: an older reader must not
rewrite or prune any new-format carrier. A4-O2 dynamic rendition validity: the host must establish the full
dependency fingerprint without the missing guest, or the final route refuses. A4-O3 transferable ownership:
copying a historical cut remaps every placement, endpoint, key and peer with no accidental rebinding. F1-O2 runtime
placement on macOS (owner decision). X3 (delete `Op::LayerAtlas`) is agreed by both leads and waits for C2's
independent reading. No candidate is frozen.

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

| Task | Voice | Output |
|---|---|---|
| F1, A1 | Fable, Astra | Independent positions: [Fable](D03-fable.md), [Astra](D03-astra.md) |
| S1, F2 | Sol, Fable | [Source map](D01-source-map.md) for the three editors. Astra's A3 corrected three generalisations; see [D04 section 2](D04-contract.md#2-every-consumer-of-pixels-per-editor) |
| F3, A2 | Fable, Astra | [Merge record r2](D03-merge.md) with both votes. [D13a temporal resolver](D13a-temporal.md) |
| A4 | Astra | Allocation vote (accept wave 3, revised wave 4 order), objection protocol, [D19 placement record and version boundaries](D19-placement-record.md) |
| F4, A3 | Fable, Astra | [D04 r2](D04-contract.md). [D10 performance and evidence standard](D10-evidence.md) with the D13b experiment plan |

## Work rows

| ID | Work and independent question | Required output | State |
|---|---|---|---|
| D01 | Where does a user's output actually come from? | Current source map, disputed assumptions, per-app replacement inventory | Active · census continues in H1, H2, H3 |
| D02 | What do professionals actually use, and what class did the census overlook? | Three ranked lists, a long tail beyond them, provenance, exclusions, coverage delta | Active · T1, T2, T3 running; LT and RT queued |
| D03 | Which abstraction can be removed? | Two API sketches and a merged contract | Agreed r2, awaiting independent review (FR1) |
| D04 | Life cycle, capabilities, memory, execution, failure and recovery | Versioned contracts, state diagrams, budget equations, denial tests | Active · [r2](D04-contract.md); C1, C2, C3 own the three contracts |
| D05 | Map every case and target to app changes | Crosswalk by ID with route or gap, phase, refusal | Open · X5 and CA2 queued |
| D06 | EffectCraft design | Symbols, patch graph, fixtures, exit gates | Active · H1 |
| D07 | FilmCraft design | The same, including direct writers, transitions, temporal evidence | Active · H2 |
| D08 | PhotoCraft design | The same, with editable and flattened results, offline fill, withheld services | Active · H3 |
| D09 | Can an unfamiliar developer solve a withheld workflow? | Minimal complete examples, diagnostics, tooling, version compatibility | Active · Fable drafting; GD1 queued |
| D10 | Performance and evidence requirements | Per-route controls, thresholds, contrary results, pending experiments | [Astra's proposal recorded](D10-evidence.md) · PQ1 queued |
| D11 | Releasable increments and dependency-ordered patches | Sequencing, upgrade and rollback plan, owner choices | Open · PH1 queued |
| D12 | Reconstruct, audit and reconcile everything | Two lead dispositions, independent reviews, diagrams, readouts, residuals | Open |
| D13a | Temporal and occurrence resolver | Types, native symbols, edge rules, fixtures | [Delivered as a design](D13a-temporal.md) · independent review owed |
| D13b | Runtime placement on macOS, permissions, lifecycle | Options, deciding measurement, owner sheet | Active · C1; [experiment plan](D10-evidence.md#d13b--signed-hardened-macos-experiment) |
| D13c | A real local generation pipeline | Pipeline, licences, memory, cancel points, unavailable list | Active · J1 |
| D13d | Can a two-input result survive a layered export? | Refusal or bake rule per format, or a native pair design | Active · GR1 G1 |
| D13e | Can EffectCraft and FilmCraft prove the exact picture supplied? | One traced source per editor, one wrong-picture rejection, costs | Active · inside H1 and H2 |
| D13f | Does a non-separable five-frame filter fit the device budget at UHD? | A legal schedule and fixture, or an unsupported profile | Active · inside C2 |
| D14–D18 | New chapters from wave 3 | GPU and memory, UI and ergonomics, discovery, capability audit, gap resolutions | Active · C2, C3, DM1, CA1, GR1 |
| D19 | Durable placement record and version boundaries | Types, native carriers, upgrade, recovery, transfer, fixtures, freeze gate | [Astra's draft](D19-placement-record.md) · PS1 queued |
| D20 | Can the host tell that a saved result still answers the request when the guest is gone? | Dependency description, counterexample, cost | Open · queued. Astra calls this the hardest unanswered question |
| D21 | Output receipts and writer evidence | One receipt definition across the three editors' writers | Active · A5 |

Dependencies constrain closure. At the end of each pass ask which newly discovered requirement would change a
contract. Give it a fresh ID, parent and stopping criterion. A new required primitive reopens the affected
contract and its dependent reviews.

## Factory timeline

Kept for the process improver. Times are UTC on 15 December 2026, read from the machine clock or from message stamps.

| Time | Event |
|---|---|
| 06:14 | Run starts at home `94b0c679562d`. Wave 1: A1 (Astra), S1 (Sol), Fable |
| not recorded | A1 and S1 delivered. Wave 2: A2 (Astra), P1 now T1 (Opus Medium). A2 delivered. A3 dispatched |
| 06:31 | Owner lifts the three-agent ceiling (relayed to this run a few minutes later) |
| 06:35–06:44 | A3 delivered. Wave 3 dispatched: 13 new tasks, 3 of them on Archbox |
| 06:45 | Checkpoint 3 |
| ~06:55 | A4 delivered (about 15 minutes after dispatch). A5 dispatched to keep the co-lead active |

Delivery times for waves 1 and 2 were not written down when they happened. From wave 3 on, each delivery is logged
here with its time.

Known waste so far: one factual error in Fable's r1 (entitlement files) caught by Astra's read, costing one
correction commit; T1 has run through two waves with no intermediate return.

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
5. Runtime placement on macOS (L-04): a separately signed runner, an entitlement in each editor, or the
   interpreter. Both leads recommend the runner. It needs a measurement on signed builds, which is its own
   authorisation.
6. The no-network policy keeps service-backed features blocked (L-08). The design records what a later policy
   decision would have to specify. It proposes no exception.
