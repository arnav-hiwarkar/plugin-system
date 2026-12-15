# Three-editor design queue

**Checkpoint 1 · 15 December · wave 1 running.** Launched from home `94b0c679562d`. Heads: EffectCraft `212e73e0a0af`, FilmCraft `9a5b06ca4b9f`, PhotoCraft `f488dbacd4bb`, kit `7c9c70be34e1`, craft-libs `51a9d4eea55d`, all clean. Keep one live row per ID. Preserve completed work by reference. Only the lead updates projectash.

| Task | Voice | Row | State | Expected output |
|---|---|---|---|---|
| A1 | Astra 6.3 High (codex) | D03 | running | Independent API and adapter boundary, three probes, objections A1-O*, three research assignments, first irreversible choice |
| S1 | Sol 6.2 High (codex) | D01 FilmCraft | running | Current-source map, per-seam changed table, bypass list, F-01 and F-42 verdicts, slot proposal, one fixture |
| F1 | Fable | D03 | delivered | [Fable's independent position](D03-fable.md), written before A1 was read |
| F2 | Fable | D01 EffectCraft, PhotoCraft | active | Changed-seam review at current heads, removal inventory |

**Next action.** When S1 returns, give the third slot to an Opus Medium product scout for D02 (After Effects batch first). When A1 returns, reconcile A1 against F1 item by item and record both votes. No candidate is frozen yet. No objection is open yet.

| ID | Work and independent question | Depends on | Required output | State |
|---|---|---|---|---|
| D01 | Recheck clean heads, changed code paths and archived lessons. Where does a user's output actually come from? | – | Current source map, disputed assumptions, per-app replacement inventory | Active · S1 running, F2 active |
| D02 | Reconcile the sample, actual plugin shortlist and missing workflow families. What important class did the previous census overlook? | – | Three ranked lists, data provenance, exclusions, reserves, coverage delta | Ready |
| D03 | Independently propose SDK and adapter boundaries from both directions. Which abstraction can be removed? | – | Two concrete API sketches, trade-offs, falsifying examples and a merged contract | Active · F1 delivered, A1 running |
| D04 | Define lifecycle, ABI, capabilities, UI, memory, execution, failure and recovery across the chosen boundary | D01, D03 | Versioned contracts, state and ownership diagrams, budget equations and denial tests | Open |
| D05 | Map each of the 300 workflows, new shortlist items and hard additions to required app changes | D01, D02, D03 | Gap crosswalk by ID with operations, scopes, UI, compute, persistence, output, phase and refusal | Open |
| D06 | Design EC compositor, time, tools, script replacement, scene reads, writer and recovery | D01, D03 | Current symbols, patch graph, native fixtures and exit gates through advanced EC | Open |
| D07 | Design FC timeline, playback, media, audio, export and recovery | D01, D03 | Equivalent FC handoff including direct writers, transitions and temporal evidence | Open |
| D08 | Design PC layers, smart filters, gestures, selection, color, models and recovery | D01, D03 | Equivalent PC handoff with editable and flattened results, offline fill and withheld services | Open |
| D09 | Trace author experience and portable composition. Can an unfamiliar developer solve a withheld workflow? | D04, D06–08 | Minimal complete examples, diagnostics, tooling, version compatibility, fourth-host counterexample | Open |
| D10 | Settle performance and evidence requirements, reopen narrow prior disputes | D04, D06–08 | Per-route controls, acceptance domains, proposed thresholds, two contrary results and pending experiments | Open |
| D11 | Break the complete design into releasable increments and dependency-ordered patches | D05–10 | W8 delta, sequencing through PC and advanced families, upgrade and rollback plan, owner choices | Open |
| D12 | Independently reconstruct, audit and reconcile all artifacts | D11 | Two lead dispositions, independent reviews, FigCraft diagrams, concise author and owner readouts, residuals | Open |

Dependencies constrain closure. Work in parallel on uncontested parts early. At the end of each pass ask which newly discovered requirement would change a contract. Give it a fresh ID, parent and stopping criterion. A new question about another suite member must challenge a shared boundary to displace three-editor work.

## Checkpoint format

Record one concise line per material change with ID, disposition (open, active, review, accepted design, blocked or superseded), exact evidence, affected decisions, outstanding objection, actor and next action. Keep active delegate IDs and expected outputs only while needed. A blocked row needs the missing fact, safe fallback and next independent task. Record explicit Fable and Astra votes separately. Only evidence from an installed host can change delivery status.

## Owner decisions to prepare

1. Does the API 4 proof replace the older API 3 milestone steps 1, 3, 4 and 5 for this unit? Recommend yes for the private proof, preserve all retirement tests.
2. How should PhotoCraft fit after the second writer, relative to the planned pure text proof? Recommend full PhotoCraft design now, then a separate image qualification before a public three-editor promise.
3. Which permission wording, File size limit, UI input policy, data compatibility policy and support windows can be recommended with evidence? Record what remains unmeasured.
4. Reconcile ADR 0003, its proposed amendments, targeted CI, writable shared dependency destination, format reservation, review timing and any future publishing scope. Keep each as a later explicit decision. An architecture choice grants no authority to implement or push.
