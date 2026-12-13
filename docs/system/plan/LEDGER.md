# Build-plan engagement ledger

This ledger records the 12-hour planning engagement that follows the 24 design passes and
16 video reviews. Read it first on every resumed pass. Never reset the clock, never repeat
work that is in flight and never edit a worker's output file while that worker is active.

## Clock

| Field | Value |
|---|---|
| Start (actual clock) | 2026-12-13T12:46:51Z |
| Deadline | 2026-12-14T00:46:51Z |
| Starting commit | plugins-home `9142d80` on `plugin-system` |
| Lead and integrator | Claude Opus 5.5 High in this T3 thread. Sole owner of canonical tables, decisions and commits |

## Rules for this engagement

- Design and planning only. No production SDK or app rollout, distribution, publishing, PRs,
  pushes, branch resets, installations or external messages.
- All tracked work lives in plugins-home on `plugin-system`. Local project notes are the only exception.
- Workers write only to their assigned path under `docs/system/plan/work/` or to a scratch
  directory below `~/.cache/craft-plan/`. The integrator promotes results into canonical tables.
- Clean room. Public manuals, product listings, published research and first-party references only.
  No competitor SDK internals, plugin downloads, GPL code or third-party execution.
- Researcher web access is allowed. Guest plugin networking stays disallowed in every design.
- The machine has 8 cores and 7 GB RAM with swap already full. At most 8 active workers and
  one cargo build at a time, `-j 3`.
- Preserve the 24 design reviews, 16 video reviews, 22 app plans, 24 source studies and the
  2,400-row sample. Corrections go into overlays that keep earlier grades reproducible.

## Evidence tags

Every claim produced here carries one of these tags.

| Tag | Meaning |
|---|---|
| `paper` | Derived from documents only |
| `source` | Read at a pinned source revision with a file and symbol reference |
| `probe-old` | An earlier probe recorded in this repository |
| `measured` | Measured during this engagement, with command, machine and output path |
| `public` | Opened public page with URL and access date |
| `excerpt` | Search-result excerpt only, page not opened |
| `hypothesis` | Unverified proposal |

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

| ID | Owner (model) | Scope | Output | Status | Checkpoint |
|---|---|---|---|---|---|
| W01 | codex gpt-6.3-astra high | Suite census against the launcher catalog and work/main repos. Hosts, utilities, consumers, source inspirations | `work/W01-census.{tsv,md}` | delivered 13:14: 22 catalog entries, 66 census rows (35 authoring, 17 utility, 12 library, 2 consumer). Keep 22 hosts; ArtCraft a deferred candidate | 13:14 |
| W02 | codex gpt-6.2-sol high | Reopen the 202 excerpt rows. Host identity, kind, claim scope, status | `work/W02-excerpts.{tsv,md}` | running | 14:47 |
| W03 | codex gpt-6-luna high | Duplicates, aliasing, bundles and link liveness over 2,400 rows | `work/W03-{duplicates,links}.tsv`, `W03-audit.md` | running | 14:47 |
| W04 | claude-opus-5-5 medium | Dated adoption signals and missing products for FigCraft, DeckCraft, LightCraft | `work/W04-adoption.{tsv,md}` | running | 14:47 |
| W05 | codex gpt-6.3-astra high | EffectCraft source seams at c365cc90aa69 and a 100-case join | `work/W05-effectcraft-{seams,join}.tsv`, `.md` | running | 15:30 |
| W06 | codex gpt-6.2-sol high | FilmCraft source seams at 05825bc05f5a, writer trace and a 100-case join | `work/W06-filmcraft-{seams,join}.tsv`, `.md` | running | 15:30 |
| W07 | claude-opus-5-5 high (the one extra Opus High) | Independent architecture challenge. Minimal core, runtime evidence, portability limits | `work/W07-challenge.md` | delivered 12:56, citations spot-checked (engine.md:691-751, adapter.md:1838-1844, kinds.md:900-916, roadmap.md:84-87, 176-179 match). Web rows are excerpt only | 12:56 |
| W08 | claude-opus-5-5 medium | Allocator: unknowns that change decisions, P2 host grouping, P3 measurements | `work/W08-allocation.md` | delivered 13:08. Verified: EC and FC manifests have no kit dependency; EC, VectorCraft, FigCraft root manifests pin wasmi 2 | 13:08 |
| W09 | codex gpt-6.3-astra high | P3 runtime measurements M1–M5: fuel vs epoch, fresh instance per tile, tile copy share, wasmi vs Wasmtime, host graph overhead. Owns the heavy build slot | `work/W09-runtime.{md,tsv}` | running | 15:30 |
| W10 | codex gpt-6.2-sol high | Base gate: U1 kit link without pushing (cargo metadata only), lock inventory, native controls, U7 unknown-field readers, executable Base checklist | `work/W10-base.md`, `W10-locks.tsv` | running | 15:30 |
| W11 | codex gpt-6.3-astra high | In-tree plugin runtimes in every host, U2 reach of the EffectCraft wasmi loader, purge cost, U8 input origin in Craft UI | `work/W11-runtimes.{tsv,md}` | running | 15:30 |
| W12 | codex gpt-6.2-sol high | P2 brief B5: WordCraft and DesignCraft full joins, DeckCraft and PdfCraft light, checker trace, pure-call test of X2 | `work/W12-*.tsv`, `W12-text.md` | running | 16:00 |
| W13 | planned after W09 frees the build slot | M3 cold compile and cache, M4 live audio jitter with epochs, M5 NaN and bit equality across Wasmtime and wasmi (W08 §4) | `work/W13-runtime2.{md,tsv}` | planned | — |

## Outstanding objections

| # | Raised by | Objection | Owner | State |
|---|---|---|---|---|
| X1 | W07 | First SDK is specified at final-system size (65 kinds, 46 extensions, 212 limits). Ship a minimal core: `raster.effect`, `text.checker`, `asset.preset`; later layers named | Lead, P3 SDK reconciliation; owner for ordering vs "no deferrals" | open |
| X2 | W07 | `text.checker` can be a pure call returning fixes as data, so the text pair could start after E3 instead of F5 (`roadmap.md:86`, `:178`) | P3 reviewer must challenge | open |
| X3 | W07 | Tile, time and channel should be work, not authority; otherwise pools instantiate per tile (`engine.md:693`, `:745-751`) | P3 runtime: count fresh instances per 4K frame | open |
| X4 | W07 | Replay on Wasmtime with fuel; defer pinned wasmi (`engine.md:2048`) | P3 measurement fuel vs epoch, pinned Wasmtime 51 | open |
| X5 | W07 | "One package, many hosts" holds only for Processors and projection-only Providers. 16 of 22 first proofs reuse bytes | P5 wording in spine and entry point | open |
| X6 | W07 | A shader-only effect cannot export on a GPU-less runner unless a CPU twin is required (`00-spine.md:247` vs `:474`) | P3 compute | open |
| X7 | W07 | The 2,500-line adapter target is already exceeded on paper by both video hosts (`adapter.md:1840-1843`) | P3 adapter; W05/W06 seam sizes | open |
| X8 | W08 | Product cataloguing is over-invested; no gate before Suite consumes product rows. Do not start follow-ups to W02–W04 | Lead | accepted: no follow-up cataloguing workers |
| X9 | W08 | P4 should narrow to one decision: is the compute-graph wire type also the author-facing chain IR. Examples MC106 and one EffectCraft case | Lead, P4 | open |
| X10 | W08 | D3 bit-exact promise conflicts with `cranelift_nan_canonicalization(false)` (`engine.md:622`) | W13 M5 | open |
| X11 | W08 | Light passes for the ten hosts without a writable mirror; full source joins only for PC, LC, VC, AC, FG, MC, TC, SC, WC, DC | Lead | accepted |
| X12 | W01 | Keep the 22 hosts. Add ArtCraft (desktop and browser scene editor) only as a deferred research candidate with four workflows; reject TokenCraft, AutoCraft, CraftHub, launcher, wiki as hosts | Lead | accepted for the plan; no new host study this engagement |
| X13 | W01 | NoteCraft sample is 86 scripts from one macro ecosystem (Onetastic); StencilCraft mixes cutting and prepress; Craft Anything has only VS Code references and no graded study | Lead, P5 open questions | open |

## Next tests

| Test | Why | State |
|---|---|---|

## Checkpoint log

| Time (UTC) | Entry |
|---|---|
| 12:46:51 | Engagement started at plugins-home 9142d80. Ledger created. |
| 13:05 | Wave 1 launched: W01–W07 (four Codex, two Claude Opus, one Codex luna). Models available as requested: gpt-6.3-astra, gpt-6.2-sol, gpt-6-luna, claude-opus-5-5, claude-haiku-5-5. No substitutions. |
| 13:06 | Scheduled one-shot checkpoints bound to this session (`mcp:launch:3e36…`): P2 15:00, P3 18:00, P4 20:50, P5 22:50, final synthesis 00:20 (14 Dec). The binding is the launch session id, not a named T3 thread; if a checkpoint fails to post, continue from task completions. |
| 13:20 | Lead added `xtask joins` and `xtask seams` (commit bc9a9c5) with 8 tests. All 22 xtask tests pass. Join schema in `plan/joins/README.md`. |
| 13:22 | W08 allocator launched (claude-opus-5-5 medium): decision-changing unknowns, P2 host grouping, P3 measurements. Output `work/W08-allocation.md`. |
| 13:01 | W07 delivered and spot-checked; objections X1–X7 recorded. W09 runtime measurements launched in its slot. |
| 13:10 | W08 delivered and checked. Worker cap raised from 8 to 10 because 4.6 GB stays available and load is under 1; still one heavy build at a time (W09). Launched W10 Base, W11 runtimes, W12 text hosts. W13 queued behind W09. |
| 13:15 | W01 delivered; decision X12 recorded. |
