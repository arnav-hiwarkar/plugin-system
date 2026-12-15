# Three-editor design queue

**Checkpoint 2 · 15 December · wave 2 running.** Home `401a5f9` and later. Heads unchanged: EffectCraft `212e73e0a0af`, FilmCraft `9a5b06ca4b9f`, PhotoCraft `f488dbacd4bb`, kit `7c9c70be34e1`, craft-libs `51a9d4eea55d`, all clean. One live row per ID. Only the lead updates projectash.

| Task | Voice | Row | State | Output |
|---|---|---|---|---|
| A1 | Astra 6.3 High | D03 | delivered | [Astra's position](D03-astra.md). Objections A1-O1, A1-O2, A1-O3 open |
| S1 | Sol 6.2 High | D01 | delivered | FilmCraft section of the [source map](D01-source-map.md) |
| F1 | Fable | D03 | delivered | [Fable's position](D03-fable.md) |
| F2 | Fable | D01 | delivered in part | EffectCraft and PhotoCraft sections of the [source map](D01-source-map.md). Fifteen PhotoCraft seam files unread |
| F3 | Fable | D03 | delivered | [Merge record r1](D03-merge.md): M1 to M5 agreed pending vote, X1 to X3 differ, F1-O1 to F1-O3 raised |
| F4 | Fable | D04 | draft r1 | [Request life cycle](D04-contract.md), Atlas frames 04 to 06 |
| A2 | Astra 6.3 High | D03, D13a | running | Dispositions on the eleven merge items at `f9e15667ebd7`, the temporal and occurrence resolver, one commissioned question |
| P1 | Opus 5.5 Medium | D02 | running | After Effects ranked targets. Writes `~/.cache/craft-design/d02/ae.tsv` and `ae-notes.md` for Fable to check and copy in |

**Specialist slot, in order.** After P1: S2 Sol High, EffectCraft adapter and removal table (D06). Then O1 Opus High, PhotoCraft adapter and a real local generation pipeline (D08, D13c). Then P2 and P3, Premiere Pro and Photoshop targets. Then S3 FilmCraft adapter (D07), the D05 crosswalk in three batches, and independent reviews of frozen candidates. Large tables and chapter drafts are written by workers to `~/.cache/craft-design/` and copied in by Fable after checking, so Fable stays the only checkout writer.

**Open objections.** A1-O1 layered delivery of a two-layer result. A1-O2 named neighbourhood basis. A1-O3 private choice custody. F1-O1 layout axis. F1-O2 runtime placement on macOS (owner decision). F1-O3 quiet failure. No candidate is frozen yet.

| ID | Work and independent question | Depends on | Required output | State |
|---|---|---|---|---|
| D01 | Recheck clean heads, changed code paths and archived lessons. Where does a user's output actually come from? | – | Current source map, disputed assumptions, per-app replacement inventory | Active · three editors mapped, fifteen PhotoCraft seam files unread |
| D02 | Reconcile the sample, actual plugin shortlist and missing workflow families. What important class did the previous census overlook? | – | Three ranked lists, data provenance, exclusions, reserves, coverage delta | Active · [method](targets/README.md), P1 running |
| D03 | Independently propose SDK and adapter boundaries from both directions. Which abstraction can be removed? | – | Two concrete API sketches, trade-offs, falsifying examples and a merged contract | Active · F1, A1 and merge r1 delivered, A2 running |
| D04 | Define lifecycle, ABI, capabilities, UI, memory, execution, failure and recovery across the chosen boundary | D01, D03 | Versioned contracts, state and ownership diagrams, budget equations and denial tests | Active · [draft r1](D04-contract.md) |
| D05 | Map each of the 300 workflows, new shortlist items and hard additions to required app changes | D01, D02, D03 | Gap crosswalk by ID with operations, scopes, UI, compute, persistence, output, phase and refusal | Open |
| D06 | Design EC compositor, time, tools, script replacement, scene reads, writer and recovery | D01, D03 | Current symbols, patch graph, native fixtures and exit gates through advanced EC | Open |
| D07 | Design FC timeline, playback, media, audio, export and recovery | D01, D03 | Equivalent FC handoff including direct writers, transitions and temporal evidence | Open |
| D08 | Design PC layers, smart filters, gestures, selection, color, models and recovery | D01, D03 | Equivalent PC handoff with editable and flattened results, offline fill and withheld services | Open |
| D09 | Trace author experience and portable composition. Can an unfamiliar developer solve a withheld workflow? | D04, D06–08 | Minimal complete examples, diagnostics, tooling, version compatibility, fourth-host counterexample | Open |
| D10 | Settle performance and evidence requirements, reopen narrow prior disputes | D04, D06–08 | Per-route controls, acceptance domains, proposed thresholds, two contrary results and pending experiments | Open |
| D11 | Break the complete design into releasable increments and dependency-ordered patches | D05–10 | W8 delta, sequencing through PC and advanced families, upgrade and rollback plan, owner choices | Open |
| D12 | Independently reconstruct, audit and reconcile all artifacts | D11 | Two lead dispositions, independent reviews, FigCraft diagrams, concise author and owner readouts, residuals | Open |
| D13a | Temporal and occurrence resolver. Does a named basis and an immutable input identity suffice in all three editors? | D03 | Types, native symbols, edge rules, key contents, memory, three fixtures | Active · A2 |
| D13b | Runtime placement on macOS. Entitlement, runner process or interpreter? | D04 | Options with cost in the three probes, the deciding measurement, owner sheet | Open · [D04 §4](D04-contract.md#4-where-guest-code-runs-on-macos-f1-o2) |
| D13c | A real local generation pipeline. Which weights are legally usable, which operators run on the host, what does it cost? | D03 | Named pipeline, licence, operator coverage, peak memory, cancel points, unavailable list | Open |
| D13d | Layered decomposition. Can a two-input result survive a layered export? | X1 | Refusal or bake rule per format, fixture | Open |

Dependencies constrain closure. Work in parallel on uncontested parts early. At the end of each pass ask which newly discovered requirement would change a contract. Give it a fresh ID, parent and stopping criterion. A new question about another suite member must challenge a shared boundary to displace three-editor work.

## Checkpoint format

Record one concise line per material change with ID, disposition (open, active, review, accepted design, blocked or superseded), exact evidence, affected decisions, outstanding objection, actor and next action. Keep active delegate IDs and expected outputs only while needed. A blocked row needs the missing fact, safe fallback and next independent task. Record explicit Fable and Astra votes separately. Only evidence from an installed host can change delivery status.

## Owner decisions to prepare

1. Does the API 4 proof replace the older API 3 milestone steps 1, 3, 4 and 5 for this unit? Recommend yes for the private proof, preserve all retirement tests.
2. How should PhotoCraft fit after the second writer, relative to the planned pure text proof? Recommend full PhotoCraft design now, then a separate image qualification before a public three-editor promise.
3. Which permission wording, File size limit, UI input policy, data compatibility policy and support windows can be recommended with evidence? Record what remains unmeasured.
4. Reconcile ADR 0003, its proposed amendments, targeted CI, writable shared dependency destination, format reservation, review timing and any future publishing scope. Keep each as a later explicit decision. An architecture choice grants no authority to implement or push.
