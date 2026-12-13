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
- Workers do not run wrap-up, `projectash note` or `projectash learn`, and do not edit project notes. They report learnings in their output; the lead records them. (Added after N2 reset its own wrap-up commits in the brain repo at ≈13:23; d88da58 held a learning to carry over.)
- Fetching an app's own locked dependency (git rev or crates.io version with lock checksum) into an isolated `CARGO_HOME` under `~/.cache` is allowed for resolution. No build scripts, no third-party execution, no installs.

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
| W05 | codex gpt-6.3-astra high | EffectCraft source seams at c365cc90aa69 and a 100-case join | `work/W05-effectcraft-{seams,join}.tsv`, `.md` | integrated 13:13. 41 paper, 54 partial, 5 blocked; 42 seams, 196 refs across 81 files. Top reach: session offer and trusted activation (100 each), private edit and undo (96), checked project and recovery (96). Join uses its own columns: normalize (Q10). Contradictions X24–X31 |
| W06 | codex gpt-6.2-sol high | FilmCraft seams at 05825bc05f5a, writer trace, 100-case join | `work/W06-filmcraft-{seams,join}.tsv`, `.md` | integrated ≈13:03. 43 paper, 43 partial, 13 blocked, 1 host-only; 46 seams, 179 anchors. Writer trace to decoded ProRes MOV. Free-text compute column needs normalization to the join schema (Q10). Discrepancies X15–X21 |
| W07 | claude-opus-5-5 high | Independent architecture challenge | `work/W07-challenge.md` | integrated. Citations spot-checked. Objections X1–X7 |
| W08 | claude-opus-5-5 medium | Allocator: decision-changing unknowns, host grouping, measurements | `work/W08-allocation.md` | integrated. EC and FC manifests verified to have no kit dependency; EC, VectorCraft and FigCraft pin wasmi 2 |
| W09 | codex gpt-6.3-astra high | Runtime M1–M5: fuel vs epoch, fresh instance per tile, copy share, wasmi vs Wasmtime, graph overhead | `work/W09-runtime.{md,tsv}` | integrated 13:13. measured: M1 fuel/epoch ≤ 1.036× PASS (5 kernels); M2 fresh instance per 4K tile on-demand 7.01% FAIL, pooling 3.59% PASS, dirty pages fail both; M3 copies 24.1% marginal PASS (4 of 9 runs over 25%); M4 wasmi 14.8× glow, 7.1× biquad FAIL, Wasmtime 1.21×/1.49× PASS; M5 planning 9 ns PASS but unfused three-pass graph 2.37× fused native (X23). Build slot passed to B2 |
| W10 | codex gpt-6.2-sol high | Base gate: U1 kit link without pushing, lock inventory, native controls, U7 readers | `work/W10-base.md`, `W10-locks.tsv` | integrated 13:13. U1: canonical kit Git URL plus full SHA, seeded isolated Cargo cache; `path` and `[patch]` drop Git provenance from the lock. Base still open: offline resolution stopped at EC `cpal` 46a1628163de and FC egui-fork c4550042e06a. Lead check: the egui commit exists in `work/main/egui` (not used by W10); `cpal` is in no local cache (Q14). U7: both flat project formats drop unknown same-schema fields on save; preservation primitive belongs in craft-libs. Native controls: EC Glow (`render-frame`, `render`), FC Alpha Glow (`render`, `export`). Nothing ran |
| W11 | codex gpt-6.3-astra high | In-tree runtimes in every host, U2 loader reach, purge cost, U8 input origin | `work/W11-runtimes.{tsv,md}` | integrated 13:21. 22 hosts, 56 rows, source only (LoopCraft paper: no checkout). Wasm guests in 7 trees: wasmi in EC, AniCraft, PhotoCraft, VectorCraft, FigCraft; Wasmtime components in SolidCraft and opt-in Craft Anything. Production Boa in EC (script, expressions) and PdfCraft. U2: registered effects reach preview, CPU/GPU composition and queue export; a fresh CLI render and browser workers skip registration, so an unresolved effect vanishes (with X24). U8: shared-frame events cannot authenticate human intent. Purge risks: silent render differences, lost audio plugin state, VectorCraft live effects, SolidCraft stored plugin data. X36, X37 |
| W12 | codex gpt-6.2-sol high | WordCraft and DesignCraft full joins, DeckCraft and PdfCraft light, checker trace, X2 pure-call test | `work/W12-*.tsv`, `W12-text.md` | integrated 13:17. 400 rows, 63 seams; lead reran both validators (pass) and installed them in `joins/`. WordCraft 95 partial, 5 host-only; DesignCraft 98 partial, 2 blocked; DeckCraft and PdfCraft light joins, all paper. Top seams: DC-02 atomic commit and undo (79), WC-01 scoped occurrence anchors (75), WC-03 detached draft acceptance (65). Refusal set for concurrent insertion, changed quote, mixed run and protected range |
| W14 | claude-opus-5-5 medium | PhotoCraft, LightCraft full, StencilCraft light | none | cancelled 13:01 within minutes of launch. Scope moved to A1 |
| A1 | codex gpt-6.3-astra high | FilmCraft join normalization (Q10); full joins PC, LC, VC, AC, FG, MC, TC and read-only seams ST; excerpt and adoption evidence for those studies (Q6, Q8); portability verdict X5, X7 with typed corrections | `work/A1-joins/`, `A1-evidence.tsv`, `A1-coverage.md` | running |
| A2 | codex gpt-6.2-sol high | Joins SC ×2, LP, GC, MA, NC, CC, SO ×2, CA; family contracts for audio, records and exact geometry; existing Wasmtime/WIT lessons; evidence for those studies | `work/A2-joins/`, `A2-evidence.tsv`, `A2-families.md` | integrated 13:31. 10 studies, 1,000 rows, 79 seams; lead reran validators under the stricter rules (defined operations, scopes, null outcomes) and installed them: all pass, 0 rows without `null:`. Partial-heavy except LoopCraft (100 paper, no checkout) and MailCraft (36 blocked, mostly network). Keep Processor and Provider split; guarded Wasm cannot promise a hard real-time callback; `table.function` and bounded-projection `doc.checker` can be pure; exact geometry needs kernel-owned rebuilds, topology identity and writer checks. Evidence: 86 opened, 6 excerpt-only, 2 unresolved. R3 and R4 reviewing |
| C1 | claude-opus-5-5 medium | Author journey to a dockable, replaceable Craft UI panel in three apps; smallest UI API; stale callbacks; consent overlap | `work/C1-ui-journey.md` | integrated 13:15. Smallest API: `View::ui` plus `Plugin::panel`, about 10 widgets, `cx.watch/doc/projection`, and a single-use revision-bound `Act` token. Moves saved panel place, missing-plugin placeholder and the consent pixel ban into layer 1. X32–X35; X33 paired with P1. Two headless tests proposed, none exist. Not traced: DesignCraft undo, WordCraft and DesignCraft focus seams |
| C2 | claude-opus-5-5 medium | Same effect and stateful tool in code, chain and graph forms; shared IR decision (X9); round-trip limits; optional std-only probe | `work/C2-authoring.md` | integrated 13:15. X9 answer NO: per-request `Plan` is not the author IR; a separate acyclic Recipe (stable IDs, bindings, declared streams, one probe level) one level up; first SDK code-only plus a read-only lowered-plan view. MC106 is the deciding case. Probe (measured, symbolic only): 8 tests pass, two seeded breakages caught; kept at `probes/c2-recipe/` with panics removed. Contested: S1 challenge |
| D1 | codex gpt-6.3-astra high | Reconcile the current SDK with W07's minimal core; typed layer-1 API compiled as a std-only stub with negotiation and lifecycle tests; verdicts X1–X7 | `work/D1-core.md`, `work/D1-stub/` | integrated 13:26, amended by S2 13:32. Decision C: one API 4 kit with independently qualified profiles; first `raster.effect`, `asset.preset`, pure `text.checker`; distinct graph and custom-kernel paths; D179 amendment (older host keeps an unsupported panel inert while an independent glow runs); placements pin implementation, semantic profile and outputs. Stub: lead reran 20 tests, clippy and fmt clean, no panics. Verdicts X1–X7 recorded in D1-core.md; contested, S2 challenging |
| L1 | codex gpt-6-luna high | Reduce W03 candidates to evidenced deltas (Q9); portability candidates; link liveness (Q7) | `work/L1-*.tsv`, `L1-identity.md` | running |
| H1 | claude-haiku-5-5 medium | Open and check the ten web sources W07 cited only as excerpts | `work/H1-runtime-citations.md` | integrated. 10 pages opened: 5 confirmed, 3 partly, 2 contradicted (JSPI support, wasmi release note). X22, X4 amended |
| E1 | claude-opus-5-5 medium | DeckCraft product evidence for all 100 rows, WordCraft excerpt and spot checks, missing products, capability needs (Q13) | `work/E1-evidence.tsv`, `E1-office.md` | integrated 13:23. DeckCraft 100 rows: 80 confirm, 18 correct (renames such as Office Timeline to Lucen Timeline; Templafy, SlideLizard and Slido listings are Teams apps; Power BI is first-party), 2 unverifiable; 53 need an account or cloud. WordCraft 32 checked: 24 confirm, 3 correct, 5 unverifiable. 13 missing DeckCraft and 10 missing WordCraft products. Keep DK101 and WC003; second cases draw.io (linked object refresh) and Mendeley citations. Corrections not yet applied to products (Q18) |
| O1 | codex gpt-6.2-sol high | Originals beyond parity: shared glow, planar repair, transition and caption editor, offline checker across hosts; ranked cross-host reuse list; X5 verdict | `work/O1-originals.md` | integrated 13:21. Four originals traced (Same Light, Plane Carry, Screen and Page, Copy Proof), 13 more ranked; top follow-ons Palette Route, Record Proof Kit, Reveal Rhythm. Three host capabilities unlock most reuse: exact render and sample binding through the native writer; scoped native projections with reviewed atomic edits; typed local result handoff with destination adoption. No new kind needed. Acceptance tests proposed only |
| B2 | codex gpt-6.2-sol high | Runtime part 2: G1 independent check of X23 (tiled and fused graph vs guarded Wasm), G2 cold compile and cache (D116), G3 audio jitter under epochs (D85), G4 NaN and bit equality (D3, X10), G5 fuel determinism with `memory_init_cow` off | `work/B2-runtime.{md,tsv}` | integrated 13:30. measured on one shared laptop: G1 FAIL tiled graph 1.71× fused native (limit 1.30), still faster than guarded Wasm 1.84×; an undersized halo gave 1,039 wrong edge pixels. G2 PASS cold compile p95 38.56 ms (limit 150), auth and deserialize 1.58 ms. G3 FAIL audio block max 2.87 ms (limit 100 µs; p99 10.41 µs, p99.9 17.56 µs pass). G4 finite outputs bit-equal across engine configs; NaN digests differ; canonicalization costs +126.6% (limit 5%). G5 fuel repeatable within a CoW setting, differs across (+65,538 at instantiation with CoW off); pooling does not change counts. Build slot free |
| N1 | codex gpt-6-luna high | Normalize the W05 EffectCraft join and seams (E-01..E-42) to the canonical schema; both validators must pass; 10-row meaning check (Q10) | `work/N1-joins/`, `N1-normalization.md` | integrated 13:18. Lead reran both validators (100 rows; seams total 105 verified) and installed `joins/effectcraft.tsv`. Losses lexical only: names dropped, `supported-on-paper` to `paper`, `guarded Wasm` to `wasm`. Seeded 10-row check (seed 20261213): 0 meaning changes |
| N2 | codex gpt-6.2-sol high | Q11 writer path and first-proof fixture as exact headless commands; Q14 Base completion: seed egui c4550042e06a from `work/main/egui`, fetch the locked `cpal` commit into an isolated cache, rerun locked offline metadata; a pixel relation that tells "plugin ran" from "plugin dropped" | `work/N2-writer-path.md` | integrated 13:26. Fixture and gates E0–F5 with first failing command per gate; decoded-pixel checks fail if either host drops the effect (X24) or captions burn before export (X15). Base still open: EC passed cpal and craft-ai-integrations pins, stops at registry `pulseaudio 0.3.2`; FC reaches the egui tree with 86 blobs missing. Lead resolving online in an isolated cache |
| P1 | codex gpt-6.3-astra high | Independent pairing on C1: X33 egui layer order and hit-testing at each pinned egui rev, including second viewports; X32 `Act` token vs undo-redo in four hosts; dev-grant-all recurrence in API 4 docs | `work/P1-authority.md` | integrated 13:26. X33: a higher layer can obscure a Foreground dialog (confirmed in EffectCraft's egui; other pins unverified offline); unconditional tooltip pass-through refuted; stronger rule: protect the presented decision surface and route input exclusively to it, not an empty paint ledger. X32: revision plus identity token works for ordinary undo-redo in all four engines but DesignCraft can restore the exact pair, and selection changes without an edit, so the token needs independent invalidation. API 4 does not auto-grant in development. Two offline Rust checks pass |
| H2 | claude-haiku-5-5 medium | Citation check: 25 W05 seam refs and up to 25 C1 refs at their pins; X35 `PanelKind::Plugin` | `work/H2-citations.{tsv,md}` | integrated . W05 25 of 25 sampled refs match (every 8th); C1 20 of 22 match, 1 drift, 1 missing (EC `ui-egui/src/dock.rs:59`). Symbol presence within ±3 lines only |
| S1 | codex gpt-6.2-sol high | Independent challenge of C2 on X9: one IR with two states vs host-native graphs vs Recipe; break the probe; reconcile code-only-first with "no deferrals" | `work/S1-ir-challenge.md` | integrated 13:21. Agree with changes. C2's 8 tests pass; 4 witness tests found 3 validation gaps (fractional history lag accepted, probe over feedback accepted, chain forward label accepted) and canonical text moving unchanged lines after one edge edit. The probe carries no MC106 evidence (no ports, revisions or caches) |
| Q1A | codex gpt-6.3-astra high | Q16: smallest shared primitive for preserving unknown plugin data through save, autosave, recovery, array edits and undo; bag vs kit envelope vs raw overlay; property-test spec | `work/Q1A-preservation.md` | integrated 13:30. Bounded, versioned, byte-preserving value in the native ordered slot: persistent placement ID, bypass, record version, opaque payload. craft-libs owns codec and fallible ownership check; each host owns identity, copy and undo semantics and save policy; the kit interprets payloads. Probe (measured, scratch only at ~/.cache/q1a-1213/probe, not committed: comments and unwraps): 20 tests; all 23 nontrivial anonymous-array permutations lose or misattach data; unique numeric IDs resolve every reorder |
| R1 | codex gpt-6-luna high | Q12 for W12: independent 40-row meaning review of the four text joins against products and pinned source; try to break X2 | `work/R1-w12-review.{tsv,md}` | integrated 13:29. Threshold exceeded: 8 of 40 sampled rows wrong (20%; WC 3, DC 2, DK 2, PD 1), 7 more doubtful. Worst: invented operations `text.field` and `text.layout`; DK031 and PD116 pass a do-nothing plugin. DeckCraft and PdfCraft `paper` is honest under the light convention. X2 counterexample DC025 (tag tree needs post-layout writer output). X40 |
| R2 | claude-opus-5-5 medium | Q12 for EffectCraft: domain meaning review of 19 join rows; pass-through acceptance tests; recurring missing SDK operations | `work/R2-effectcraft-review.{tsv,md}` | integrated 13:23. Threshold exceeded: 7 of 19 sampled rows (7 of 14 unblocked) pass a do-nothing plugin; 13 of 81 checks wrong, 15 doubtful (seed 1213). Recurring missing operations: host camera and lights (11), host masks and glyphs as inputs (8), bounded user program (6). X38, X39. Product workflow claims not checked against public pages |
| K1 | codex gpt-6.3-astra high | Permission enforcement conformance: by-construction vs by-rule per family, old-kit defects (params ignored, files.read as write, dev grant-all, file hole), revocation of in-flight and cached work (X30), suite of at most 25 adapter tests | `work/K1-permissions.md` | integrated 13:31. API 4 names the needed checks, but several are by rule (adapter must remember), not by construction: dev grant-all, command params ignored, files.read classed as write are all "removed by rule"; package-wide union and path-to-render are removed by construction. Two SDK type gaps (X42). OwnData counterexample: no route to another placement under the full rules. Probe (measured) reproduced X30's revision-blind frame key. 22 parameterized conformance tests proposed |
| M1 | codex gpt-6.2-sol high | Per-host adoption and purge for 22 hosts: removed mechanism, stored data to keep, lost capability, adapter size from seams, first provable step; adoption order and parallelism; recipe for another host or 100 products | `work/M1-adoption.md` | integrated 13:32. Per-host plan with a falsifiable first test for all 22 hosts. Keeps EffectCraft → FilmCraft → WordCraft and DesignCraft for release, starts reader and text proofs earlier, groups later hosts by shared capability; a wasmi-first wave has smaller initial wiring but leaves writer and text proofs open. 230 seams / 1,548 units across 13 hosts (280 / 1,863 with 50 provisional groups). At most three agents per batch (two writers, one independent reviewer). Four legacy data counterexamples tied to Q1A; both outcomes of X36. Recipe for another host or 100 products in §Repeat |
| F1 | codex gpt-6.2-sol high | Rewrite all 100 EffectCraft acceptance cells with a `null:` outcome; add missing operations; apply R2's corrected cells; confirm product workflows on public pages | `work/F1-joins/`, `F1-acceptance.md` | integrated 13:38. Lead revalidated and installed: 95 unblocked rows with `null:` (0 without), 93 distinct shapes. 74 missing-operation uses in 50 rows, 47 tags; families: live camera or light (12 rows), sampled masks, contours or glyphs (11), user program (7), online access (7, blocked), generated media as asset (3), larger output extent (3), click order (2), timed peer (2). Ten seeded counterexamples in F1-acceptance.md |
| C3 | claude-opus-5-5 medium | C1 leftovers: DesignCraft undo and revision path, WordCraft and DesignCraft keyboard focus, shortcuts and IME vs plugin panels, FilmCraft monitor overlay hit-testing | `work/C3-ui-seams.md` | integrated 13:33. Source reading only. DesignCraft undo does not break `Act` (fresh revision per undo or redo from one process counter; link checks change metadata without a bump; selection advances the revision). Keys and IME break C1: DesignCraft egui text fields write uncommitted IME text into the bound string; in WordCraft a plugin field keeps composing across a document undo and a later commit with a fresh `Act` lands on the undone value. FilmCraft monitor overlay fits at `monitor.rs:363–368` if painter-only. X43 |
| H3 | claude-haiku-5-5 medium | FilmCraft citation check: 25 W06 seam refs and up to 25 writer-trace and X15–X21 refs at 05825bc05f5a; does each objection's code support it | `work/H3-citations.{tsv,md}` | integrated 13:29. W06 seam sample 25 of 25 match (every 7th of 179 anchors); writer trace 25 of 25 (symbol definitions only); all seven X15–X21 supported by their cited code |
| S2 | codex gpt-6.2-sol high | Q15: independent challenge of D1 Decision C; recompute X7 adapter sizes; graph vs custom-kernel paths against X23; D179 amendment visibility; first-proof coverage; break the stub | `work/S2-core-challenge.md` | integrated 13:32. Agree with changes: Decision C's three profiles cover both first-proof pairs; keep D179's package-wide registry check for the first stable release (D1's inert-panel amendment rejected for now); qualify partial admission separately with visible diagnostics. X7 arithmetic (200-line wiring allowance, shared helpers): EffectCraft 2,260, FilmCraft 2,515 lines. Stub defect: a new test shows it stages glow pixels while a required sibling is disabled |
| T1 | claude-opus-5-5 medium | Rewrite WordCraft and DesignCraft joins: `null:` acceptance for every unblocked row, decide each `missing:text.*` operation, fix R1 wrong cells, mark writer-output checks | `work/T1-joins/`, `T1-text-acceptance.md` | integrated 13:36. Lead revalidated and installed. 198 unblocked rows now have `null:`; 42 of 50 `missing:text.*` mapped to defined operations (`text::rewriterange`, `text::comment`, `text::readchanges`, `text::review`, `textlayoutread`), 1 dropped, 8 kept as named capabilities (`typed-field-insert` ×5, `named-style-define/apply`, `glyph-cluster-coverage`). 11 rows marked writer-output. Found `Edit::field`/`FieldInit` (document-api.md:1605) undefined, and a validator gap for terms inside generics (fixed) |
| T2 | codex gpt-6-luna high | Rewrite DeckCraft and PdfCraft light joins: `null:` acceptance, operation decisions, "no host seam selected" evidence, E1 non-add-in flags | `work/T2-joins/`, `T2-light-acceptance.md` | integrated 13:38. Lead revalidated and installed: DeckCraft and PdfCraft 0 rows without `null:`; DK031 and PD116 now require reopened content and links. `text.replace` and `text.rewrite` mapped to defined typed edits; DK010 proofing language and DK072 agenda fields stay missing. "no host seam selected" stated on every seamless row |
| R3 | codex gpt-6-luna high | Independent 40-row meaning review: SoundCraft ×2, LoopCraft, GridCraft, MailCraft; MailCraft blocked rows; live-audio promises vs X41 | `work/R3-audio-records-review.{tsv,md}` | integrated 13:39. 7 of 40 sampled rows wrong (17.5%): SoundCraft Logic 0, Pro Tools 1 (PT132 live metering vs X41), LoopCraft 0 (honest paper, no checkout), GridCraft 3, MailCraft 3. MailCraft: 4 of 5 sampled blocked rows are true policy blocks; MA048 overblocked; MA051 and MA024 hide remote dependencies. SoundCraft seams support the host plumbing they claim |
| R4 | claude-opus-5-5 medium | Independent 40-row meaning review: NoteCraft, CADCraft, SolidCraft ×2, Craft Anything; geometry null outcomes; X13 sampling bias | `work/R4-notes-cad-review.{tsv,md}` | integrated 13:36. Threshold exceeded: 20 of 40 sampled rows wrong (50%), 43 of 160 checks wrong. Cause: rows filled from a few templates (6–10 distinct operation-and-seam shapes per study). Wrong kinds (shortcut and EM solver as `cad.feature`, picture stacking as `text::rewriterange`), blocked without reason (SO164, CA116, CC092), nulls a correct plugin also produces (SO148, SO072, SO019), seams that lack the operation (NC-04), `cad::manufacturing` misread as CAM. X13 confirmed: NoteCraft 87 of 100 Onetastic macros; Craft Anything all VS Code. X44 |
| BM1 | codex gpt-6.3-astra high | Benchmarks and rejection criteria: native-relative thresholds, measured vs contradicted vs guessed, each perf check paired with a correctness check, reusable protocol, what this laptop cannot measure | `work/BM1-benchmarks.md` | running |
| AM1 | codex gpt-6.2-sol high | Exact chapter amendments for resolved decisions X3, X4, X9, X10, X23, X30, X32, X33, X35, X41, X42, D1/S2, Q1A as an overlay (chapters unchanged), with cross-chapter conflicts | `work/AM1-amendments.md` | running |
| W1 | codex gpt-6.3-astra high | Rewrite CADCraft, SolidCraft ×2 joins row by row from products (X44); new CC/SO seams for real native routes; recheck R4's 18 rows | `work/W1-joins/`, `W1-cad.md` | running |
| W2 | claude-opus-5-5 medium | Rewrite NoteCraft and Craft Anything joins row by row (X44); new NC/CA seams; five missed workflows per host from the X13 bias; recheck R4's 16 rows | `work/W2-joins/`, `W2-notes-anything.md` | running |
| R5 | codex gpt-6.2-sol high | Re-review the rewritten text joins: R1's 40 rows plus 20 fresh; are `text::rewriterange` and `textlayoutread` mappings sound | `work/R5-text-rereview.{tsv,md}` | running |
| W3 | codex gpt-6.3-astra high | Rewrite GridCraft and MailCraft joins row by row; MailCraft local vs remote block audit; fix PT132 live promise; recheck R3's 24 rows | `work/W3-joins/`, `W3-records.md` | running |

## Priority queue (lead backlog)

Score: decisions unblocked, workflows served, severity of wrong output or authority exposure,
uncertainty, then cost. Higher rows go first when a slot frees.

| # | Work | Decision or gap it serves | Goes to |
|---|---|---|---|
| Q1 | Remaining 16 hosts' joins batched by contract | Every host covered; seam counts decide X7 | A1 (8 studies), A2 (10 studies) running |
| Q2 | Cold compile and cache (D116), live audio jitter with epochs (D85), NaN and bit equality (D3, X10) | Three runtime decisions | done by B2 |
| Q3 | Minimal core vs layered SDK, typed and compiled | First kit scope and gate order | D1 running; independent Sol challenge after |
| Q4 | Craft UI integration with a refusal test per promise | UI layer placement, consent surface | C1 running; needs W11 U8 |
| Q5 | Authoring forms and IR decision (X9) | P4 decision | C2 running |
| Q6 | 142 excerpt rows outside StencilCraft | Evidence quality | A1 (AC, VC, TC, MC, PC rows), A2 (MA, SO, LP, PT, GC, SC rows); WC, DC, PD rows to W12's successor |
| Q7 | Link liveness of unique source URLs | Stale-link rate | L1 after Q9 |
| Q8 | Adoption evidence FigCraft, DeckCraft, LightCraft | Ranking where evidence supports it | A1 (FG, LC); DeckCraft open |
| Q9 | Reduce W03 candidates to evidenced deltas | Product identity | L1 running |
| Q10 | Normalize W06 and W05 joins into the canonical schema | Validated joins for the video hosts | A1 (FilmCraft) running; EffectCraft done by N1 |
| Q11 | Writer data path probe: first-proof fixture from W06 (two strengths, decoded MOV) as a headless plan with exact commands | E0 and F-gates become executable | done by N2 |
| Q12 | Independent review of A1 and A2 joins by a different model (sample 10% of rows against source) | No self-certification of coverage | Haiku or Luna when A1/A2 deliver |
| Q13 | DeckCraft adoption and evidence (97 prior rows) | Weakest study evidence | done by E1 |
| Q18 | Apply E1 (and later A1, A2) product corrections to the product study files; rerun `xtask products` | Product identity | Luna, batched after A1 and A2 deliver |
| Q14 | Complete Base offline resolution: egui fork commit is local in `work/main/egui`; `cpal` 46a1628163de is in no local cache | Base gate closure | done 13:29 by the lead (measured): both graphs resolve under exact locks, EC 1,398 and FC 1,502 packages; see work/LEAD-base-resolution.md |
| Q15 | Independent check of D1 minimal core when it delivers | Package C decision X1 | done by S2 |
| Q16 | Shared project-field preservation primitive in craft-libs (W10 U7, X28) as a design note with a property test spec | Missing-plugin recovery in every host | done by Q1A |
| Q17 | Mosaic decision test (S1 §Decision test): one source-editable graph, two instances, a diamond, six outputs; native route vs bounded Recipe in MaterialCraft and TextureCraft; count maintained code | Recipe yes or no | Spec exists; execution after the first proof |

## Outstanding objections

| # | Raised by | Objection | Owner | State |
|---|---|---|---|---|
| X1 | W07 | First SDK is specified at final-system size (65 kinds, 46 extensions, 212 limits). Ship a minimal core: `raster.effect`, `text.checker`, `asset.preset`; later layers named | Package C; owner for ordering vs "no deferrals" | proposed by D1, agreed with changes by S2: narrow first SDK (raster.effect, asset.preset, pure text.checker) with every replacement gate kept; owner to confirm against "no deferrals" |
| X2 | W07 | `text.checker` can be a pure call returning fixes as data, so the text pair could start after E3 instead of F5 (`roadmap.md:86`, `:178`) | W12 source test, then package D | partly resolved by W12, narrowed by R1 (DC025: checking an exported PDF tag tree needs writer output, so not every checker is a pure call over a slice): the checker is a pure call over admitted slices returning findings and fixes as data; a private trial after E3 is viable once both hosts meet native prerequisites (writable WordCraft fork, private drafts, DesignCraft L1). Official Text gate stays after F5 unless the roadmap changes |
| X3 | W07 | Tile, time and channel should be work, not authority; otherwise pools instantiate per tile (`engine.md:693`, `:745-751`) | W09 M2 | partly resolved, measured: fresh instance per 4K tile passes only with the pooling allocator (3.59% vs 7.01% on-demand), and dirty pages fail both. Lead check: `engine.md:615` builds Wasmtime without the pooling allocator and `engine.md:750` requires a fresh instance for any narrower tile, time or channel grant, so the guarded config as written fails M2 and dirty memory fails under any allocator. Supports X3: make tile, time and channel work, not authority, or add pooling to D115 |
| X4 | W07 | Replay on Wasmtime with fuel; defer pinned wasmi (`engine.md:2048`). H1: Wasmtime docs say fuel differs across platforms unless `memory_init_cow` is off, so a replay profile must disable it. wasmi 2.0 does have a first-party changelog claiming about 2.2× geomean over 1.0 | W09 M1, M4 | supported, measured (W09, B2 G5: replay must fix the CoW setting and record it, since fuel differs by 65,538 across settings): fuel within 1.036× of epoch on 5 kernels; wasmi 7–15× slower than Wasmtime, so wasmi only for offline replay if at all. Determinism with CoW off is B2 G5 |
| X5 | W07 | "One package, many hosts" holds only for Processors and projection-only Providers. 16 of 22 first proofs reuse bytes | P5 wording | resolved 13:21 by O1 (source): holds as the launch promise for unchanged executable entries under equivalent projections. W07's 16 of 22 counts planned reuse rows, not identity in 16 hosts or a success rate. Caption and story editors stay per-host entries; result handoff needs a verified transfer |
| X6 | W07 | A shader-only effect cannot export on a GPU-less runner unless a CPU twin is required (`00-spine.md:247` vs `:474`) | Package B | open |
| X7 | W07 | The 2,500-line adapter target is already exceeded on paper by both video hosts (`adapter.md:1840-1843`) | Package A seam sizes | narrowed by D1 and S2 (paper arithmetic): EffectCraft about 2,260 lines, FilmCraft about 2,515, just over the 2,500 cap; unverified until code exists |
| X8 | W08 | Product cataloguing is over-invested before Suite | Lead | narrowed by steering: no standalone cataloguing workers; evidence work rides with host batches |
| X9 | W08 | P4 should narrow to one decision: is the compute-graph wire type also the author-facing chain IR | Package C | resolved 13:21 (C2 and S1 agree): the per-request `Plan` is the compute wire, not the author IR. Open part is Q17: host-native editable graphs and code-free graph assets first; a shared `Recipe` only if the Mosaic test (MN144, TG137) shows a gap or duplicated code. Code-first is fine as order for the first proof; cutover of a host whose parity needs editable code-free graphs waits for them ("no deferrals") |
| X10 | W08 | D3 bit-exact promise conflicts with `cranelift_nan_canonicalization(false)` (`engine.md:622`) | Package B (Q2) | resolved 13:30 by B2 G4 (measured): promise bit equality for finite outputs only, which held across all three engine configs; NaN payloads stay unspecified, because canonicalization costs +126.6% on glow |
| X11 | W08 | Full source joins only where a writable mirror exists | Lead | narrowed by steering: read-only hosts still get source seams at their pinned checkout |
| X12 | W01 | Keep the 22 hosts. ArtCraft is a deferred research candidate; TokenCraft, AutoCraft, CraftHub, launcher and wiki are not hosts | Lead | accepted |
| X13 | W01 | NoteCraft sample is 86 scripts from one macro ecosystem; StencilCraft mixes cutting and prepress; Craft Anything has only VS Code references | Package A, P5 open questions | open |
| X14 | W08 | Seven hosts already ship plugin runtimes in tree; the clean video trees have no kit link; both video hosts have headless CLIs | W10, W11 | partly resolved: W10 shows the kit can link by canonical URL plus SHA without pushing; W11 confirms 7 Wasm guest trees and 2 production Boa hosts, and that CLI renders bypass registration. Remaining: Base resolution (N2) |
| X15 | W06 | Captions can enter before the proposed export stage: `seq_canvas` and `plan_frame` already add captions and `Pipeline::frame` may bypass `finish` (FilmCraft 05825bc05f5a). Split picture and caption stages before an export processor | Package A, P5 FilmCraft plan | open, source |
| X16 | W06 | A placement whose definition is missing disappears from routing and execution (`has_standard_effects`, `gpu_chain`, `item_layer_ex` filter by `EffectInstance::def()`). Missing-plugin recovery needs F-31 preservation and old-reader refusal | Package A | open, source |
| X17 | W06 | Failed transition sides become blank, interpolation keeps the first picture, `video_frame` substitutes neighbours. Contract distinguishes empty, missing, pending and denied; source does not | Package A, package D refusal tests | open, source |
| X18 | W06 | `layers@1` offered but `ItemEnv::track` takes a track position and excludes temporal predecessors (PR049, PR057, PR063) | Package A | open, source |
| X19 | W06 | Caption sidecar is written before the encoder starts and `Out::create_path` truncates the primary; web `Saves::flush` can submit last bytes twice. No reversible publishing transaction | Package B writer path | open, source |
| X20 | W06 | Native `extract` skips locked tracks; ripple has undo but no ex-ante authorization (PR017, PR003) | Package A | open, source |
| X21 | W06 | MP4/MOV builds one program audio track; numbered EXR writer takes RGBA8. Format names do not establish stems or float output | Package B | open, source |
| X22 | H1 | caniuse (opened 13 Dec) lists JSPI in Chrome 137+, Firefox 153+ and Safari 27+. W07 called browser session entries premature because Safari lacked it. D48 and the web session-entry restriction (`00-spine.md:204-206`) may be reopened, pending a real browser probe this machine cannot run | Package C, P5 open question | open, public |
| X23 | W09 | Planning is 9 ns, but an unfused three-pass host graph runs 2.37× a fused native loop. The graph path loses to one guarded Wasm call unless the host tiles or fuses | B2 G1 independent check (Sol), then package C | resolved 13:30 by B2 G1 (measured): tiling alone leaves the graph at 1.71× fused native, so a host graph must fuse kernels or offer a custom kernel; it still beats guarded Wasm (1.84×). Halo must be derived, not authored: 1,039 wrong pixels from an undersized halo |
| X24 | W05 | `run_effect_stack` drops an enabled effect whose spec is missing (`find` filter, pipeline.rs:906–916) and `run_slot` returns the input on failure, clearing the error on a later success (725–732). Contract requires a result or fault for every occurrence | Package A | open, source |
| X25 | W05 | `parent_fixes` returns empty for a singular matrix and `set_parent` assigns before the fix (EC S-32). Compensated parenting needs a fallible all-or-nothing result | Package A | open, source |
| X26 | W05 | `collapse_undo` truncates the whole later undo suffix; tracking writes frames before finish (S-19). Interleaved user edits are lost | Package A | open, source |
| X27 | W05 | `set_key` copies prior easing and flags; `KeyRef` is a tick (S-07, S-03). Key identity does not survive a move | Package A, SDK §7.7 | open, source |
| X28 | W05 | `from_json_repaired` deserializes before checking; autosave writes direct `to_json_compact` (S-05). A checked save alone cannot protect recovery | Package A, with W10 U7 | open, source |
| X29 | W05 | `replace_project` clears instance IDs; unoverridden mirrors read tick zero (S-35, S-36). Occurrence overrides are not durable | Package A | open, source |
| X30 | W05 | `FrameKey.id` omits revision and `run_chain` returns an input clone on a deferred miss (S-11, S-12). Revoked or stale work can reach display or export | Package B | narrowed by K1 (measured probe): adding the revision is not enough, because revocation can happen at the same revision after a correct lookup. Partition cache by authority generation and recheck at fill and at handoff |
| X31 | W05 | Queue rows clone the project at execution, not enqueue (S-39); `lights_at` returns many but `comp_scene` takes the first (S-24); masked vs source differs by route (S-21) | Package A | open, source |
| X32 | C1 | `ui.md:191` edit has no base revision: an action captured at N commits after undo to N−1. Proposed single-use `Act` token bound to revision plus document identity; EC state id is an address and passes after undo then redo | Package C, D119 | narrowed by P1 (source): bind the displayed action to the transaction base explicitly; the token needs its own invalidation (DesignCraft restores the exact revision and identity after undo, redo and cancel; selection changes without a document edit) |
| X33 | C1 | egui `Tooltip` and `Debug` layers paint above `Foreground` dialogs, so plugin pixels can cover the consent button. Proposed rule: no plugin pixels in any window while a consent sheet is open | P1 pairing (Astra), package C | resolved 13:26 by P1 and W11 (source): consent needs a host-owned decision surface with exclusive input routing and no overlapping guest layer; C1's "no plugin pixels anywhere" rule is neither necessary nor sufficient across deferred viewports |
| X34 | C1 | All four traced apps drop or rewrite unknown panel keys on layout load; DesignCraft shows Info for any unknown id. Saved panel place and missing-plugin placeholder move into layer 1 | Package A | open, source |
| X35 | C1 | `adapter.md:1169` cites an EC `PanelKind::Plugin` absent at c365cc90aa69 | P5 doc fix | confirmed by H2: no `PanelKind::Plugin` or `PlaceId` at c365cc90aa69; count `Plugin(PlaceId)` as new adapter work in every app |
| X36 | W11 | Replaced systems already reach the network: the EC script Socket bridge can open TCP (`crates/script/src/socket.rs:1–29@c365cc90aa69`) and FigCraft's sandbox grants HTTP (`crates/plugin/src/sandbox.rs:677@3edf3755897f`). Goals say never lose a capability the replaced system had; RULES and goals say plugins get no network. Conflict for the purge | Owner question (P5 open questions); joins must mark such rows `blocked` (validator enforces) | open, source, owner call |
| X37 | W11 | Craft Anything's plugin check error branch sets `passed` to true (`crates/ai/src/rebuild/kinds/plugin_check.rs:52–61@b8be97a8ce47`); a failed check reports success | A2 Craft Anything join; app owner | open, source |
| X38 | R2 | Join acceptance tests mostly check refusals and bookkeeping, so a do-nothing plugin passes (7 of 14 unblocked EffectCraft rows sampled). Applies to every study until checked | Validator counts `acceptance_without_null`; F1 rewrites EffectCraft; R1 checks the text joins; then make it an error | resolved 13:38 for EffectCraft (F1) and the four text studies (T1, T2): every unblocked row states a differing null outcome. A2's studies already had them, but R4 shows they can still be wrong (X44). R5 re-reviewing the text rewrites. Validator still counts; switch to an error after A1 lands |
| X39 | R2 | `scene@1` is withheld (`sdk.md:421`), so AE019 Element 3D cannot render models matching the comp camera; 11 rows need host camera and light reads. AE083 Automation Blocks may be a design gap (EC already meters scripts, E-18), not a policy block | Package C (D1), F1 | open, source |
| X40 | R1 | W12 named operations no chapter defines (`text.replace`, `text.rewrite`, `text.layout`, `text.field` and others; 64 uses) as if they existed | Fixed by rule: `xtask joins` now requires every operation not marked `missing:` to be a backticked term in the SDK chapters; the lead prefixed the 64 uses | resolved 13:29, enforced |
| X41 | B2 | Live audio with epoch interruption on a non-real-time Linux desktop misses a 100 µs block bound (max 2.87 ms; 1,269 of 135,000 slots coalesced). A live audio worklet cannot promise glitch-free output on this class of machine | Package B; D85 stays offline-only until a real-time host is measured | open, measured |
| X42 | K1 | Two SDK signatures accept wrong calls: `apply_preset` type-checks inside a `Tx` whose access set is empty (`sdk.md:716–721`), and `pick_save` returns `Option<FileRef>` that can be read (`sdk.md:4233–4239`). Proposed: one registry generates SDK bounds and the wire dispatcher; split live `FileInput`, single-use `Destination`, inert saved reference | Package C | open, measured (type-check probe) |
| X43 | C3 | A plugin text field under IME composition survives a host undo and later commits over the undone value (WordCraft `text.rs:1077–1080`); DesignCraft fields expose uncommitted IME text (egui `builder.rs:1545`). Proposed Rule K: plugins never receive key, text or IME events and own no shortcut; defer `text_field` from layer 1 until `undo_chord_during_plugin_field_preedit` passes in every app; craft-libs ends composition on foreign commands and value refresh | Package C, craft-libs | open, source |
| X44 | R4 | Templated joins pass the validator but are half wrong (A2's NoteCraft, CADCraft, SolidCraft ×2, Craft Anything). Validator now reports `distinct_shapes`; A2 studies show 6–17 vs 79–95 for hand-traced ones | Rewrites W1 and W2; R3 for the other five A2 studies | open, measured by review |

## Progress measures

| Measure | Now |
|---|---:|
| Decisions resolved this engagement | X12 accepted; X9 and X5 resolved; X4 supported by measurement; X3, X14, X2 partly resolved |
| Objections open | 29 of 39 (28 open, 1 contested); 2 resolved (X5, X9), 1 confirmed (X35), 1 accepted, 1 supported, 3 partly resolved, 2 narrowed |
| Host studies with a validated join | 15 of 24 by validator (EffectCraft, the four text studies, and A2's ten); meaning reviews show 20–37% sampled-row error in the first five, rewrites running |
| Corrected or blocked product claims | 24 (StencilCraft: 23 corrected, 1 replace) |
| Measured runtime results | 5 (W09 M1–M5) plus 1 symbolic IR probe (C2) |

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
| 13:13 | W05, W09, W10 integrated. X3 partly resolved (pooling needed), X4 supported, X14 partly resolved, X23–X31 added. Lead found the FilmCraft egui pin in `work/main/egui`; `cpal` has no local copy (Q14). Policy: fetching an app's own locked dependency into an isolated cache under ~/.cache is allowed for metadata only; no build scripts, no third-party execution. |
| 13:15 | C1 and C2 integrated; X32–X35; X9 proposed NO. C2 probe copied into `probes/c2-recipe/` with its unwraps and indexing panics replaced by errors (8 tests, clippy and fmt pass). Launched N1 (Luna), N2 (Sol), P1 (Astra), H2 (Haiku), S1 (Sol). Active 14: W11, W12, A1, A2, D1, L1, E1, O1, B2, N1, N2, P1, H2, S1. One slot kept for Q15 on D1 delivery. |
| 13:16 | H2 integrated: W05 and C1 citations hold (0/25 and 1/22 missing); X35 confirmed. Active 13. Q16 launched as Q1A (Astra). |
| 13:17 | W12 integrated: first 4 canonical joins validated by the lead (400 rows, 63 seams) and installed. X2 partly resolved. Active 13; R1 launched for Q12 on W12. Active 14. |
| 13:18 | N1 integrated: EffectCraft join validated by the lead and installed (5 of 24). R2 (Opus Medium) launched for its meaning review. Active 14. |
| 13:21 | S1 integrated. X9 resolved: Plan is not the author IR; Recipe question moved to Q17. Probe gaps recorded; probe unchanged. Active 13. |
| 13:23 | W11, O1, E1, R2 integrated. X5 resolved; X14 narrowed; X36 (existing network use vs no-network rule, owner call), X37, X38 (do-nothing plugins pass acceptance), X39 added. Validator now checks scopes against permission families, requires blocked for guest network, and counts acceptance cells without `null:` (a75a7e0, 948cfad). Launched K1 (Astra), M1 (Sol), F1 (Sol). Active 12: A1, A2, D1, L1, B2, N2, P1, Q1A, R1, K1, M1, F1; Q15 held for D1. |
| 13:24 | Launched C3 (Opus Medium) and H3 (Haiku). Active 14 with Q15 held for D1. |
| 13:29 | D1, N2, P1, H3, R1 integrated. X33 resolved, X32 narrowed, X40 added and enforced. Lead resolved both app graphs online under exact locks (Base dependency half measured). Validator now rejects undefined operations; 64 uses in installed joins prefixed `missing:`. S2 launched for Q15. Active 10. |
| 13:29 | Launched T1 (Opus Medium) and T2 (Luna) to rewrite the four text joins. Active 12: A1, A2, L1, B2, Q1A, K1, M1, F1, C3, S2, T1, T2. |
| 13:30 | B2 and Q1A integrated. X10, X23 resolved by measurement; X4 amended (fix CoW in replay); X41 live audio jitter added. Q2 and Q16 done. Build slot free. |
| 13:31 | A2 joins installed (15 of 24 validated). K1 integrated: X30 narrowed, X42 added. R3 (Luna) and R4 (Opus Medium) launched to review A2. Active 10: A1, L1, M1, F1, C3, S2, T1, T2, R3, R4. |
| 13:32 | BM1 (Astra) launched for benchmarks and rejection criteria. M1 integrated. Active 10: A1, L1, F1, C3, S2, T1, T2, R3, R4, BM1. |
| 13:32 | S2 integrated: D1 amended (keep D179 registry check), X7 narrowed (FC 2,515 lines), X1 proposed. Entry point draft written at plan/README.md. Active 9: A1, L1, F1, C3, T1, T2, R3, R4, BM1. |
| 13:33 | C3 integrated: X43 (IME under undo) with proposed Rule K. AM1 (Sol) launched for chapter amendments. Active 9: A1, L1, F1, T1, T2, R3, R4, BM1, AM1. |
| 13:37 | T1 and R4 integrated; T1 text joins installed; X44 added; validator reports `distinct_shapes`. Launched W1 (Astra) and W2 (Opus Medium) for the R4 rewrites. Active 9: A1, L1, F1, T2, R3, BM1, AM1, W1, W2. |
| 13:38 | T2 integrated and installed; all four text joins have null outcomes. R5 (Sol) launched to re-review them. Active 9: A1, L1, F1, R3, BM1, AM1, W1, W2, R5. |
| 13:38 | F1 integrated; EffectCraft join installed with null outcomes. X38 resolved for six studies. Active 8: A1, L1, R3, BM1, AM1, W1, W2, R5. |
| 13:39 | R3 integrated. W3 (Astra) launched for GridCraft, MailCraft and PT132. Steered A1 with the tightened join rules and the X44 templating finding (its scratch uses a generator script). Active 8: A1, L1, BM1, AM1, W1, W2, R5, W3. |
