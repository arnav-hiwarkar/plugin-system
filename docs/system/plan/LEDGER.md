# Build-plan engagement ledger

This ledger is the live index for the 12-hour planning engagement that follows the 24 design
passes and 16 video reviews. Read it first on every resumed pass. Never reset the clock, never
repeat work that is in flight and never edit a worker's output file while that worker is active.

## Clock

| Field | Value |
|---|---|
| Start (actual clock) | 2026-12-13T12:46:51Z |
| Deadline | 2026-12-14T00:46:51Z |
| Starting commit | plugins-home `9142d80` on `plugin-system` |
| Lead and integrator | Claude Opus 5.5 High in this T3 thread. Sole owner of canonical tables, decisions and commits |

## Owner steering (13:01, corrected ≈13:04, binding for every checkpoint)

The ≈13:04 correction supersedes the 13:01 Astra-centric team limit. Do not restart the
W02, W03, W04 and W14 tasks cancelled at 13:01. Their partial findings stay, and their open questions
live inside the broader packages below.

- Run a research centre that grows the evidence base. Keep the original deadline, full suite
  scope and all substantive goals. X8 and X11 do not remove scope.
- Use the full model mix in parallel on independent questions, with real deliverables. Example
  at eight workers: two Astra High, two Sol High, two Opus Medium, one Luna, one Haiku. Adapt
  to the phase and bottleneck. No Astra quota and no blanket six-worker cap. At most 15 active
  agents, within verified machine limits, and only one heavy build at a time. Keep no slot idle
  when useful safe work fits. Few extra Opus High workers.
- Astra High takes the hardest cross-cutting unknowns: performance and runtime, permissions and
  proof design, reconciling incompatible proposals. Sol High owns deep source-to-output research
  and host joins and shares consequential architecture choices. Opus Medium does domain and UX
  journeys. Luna and Haiku do bounded evidence reduction, citation and identity checks.
- The Opus lead owns global architecture, trade-offs and canonical integration.
- Every brief states the question, inherited evidence, the observation that would change a decision,
  the deliverable and its path, one hard counterexample, a falsifiable test and a stop condition.
  Workers look for stronger alternatives and new gaps before recommending.
- Contested claims are paired with an independent model. No self-certification.
- One feedback loop: reuse evidence by canonical product identity and pinned host revision.
  Prioritize by decisions unblocked, workflows served, severity of wrong output or authority
  exposure, uncertainty and cost. Trace each bottleneck as source evidence → user workflow →
  reusable SDK operation → exact app seam → permission or refusal → measurable test → decision.
- Measure progress by decisions resolved, unique workflows explained, missing app capabilities,
  blocked or corrected claims and tests with discriminating failure controls. No vanity counts.
- Every host gets meaningful coverage, including read-only ones. Leave a recipe and reusable
  validation commands for adding another app or 100 products after the window.

## Rules for this engagement

- Design and planning only. No production SDK or app rollout, distribution, publishing, PRs,
  pushes, branch resets, installations or external messages.
- All tracked work lives in plugins-home on `plugin-system`. Local project notes are the only exception.
- Workers write only to their assigned path under `docs/system/plan/work/` or to a scratch
  directory below `~/.cache/craft-plan/`. The integrator promotes results into canonical tables.
- Clean room. Public manuals, product listings, published research and first-party references only.
  No competitor SDK internals, plugin downloads, GPL code or third-party execution.
- Researcher web access is allowed. Guest plugin networking stays disallowed in every design.
- The machine has 8 cores and 7 GB RAM with swap already full. At most 15 active agents,
  fewer when free memory drops under 2 GB. One heavy cargo build at a time, `-j 3` or less.
  Small std-only stub checks (`-j 1`, under 5 minutes) may run beside it.
- `/tmp` has a per-user quota that filled at ≈13:05. Scratch goes under `~/.cache/craft-plan/`.
  The 12 Dec engine-perf scratch moved from `/tmp/claude-1000/craft-engine-perf` to
  `~/.cache/craft-engine-perf-1212` (cited by `research/engine-perf.md`).
- Preserve the 24 design reviews, 16 video reviews, 22 app plans, 24 source studies and the
  2,400-row sample. Corrections go into overlays that keep earlier grades reproducible.

## Evidence tags

| Tag | Meaning |
|---|---|
| `paper` | Derived from documents only |
| `source` | Read at a pinned source revision with a file and symbol reference |
| `probe-old` | An earlier probe recorded in this repository |
| `measured` | Measured during this engagement, with command, machine and output path |
| `public` | Opened public page with URL and access date |
| `excerpt` | Search-result excerpt only, page not opened |
| `hypothesis` | Unverified proposal |

## Ownership across the window

| Package | Contract it owns | Current holder | Next holder |
|---|---|---|---|
| A. Host capabilities and coverage | Per-host joins, seams at pinned revisions, product identity, every host covered | W05 EffectCraft (Astra), A1 pixel/vector/graph hosts + FilmCraft normalization (Astra), A2 audio/records/CAD hosts (Sol), W12 text hosts (Sol), L1 identity reduction (Luna) | Independent join review by a different model when A1 and A2 deliver |
| B. Runtime, data path and measurement | Engine, copies, instances, determinism, audio, writer path, Base | W09 measurements (Astra), W10 Base (Sol), H1 runtime citations (Haiku) | Q2 runtime part 2 (Sol or Astra) when the build slot frees; writer data path probe |
| C. SDK, author tooling and UI | Minimal core vs layers, package and negotiation, Craft UI, authoring forms (P4) | D1 minimal core typed and compiled (Astra), C1 UI author journey (Opus Medium), C2 authoring forms and IR (Opus Medium) | Independent challenge of D1 by Sol |
| D. Adversarial integration and permissions | Independent checks of X1–X4, runtime purge, authority and refusal tests | W11 runtimes and input origin (Astra) | Permissions and proof design review in P5, by a model that did not author A–C |

## Phases

| Phase | Window (UTC) | Goal |
|---|---|---|
| P1 | 12:47–14:47 | App census, evidence audit of excerpt and weak rows, two deep editor studies, architecture challenge |
| P2 | 14:47–18:47 | Per-host task joins to SDK operations, scopes, UI, host changes, compute, refusal, saved state, tests |
| P3 | 17:47–21:47 | One portable SDK, engine and adapter reconciliation. Runtime and UI challenges with measurements |
| P4 | 20:47–22:47 | Authoring forms: code, operation chains, node graphs, hybrid. Shared IR decision |
| P5 | 22:47–00:47 | Adversarial reviews, contradiction fixes, local validation, entry point, STATUS, notes |

## Assignments

Status values: `planned`, `running`, `delivered`, `integrated`, `rejected`, `cancelled`.

| ID | Owner (model) | Scope | Output | Status |
|---|---|---|---|---|
| W01 | codex gpt-6.3-astra high | Suite census against the launcher catalog and work/main repos | `work/W01-census.{tsv,md}` | integrated. 22 catalog entries, 66 census rows (35 authoring, 17 utility, 12 library, 2 consumer). Decision X12 |
| W02 | codex gpt-6.2-sol high | Reopen the 202 excerpt rows | `work/W02-excerpts.{tsv,md}` | cancelled 13:01 by steering. Partial kept: all 60 StencilCraft rows opened, 36 confirm, 23 correct, 1 replace (ST159). 142 rows return to Q6 |
| W03 | codex gpt-6-luna high | Duplicates, aliasing, bundles and link liveness | `work/W03-duplicates.tsv` | cancelled 13:01. Partial kept: 6,291 candidate pairs (3 same-study names, 15 kind conflicts, 30 bundle members, 219 cross-study names, 6,024 shared-source pairs). Link liveness not run: Q7 |
| W04 | claude-opus-5-5 medium | Adoption signals for FigCraft, DeckCraft, LightCraft | none written | cancelled 13:01 before output. Q8 |
| W05 | codex gpt-6.3-astra high | EffectCraft source seams at c365cc90aa69 and a 100-case join | `work/W05-effectcraft-{seams,join}.tsv`, `.md` | running |
| W06 | codex gpt-6.2-sol high | FilmCraft seams at 05825bc05f5a, writer trace, 100-case join | `work/W06-filmcraft-{seams,join}.tsv`, `.md` | integrated ≈13:03. 43 paper, 43 partial, 13 blocked, 1 host-only; 46 seams, 179 anchors. Writer trace to decoded ProRes MOV. Free-text compute column needs normalization to the join schema (Q10). Discrepancies X15–X21 |
| W07 | claude-opus-5-5 high | Independent architecture challenge | `work/W07-challenge.md` | integrated. Citations spot-checked. Objections X1–X7 |
| W08 | claude-opus-5-5 medium | Allocator: decision-changing unknowns, host grouping, measurements | `work/W08-allocation.md` | integrated. EC and FC manifests verified to have no kit dependency; EC, VectorCraft and FigCraft pin wasmi 2 |
| W09 | codex gpt-6.3-astra high | Runtime M1–M5: fuel vs epoch, fresh instance per tile, copy share, wasmi vs Wasmtime, graph overhead | `work/W09-runtime.{md,tsv}` | running (owns the heavy build slot) |
| W10 | codex gpt-6.2-sol high | Base gate: U1 kit link without pushing, lock inventory, native controls, U7 readers | `work/W10-base.md`, `W10-locks.tsv` | running |
| W11 | codex gpt-6.3-astra high | In-tree runtimes in every host, U2 loader reach, purge cost, U8 input origin | `work/W11-runtimes.{tsv,md}` | running |
| W12 | codex gpt-6.2-sol high | WordCraft and DesignCraft full joins, DeckCraft and PdfCraft light, checker trace, X2 pure-call test | `work/W12-*.tsv`, `W12-text.md` | running |
| W14 | claude-opus-5-5 medium | PhotoCraft, LightCraft full, StencilCraft light | none | cancelled 13:01 within minutes of launch. Scope moved to A1 |
| A1 | codex gpt-6.3-astra high | FilmCraft join normalization (Q10); full joins PC, LC, VC, AC, FG, MC, TC and read-only seams ST; excerpt and adoption evidence for those studies (Q6, Q8); portability verdict X5, X7 with typed corrections | `work/A1-joins/`, `A1-evidence.tsv`, `A1-coverage.md` | running |
| A2 | codex gpt-6.2-sol high | Joins SC ×2, LP, GC, MA, NC, CC, SO ×2, CA; family contracts for audio, records and exact geometry; existing Wasmtime/WIT lessons; evidence for those studies | `work/A2-joins/`, `A2-evidence.tsv`, `A2-families.md` | running |
| C1 | claude-opus-5-5 medium | Author journey to a dockable, replaceable Craft UI panel in three apps; smallest UI API; stale callbacks; consent overlap | `work/C1-ui-journey.md` | running |
| C2 | claude-opus-5-5 medium | Same effect and stateful tool in code, chain and graph forms; shared IR decision (X9); round-trip limits; optional std-only probe | `work/C2-authoring.md` | running |
| D1 | codex gpt-6.3-astra high | Reconcile the current SDK with W07's minimal core; typed layer-1 API compiled as a std-only stub with negotiation and lifecycle tests; verdicts X1–X7 | `work/D1-core.md`, `work/D1-stub/` | running |
| L1 | codex gpt-6-luna high | Reduce W03 candidates to evidenced deltas (Q9); portability candidates; link liveness (Q7) | `work/L1-*.tsv`, `L1-identity.md` | running |
| H1 | claude-haiku-5-5 medium | Open and check the ten web sources W07 cited only as excerpts | `work/H1-runtime-citations.md` | integrated. 10 pages opened: 5 confirmed, 3 partly, 2 contradicted (JSPI support, wasmi release note). X22, X4 amended |
| E1 | claude-opus-5-5 medium | DeckCraft product evidence for all 100 rows, WordCraft excerpt and spot checks, missing products, capability needs (Q13) | `work/E1-evidence.tsv`, `E1-office.md` | running |
| O1 | codex gpt-6.2-sol high | Originals beyond parity: shared glow, planar repair, transition and caption editor, offline checker across hosts; ranked cross-host reuse list; X5 verdict | `work/O1-originals.md` | running |

## Priority queue (lead backlog)

Score: decisions unblocked, workflows served, severity of wrong output or authority exposure,
uncertainty, then cost. Higher rows go first when a slot frees.

| # | Work | Decision or gap it serves | Goes to |
|---|---|---|---|
| Q1 | Remaining 16 hosts' joins batched by contract | Every host covered; seam counts decide X7 | A1 (8 studies), A2 (10 studies) running |
| Q2 | Cold compile and cache (D116), live audio jitter with epochs (D85), NaN and bit equality (D3, X10) | Three runtime decisions | Next heavy-build holder after W09 |
| Q3 | Minimal core vs layered SDK, typed and compiled | First kit scope and gate order | D1 running; independent Sol challenge after |
| Q4 | Craft UI integration with a refusal test per promise | UI layer placement, consent surface | C1 running; needs W11 U8 |
| Q5 | Authoring forms and IR decision (X9) | P4 decision | C2 running |
| Q6 | 142 excerpt rows outside StencilCraft | Evidence quality | A1 (AC, VC, TC, MC, PC rows), A2 (MA, SO, LP, PT, GC, SC rows); WC, DC, PD rows to W12's successor |
| Q7 | Link liveness of unique source URLs | Stale-link rate | L1 after Q9 |
| Q8 | Adoption evidence FigCraft, DeckCraft, LightCraft | Ranking where evidence supports it | A1 (FG, LC); DeckCraft open |
| Q9 | Reduce W03 candidates to evidenced deltas | Product identity | L1 running |
| Q10 | Normalize W06 and W05 joins into the canonical schema | Validated joins for the video hosts | A1 (FilmCraft); EffectCraft after W05 delivers |
| Q11 | Writer data path probe: first-proof fixture from W06 (two strengths, decoded MOV) as a headless plan with exact commands | E0 and F-gates become executable | After W10 Base delivers |
| Q12 | Independent review of A1 and A2 joins by a different model (sample 10% of rows against source) | No self-certification of coverage | Haiku or Luna when A1/A2 deliver |
| Q13 | DeckCraft adoption and evidence (97 prior rows) | Weakest study evidence | E1 running |

## Outstanding objections

| # | Raised by | Objection | Owner | State |
|---|---|---|---|---|
| X1 | W07 | First SDK is specified at final-system size (65 kinds, 46 extensions, 212 limits). Ship a minimal core: `raster.effect`, `text.checker`, `asset.preset`; later layers named | Package C; owner for ordering vs "no deferrals" | open |
| X2 | W07 | `text.checker` can be a pure call returning fixes as data, so the text pair could start after E3 instead of F5 (`roadmap.md:86`, `:178`) | W12 source test, then package D | open |
| X3 | W07 | Tile, time and channel should be work, not authority; otherwise pools instantiate per tile (`engine.md:693`, `:745-751`) | W09 M2 | open |
| X4 | W07 | Replay on Wasmtime with fuel; defer pinned wasmi (`engine.md:2048`). H1: Wasmtime docs say fuel differs across platforms unless `memory_init_cow` is off, so a replay profile must disable it. wasmi 2.0 does have a first-party changelog claiming about 2.2× geomean over 1.0 | W09 M1, M4 | open, public |
| X5 | W07 | "One package, many hosts" holds only for Processors and projection-only Providers. 16 of 22 first proofs reuse bytes | P5 wording | open |
| X6 | W07 | A shader-only effect cannot export on a GPU-less runner unless a CPU twin is required (`00-spine.md:247` vs `:474`) | Package B | open |
| X7 | W07 | The 2,500-line adapter target is already exceeded on paper by both video hosts (`adapter.md:1840-1843`) | Package A seam sizes | open |
| X8 | W08 | Product cataloguing is over-invested before Suite | Lead | narrowed by steering: no standalone cataloguing workers; evidence work rides with host batches |
| X9 | W08 | P4 should narrow to one decision: is the compute-graph wire type also the author-facing chain IR | Package C | open |
| X10 | W08 | D3 bit-exact promise conflicts with `cranelift_nan_canonicalization(false)` (`engine.md:622`) | Package B (Q2) | open |
| X11 | W08 | Full source joins only where a writable mirror exists | Lead | narrowed by steering: read-only hosts still get source seams at their pinned checkout |
| X12 | W01 | Keep the 22 hosts. ArtCraft is a deferred research candidate; TokenCraft, AutoCraft, CraftHub, launcher and wiki are not hosts | Lead | accepted |
| X13 | W01 | NoteCraft sample is 86 scripts from one macro ecosystem; StencilCraft mixes cutting and prepress; Craft Anything has only VS Code references | Package A, P5 open questions | open |
| X14 | W08 | Seven hosts already ship plugin runtimes in tree; the clean video trees have no kit link; both video hosts have headless CLIs | W10, W11 | open |
| X15 | W06 | Captions can enter before the proposed export stage: `seq_canvas` and `plan_frame` already add captions and `Pipeline::frame` may bypass `finish` (FilmCraft 05825bc05f5a). Split picture and caption stages before an export processor | Package A, P5 FilmCraft plan | open, source |
| X16 | W06 | A placement whose definition is missing disappears from routing and execution (`has_standard_effects`, `gpu_chain`, `item_layer_ex` filter by `EffectInstance::def()`). Missing-plugin recovery needs F-31 preservation and old-reader refusal | Package A | open, source |
| X17 | W06 | Failed transition sides become blank, interpolation keeps the first picture, `video_frame` substitutes neighbours. Contract distinguishes empty, missing, pending and denied; source does not | Package A, package D refusal tests | open, source |
| X18 | W06 | `layers@1` offered but `ItemEnv::track` takes a track position and excludes temporal predecessors (PR049, PR057, PR063) | Package A | open, source |
| X19 | W06 | Caption sidecar is written before the encoder starts and `Out::create_path` truncates the primary; web `Saves::flush` can submit last bytes twice. No reversible publishing transaction | Package B writer path | open, source |
| X20 | W06 | Native `extract` skips locked tracks; ripple has undo but no ex-ante authorization (PR017, PR003) | Package A | open, source |
| X21 | W06 | MP4/MOV builds one program audio track; numbered EXR writer takes RGBA8. Format names do not establish stems or float output | Package B | open, source |
| X22 | H1 | caniuse (opened 13 Dec) lists JSPI in Chrome 137+, Firefox 153+ and Safari 27+. W07 called browser session entries premature because Safari lacked it. D48 and the web session-entry restriction (`00-spine.md:204-206`) may be reopened, pending a real browser probe this machine cannot run | Package C, P5 open question | open, public |

## Progress measures

| Measure | Now |
|---|---:|
| Decisions resolved this engagement | 1 (X12) |
| Objections open | 11 |
| Host studies with a validated join | 0 of 24 |
| Corrected or blocked product claims | 24 (StencilCraft: 23 corrected, 1 replace) |
| Measured runtime results | 0 |

## Checkpoint log

Times before 13:01 were reconstructed after an error in hand-entered times and are approximate.

| Time (UTC) | Entry |
|---|---|
| 12:46:51 | Engagement started at plugins-home 9142d80. Ledger created. |
| ≈12:49 | Wave 1 launched: W01–W07. Requested models all available: gpt-6.3-astra, gpt-6.2-sol, gpt-6-luna, claude-opus-5-5, claude-haiku-5-5. No substitutions. |
| ≈12:50 | One-shot checkpoints bound to this session (`mcp:launch:3e36…`): P2 15:00, P3 18:00, P4 20:50, P5 22:50, final 00:20 (14 Dec). The binding is the launch session id, not a named T3 thread. |
| ≈12:52 | Lead added `xtask joins` and `xtask seams` (bc9a9c5) with 8 tests. All 22 xtask tests pass. |
| ≈12:54 | W08 allocator launched. |
| ≈12:56 | W07 delivered and spot-checked; X1–X7. W09 launched. |
| ≈12:58 | W08 delivered and checked. W10, W11, W12 launched (10 active). |
| ≈13:00 | W01 delivered; X12. W14 launched. |
| 13:01 | Owner steering received. Cancelled W02, W03, W04, W14 and kept their partial evidence. Active: W05, W06, W09, W11 (core), W10, W12 (supporting). |
| ≈13:03 | W06 integrated: writer trace, 46 seams, X15–X21; joins need normalization (Q10). A1 launched (Astra). |
| ≈13:04 | Owner correction: full model mix, ceiling 15 agents, no restarts of cancelled tasks. Launched C1, C2 (Opus Medium), A2 (Sol), L1 (Luna), H1 (Haiku), D1 (Astra). Active 12: W05, W09, W10, W11, W12, A1, A2, C1, C2, D1, L1, H1. Checkpoint prompts updated to the new limits. |
| ≈13:05 | /tmp per-user quota filled. Moved 745 MB of 12 Dec scratch to ~/.cache; nothing deleted. |
| 13:07 | E1 launched (Opus Medium) for Q13. Active 13. |
| 13:08 | H1 integrated. X22 added; X4 amended with the fuel and copy-on-write caveat. |
| 13:09 | O1 launched (Sol) for originals beyond parity, a requested P2 item no one held. Active 13. |
