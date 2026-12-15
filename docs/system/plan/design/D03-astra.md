# D03 · Astra's independent position (A1)

**15 December 2026 · Astra 6.3 High, task A1, returned through T3.** Recorded by Fable as delivered. Only the link
form changed: absolute local paths became repository-relative paths. Astra wrote this without seeing
[Fable's position](D03-fable.md). The joint reading is in the [merge record](D03-merge.md). Back to the
[queue](QUEUE.md).

---

**Verdict: revise before accepting the advanced contracts.** I support the private three-profile proof and the
existing preservation, authority and writer obligations. I withhold acceptance of the general temporal read
contract, offline variation adoption and layered transition output pending A1-O1 to A1-O3 below.

**Evidence.** Read-only source inspection on 15 December 2026. Home `94b0c679562d`, EffectCraft `212e73e0a0af`,
FilmCraft `9a5b06ca4b9f`, PhotoCraft `f488dbacd4bb`, kit `7c9c70be34e1`, library mirror `51a9d4eea55d`. Selected
working files matched HEAD. The kit currently contains `ext-core` and `ext-store`. The consuming locks select other
library revisions, including multiple revisions in EffectCraft. An old PhotoCraft comparison failed on missing
promisor blob `28d640225fd4`; current source was readable. No builds, execution or performance measurements. All
results below are source observations, inferences or proposals. No delivery credit.

## 1. Three native traces

Paths are relative to each named repository.

### EffectCraft: a transition between independently animated layers

**Observed.** `crates/engine/src/cmd/effect.rs:274` resolves an effect, constructs a property group and appends it
inside `Session::edit`. `crates/render/src/pipeline.rs:1641` `content_buf_timed` can return a cached buffer before
executing the stack. On a miss it evaluates `effect_source` and `apply_effects_timed`. `run_effect_stack` at 822
collects resolved static specs with `filter_map` at 913. `crates/render/src/fx_host.rs:70` returns a peer's source
or content, missing its final placement and opacity.

The CPU `draw_comp` at 761 and `crates/gpu/src/walk.rs:113` independently walk visible layers, handle collapse and
quantize after contributions. GPU `draw_resident_fx` at 337 has its own eligibility checks.
`crates/ui-egui/src/frames.rs:2152` can satisfy a request from disk before `render_guarded`. GPU display and CPU
rendering converge on viewer frames consumed by `app/viewer_frames.rs:172`.

Writers diverge.

- `crates/engine/src/cmd/comp_more.rs:273` renders PNG directly through `Session::render` and `write_output`.
  Clipboard is another destination.
- `crates/engine/src/render_queue.rs:429` → `crates/host/src/lib.rs:35` `FileExporter` →
  `crates/export/src/lib.rs:311` routes sequences, GIF, WebM and movies. `crates/export/src/pipeline.rs:928` can
  hand GPU YUV420 directly to `encode.rs:396`. Sequence `skip_existing` can omit rendering.
- `crates/engine/src/cmd/frame_export.rs:50` `isolate` renders the whole comp, then solos each layer and resets
  its blend and opacity for PSD/EXR. A two-layer result cannot generally survive that decomposition. Lottie uses a
  separate structural exporter.

**Proposal.** Introduce a native pair occurrence before both layer walks and cache lookup. Resolve adjacent Normal
2D endpoints independently through masks, effects, placement and opacity on transparent black. Consume the pair
once at the incoming position. Quantize once there. Reject unsupported backdrop dependencies. A layered export
needs a declared combined baked layer or explicit refusal.

### FilmCraft: five-frame processing on a reversed or held clip

**Observed.** `crates/engine/src/commands.rs:3855` `effects.apply` appends an instance inside `edit_sequence`.
`crates/project/src/track.rs:194` separates `source_time_at` from `effect_time_at`. A hold can freeze the picture
while parameters continue moving. Reverse uses the instant before the mirrored boundary.
`crates/render/src/lib.rs:726` `video_source_time` additionally snaps reversed decode requests. `media_image` can
fall back to one frame when interpolation fails.

`seq_canvas` → `item_layer_ex:598` → `base_layer`/`media_image` → `mask::apply_effect` → opacity masks →
transformed picture → blend. `crates/render/src/vfx.rs:122` `ItemEnv::frame` adds seconds in timeline time,
rebuilds the prefix with `env: None`, and explicitly skips earlier temporal effects. `vfx/temporal.rs:38` `echo`
silently omits absent neighbours.

`crates/ui-egui/src/frames.rs:1620–1689` uses rendered preview files before `plan_frame` or `try_monitor_rgba8`.
The monitor can show a nearby frame. GPU `crates/render/src/plan.rs:261,527` chooses a supported chain or a
CPU-rendered layer. The new `transitions::apply_timed` at `crates/render/src/transitions.rs:55` already reverses
native inputs and progress.

`crates/export/src/pipeline.rs:288` can return GPU `render_rgba8` before `finish`. Other routes use GPU float or
CPU `render_sequence`. `job.rs:125,482,580,686` renders batches, encodes and drains MP4/MXF/Matroska writers.
`run.rs:130,241–285` separately writes GIF and image sequences. `crates/engine/src/keyboard.rs:624` exports a
program still directly or a raw source still. `crates/engine/src/previews.rs:689` writes SDR ProRes previews.
`export_tools.rs:565` writes the caption sidecar before export.

**Proposal.** Replace temporal re-entry with host resolution of a bounded upstream dependency graph. Preserve exact
source brackets, occurrence, effect clock and prefix separately. Refuse missing required support. Include preview
files, direct GPU output, stills and sidecars in qualification. Leave sound and duration unchanged.

### PhotoCraft: selection-bound local generation

**Observed.** `crates/engine-core/src/cmd/edit_menu_cmds/content_aware.rs:427` supplies a useful native control.
It snapshots the source, checks group locks, computes a bounded selection window in `content_aware_plan_with`,
runs cancellable `fill_owned`, then `apply_content_aware_fill:592` creates a raster layer, multiplies alpha by
coverage and inserts above the source inside one edit. `crates/engine-core/src/jobs.rs:2369` checks document
identity and snapshot pointer and restores the intended layer context. `session/execute.rs:334` owns history.

`crates/ui-egui/src/canvas/gpu_canvas.rs:951` chooses GPU composition or CPU `render_cached`.
`crates/compose/src/render.rs:54,65` can reuse a prefix. `apps/photocraft/src/services.rs:183` `save_through` calls
`encode_with`, commits and writes atomically. `crates/io/src/lib.rs:1333–1513` checks scratch health and
dispatches native document plus previews, layered PSD/PSB, TIFF, ORA, PDF or flat bands. `file_cmds/export.rs:84`
and `video_cmds.rs:687` separately export isolated layers and frames.

**Proposal.** Adopt actual generated pixels as an ordinary editable raster layer with a separate editable coverage
mask. Keep alpha independent of selection so coverage applies once. Clear pixel storage outside authorized result
support. A private preview must never enter the live layer stack, prefix cache, autosave or exports.

## 2. Small common contract

**Proposal.** Make the reusable unit a typed operation with checked inputs, an execution phase and an explicit
result consumer. Keep kind and slot contracts for discovery and compatibility. Derive permissible operations,
scheduling and limits from the registered phase. Keep shapes as author documentation and generated trait
families. Remove the independent nine-shape dispatch requirement in D1 §2. A provider already spans multiple
execution contexts, and an asset executes none.

Illustrative Rust signatures, with generated codecs and authority bounds omitted.

```rust
trait Raster: Entry {
    type Inputs: Ports;
    fn plan(cx: PlanCx<'_>, inputs: Self::Inputs,
            params: &Self::Params) -> Result<Plan>;
}

enum Sample {
    Current,
    LocalFrame(i32),
    SourceOrdinal(i32),
    SourceTime(RationalTime),
    Anchor(RationalTime),
}

impl Graph<'_> {
    fn read(&self, port: Input, at: Sample,
            stage: Stage, edge: Edge) -> Result<Image>;
    fn child(&self, id: ChildId,
             ports: &[NamedImage]) -> Result<Image>;
    fn kernel(&self, id: KernelId,
              inputs: &[Image], args: Args) -> Result<Image>;
}

fn run(cx: RunCx<'_>, inputs: &[Tile<'_>],
       output: TileMut<'_>) -> Result<()>;

trait Job: Entry {
    fn run(cx: &mut JobCx<'_>,
           args: &Self::Params) -> Result<JobEnd>;
}

impl JobCx<'_> {
    fn infer(&mut self, model: Model,
             inputs: &[TensorInput<'_>]) -> Result<TensorResults>;
    fn offer_choices(&mut self, target: ImageTarget,
                     choices: Vec<LayerCandidate>) -> Result<JobEnd>;
}

struct LayerCandidate {
    pixels: RasterSource,
    mask: CoverageSource,
    origin: PixelPoint,
    provenance: GenerationRecord,
}
```

`offer_choices` is initially a PhotoCraft-specific final Job result, extending D181's review-before-adoption
precedent. Each candidate is immutable. The host can accept exactly one or discard all after the guest returns. No
generic transaction handles cross into a panel.

```rust
trait NativeSlot {
    fn capture(&self, use_: Use) -> Result<Snapshot>;
    fn resolve(&self, snapshot: &Snapshot,
               need: Need) -> Result<ResolvedInput>;
    fn adopt(&mut self, checked: CheckedDraft) -> Result<ChangeSet>;
}

trait Output {
    fn submit(&mut self, plane: Plane<Picture>) -> Result<Submission>;
    fn drain(self) -> Result<ConsumedCoverage>;
}
```

The kit owns validation, local consent state, generation checks, Wasmtime execution, scheduling, reservations,
graph lowering, cache eligibility and guarded settlement. Editors own native temporal meaning, placement, history,
actual codec inputs and rendering paths. A fourth host supplies typed sample blocks or geometry using these same
ownership rules without acquiring image semantics.

**Second deletion.** Replace D82's dedicated `Op::LayerAtlas` wire variant with ordinary resolved reads plus a
revisioned host packing kernel. Preserve `temporal.atlas` as SDK convenience, ordered rectangles, per-cell sampling
limits, duplicate sharing and the 32-sample bound. Withdraw this simplification if a real tiled consumer requires
dependencies or residency that ordinary reads cannot represent.

### Ownership and cost

| Object | Owner and lifetime |
|---|---|
| Snapshot, grant, occurrence | Editor captures on its owning thread. Kit binds immutable identity through completion. Host rechecks at delivery or commit |
| Plan, input leases, output | Compute workers hold checked inputs through last reader. Wasm slices exist only during a call. Output stays private until validation. Device allocations survive cancellation through fence completion |
| Cache | Host owns immutable planes and complete dependency identities. Each consumer receives a fresh checked lease. Evict when unreferenced. Cancellation detaches one waiter |
| Model and candidates | Dedicated Job instance owns temporary tensor handles. Host retains sealed candidates under one bounded review generation. Cancel, expiry, changed inputs or revoke retire them. Adoption transfers selected native tiles to document history |
| Writer | Encoder owns submitted leases until consumption and drain. Broker owns the staged output set after durable handoff |

**Arithmetic, unmeasured.** Six 4K RGBA16F surfaces occupy 379.69 MiB. RGBA32F occupies 759.38 MiB. Five 272²
float inputs and one 256² output need 6.64 MiB per tile worker before copies, decoder storage and scratch. An
illustrative 1024² float crop, three float candidates and one float mask need 68 MiB before weights, activations,
transfers or history. Reserve peak simultaneous backing allocations, including retiring work. Apply backpressure
or refuse. A smaller tile cannot rescue global attention or reset cumulative device limits.

## 3. Probe verdicts and objections

**Graph transition: pass on paper within D129/D131.** Two chronological endpoints, explicit foreground/background
bindings, parent-owned progress and reusable same-package `Compound` with published lanes suffice. Preserve native
editable topology under X9. Independent child clocks, feedback and arbitrary peer packages remain unavailable.
FilmCraft must avoid reversing an already reversed native pair.

**A1-O1: layered delivery remains open.** Withdraw when asymmetric transformed translucent layers, a keyed child
and an untouched upper sentinel survive viewer, queue and reopened layered results, or the unsupported route
explicitly refuses before writing. Compare recomposed layers independently of the embedded composite.

**Five-frame effect: gap.** D82/D131 define strict brackets and distinct clocks. SDK §5.1.5 (`docs/system/sdk.md:989`)
leaves `frame(offset)` ambiguous between adjacent decoded pictures and adjacent presentation steps under reverse,
speed or holds. D130 feedback cannot repair an omitted temporal prefix.

**A1-O2: require a named neighbourhood basis.** Withdraw when a timestamp-labelled, variable-rate clip with an
earlier temporal effect distinguishes both bases under reverse, 2× speed, hold with animated parameters, shuffled
seeks and direct export. Warm and cold outputs must agree. Missing support must fail or follow the declared edge
rule.

**Offline generator: gap.** D123 supplies pinned graphs, tokenization, tensor edges and retained state. D140
supplies pixels and masks. `JobEnd` (`docs/system/sdk.md:2835`) lacks a sealed multi-candidate review result. A
checkpoint can commit a unit, making it unsuitable for staging alternatives. The existing inference profile also
needs a real compatible pipeline and timing qualification.

**A1-O3: require private choice custody.** Withdraw when three unequal results from a pinned local tokenizer, text
encoder, denoiser and decoder can be reviewed after guest teardown. Record seed, sampler, schedule, transforms,
graph digests and accepted pixels. Keep prompt retention explicit. Cancel, document replacement, changed
selection, revoked grant and failed allocation must produce zero edits. Acceptance creates exactly one undoable
layer and mask that reopen without the model. PC097/098 remain blocked as service integrations.

**Strongest competitor.** A universal editable graph with effects, jobs, widgets and writes as nodes offers one
debugger and reusable compositions. It fails at native history, trusted review, live audio and nondeterministic
adoption unless it recreates distinct execution and ownership protocols. The proposed narrower design pays for
explicit domain projections and cannot express a new host operation until an adapter implements it. That is an
honest portability limit.

## 4. Research priorities and irreversible choice

1. **Exact temporal and occurrence resolution.** Prove a common resolver against two nested placements, temporal
   prefixes, variable timestamps and concurrent preview/export. Stop when named bases and immutable input
   identities either suffice or require a richer map.
2. **Real offline inference and review.** Select a legally usable local pipeline, enumerate unsupported operators,
   peak CPU/device memory, cancellation boundaries and accepted-pixel fidelity. Stop at the first unrepresentable
   edge or a complete bounded execution.
3. **Unrequested: recoverability of layered decomposition.** Challenge whether a baked pair can preserve both
   recomposition and intended editing in PSD/EXR, including hidden content and masks. A negative result changes
   slot eligibility, export UI and the saved fallback contract.

**First irreversible choice.** Persisting a plugin-dependent document establishes identity and preservation
obligations before a public SDK release. Freeze occurrence ownership, opaque bytes, exact implementation pin and
unknown-record handling before the first durable placement write. The latest safe decision point for exact format
numbers is the prior-reader and recovery qualification against merged pins in W8 packages 14 and 16
(`docs/system/plan/work/W8-implementation-order.md:117`). Decide format policy earlier under ADR 0003. Until then
keep all experiments private and disposable. No approval or implementation authority is implied.
