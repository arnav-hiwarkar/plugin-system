# The adapter

12 December 2026 · Design, not yet built · Chapter of `docs/system/`, under [the spine](00-spine.md)

**Revision 2 · 12 December 2026.** Applies D51, D56–D93, D95–D99 and D101–D110 at the adapter boundary.
D109 and D120 govern live audio.

This chapter defines layer L4: the code each app writes, and everything the kit does so that code stays small. It
uses the spine's words and the kind names of its Appendix A. Its evidence is the one adapter that exists
([research/effectcraft-audit.md](research/effectcraft-audit.md): 4,357 lines in `crates/plugin`, a 494-row command
census, 1,538 lines of document projection in the engine and 498 changed files outside the crate), the seams of the
twelve local apps ([research/app-seams.md](research/app-seams.md)) and the existing adapter kit
([research/kit-audit.md](research/kit-audit.md) section 8). Nothing here is built. Every size is an estimate.

Other chapters own the detail of what this one names: [document-api.md](document-api.md) (the document traits),
[ui.md](ui.md) (slots and views), [persistence.md](persistence.md) (records), [permissions.md](permissions.md) (the
gate and `Authorized<T>`), [engine.md](engine.md) and [compute.md](compute.md) (runtime and execution).

Words this chapter adds:

| Word | Meaning |
|---|---|
| Port | A host trait the kit calls. An app implements only the ports its slots and extensions need |
| Medium | The app's buffer type for one family of Processor kinds (its frame, tile, path set, mesh) |
| Generation | One attach batch. Every row an app registers belongs to one generation and leaves with it |
| Pump | The one call the app makes each frame so the kit can run app-thread work |
| Sink | One place an app writes output: preview, export, proxy, thumbnail, direct writer, batch |
| Scope | The output dependencies of a sink. Separate from an engine task scope, which joins compute work (§5.1) |
| Fingerprint | The kit's half of a cache key: everything about the plugin side of a planned call |
| Health | The kit's ledger of failed, missing and suspended placements per document |

## 1. What an adapter is, and is not

An adapter is one crate in the app's repository, `crates/plugin-adapter`. It does three things.

1. It says what the app hosts. The offer lists slots, extensions and limits, families, exposed commands and sinks.
2. It translates between app types and kit types: values, buffers, document nodes, places on screen.
3. It calls the kit from the app's own loops: startup, frame, render, audio callback, save, export.

It is not a runtime, a gate, a cache, a store, a UI toolkit, a second document model or a place for policy. It never
decides whether a plugin may do something. It never draws plugin UI. It never reads a file for a plugin. The rule
for where code goes: if two apps would write it the same way, it is kit code.

| Concern | The kit does | The app does |
|---|---|---|
| Lifecycle | Reads the local store, verifies, compiles and caches modules, binds entries to the offer, keeps state per entry, runs consent, leases, hot reload, crash recovery and safe mode | Calls `Plugins::start` once, `pump` each frame, `shutdown` at exit |
| Registration | Builds one attach batch per generation, orders it, withdraws it at a safe point | Declares slots. Inserts rows into its catalogs on `attach`, removes them by generation on `detach` |
| Permissions | The gate, grants, consent sheets, the activity log, the file, clipboard and transfer brokers | Routes trusted input and the real invocation origin. Marks each command with an exposure class and serves only authorized operations |
| Parameters | Schema, generated inspector, validation, unit and space conversion, uniform packing, hashing, presets, migration | Converts one value each way. Samples its own animated property. Owns interpolation |
| Rendering | Read the manifest, plan, resolve probes, tile, run Wasm, shaders and host kernels, convert formats, enforce budgets, cancel, record failures, apply fallbacks | Builds a request, resolves inputs, lends buffers from its pool, folds the fingerprint into its cache key, calls the driver from every sink |
| Audio | Pinned streams, event queues, sample loader, device-slot timing and separate CPU-time stops, meters and retirement | Supplies the path period and buses, prepares off the callback, routes blocks, compensates latency and keeps tails and saved data |
| Documents | The common node model, families, schema checks, transactions, diff validation, stale-revision refusal | Projects its document as nodes. Stages edits in a private draft. Publishes once |
| Undo | Transaction validation, gesture keys and a run key shared by the committed units of a Job | One native undo step per user action or Job run. Roll back a failed draft |
| UI | The view runtime, widgets, the inspector, canvas, overlays, the Plugins window, consent, placeholders | Names its slots. Gives dock, inspector, menu and status anchors. Maps viewport spaces |
| Persistence | Typed projection of known payloads, missing report, migration and data quotas | Owns native slot, identity and copy/undo policy. Stores a bounded `StoredPlacement` in the native slot, or in an owner-bound bundle attachment for a carrier that cannot store it. craft-libs owns the opaque codec and fallible inventory check. |
| Export | Preflight, `hook.check`, Health, chaining, staged publication and receipts | Lists every sink. Wraps each write in `Guarded`. Reports scope and lends the app's native writers |
| Jobs | The Job lane, units, cursors, progress, pause, resume, cancellation and admission | Reports document lifetime. Serves revision-scoped data and uses its native undo grouping |
| Errors | Typed failures, the ledger, logs, suspension after repeats, user-facing text | Never substitutes a result. Shows the kit's notices in its slots. Maps its own errors to `HostError` |

## 2. The host traits

### 2.1 Shape

An app implements `AppHost` and then only the ports its slots and extensions need.
Each port is implemented in exactly one place, and that place fixes its thread.

| Implemented on | Lifetime and thread | Traits |
|---|---|---|
| The adapter object `A` | The whole app session. `Send + Sync`. Any thread | `AppHost`, `ParamBridge`, `MediaHost`, `FamilyWriter<F>` |
| A marker type `M` | Static. No state | `Medium` |
| `A::Live<'a>` | One `pump`. The app thread. Borrows the app's session and UI state mutably | `PlacementHost`, `DocumentPort`, `CommandHost`, `ShellHost`, `PromptHost`, `OutputHost` |
| The app's render or audio context | One driver call. The thread that made the call | `ProcessorHost<M>`, `FactHost<M, E>`, `TemporalHost<M>`, `AudioHost` |
| The app's optional frame cache | Render threads, shared across requests | `FrameCache<M>` |

Three rules hold for every port.

1. **No port without a slot, no slot without a port.** A slot is declared through an `OfferBuilder` method whose
   `where` clause names the port. The builder stores the accessor. The kit has no other way to reach a port, so
   offering a slot the app cannot serve does not compile. The same rule holds for every extension that needs a
   port. The kit never calls a port outside the bound offer.
2. **Every plugin request arrives as `Authorized<T>`** ([permissions.md](permissions.md) section 4). It has private
   fields, no constructor outside the kit, no `Clone` and no deserialiser. `args()` reads the resolved arguments.
   A port cannot be called with an unchecked request, in a test or by mistake.
   Map the current document, entry, origin, projection and temporary grants to a host authority (D117).
   Share a mailbox within a package. Keep mutable instances and replies scoped to the exact authority.
3. **The UI thread never waits for a plugin.** It serves queued work in `pump`. No port waits on a session
   actor. A host call never enters a guest. Queue resulting events and calls for later delivery. Release document
   locks before waiting for a user, I/O or a render. Only a render thread can join compute work (§5.1).

| The kit guarantees before every port call that carries an `Authorized<T>` | Every port method guarantees back |
|---|---|
| **Authorised.** The six gate checks passed: declared, granted, in scope, in phase, identity fresh, in budget | It does exactly what `args()` says and touches nothing wider |
| **Validated.** Arguments are decoded, bounded, finite and normalised. Targets exist in the projection the entry may see. Sizes are inside the offer's limits | It returns an honest `Err`, never a substitute result (the input frame, an empty answer, a default) |
| **In budget.** The kit reserves memory, work time, elapsed time, output size and call count against call and aggregate budgets | It does not panic, and does not block on I/O on the app thread or the audio thread |
| **Live.** Not cancelled, not from a withdrawn generation, not for a closed document | Identities it returns are stable for the document's life and never reused |

After the call the kit checks the reply: shape, size, identity and, for edits, the actual write set. Sections 2.2
to 2.11 give each port's purpose and signatures. Section 2.12 gives each port's thread and its specific guarantees.

### 2.2 `AppHost`: the core every app implements

Purpose: identity, the offer, and the two registration calls. This replaces `AppAdapter`, `Offer` and
`RasterRegistry` (`plugin-host/src/lifecycle.rs:166-190`, `plugin-host/src/app.rs:7-30`).

```rust
pub trait AppHost: Sized + Send + Sync + 'static {
    const APP: AppId;
    type Live<'a>
    where
        Self: 'a;

    fn offer(offer: &mut OfferBuilder<Self>);
    fn build(&self) -> BuildInfo;
    fn attach(&self, batch: Authorized<Attach>) -> Result<Attached, AttachError>;
    fn detach(&self, generation: Generation);
    fn wake(&self);
    fn notify(&self, notice: Notice);
}
```

The offer is a pure function of the adapter type. `offer` takes no `self`. The kit can export the offer without
starting the app (section 6). Neither generating the offer nor binding entries runs package code. Authors register
entries with the `Plugin` builder and `craft_plugin::export!(plugin)`. Only `craft-ext build` calls
`craft_descriptor`, once on the author's machine with no host call served. Without that export, it reads
`[[static_entry]]` rows from `Craft.toml`. The packer writes the description to `plugin.json`. The host reads it there.

The builder returns a typed handle to each registered slot. Only that handle can add an extension and its limits.

```rust
impl<A: AppHost> OfferBuilder<A> {
    pub fn processor<M: Medium>(&mut self, slot: Slot<Pull<M>>) -> Offered<'_, A, Pull<M>>
    where
        A: ParamBridge,
        for<'a> A::Live<'a>: PlacementHost;
}

impl<A: AppHost, K> Offered<'_, A, K> {
    pub fn extension<E: Extension<K>>(&mut self, limits: E::Limits) -> &mut Self
    where
        A: Serves<K, E>;
}
```

The kit generates sealed `Serves` implementations from the [kind registry](kinds.md#13-the-registry).
It checks the kind and limits against the registry schema. For example, a slot offering
`temporal@1` requires `for<'r> M::Host<'r>: TemporalHost<M>`. A `command` slot offering `prompts@1` requires
`for<'a> A::Live<'a>: PromptHost`. A raw slot id or a JSON field cannot install an accessor.
`anim@1` uses the parameter bridge for the kinds the app can keyframe or automate. An entry declares
`type Ext = (Req<Temporal>, Opt<AuxChannels>)` to require one extension and use another when available.

| Builder method | Declares | `where` clause |
|---|---|---|
| `assets(slot)` | A library that takes an Asset kind | Native library route through `SlotTable`. Execution of a shader or model needs a separately offered compute route |
| `processor::<M>(slot)` | A slot for a pull-style Processor | `A: ParamBridge`, `A::Live: PlacementHost`, `M::Host: ProcessorHost<M>` |
| `audio::<H>(slot)` | A slot for an audio kind and its graph-building context | `A: ParamBridge`, `A::Live: PlacementHost`, `H: AudioHost` |
| `document(schema, families)` | The node schema and family versions | `A::Live: DocumentPort` |
| `commands(registry)` | Exposed app commands and the slot for `command` entries, including core questions | `A::Live: CommandHost + DocumentPort` |
| `views(slots)` | View, tool and lane slots | `A::Live: ShellHost` |
| `elements(slots)` | Saved elements and their layout, interaction and output slots | `A::Live: PlacementHost + DocumentPort + ShellHost + OutputHost` |
| `sinks(sinks)` | Every output path | `A::Live: OutputHost` |
| `media::<M>(limits)` | `media.read` with its limits | `A: MediaHost<M>` |
| `io(slots)` | Import, export and codec slots | `A::Live: OutputHost` and `A: FamilyWriter<F>` for each plan type `F` offered |
| `providers(slots)`, `hooks(points)`, `services(list)`, `limits(limits)` | Provider slots, hook points, host services and named limits | Kit drivers. App-backed services and hook actions require typed accessors. The local `asset.source` provider requires a browser mount and typed drop targets |

Only registered extensions can be offered. D43 adds `anim@1` to that registry.
Follow [the promotion rules](kinds.md#18-adding-a-kind-or-an-extension) for a registered
`app.<app>.*` contract. Compare actual results in both hosts before sharing a name. A change required of every entry needs a new kind major.

The app's side of the kit is one object, evolved from `Lifecycle<A>` (`plugin-host/src/lifecycle.rs:289`):

```rust
impl<A: AppHost> Plugins<A> {
    pub fn start(host: Arc<A>, startup: Startup) -> Result<Self, StartError>;
    pub fn pump(&self, live: &mut A::Live<'_>, budget: Duration) -> Pumped;
    pub fn driver<M: Medium>(&self) -> Driver<M>;
    pub fn audio(&self) -> AudioDriver;
    pub fn guard(&self) -> Guarded<'_, A>;
    pub fn document_opened(&self, document: DocumentInfo);
    pub fn document_closing(&self, document: DocumentId);
    pub fn changed(&self, document: DocumentId, change: Change);
    pub fn findings(&self, document: DocumentId, range: AnchorRange) -> Findings<'_>;
    pub fn device_lost(&self);
    pub fn shutdown(self, deadline: Duration) -> ShutdownReport;
}
```

`Plugins::pump` serves the kit's app queue. From L0 call it in every app-owned event loop, including modal
loops and the headless runner when present. Serve a batched read on one snapshot. The kit posts `wake` when work
arrives and reports pending work on return. If an OS dialog owns the loop, the picker remains a user wait.
Other queued calls expire with `Busy` at `call.queue_wait` (2 s). Never run a nested pump inside a port call.

At L0, `Startup` binds the profile, UI thread, native picker and host-owned decision surface. Mount Plugins, provider badges and safe mode without requiring a document. Route pointer, keyboard, commands and platform accessibility input exclusively to the decision surface while it is active. Keep guest layers from overlapping it, including deferred children and floats. Guest paint elsewhere may remain visible and inert. Preserve origin before events merge and the original action through layout reruns. Withhold approval if the platform route cannot meet UI §10. The app supplies navigation, locale, theme and scale.
`SlotTable` routes validated asset descriptors into native libraries. The kit indexes `asset.bank`
presets by stable id and sample digest, registers `asset.font` only for this session and checks pack identities.
An offered vocabulary import maps reviewed paths and aliases to native term ids in one edit.

At the first code level, `Plugins::start` sets `EngineOptions.memory_pool` from machine capacity and user settings.
Use `memory.pool` (one quarter of RAM, minimum 1 GiB, maximum 16 GiB) or `memory.pool.web` (1 GiB). The kit admits
instances, helpers and CPU tensors together. Keep requested and free bytes in the [trusted host report](limits.md#1-rules) on refusal. The kit drains completions
and `Engine::reports` into Health and the Plugins window, including stalled execution domains, quarantine and audio faults.

### 2.3 `ParamBridge`: the app's value model to the kit's

Purpose: convert one parameter value each way. The kit owns the schema, ranges, units, coordinate spaces, uniform
packing and hashing. The app owns its property type and its interpolation. This replaces `ParamValues`
(`plugin-host/src/app.rs:7-13`) and the 210 lines of conversion in EffectCraft's `effects.rs:128-338`.

```rust
pub trait ParamBridge {
    type Value;

    fn accepts(kind: &ParamKind) -> Fit;
    fn to_host(spec: &ParamSpec, value: &ParamValue) -> Result<Self::Value, ParamError>;
    fn to_plugin(spec: &ParamSpec, value: &Self::Value) -> Result<ParamValue, ParamError>;
}

pub enum Fit {
    Animated,
    Static,
    No,
}

pub trait ParamSource {
    fn at(&self, id: ParamId, time: RationalTime) -> Option<ParamValue>;
    fn varies(&self, id: ParamId) -> Varies;
}
```

`ParamSource` is what a driver reads during `plan`. An app does not implement it by hand: `Sampled::<A>::new(specs,
|id, time| …)` builds one from a closure over the app's property group, and `Sampled::animated(group)` builds one
from any type that implements the craft-libs `Animated` trait (section 9, change 6).

The kit applies a preset's single payload of parameters, optional state and optional stages using
`PresetMode::{Merge, Replace}`. The app maps it through the same native value and draft paths as its own presets.

### 2.4 `Medium` and `ProcessorHost<M>`: raster, vector, geometry and graph nodes

Purpose: let the kit's driver read and fill the app's own buffers, and resolve the inputs a plan asked for. One
pair of traits serves every pull-style Processor kind. Reason: a processor is "a pure function over buffers the
host schedules" whatever the buffers hold, so one driver and one cache contract cover all of them.

```rust
pub trait Medium: 'static {
    type Buffer;
    type Pool;
    type Host<'r>: ProcessorHost<Self> where Self: Sized;

    fn desc(buffer: &Self::Buffer) -> BufferDesc;
    fn lend(buffer: &Self::Buffer) -> Lent<'_>;
    fn fill(pool: &Self::Pool, desc: &BufferDesc, write: Fill<'_>) -> Result<Self::Buffer, AllocError>;
    fn texture(_buffer: &Self::Buffer) -> Option<GpuView<'_>> {
        None
    }
}

pub trait ProcessorHost<M: Medium> {
    fn input_facts(&self, port: Authorized<InputId>) -> Result<InputFacts, InputError>;
    fn identity(&self, need: Authorized<Need>) -> Result<InputIdentity, InputError>;
    fn input(&mut self, need: Authorized<Need>) -> Result<Input<'_, M>, InputError>;
    fn pool(&self) -> &M::Pool;
}

pub trait FactHost<M: Medium, E>: ProcessorHost<M> {
    fn facts(&mut self, need: Authorized<FactNeed<E>>) -> Result<Facts<E>, InputError>;
}

pub trait TemporalHost<M: Medium>: ProcessorHost<M> {
    fn input_at(&mut self, need: Authorized<TemporalNeed>) -> Result<Input<'_, M>, InputError>;
}

pub enum Input<'a, M: Medium> {
    Lent(&'a M::Buffer),
    Owned(M::Buffer),
    Empty,
}
```

`Medium` is implemented on a local marker type, one per buffer type, because the app's frame type and the kit's
trait live in two other crates. `Lent` borrows the app's memory. `Fill` lets the kit populate an
app-owned destination. A host producer may write there directly. Count guest output staging,
validation and assembly under [engine §8.7](engine.md#87-copy-counts).
`input_facts` supplies metadata for every input.
For each authorized need, `identity` returns the content identity at the requested time, stage, port and region
without rendering it. `FactHost<M, E>::facts` answers typed questions for extensions that need them (camera,
placement transform, mask outline) and replaces `SceneHost` and `RasterHost::masks` (`plugin-host/src/host.rs:117-161`).

| Kinds | `M::Buffer` in the app | Kit layout |
|---|---|---|
| `raster.effect`, `raster.generator`, `raster.transition`, `raster.blend` | Frame, layer image or tile | `Layout::Rgba32f` is the scene-linear, premultiplied default. The slot can offer other layouts or typed planes |
| `color.transform` | Image or paint values | Raster pixels or `colour values with space tag` |
| `paint.brush` | Ordered stroke samples, dabs and optional canvas tiles | Samples to samples, samples to dabs or both. Tiles require `canvas-read@1` |
| `material.node` | Named sockets | Colour, Grey, Vector2, Vector3, Value, Label, Spline or Mesh. Dependencies per output |
| `vector.effect`, `vector.generator` | `Paths`, empty for a generator. Optional declared pre-effect grid for effects | `path segments`, paints and bounded instance list |
| `mesh.effect` | Mesh | Vertex and index buffers |
| `cad.feature` | Named topology | A plan of exact modelling operations the host executes |
| `motion.modifier`, `expr.function`, `table.function` | None. The kit's `Values` medium | Value arrays. The app passes `NoInputs` |

At L1 the app supplies the following inputs and consumes the validated result through `Driver<M>`. An offered
native operation registers its typed evaluator through `OfferBuilder::services`. The driver runs it outside
guest calls against pinned inputs.

| Input | Native responsibility |
|---|---|
| Graph and material ports | Supply per-output dependencies, dimensions, precision, seed and addressing. Preserve exact label ids, quantise at port boundaries and invalidate dependent outputs. Bind the `surface` interface to material or paint channels and keep the flat fallback |
| Paths, meshes and exact geometry | Map contours to f64 cubics with stable ids and winding. Apply checked topology remaps. Execute exact CAD plans with native tolerances, retain topology history and re-resolve entity generations and parameters or mark the link dangling |
| Appearance | Advertise supported source scales, layouts and instance work limits. Resolve isolated content before effects. Preserve the same paint order through caching, expansion and print |
| Mesh maps | Validate set, tile, geometry, basis, validity and content stamps for each declared map. Reject stale required inputs even on a cache hit |
| Brush | Supply ordered samples, admitted picks and the initial canvas only for declared canvas reads. Never fill a deliberate gap. Stamp and blend dabs in order on a private surface. Commit once or drop the stroke |
| Values | Supply ordered motion indices or typed expression and cell arguments. Own the dependency graph, cycles, pending results, spill checks and recalculation clock. The kit batches calls and skips durable caching for volatile functions |

### 2.5 `AudioHost`: push-style audio

Purpose: prepare and place audio units for `audio.effect`, `audio.instrument` and `note.effect`. The audio thread
itself calls no trait: it calls `AudioUnit::process`, a kit method (section 5.9).

```rust
pub trait AudioHost {
    fn config(&self, placement: PlacementId) -> Result<AudioConfig, RenderFailure>;
    fn side_input(&mut self, need: Authorized<AudioNeed>) -> Result<AudioTap, InputError>;
    fn latency_changed(&mut self, placement: PlacementId, samples: u32);
}
```

At L1 `AudioHost::config` supplies the session rate, maximum frames, resolved `Channels` per port,
mode and admitted device bounds. Pass the actual [device cycle](engine.md#116-live-audio-timing)
(sequence, device frames and device rate) separately on each live call. Preserve it through every
split. The host block identifies the graph block, span offset and length. Offline has no cycle. Check the callback stack
against `module.stack` (256 KiB for guest code) before offering live Wasm. The graph builder resolves side inputs
and prepares aligned dry buses, silence or unchanged note events for the kit. See §5.9 for handoff.

For `streaming@1`, the typed extension accessor supplies the sound pack or content-root binding for each
region. At prepare the kit rechecks the grant and file stamp, retains the lease and gives its loader an
authorized `SampleSource`. L1 playback requires an admitted binding. Creating a binding from session code
requires L2 and `tx.bind_streams(&placement, id, &files)` under `common::OwnData`. Check `files` for external
inputs. The kit checks the binding's authority and source generation at each delivery. Revocation retires
the slot, resident heads and pending fills. No path, file token or picker reaches the callback.

### 2.6 `DocumentPort`: the document model

Purpose: the common node model, families and transactions. The signatures are fixed in
[permissions.md](permissions.md) section 4 and specified in [document-api.md](document-api.md). This chapter only
fixes where the port sits. It replaces `DocHost` and the document half of `CoreHost`
(`plugin-host/src/host.rs:85-114`).

```rust
pub trait DocumentPort {
    fn read(&self, read: Authorized<ProjectionRead>) -> Result<Projection, ReadError>;
    fn begin(&mut self, begin: Authorized<BeginDraft>) -> Result<Draft, Conflict>;
    fn stage(&mut self, draft: &mut Draft, edit: Authorized<StageEdit>) -> Result<(), EditError>;
    fn publish(&mut self, draft: Draft, commit: Authorized<CommitDraft>) -> Result<Receipt, Conflict>;
}
```

At L2 the app supplies the native snapshot, stable keys, clocks and space maps for each offered family in
[document-api §7](document-api.md#7-families). Capture selection, focus, view and document epochs together.
Distinguish ready, empty, missing and pending reads. A snapshot-based app can use `SnapshotDraft<U: UndoGroup>`
for `begin` and `publish` when its native history supports the required grouping.

- **Stage.** The app resolves draft children, checks constraints and indirect edits, and prepares dependencies,
  the actual diff and a typed receipt inside the rollback boundary. The kit validates them and seals the draft
  digest. A trap after sealing still drops the draft.
- **Publish.** Recheck the digest, authority, cancellation and revision under the native write guard. On revision
  change, prove the dependencies and intended diff still hold or return `Conflict`. Swap document, selection,
  history and receipt atomically. An empty change creates no history. A selection-only change uses view history.
  With a second approved source, guard both revisions in document order. Write one destination. Build a new
  document privately and expose it only on success, without saving it to disk.
- **Notify.** Register watches with their first snapshot. Route one delta per commit through `Plugins::changed`,
  including undo, redo and peer edits. Send separate view changes for selection, tool and time. Keep causal
  origin across reactions. The kit filters before queueing and delivery, retires stale handles, coalesces changes,
  resets on gaps or `watch.pending` (256 changes per watch) and stops cycles at `watch.hops` (4 hops).
- **Share.** Capture the native version frontier, role and locks. Replicate only committed native diffs, records
  and assets. Keep gestures, private previews and grants local. Require conflict detection and undo that preserves
  unrelated peer edits before offering shared edits.

The app's `read` supplies a stable order and resumes against a pinned revision. The kit issues a cursor, counts
one call per page and expires the last page's lease on advance unless the handles were pinned. `query.page()`
uses `query.page.handles` (512 nodes with handles per page) and `handles.live` (65,536 live handles per session).
`query.project::<T>()` returns `Page<T>` of plain values under `query.page.rows` (4,096 rows or 1 MiB per page).
`query.collect_all` (4,096 rows) is the bound for a whole collection. The app maps native fields to the typed
projection and must report a stale read if that revision can no longer be served.

The kit checks target scope, validates each member and charges `tx.set_many`, `tx.keys_set`, `tx.keys_shift`,
`tx.keys_scale`, `tx.keys_remove`, `tx.rows_write`, `tx.items_patch` and `tx.move_rows` as one step per list
against `draft.steps` (1,000 steps) and by size against `draft.bytes` (8 MiB inline in a Command, View or Tool
draft, 64 MiB in a Job unit). The app applies the list to its draft in native order, as a whole. Moving rows carries
formatting. A fix uses the same accounting against `fix.edits` (32 steps per alternative). Apply All is a reviewed
union of alternatives the host applies after checking conflicts.

For motion the app maps the [native schema](document-api.md#71-motion), including fixed children, ordered shape
contents, instance paths, masks, markers, templates, overrides and mesh-bound pins. Publish property capabilities,
clocks, spaces and interpolation precision. Keep key ids stable through time edits. Validate collisions, ease,
topology and all remapped links in the draft. Apply protected spans in `tx.apply_fragment(fragment, remap)`,
check the source digest in `tx.relink(asset, &file, expected)` and return one `IdMap` from
`tx.duplicate_tree(roots, mode)` for `CopyMode::{Deep, Linked, Local}`. A controls placement is a `raster.effect`
whose `plan` returns `g.passthrough()`. Keep its parameters and remove the pass from rendering.

For [timeline edits](document-api.md#72-timeline) the app computes the complete consequences of one
extraction or exposure split on a private copy. Check the expanded targets before disclosing a diff.
Revalidate the reviewed revision and effects at acceptance. Never hold a native undo group open across
a suspended callback. The adapter owns exact clocks and the kit projects processor times only after
[admission](compute.md#time-dependencies). Preserve ordered transition inputs even for reverse.

Publish an expression grammar and version only for live evaluation. A sampled scalar ease can bind
without a grammar. Store the checked native table. For live expressions `expr.authored()` reads the saved plan without evaluation.
`expr.evaluated(time)` and the single-call `expr.sample(&times)` use a pinned snapshot with per-sample diagnostics.
Validate type, scope, times and cycles even on disabled plans. Resolve `DraftRef` for earlier draft properties.
Apply set, clear and enable without losing authored keys. Evaluate on the render thread when a function or colour
sample needs compute. The app pump captures the inputs and returns. The kit resolves `expr.function` through
its value driver on a separate evaluation request. The pending read completes without re-entering the caller.
A missing function yields the last baked value or `Missing`, with a diagnostic. Bake from the original snapshot
and keep the prior plan for restore.

### 2.7 `CommandHost`: app commands and plugin commands

Purpose: run an exposed app command inside a plugin's transaction, and give plugin `command` entries the context
they were invoked in. This replaces `CoreHost::{access, command, command_state}` and the hand-written access logic
in EffectCraft's `gate.rs:75-343`.

```rust
pub trait CommandHost {
    fn state(&self, command: CommandId) -> CommandState;
    fn context(&self, origin: &Origin) -> InvokeContext;
    fn ask(&mut self, question: Authorized<CoreQuestion>) -> AnswerTicket;
    fn run(&mut self, draft: &mut Draft, call: Authorized<RunCommand>) -> Result<CommandOutcome, EditError>;
}
```

At L2, `Census` and [typed dispatch](document-api.md#8-app-commands) use one app registry for GUI, CLI, MCP and
guest routes. Authenticate control clients and retain each caller's exposure and origin. Register a typed handler
for each offered operation. Resolve defaults, aliases, nested steps and all effects before dispatch. Refuse any
unclassified branch. `CommandHost::run` serves only Normal edits in the outer draft. Queries use `DocumentPort::read`,
Jobs return a ticket and actions use the registered host handler outside a draft. This covers viewer seek, native
signing, redaction and Edit in. Give user buttons a versioned id and checked arguments. Recheck on activation.

For an explicitly bound nested command keep the [full path](permissions.md#11-plugin-to-plugin-commands)
and one caller budget. Dispatch to a fresh caller-bound instance. Reject occupied targets, cycles and
paths beyond `command.depth` (4 nested calls). Only authorized reads and staged edits reach the ports.
Deliver the typed result to the original waiting operation. Validate all path generations again at commit.

Every `command` host serves choice (including keywords), node pick, text and number through `CommandHost::ask`.
For point, distance and angle the slot offers `prompts@1` through the viewport port in section 2.8. The kit sends
one typed question at a time outside `edit`. The app shows it in host UI and answers the ticket with a value or
cancellation. No draft lock or undo group spans a question. Recheck scope, grants and revision on resume.

Any `prompts@1` question may carry `prompt.keywords` (8 keyword options per question). A command asks the host
for a pick. Record each answer with its question and step. For point, distance and angle keep the coordinate frame and
snap references. Macros and tests replay without prompting. Resolve snaps again against the referenced nodes.
A lost reference gives `StaleAnswer` and an unanswered headless question gives `AnswerMissing`.

### 2.8 `ShellHost`: slots, docking, inspector and viewport spaces

Purpose: put a kit-drawn view where the user expects it and map coordinates. The view runtime, widgets, events and
placeholders are the kit's ([ui.md](ui.md)). An app on Craft UI docking gets `place` and `remove` from
`craft_plugin_ui::shell::Dock` and writes one arm in its panel-body dispatch.

```rust
pub trait ShellHost {
    fn place(&mut self, view: Authorized<PlaceView>) -> Result<Placed, ShellError>;
    fn remove(&mut self, place: PlaceKey);
    fn target(&self, slot: SlotId) -> Option<TargetView>;
    fn space(&self, viewport: ViewportId, space: SpaceId) -> Option<SpaceMap>;
    fn pick(&mut self, request: Authorized<PickFile>) -> PickTicket;
    fn swap(&mut self, _body: Authorized<SwapBody>) -> Result<Restore, ShellError> {
        Err(ShellError::NotOffered)
    }
}
```

The geometric part of `ShellHost` is a separate required port for `prompts@1`.

```rust
pub trait PromptHost: ShellHost {
    fn prompt(&mut self, question: Authorized<GeometricQuestion>) -> AnswerTicket;
}
```

Every slot states its audience. A private slot serves the editor or presenter. A public slot gets only the
projected content. Use separate mounts and projections for the two audiences. Notes and device capture stay
private, even when the same entry is mounted in both. Keep state, derived caches, render results and accessibility
data that have seen private content out of a public projection. If that separation cannot be enforced, refuse
the public route.

| Slot | What the app provides |
|---|---|
| Dock | A docked `ui.panel` with a persistent place key |
| `dialog`, `workspace` | A `ui.page` inside a host-owned modal frame or full-window editor |
| `clip-editor` | A `ui.lane` with `clip@1` or a `ui.page` under one clip, in clip time |
| `instrument-window` | A `ui.page` for one `audio.instrument` placement, with the host's preset and input controls |
| Item badges | `ui.decorations` is a Provider. The host requests visible items in batches and draws the returned marks |
| Asset browser | The kit serves local `asset.source` pages and thumbnails. The app mounts its browser, maps drag targets to supported drop types and routes drops through its guarded native import path |

At L1, mount the generated inspector and placement status through the kit's parameter UI. Supply the native
property editor, automation or keyframe route and viewport transform for declared handles. At L2, `ShellHost`
connects the following parts of [the UI](ui.md#8-windows-and-dialogs). L3 adds panel extension and replacement.

| Seam | App and kit responsibilities |
|---|---|
| Mount | The app gives `shell::Dock` the native frame, focus and keymap, settled input, IME commits, theme, scale and accessibility root. The kit scopes every mount by audience, window, document and generation. Retire its whole subtree on close. Register inert saved places before layout reconciliation. At L3 keep host chrome and restore the built-in on failure or revoke |
| Viewport | Supply exact forward and inverse mappings, snap candidates, pointer capture and the ordered bands of [UI §5](ui.md#52-bands). Keep marks out of output. Editable points use a tool or `interact@1`. The kit replaces each gesture preview from its base, commits once on release and cancels on lost capture, authority or target |
| Media | Supply viewer and bus feeds through the kit's `taps@1` bridge under `media.read`. Drop oldest, skip hidden mounts and never stall playback. Route `cx.seek(time)` to the native viewer as view state only |
| Jobs and messages | Mount the kit's Jobs list from status, Window and Plugins. Route host prompts, attributed dialogs, notifications, findings, quota questions and receipt navigation through the same shell |

Open a placement editor from the entry menu, stack double-click or inspector. Focus the existing page on reopen.
With `preview@1`, a command may call `cx.open_page(page, Bind::Draft(id))` as its **last act**. The kit holds
the draft after the command returns. A further host call from the command fails with `Busy`. A headless request
returns `NeedsUser`. A placement page uses `Bind::Placement(id)`. The page reads `cx.bound()` as
`Bound::Draft(&mut EditDraft<'_, E>)`, `Bound::Placement(instance)` or `Bound::None`. A binding adds no authority.

Admit a command draft only within the intersection of the page and command scopes. Recheck both on each restatement and at OK.
The page restates the whole change against its base. The inspector, handles and pending canvas band share that
private state. Undo stays local. OK rechecks the target, revision and grants and publishes once. Cancel, close,
an outside edit to the target or lost authority drops everything, including a proposed new placement. A panel's
staged preview also ends on any document change or switch. Pending work never enters a save, export or final cache.

For `ui.preview(&preview)` the kit checks `Preview { source, overrides, region, scale }` and routes
`PreviewSource::{Placement, Child, Entry, Stack, Item, Plan}` according to the slot and
[preview binding](ui.md#39-preview) to the authorized renderer (§5.1). The shell presents
the result or an accessible placeholder. No pixels reach the requesting view.
Display needs no media grant. Independently admit the entry that renders the preview.
EffectCraft offers `view3d@1` for the view's own `draw@1` result with a non-shader fallback.

### 2.9 `PlacementHost`: persistence hooks

The kit can inspect every placement and submit one reviewed group for replacement. The record format and the rules
for missing plugins are in [persistence.md](persistence.md). This replaces the duplicated reference records in
EffectCraft's engine (`engine/src/plugin_refs.rs:25-78`, `project/src/plugin_data.rs:1-41`).

```rust
pub trait PlacementHost {
    fn each(&self, document: DocumentId, visit: &mut dyn FnMut(PlacementView<'_>));
    fn rewrite(&mut self, change: Authorized<Rewrite>) -> Result<(), EditError>;
    fn bag<'d>(&mut self, _draft: &'d mut Draft, _place: Authorized<DataPlace>) -> Result<&'d mut DataBag, EditError> {
        Err(EditError::NotOffered)
    }
}
```

Before L0, carry `StoredPlacement` in each native slot and use the fallible `ForeignRecords` owner check and native atomic writer for save, copy, history and recovery.
Raise the format version before live writes. Qualify the actual old reader for refusal or lossless preservation
and keep the pre-upgrade file. Preserve unknown frames, legacy data and possible dependencies inert and byte-exact.
A copy requiring unknown reference changes must retain its identity space or refuse live copy. Use a portable
bundle sidecar when the format cannot carry records. Bind it to the source digest and native owners.
Journal the base revision, member identities and digests of synced files. Guard the switch to a verified complete
generation. Recover one whole generation. On conflict keep both versions. Without a guard offer Save a Copy.
On web follow [snapshot recovery](persistence.md#13-autosave-recovery-collaboration-and-web). A user download is a separate copy, never a verified publication.

From the first saved slot, `PlacementTable` uses `each` to index stable owner and placement ids, pins, fallbacks,
render profiles and dependencies. The app retains reachable assets and blob pages through history and compaction.
Supply a single id remap for a native fragment, including keys and links. Preserve unresolved slots. Keep bags
with their owners. At L2, `PlacementHost::bag` exposes only the admitted namespace on a private draft.
Use `rewrite` for reviewed upgrades and repairs. One `Authorized<Rewrite>` contains a nonempty
group for one document, expected owners and generations, before-image identities, the
validated replacements, link changes and staged asset leases. Invoke once for the group.
The app compares and adopts it in one native edit or leaves the document untouched.
A later [save result](persistence.md#save-outcomes) cannot change the edit result.
Undo restores exact bytes. The kit never reruns migration on replay. A concurrent pin change and old-state edit
keep both candidates for resolution.

For offered Bake and Freeze, `PlacementTable` checks rendition identity, profile, coverage and quality. The app
stages native media and commits it with the binding in one undo step. Keep the original linked and inactive for
Freeze. Thaw requires the exact ready pin. A stale version needs explicit acknowledgement and covered bounds.
[Persistence §8](persistence.md#8-bake-and-freeze) defines the loss report and recovery rules.

The kit exposes values and animation by stable parameter and key ID. Merge only after
[whole-group validation](persistence.md#undo-and-shared-history). Keep opaque replacements whole. `tx.set_placement_data(&placement, &value)?` writes a versioned value within
`placement.value` (16 MiB per placement). It merges whole and is read as an immutable input by `cx.data::<T>()`.
Check installation, exact package digest and live placement generation for `common::OwnData`
and `common::OwnFrames` through commit. Check frame input bindings at each delivery. A consent line describes each use. Edits and frame reads
outside those scopes need the respective `document.edit` or `media.read` grant.

Named blobs use `tx.placement_blob(&placement, name)?` with `write_page` and `finish`.
Session code reads `cx.blob(name)?.read(range)?`. A plan binds a range with `g.blob(name, range)`.
The kit stages and hashes pages, stores immutable blobs by digest, and accounts for `blob.page` (1 MiB),
`blob.bytes` (4 GiB per blob) and `data.document` (1 GiB per package per document by default, per item in a
catalogue). The Plugins window shows usage and Clear. The app attaches blob references in its draft and supplies
managed storage that follows save, undo and recovery. A painted mask lives in a native mask node.

For source-keyed analysis the app supplies the rendition fingerprint, source range and time map when opening a
draft and when committing it. The kit writes the stamp and computes `cx.data_state() -> DataState`,
with `Fresh`, `Stale(StaleReason)` or `Missing`. Splits copy the record and share the blob. Trim, slip and move
preserve validity. Retime preserves it when the entry declares source-keyed data. Relink and upstream changes
mark affected results stale. The kit badges the result and invalidates dependent plans. The app rechecks the stamp
at a Job commit so unrelated document edits can stand while a changed source rejects the analysis.

At L3, store a measured fallback with size, baseline, ascent, descent and accessible text for each element.
Lay it out without calling the entry. Map grips and named snap points into the
host's spaces. Re-evaluate anchored geometry after layout and draw the display list for
`Target::{Screen, Print, Plot}`. Keep stable series roles, editable marks and last-good data for `element.chart`.
The kit merges widget sub-records by author and shows saved fallback content to everyone. The app stores those
records and supplies stable author ids. Only peers with the package on run the widget.

### 2.10 `OutputHost`: export, import and job hooks

Purpose: tell the kit what an output job will render and serve `io.exporter`, `io.importer` and `io.codec`.
At L2 the kit runs user-started imports and exports in the Job lane. Providers handle probes and thumbnails. File
recognition uses manifest magic or the user's explicit choice. Codecs and previews have session setup and pure
buffer work. `FilePreview` is the trait for `io.preview`. `batch@1` applies to importers, exporters, commands and Jobs.

```rust
pub trait OutputHost {
    fn scope(&self, sink: SinkId, request: &SinkRequest) -> Result<Scope, OutputError>;
    fn export_source(&mut self, read: Authorized<ExportRead>) -> Result<ExportSource, OutputError>;
    fn import(&mut self, result: Authorized<Imported>) -> Result<Receipt, EditError>;
}

pub trait FamilyWriter<F>: Send + Sync {
    fn preview_plan(&self, plan: Authorized<F>) -> Result<PlanPreview, OutputError>;
    fn write_plan(&self, plan: Authorized<F>, sink: &mut StagedSink) -> Result<ExportReport, OutputError>;
}
```

The `io.exporter` slot names its source and result types. `export_source` supplies a document projection,
rendered frames or samples, a resolved page display list, a reviewed-operation list or a scene snapshot at one
revision. An exporter stages bytes or returns
`FamilyPlan::{Imposition(page::Imposition), Toolpath(cad::Toolpath), Placement(vector::Placement)}`.
The kit unwraps the admitted variant for the typed `FamilyWriter<F>` and binds the host preview and commit to
the same plan and source revision. The app renders a `PlanPreview`, a host-only display list or raster source
with its loss and unplaced-item report, for `PreviewSource::Plan`. It maps approved plans to its native
imposition, toolpath or placement writer from a pinned snapshot. A plan that changes the document uses a
checked draft commit. A machine post is an
`io.exporter` that takes the toolpath and emits the machine's text. The kit runs `chain@1` filters on another
exporter's staged output in order, validates each handoff and keeps the [broker journal](permissions.md#output). Expose only [authorized entry receipts](permissions.md#who-can-observe-a-result). The kit serves `out.read_back(name, range)`
from that exporter's own stage only, under `file.read` (4 MiB per read). This exposes no destination contents.

One export creates one `Publication`. The kit owns staging, review, destination identity checks and commit.
The writer sees a staged sink. Stages live on the destination volume. A single file or new folder lands atomically.
For a set in an existing folder, `const PUBLISH: Publish` defaults to `Publish::AllOrNone`. The kit journals the
moves and backs up reviewed overwrites. Qualify the destination for [guarded recovery](permissions.md#output).
On a proven abort, compensate only unchanged objects attributable to this publication.
Preserve competing writes. Reconcile uncertain outcomes before retry. The set can be
partly visible during recovery. Never promise simultaneous directory visibility.
`Publish::PerItem` keeps successful items. Each multi-file item still commits as a set. Both modes yield a
`Receipt` per file. Cancel drops stages awaiting handoff. Reconcile admitted sets and report actual outcomes.
Commit any document edit before file publication. On retry match the approved inputs, settings and
destinations against the private journal. Skip confirmed completions even when a guest page is empty.

An `io.codec` uses bounded streaming buffers with backpressure, seek, timestamp reordering, channel layout and
a final directional [drain](kinds.md#iocodec1). Expose RAW stages only for a validated
[process and calibration](compute.md#raw-stages). Bind packet and frame rings to the stream
generation. Retire outstanding work on seek, revoke or source replacement. Its output follows the same staging and cancellation rules. For joined output the app exposes
picture and sound from the same pinned revision and range. The kit delivers `Streams` in presentation order or
validates the `MuxPlan` of encoded packets for the app's container writer. The app maps imported stream ids and
timestamps into its native import. At L1 a raster slot can offer `sound@1`. Its processor input resolver supplies
the window that `sound.sound(g, source, window)` requests.

For photo workflows `DocumentPort` resolves draft layer references, source uses and catalogue
versions under the pinned revision. `ProcessorHost` supplies the exact stage input and brush
pickup barriers. `OutputHost` checks the final chain against the length and metadata policy and
records each mirror action. A derivative import is a subsequent guarded catalogue transaction
consuming a verified publication. It never creates a file in the catalogue transaction.
Test a late return after undo or catalogue switch and a duplicate delivery after a crash.

At L2, `DocumentPort` pages immutable queue snapshots and stages `tx.enqueue(request)` with
`motion::Enqueue` and `files::Location`. Validate the composition, range, render preset,
output preset or exporter settings, name and live write grant. Publish the row with the
resulting revision or publish neither. Keep versions for waiting-row edits and stable ids for outputs.
The kit asks before starting unless a reviewed `batch@1` run covers the exact request. Recheck grants on start
and publication. The native queue uses `OutputHost`, the same sinks and drivers as interactive export, and
joins the broker journal to the run’s `RenderStamp` in the host. Pause and resume retain it. Reconcile by stamp after
reconnect. The kit delivers [stamped notices](sdk.md#710-the-render-queue) with typed progress and terminal outcomes through
`cx.watch(Topic::Render)` and `cx.render_events()`. Keep publisher rows private. Page file statuses
under a separate queue read. Verify the approved encoder delivery in the host journal before re-import.

At L2 resolve a [Job start](permissions.md#starting-a-job) and its broker parameters before the
kit admits one segment on a fresh instance. Recheck the exact chain on dequeue. It enters `run` once for the whole segment.
Each unit gets a fresh draft, budget, clocks and receipt. Use `job.unit` (`call.memory` 256 MiB, `call.work` 30 s,
`call.elapsed` 60 s, `call.output` 64 MiB per chunk and `call.host_calls` 256 calls by default).
`job.elapsed` (10 minutes) bounds wall time between seams, waits included. A checkpointing run has no total
time or call cap (`job.calls`). Queue under `job.concurrent` (2 running Jobs per installation).

1. At `cx.checkpoint(&cursor)`, the kit checks [all retained inputs](permissions.md#job-units-pause-and-resume) and `job.cursor` (1 MiB) under the commit guard. The app commits the edit and local
   recovery record together through `DocumentPort::publish`. Keep the pin, target, original stamp, cursor,
   partial result and undo key. A refusal advances neither. Release leased handles after success.
2. After saving, check retirement, cancellation and pause in that order. Only continuation keeps the instance. A cancelled
   open unit or interruption loses only uncommitted work. Finish with
   `Done` or `DoneWith(report)` for a final unit without a cursor. `Partial(result)` only names prior
   commits. On cancel offer Keep or undo the committed group.
   `UndoGroup` joins all units per destination, preserving intervening edits. Refuse unsafe overlap. Undo of an
   unfinished run stops it and invalidates its cursor.
3. The kit posts progress and completion to the Jobs list and the package's separate session actor. A parked
   question expires at `job.parked` (5 minutes). Close interrupts the run. Resume is a user action. Recheck
   the eligible local cursor, pin, source and grants, then start a fresh segment with fresh handles. Read `cx.cursor::<T>()?` once at
   entry. A changed source needs a restart or discard. Document open never resumes work.
4. For an [admitted synthetic fixture](permissions.md#diagnostics-and-replay) the kit records a requested Job capture as a folder of per-unit `.crec` files with seam markers. Use
   [fixture replay](tooling.md#7-debugging) to reconstruct the invocation containing
   the selected unit. The replay runs on recorded answers outside the app.

At L2 the kit admits unattended triggers only at the approved `background` events and rates. The app stops
reporting document events at close. Defer Opened until the session's first admitted demand. A timer carries
no gesture. Unattended work cannot open a consent prompt.

A `hook.event` point may register a typed action handler with a fixed vocabulary and count limit. The kit validates
the entire reply before the app applies its actions in order inside `pump`. Drop a stale or cancelled step's reply.
An event without a vocabulary accepts no actions. Each hook entry names one event. A `hook.check` answers
Allow, Warn or Block under the [check deadlines](limits.md#3-one-call-by-shape). Expire even queued checks and discard late answers.
Notify hooks use the Hook, notify row in [limits](limits.md#3-one-call-by-shape). For an irreversible action
such as send or publish, apply the event's warning or veto policy before handoff (§5.8). The entry gets no
transaction, question or confirmation route. Only the host asks the user and acts.

### 2.11 `MediaHost<M>`: assets and media reads

Purpose: serve authorized frames, samples and managed assets under `media.read` or `common::OwnFrames` for Jobs,
tools and panels. This replaces `TimeReadsHost::{frame, audio}` (`plugin-host/src/host.rs:148-154`) and the bounded
media jobs in EffectCraft's `gate.rs:451-544`. Files are never served here: the kit's broker owns them.

```rust
pub trait MediaHost<M: Medium>: Send + Sync {
    fn info(&self, query: Authorized<MediaQuery>) -> Result<MediaInfo, MediaError>;
    fn frame(&self, read: Authorized<FrameRead>, cancel: &Cancel) -> Result<M::Buffer, MediaError>;
    fn samples(&self, read: Authorized<SampleRead>, cancel: &Cancel, into: &mut SampleSink<'_>) -> Result<(), MediaError>;
    fn asset(&self, read: Authorized<AssetRead>, into: &mut ByteSink<'_>) -> Result<AssetStamp, MediaError>;
}
```

At L2 the app supplies revision-pinned evaluated targets for `cx.pixels(target, spec)` and `cx.stats(target, spec)`.
Map region, scale, isolation and trim from `RenderSpec`. The kit checks `media.read`, schedules rendering
through the driver, streams chunks or leases a `RasterSource`, and reduces counts, histograms, mean, extrema
and contrast. Preserve the crop origin and distinguish empty coverage. Pin every target before reducing.
`common::OwnFrames` covers only bound inputs, including audio sample frames. A display-only preview uses §2.8.
Original file bytes stay in the file broker. A raw decoder uses `io.codec` with picked-file authority.

The kit also produces a tiled, revision-scoped `RasterSource` from `cx.render(graph)` or
`cx.raster_writer(size, layout)`. It checks complete, non-overlapping coverage and finite values for written
tiles, manages storage and hands the app a reference for new layers, replacement pixels, masks and channels
in `DocumentPort::stage`. The app maps the reference into its
native image store under the draft commit. Charge the pixel data to document storage. Discard uncommitted
references with the draft.

### 2.12 Threads and guarantees, per port

| Port | Called on | The kit guarantees before the call | The app guarantees back |
|---|---|---|---|
| `AppHost` | `attach`, `detach`: app thread, inside `pump`. `wake`, `notify`: any kit thread; they only post | Every entry in a batch is verified, bound to a slot this app offered, enabled and granted. A batch is all or nothing. `detach(g)` is called once, when no call of generation `g` is in flight | After `attach` each entry is listed where its slot says. After `detach` no row of that generation is reachable from a new lookup. Neither needs a restart |
| `ParamBridge` | Static functions, on the app thread (inspector, presets, edits) and render threads (`plan`) | `spec.kind` is one `accepts` took. `value` is in range and in canonical units. A kind with `Fit::No` makes the entry `Not hosted here`, naming the parameter. `Static` hides the keyframe control | `to_plugin(to_host(v)) == v` for every accepted kind. Keys are stored by stable `ParamId`, never by position or label. Sampling uses the app's own interpolation at the exact time asked |
| `Medium`, `ProcessorHost<M>`, `FactHost<M, E>`, `TemporalHost<M>` | The caller of `plan` or `execute`, sequential within one call. Parallel calls use separate host values | Every `Need` was declared, offered and validated against region, time and size. Shared reads are reused. An output is written whole or dropped | Return the requested region, time and input stage. The normal stack source is upstream. `input::Source::PreEffect` resolves the layer before its effects. Return `Empty` only for a valid empty input and keep a lent buffer immutable until return |
| `AudioHost` | The app's graph-building thread, never the audio thread | `prepare` allocates everything a unit will ever need. `process` allocates nothing, takes no lock, makes no host call. A unit dropped on any thread is freed on a kit thread | `config` is the real sample rate, maximum block, device bounds, resolved channels and offline flag. The app re-prepares when one changes, applies the latency, renders the tail, saves persistent placement data separately from signal state |
| `DocumentPort` | App thread inside `pump` | Commit consumes the checked draft once. A displayed view action supplies its exact base and a separately invalidatable identity checked and consumed at commit. Source-keyed analysis still checks its own start stamp | A refused or dropped draft leaves document, selection, history and events unchanged. Each commit yields one native change set and undo group with its revision and changed node IDs |
| `CommandHost` | App thread, inside `pump` | `ask` carries a core question outside a draft. For `run`, the command class is Normal. Its typed arguments passed the registry's schema. Its effect resolver ran and every effect is covered by the entry's grants. Nested commands were expanded and checked first | `run` executes the same code path as the menu item, against the draft, with no dialog, no file I/O and no second undo record. `context` returns selection, time and targets captured at one revision |
| `PromptHost` | UI thread, inside `pump` | Only a bound `prompts@1` question for a live invocation | Resolve geometry in the captured frame, record snaps and complete or cancel the ticket once |
| `ShellHost` | The app's UI thread, inside `pump` | The slot is in the offer and accepts this view kind. A place key is never reused. `swap` is called only after the user chose the replacement in the Plugins window, for a slot marked replaceable | A placed view keeps its key across layout save and restore and shows the kit's placeholder when its owner is gone. `space` is the exact mapping the app draws with. `swap` keeps the native chrome and returns a `Restore` that puts the native body back in one call |
| `PlacementHost` | App thread inside `pump`. Walk every native slot at open, before acceptance of an edit and at save | Validate the bounded frame and ownership independently of typed kit projection. A typed rewrite must match the exact owner and ID and stay within quota | The native slot carries the value through copy, move, undo and recovery. Visit disabled and missing placements. Compare the changed inventory to the authorized edit. Opening calls no guest. |
| `OutputHost`, `FamilyWriter<F>` | `OutputHost` captures scope, sources and import edits in `pump`. `FamilyWriter<F>` previews and stages on an output worker from the resulting snapshot | `Guarded` asks applicable checks and consults Health before staging and publication. Imported results pass schema and budget validation | `scope` includes nested placements. Every sink writes through `Guarded` (section 5.8). The worker holds immutable inputs, and live document edits return through a draft |
| `MediaHost<M>` | Off the UI and audio threads, from a pinned snapshot. Evaluated reads use the render thread | Admission covers the item and range. Input shape and the offer's named resource limits passed admission | A read at a revision returns that revision's content or `MediaError::Stale`. It honours `cancel` within a decode step. `AssetStamp` is a content digest |
| `FrameCache<M>` | Render thread, through `Driver::cached` | The kit supplies a sealed cache key for the exact authority generation. Check live admission on lookup, at atomic fill and again at every sink handoff | Return a complete immutable buffer set and receipt together. Insert atomically and retire by generation |

## 3. How the kit keeps the adapter small

### 3.1 Helpers

| Helper | From | What it does for the app |
|---|---|---|
| `SlotTable<A>` | `plugin-adapter/src/slots.rs` (`Slots`) | Routes each slot id to one of the app's catalogs. `attach` and `detach` become one line each. Issues place keys that are never reused |
| `Catalog` lease | New, over the craft-libs `catalog` crate (section 9) | The unload-safe registry: owned rows, immutable snapshots, removal by generation. Replaces static registries and leaked descriptors |
| `Driver<M>` | New, from EffectCraft `effects.rs:805-876` and `plugin-host/src/plugin.rs:540-845` | Read descriptors, plan, resolve probes, execute, convert, tile, settle failures (section 5) |
| `AudioDriver`, `AudioUnit` | New | Prepare, process, latency, tail, state, retire (section 5.9) |
| `Sampled<A>` | New, from EffectCraft `effects.rs:128-338` | The parameter evaluator: turns a closure over the app's properties into a `ParamSource`; scales points and lengths to the buffer grid; resolves choices; packs uniforms; hashes |
| `PlacementTable` | New, over `SavedRefs` (`plugin-adapter/src/saved.rs`) | Per-document index of placements: record, binding, Health. Builds the open report and the missing list. Tracks exact pins and stages user-requested upgrades |
| `SavedRefs`, `Kept` | Kept | The record codec and the untouched copy of a missing plugin's values |
| `UndoGroup`, `SnapshotDraft<U>` | `plugin-adapter/src/undo.rs`, extended | The undo contract, plus `begin` and `publish` for snapshot-based apps |
| `Guarded<A>` | `plugin-adapter/src/guarded.rs` | The one writer for save and every sink: scope, `hook.check`, Health, staged write, typed result |
| `DataBag` | `plugin-adapter/src/data.rs` | Plugin data per place with the kit's quotas. The hand-written base64 goes; bytes ride in the craft-libs foreign record |
| `Offer::of::<A>()` | New, from `Offer` and `AppCap` | The offer generator and `offer::diff` (section 6) |
| `Census` | `plugin-adapter/src/access.rs` (`AccessTable`) | The command exposure classifier: reads each command's class, effects and schema from the registry; fails on an undecided command; emits the offer's command rows |
| `Health` | `plugin-host/src/plugin.rs:485-522` (failure memo) | Records every failed, missing and suspended placement. `Guarded` and the Plugins window read it. The app cannot clear it |
| `shell::Dock`, `shell::Menus` | `plugin-ui`, new module | `ShellHost::place` and `remove` over Craft UI docking; menu, palette and keymap rows from one generation |
| `conformance` | `plugin-adapter/src/conformance.rs` | The suite and the `Subject` trait (section 7) |

The following seams are required at the named level for the offered slots, families and extensions they serve.
An L2 app that skips L1 still uses the kit's headless runner and any render or persistence seam its L2 offer needs.

| Decision | Level and seam | The kit does | The app writes |
|---|---|---|---|
| D27, D48, D108, execution | L0, `Startup` and `Plugins::pump`. L1 or L2 at first execution, `Driver<M>` for compute | Admits memory, schedules workers, enforces call limits, delivers reports and checks web transport | Register UI identity, serve every app loop, submit compute from a render thread and supply the headless runner |
| D24–D25, records and repair | Before L0, the native-slot `StoredPlacement` codec, fallible `ForeignRecords` inventory and native atomic writer. First saved slot, `PlacementTable` and `PlacementHost` | Inert inspection, validation, remapping, repair and rendition checks | Attach records, preserve dependency closure, qualify old readers, guard native commits and retain history |
| D27, D47, authority | L0, `Startup` and Plugins window. Every execution level, gate and `Guarded` | Trusted sheets, coordinator, broker leases, activity log and ordered revocation | Route genuine input, supply policy and identity changes, invalidate affected UI and caches and guard each handoff |
| D18, D30, D45, D98–D99, session routes | L2, `Census`, `CommandHost`, `DocumentPort`, `Plugins::changed` and kit Provider and Hook drivers | Typed dispatch, subscriptions, timers, prompts, staged fixes, filtered replies and ordered actions | Supply origins and handlers, context, change sets, native event points and review destinations. Bind connector schema and paged pulls to a revision and cancel token |
| D20, D25, D28, D87, elements and panels | L3, `PlacementHost`, `ShellHost`, `DocumentPort`, `OutputHost` and the kit Element driver | Check display lists, per-author records, private mounts, replacement approval and restore | Supply native layout and hit geometry, saved measurements, print and plot routes, extension anchors and reversible body swap |
| D26, D88, D92, clipboard and transfer | L2 clipboard broker and `ShellHost`. L3 transfer broker and `DocumentPort` | Check direction and gesture for `clipboard.text` (1 MiB plain text). Check both approvals, digest, schema, expiry and consume-once transfer | Route native copy and paste. Declare extra formats. Remap a checked fragment, report losses and commit the destination separately |
| D57, paged reads and list edits | L2, `DocumentPort` | Projection encoding, cursor and lease handling, list validation, quotas, reviewed union and draft coordination | Revision-pinned read and ordered native list edit mappings for each offered family |
| D58, D101, D106, Job units | L2, `DocumentPort`, `ShellHost`, document lifecycle | Job instances, admission, cursor persistence, pause, Resume, progress, cancellation and run keys | Mount status and lifecycle hooks, map run keys to native undo and recheck native dependencies at commit |
| D59–D61, data, blobs and source stamps | L1, `PlacementHost` and input resolution. L2 writes through `DocumentPort`, including apps that first offer saved data there | Ownership checks, blob writer, range leases, digest storage, stamp comparison and staleness badges | Persist attachments, map input owners and supply native range, time map and rendition identities. Carry references through native split and duplicate |
| D63–D64, picked files and locations | L2, `ShellHost::pick` and guarded output | `FileRef::read(range)` with identity, size and modification stamp and `FileError::Changed`. `FileRef::snapshot()` is explicit. `FolderRef::list(page)` is a read-only root listing. The broker owns `Location`, `cx.location(name)` and the written-files ledger | Connect native pickers, mount location management, route every export through the broker and store location names in recipes |
| D65 and D97, scoped store | L2 for Session entries, L1 for host-managed Processor checkpoints, app profile and project or library lifecycle | `cx.store(Scope::{User, Library, Project})`, evictable `.cache()`, durable `.index()` marked rebuildable or kept, accounting, consent, Clear and inherited sensitivity | Supply stable scope ids and lifecycle. Mark sensitive reads and writes in projections, mount the kit's sizes, prompts and Clear. Derived data about people stays in the scoped store and leaves through reviewed host action |
| D66, inference | L0 model installation, L1 for offered Processor nodes, L2 for offered Session inference, `Startup` compute context and typed offer | `inference@1`, `inference.infer(g, &model, inputs)` / `Op::Infer`, profile validation at check and install, model memory admission, tiling, GPU and CPU fallback and operator fixtures | Give the kit a compute context and declare the service on each supported slot. Mount install for bundled `asset.model` or the user-installed `.craftmodel` pack |
| D68 and D195, licences | L0, Plugins window and profile | Offline verification of `.craftlicence`, opaque installation code and exact [feature sets and generation checks](permissions.md#licence-files) for running entries | Mount file import and entitlement display through the kit's Plugins window |
| D70–D71, expressions and motion | L1, value driver, `ParamBridge` and controls placement. L2, `DocumentPort` family reads and edits | Binds `expr.function`, tracks dependencies, handles `anim@1`, maps stable parameter ids and removes controls from render | Map the app's expression language, interpolation, native shapes, keys, markers, pins and motion edits as in section 2.6 |
| D72, queue and joined output | L1, `ProcessorHost` for `sound@1`. L2, `DocumentPort`, `OutputHost` and native queue or container | Validates queue requests, reviews starts, pairs streams, validates packet order and separates run notices from file outcomes | Map queue rows and requests, deliver pinned picture and sound, wire native mux and stream import, and serve the audio window for an offered `sound@1` slot |
| D73–D74 and D89–D90, family additions | L1 for exact `cad.feature` execution. L2 for offered `catalog`, `cad`, `table` and `page` operations through `DocumentPort` | Typed documents, list and snapshot machinery, `curves64` validation, `entity@1` checks, `table.fork` Job scope and `common::Structure` gating | Map catalogue metadata, recipes and membership, native topology and generation, sheets and range writes, paged print facts, structure, marks, scale and signing. Keep redaction and signing in native host actions |
| D113, D125, manufacturing and import | L2, `DocumentPort` and `OutputHost` | Check scopes, typed records, local import tables and charge complete drafts | CADCraft reads records. SolidCraft also validates writes, checks shells in the kernel and assigns native names on acceptance |
| D75, D103, plans and chains | L2, `OutputHost` with `FamilyWriter<F>` per offered variant | Plan validation and preview binding, staging, filter ordering and item receipt lookup | Map pinned export inputs and supply native plan preview and writer or commit. The post exporter writes machine text |
| D76, publication | L1, every `Guarded` sink. L2, the same seam for Session import and export workflows that publish | Publication journal, same-volume staging, reviewed overwrite backups, rollback, recovery and per-file receipts | Route writers into the staged sink and report their true scope. Register only destination backends the kit can safely publish to |
| D77, large pixels | L2, raster driver and `DocumentPort` image edits | Creates, validates and leases `RasterSource` data, retires abandoned tiles | Lend the app's image pool and attach the reference to native layer, replace, mask and channel edits |
| D6, D42, D78, D102, D104, pages and preview | L2, `ShellHost`, `DocumentPort` and the preview render path | Draft and placement bindings, staged preview lifetime, `interact@1` handles, widget and preview scheduling, plus `view3d@1` for an offered slot | Mount page chrome, pair canvas and page state, supply preview sources and show the rendered result |
| D79, evaluated pixels and statistics | L2, `MediaHost<M>` evaluation seam | Permission checks, revision leases, chunk delivery and reductions | Resolve node, group, item and region with the requested isolation, scale and trim |
| D80, raster inputs | L1, `ProcessorHost`, `Medium` and `ParamBridge`. L2, image edits through `DocumentPort` | Validates `Coverage::{Selection, Mask}`, `input::Source::PreEffect`, `IdMatte` and `raw@1` `mosaic16`. Includes selection epoch in the cache key | Declare supported input points and lend source pixels, coverage, id planes or mosaics with their pattern, levels and matrices. Map selection read and replace, mask write, channel and adjustment creation |
| D81, tools | L1, `paint.brush` stroke and dab drivers. L2, `ShellHost` and `PromptHost` for tools and questions | Normalizes hover, hit parts, fixed-rate ticks and app-state events. Schedules ordered brush stages and ends or cancels on overflow | Supply hit ids and part coordinates, stroke targets and state changes. For `pick3d@1`, route the surface query to the host pick. Show keywords on geometric prompts |
| D82–D83, temporal data and simulation | L1, `TemporalHost`, `Medium` and the compute driver. L2, full-clip analysis through the media seam | Validates declared `time_map`, runs `temporal.anchor(g, input, time)`, `Op::LayerAtlas`, `Op::Sort`, `Op::Bin` and `Op::Scan`. Keeps `feedback@1` `history_array` and store checkpoints | Resolve mapped time, region and layer identities. Lend the requested buffers. Bind timed geometry as `asset.mesh`. Leave reserved `rays@1` unoffered |
| D84, nesting | L1, raster `ProcessorHost`, `ParamBridge` and `PlacementHost` for `nest@1` | Resolves `Op::Entry` to the same package or an offered host built-in, validates dependencies and cycles and includes nested inputs in fingerprints. Registers `Published` lanes from the checked `Compound` with placement-local ids, validates their target sets and keeps the static parameter block unchanged | Offer built-in descriptors and their existing evaluator through the render seam. Store published ids in placement data and sample those values through the existing parameter bridge |
| D85–D86, D109–D110, audio | L1, `AudioHost`, `AudioDriver` and `AudioUnit`. L2 for session bindings and clip editor mounts | Generate events, pin preload heads, read ahead, route consumed frames, enforce live policy and report CPU and disk meters | Resolve authorized sources off the callback, supply path period and buses, map timed events and route the kit's output unchanged. Mount meters and surface faults (§5.9) |
| D87, shared widgets and shows | L3, `PlacementHost` for widget records. L2 for a tool or Session entry offered in a show, `ShellHost` and event dispatch | Merges per-author records, renders saved fallback with no code at open, delivers `ShowEvent::{Visit, Reveal}` under `show@1` and gates admitted pointer tools | Preserve author ids and records. Send visit and reveal from the native show and route its input with public and private projections |
| D144, worksheet evaluation | L1 Values and L2 `DocumentPort` on GridCraft | Check layout, batch slots and retirement. Lease a Job fork and its trial results only within a unit | Bind the closed graph and isolate each candidate. Replay one selected vector before native adoption. Emit only settled live stamps |
| D145, text and review | L2 `DocumentPort` and finding driver | Check a partition of the original window, distinguish display and edit authority, bind the exact review | WordCraft checks complete native change groups and compaction. Both text hosts validate resulting style runs and layout |
| D146, letters | L2 WordCraft generated commands and host Job | Bind a sealed source, ordered keys, projection and private result | Resolve typed slots on the same row across all stories. Adopt a new native document once |
| D88, ranges and links | L2, `DocumentPort` text. L3 for saved linked elements and transfers | Validates `TextRange` and `tx.link_range`, stores `DataLink`, gates file refresh and keeps transfer consume-once | Map stable editable ranges and include computed folios and list numbers. Wire file Refresh and authorized location use. Resolve sibling-app links in the host without guest code |
| D91, host services | L1 plan and L2 session services through `OfferBuilder::services` | Runs [compute §9](compute.md#9-host-services) kernels, codecs and shaping. Validates `cx.recognise(&raster)` and `cx.fonts()`, leases font handles and pins service revisions | Offer a codec or package-font path only through the decoder registry. For recognition, supply a host model that returns words, boxes and confidence. For fonts, map the qualified resolver, metrics, outlines and matching. Math layout stays with plugins |
| D92, external edit | L2, `Census` action handler with `OutputHost` export and import | Gates `cx.edit_in(file_type, mode)`, reviews the action, manages staging and watches the exported file while the document is open | Provide the user's editor settings, native format writers and import as a new version. Launch only the editor chosen by host settings. Route large cross-app hand-offs through host-managed files at L3 |
| D93, layout and ink | L1, `Medium` and `ParamBridge`. L3, element display lists | Negotiates declared layouts, converts and reports an unsupported layout with an available conversion action | Describe native layouts, space and alpha truthfully. Preserve named inks in element paint |
| D95, D105, offers | L0 and every later level, `AppHost::offer` and conformance | Generates canonical files and host columns and checks each offered capability against the real adapter | Use the typed builder. Give local `asset.source` to every app asset browser at L2 and exercise native slots, routes and sinks in conformance |

For D138 the kit seals the complete connector snapshot after checking keys across pages.
`DocumentPort` preserves range and row identities, compares base and local evidence, stages
reflow and exposes the final diff to the trusted review. An adapter unable to compose a private
candidate omits the operation. The host's output checker owns native imposition bytes.

The file broker keeps folder grants per package and app profile. A recipe or watch starts only when the user starts
it in the current session. A mirror may replace or delete only a file the ledger records for that package.
The kit owns `file.read` (4 MiB per read, no file size cap), `file.snapshot` (512 MiB per explicit copy),
`folder.page` (1,000 entries per page), `folder.depth` (32 levels) and `output.file` (no per-file cap).
It checks free space against `disk.reserve` (the smaller of 5 GiB or 5 % free) and uses `output.review`
(file count, estimated bytes, first 100 names and a pattern for the rest). A `transfer.value` (64 MiB,
consumed once) carries small hand-offs.
For [D136](document-api.md#static-vector-transfer), negotiate per direction and target.
`ShellHost` authenticates each foreground review. The broker owns staging and the consumption
receipt. Each `DocumentPort` supplies its projection, coordinate map, closure and paint checks.
Only the receiver has an adoption draft. Without durable consumption or authenticated local
handoff, omit the offer. Do not synthesize it with clipboard data or guest networking.

For shared widgets `PlacementHost` supplies the document-local author mapping, conditional journal
and accepted order. The kit checks the record profile and merged capacity, recomputes public counts
and tests rendition freshness as specified in [persistence §13](persistence.md#shared-widget-recovery).
Hide shared interaction when a target lacks any required guarantee.

The store uses `store.cache` (1 GiB per package by default, at most 5 % of free disk) and `store.index`
(256 MiB per package per library or project by default). `store.index.user` defaults to 256 MiB per package per
app profile. The kit prompts with the size of a raised index quota.
Advertise [inference](compute.md#inference-service) per target, slot and phase with profile,
qualified backends, helper versions, layouts and effective limits. Require a qualified CPU reference.
A compute context or installed pack alone creates no slot. Bind a speech Job with its model set,
audio projection and time map separately. Test offline cancellation, lost device, disabled asset,
unavailable helper, mismatched pack digest and stale input before publication. Verify that an
unrelated sibling keeps working. Enforce `nn.time` across the whole call and [all byte accounts](limits.md#11-inference).

The network, local-service and device brokers are refused in the core. The later gate admits network origins per
package grant, streams bodies through broker handles and issues receipts for host-staged uploads. Long-lived
streams need their own grant class. Local services need an OS-authenticated loopback peer. Device requests would
use a host-owned handle scoped by a device grant. `device.script` stays reserved. The core offer lists none
of these routes.

Tools receive `PointerEvent::Hover`, `PointerEvent::Tick` and `Hit { node, contour, index, part }`.
The part is `Part::{Body, Anchor, HandleIn, HandleOut, Segment(t)}`. The app maps
`StrokeTarget::{Layer, Mask, Channel, Selection}` and publishes `AppState::{Foreground, Background, Brush}`.
An overlay may carry a tooltip drawn by the kit.

### 3.2 Hosting `raster.effect` end to end

This is the `raster.effect` part of a FilmCraft-shaped L1 adapter. It covers keyframed parameters,
temporal source reads, caching, saved placements and unload. Names from the app (`Image`, `ImagePool`, `Clip`,
`EffectInstance`, `EffectRow`, `Renderer`, `Session`, `Value`) stand for its own types.

The app also registers every sink and supplies `OutputHost` (section 5.8) and its headless runner (section 8).
The example uses one output. Section 5.1 covers references to other outputs.

Core, offer and registration:

```rust
pub struct Fc {
    slots: SlotTable<Fc>,
    repaint: Repaint,
}

pub struct FcRaster;

pub struct FcLive<'a> {
    pub session: &'a mut Session,
}

pub const CLIP_EFFECTS: SlotId = SlotId::new("clip.effects");

impl AppHost for Fc {
    const APP: AppId = AppId::new("filmcraft");
    type Live<'a> = FcLive<'a>;

    fn offer(offer: &mut OfferBuilder<Self>) {
        offer.processor::<FcRaster>(
            Slot::new(CLIP_EFFECTS, kind::RASTER_EFFECT, Audience::Private)
                .inputs(&[InputKind::Source])
                .fallback(Fallback::MarkedSource)
                .on_final(OnFailure::Stop),
        )
        .extension::<Temporal>(TemporalLimits::default())
        .extension::<Anim>(AnimLimits::from_bridge::<Self>());
        offer.sinks(FILM_SINKS);
    }

    fn build(&self) -> BuildInfo {
        BuildInfo::new(env!("CARGO_PKG_VERSION"))
    }

    fn attach(&self, batch: Authorized<Attach>) -> Result<Attached, AttachError> {
        self.slots.attach(batch)
    }

    fn detach(&self, generation: Generation) {
        self.slots.detach(generation);
    }

    fn wake(&self) {
        self.repaint.request();
    }

    fn notify(&self, notice: Notice) {
        self.repaint.toast(notice.text());
    }
}

impl From<&BoundEntry> for EffectRow {
    fn from(entry: &BoundEntry) -> Self {
        EffectRow::plugin(entry.id().clone(), entry.label().to_owned(), entry.bound().clone())
    }
}
```

Buffers and parameters:

```rust
impl Medium for FcRaster {
    type Buffer = Image;
    type Pool = ImagePool;
    type Host<'r> = ClipInputs<'r>;

    fn desc(image: &Image) -> BufferDesc {
        BufferDesc::raster(image.width(), image.height(), Layout::Rgba32f)
            .colour(image.space().into())
            .origin(image.origin())
            .pixel_aspect(image.pixel_aspect())
    }

    fn lend(image: &Image) -> Lent<'_> {
        Lent::pixels(bytemuck::cast_slice(image.pixels()), image.stride())
    }

    fn fill(pool: &ImagePool, desc: &BufferDesc, write: Fill<'_>) -> Result<Image, AllocError> {
        let mut image = pool.take(desc.width(), desc.height()).ok_or(AllocError::OutOfBudget)?;
        let stride = image.stride();
        write.into(bytemuck::cast_slice_mut(image.pixels_mut()), stride)?;
        Ok(image)
    }
}

impl ParamBridge for Fc {
    type Value = Value;

    fn accepts(kind: &ParamKind) -> Fit {
        match kind {
            ParamKind::Float { .. } | ParamKind::Int { .. } | ParamKind::Bool | ParamKind::Angle => Fit::Animated,
            ParamKind::Colour | ParamKind::Point | ParamKind::Choice { .. } => Fit::Animated,
            ParamKind::Asset { .. } => Fit::Static,
            _ => Fit::No,
        }
    }

    fn to_host(spec: &ParamSpec, value: &ParamValue) -> Result<Value, ParamError> {
        match value {
            ParamValue::Float(number) => Ok(Value::Number(*number)),
            ParamValue::Int(number) => Ok(Value::Number(f64::from(*number))),
            ParamValue::Bool(flag) => Ok(Value::Flag(*flag)),
            ParamValue::Colour(rgba) => Ok(Value::Colour(*rgba)),
            ParamValue::Point(point) => Ok(Value::Point(*point)),
            ParamValue::Choice(key) => Ok(Value::Choice(spec.choice_index(key)?)),
            ParamValue::Asset(asset) => Ok(Value::Asset(asset.clone())),
            _ => Err(ParamError::unsupported(spec)),
        }
    }

    fn to_plugin(spec: &ParamSpec, value: &Value) -> Result<ParamValue, ParamError> {
        match (value, &spec.kind) {
            (Value::Number(number), ParamKind::Int { .. }) => Ok(ParamValue::Int(spec.round(*number)?)),
            (Value::Number(number), _) => Ok(ParamValue::Float(*number)),
            (Value::Flag(flag), _) => Ok(ParamValue::Bool(*flag)),
            (Value::Colour(rgba), _) => Ok(ParamValue::Colour(*rgba)),
            (Value::Point(point), _) => Ok(ParamValue::Point(*point)),
            (Value::Choice(index), _) => Ok(ParamValue::Choice(spec.choice_key(*index)?)),
            (Value::Asset(asset), _) => Ok(ParamValue::Asset(asset.clone())),
        }
    }
}
```

The render call site and its inputs:

```rust
pub struct ClipInputs<'a> {
    renderer: &'a mut Renderer,
    clip: &'a Clip,
    upstream: &'a Image,
}

impl ProcessorHost<FcRaster> for ClipInputs<'_> {
    fn input_facts(&self, port: Authorized<InputId>) -> Result<InputFacts, InputError> {
        self.clip.input_facts(*port.args(), self.upstream)
    }

    fn identity(&self, need: Authorized<Need>) -> Result<InputIdentity, InputError> {
        self.renderer.source_identity(self.clip, need.args(), self.upstream)
    }

    fn input(&mut self, need: Authorized<Need>) -> Result<Input<'_, FcRaster>, InputError> {
        match need.args() {
            Need::Source { at: None, .. } => Ok(Input::Lent(self.upstream)),
            _ => Err(InputError::NotOffered),
        }
    }

    fn pool(&self) -> &ImagePool {
        self.renderer.pool()
    }
}

impl TemporalHost<FcRaster> for ClipInputs<'_> {
    fn input_at(&mut self, need: Authorized<TemporalNeed>) -> Result<Input<'_, FcRaster>, InputError> {
        let source = need.args();
        self.renderer
            .read_resolved_input(self.clip, source)
            .map(Input::Owned)
            .map_err(InputError::host)
    }
}

impl Renderer {
    fn plugin_effect(&mut self, clip: &Clip, effect: &EffectInstance, row: &EffectRow, upstream: Plane<FcRaster>, job: &FrameJob) -> Result<Plane<FcRaster>, Stopped> {
        let driver = self.raster.clone();
        let params = Sampled::<Fc>::new(row.descriptor().params(), |id, time| effect.value_at(id, clip.effect_time(time)));
        let request = Request::new(effect.placement(), job.region(), job.extent())
            .scale(job.scale())
            .time(clip.time_context(job.time()))
            .quality(job.quality())
            .intent(job.intent())
            .params(&params)
            .placement_data(effect.placement_data())
            .cancel(job.cancel());
        let mut inputs = ClipInputs { renderer: self, clip, upstream: upstream.buffer() };
        let planned = driver.plan(row.bound(), &request, &mut inputs);
        let rendered = planned.and_then(|plan| {
            let key = inputs.renderer.cache.key(clip, job).with(plan.fingerprint()).with(plan.input_identities());
            let cache = inputs.renderer.cache.clone();
            driver.cached(plan, &mut inputs, &cache, key)
        });
        driver.settle(rendered, &request, Some(upstream))?.into_single()
    }
}
```

Here the app's `read_resolved_input` fetches the exact authorized upstream occurrence,
stage, port, sample and region named by the need and used for its identity. Resolve
the [time map](compute.md#time-dependencies) once before lookup. Never pass a decoded sample
back through clip speed or silently switch to raw media. The single-port example
borrows the upstream plane and retains its identity through settlement.

Saved placements, startup and the frame loop:

```rust
impl PlacementHost for FcLive<'_> {
    fn each(&self, _document: DocumentId, visit: &mut dyn FnMut(PlacementView<'_>)) {
        for (clip, effect) in self.session.project().plugin_effects() {
            visit(PlacementView::new(effect.placement(), CLIP_EFFECTS, effect.record()).on(clip.id().into()));
        }
    }

    fn rewrite(&mut self, change: Authorized<Rewrite>) -> Result<(), EditError> {
        let change = change.args();
        self.session
            .edit_group("Update plug-in effect", |project| project.set_plugin_record(change.placement(), change.record().clone()))
            .map_err(EditError::host)
    }
}

pub fn start(effects: Arc<Catalog<EffectId, EffectRow>>, repaint: Repaint, profile: &Path, gpu: GpuShare) -> Result<Plugins<Fc>, StartError> {
    let host = Fc { slots: SlotTable::new().route(CLIP_EFFECTS, effects), repaint };
    Plugins::start(Arc::new(host), Startup::new(profile).gpu(gpu))
}

pub fn frame(plugins: &Plugins<Fc>, session: &mut Session) -> Pumped {
    plugins.pump(&mut FcLive { session }, FRAME_BUDGET)
}
```

The kit supplies wire code, instance pooling, tiling, format conversion, permission checks, generated inspector
and keyframe UI, consent, failure records, placeholders and hot reload. In EffectCraft's old adapter,
`effects.rs` (1,148 lines) plus parts of `manage.rs` served the same render seam.

The app changes its effect registry to a `Catalog` (section 4.2). Lookups that currently filter out an unknown
definition ask the catalog for a missing result, including FilmCraft's `EffectInstance::def`,
`has_standard_effects` and `gpu_chain`. The inspector mounts the kit's generated and unavailable rows.
The format stores the foreign record (section 9, change 1). [Checks FC-01](../redesign/pair/checks.md).

## 4. Registration and lifecycle from the app's side

### 4.1 Events

Pass the remaining [pump allowance](limits.md#17-views-canvas-and-parameters) to `Plugins::pump`.
Share it across windows and repeated passes of the same app frame. Charge mount operations to
the UI share as well. Check expiry before serving a queued operation and preserve one revision
for a batch. Schedule costly preparation off-thread against a snapshot. Recheck on adoption.

[Player continuations](apps/anicraft.md#test-movie) suspend just that player's transition. Retain
its original stamp and remaining budgets across mailbox turns. The app drops the suspended candidate
on cancel or drain. The kit never delivers its response to the next occupant of the slot.

```text
 start ──► Bound ──attach(g)──► Attached(g) ──entry off, updated or app exit──► Draining(g) ──leases = 0──► detach(g)
             │ per entry: Eligible | Not hosted here (why)                         new lookups no longer see g
             └ Off entries stay bound and are not attached
```

| Event | The kit does | Ports called, all inside `pump` | The app must |
|---|---|---|---|
| Startup | `Plugins::start` opens the local store, reads manifests and consent state. No plugin code runs. It builds the offer from `A::offer` and refuses to start if it differs from the offer embedded at build | None | Call `start` after its catalogs exist and before the first document opens |
| Bind | Compares each manifest entry with every slot without running code: `Eligible` or `Not hosted here (why)`. Active entries form generation 1 | `attach(1)` | Insert rows. Nothing else |
| Document open | After `document_opened`, walks the placements, builds the `PlacementTable` and the open report: bound, missing, off, changed version | `PlacementHost::each`, `notify` | Show saved or cached results and the report. Run nothing, including hooks and migrations. Never enable an entry from the document |
| First admitted demand | Checks pinned bindings, current grants and resources. Delivers the deferred Opened event at the first admitted demand of the session | Relevant driver ports | Issue fresh demand. Keep open, mount and restore inert until demand |
| Enable | Shows the consent sheet when the entry asks for a permission, stores the grant, attaches a new generation holding the entry | `attach(n)` | Have the row appear in menus and search with no restart |
| Hot reload, update | Verifies and compiles the new digest. Attaches only newly active rows after [continuity and decision checks](permissions.md#10-identity-and-trust-without-a-marketplace). Keeps saved placements on their exact pins. Drains unused generations | `attach(n+1)`, `detach(n)` when unused | Rebuild lists on the catalog's generation change |
| User upgrades a placement | Stages a [direct conversion](persistence.md#one-upgrade-plan), checks binding and grants before exposure and adoption, then replaces the whole group | `rewrite` | One undo step. Failure keeps the original |
| Disable, uninstall, suspend, revoke | Closes admission, retires affected authorities and cancels dependent work | `ShellHost::remove`, `detach(n)` | Drop affected previews and caches. Keep the records and show the reason. Restore replaced bodies |
| Profile switch | [Retire the old session](permissions.md#changing-profiles-and-removing-installations) and close its tool channels | Remove old mounts and detach bindings | Clear projections and input before starting the next session |
| Device lost | After `device_lost`, retires the device generation and quarantines implicated shaders | None | Invalidate views. Recreate a shared device outside the render callback and resubmit only after admission |
| Document close | After `document_closing`, cancels jobs and calls bound to the document and drops its table | `ShellHost::remove` | Call it before dropping the session |
| Shutdown | Stops accepting calls, cancels, joins actors, flushes logs and state, drains everything | `detach` per generation | Call `shutdown` before destroying its catalogs |
| Crash recovery | Entries that were running native or unsandboxed code during a crash start Off with a notice (kept from `lifecycle.rs:649-685`) | None | Nothing |

**The safe point.** A `Bound` handle, Job or `AudioUnit` holds a generation lease. Stop new lookups before
draining. On update a final job can finish on its leased digest while authority remains live. Detach in `pump`
only after the last lease retires. Keep saved pins available separately for open documents and undo.

**Revocation.** From L0 use one kit coordinator per app and profile across GUI, automation and headless use.
Close admission on disconnect or an unclean shutdown until recovery. Send policy, scope and identity changes
to the gate before serving a new context. Order revocation against each delivery, native commit and publication
unit. Recheck authority under that guard. A lease never extends a grant. If revocation wins, drop pending work,
retire affected instances and clear their results, including mount, accessibility and store data. If handoff
wins, retain its receipt. Replay only a matching receipt after a lost acknowledgement. Otherwise report
`OutcomeUnknown`. The kit pre-reserves sensitive receipts, redacts activity and offers Clear under
`activity.age` (30 days) and `activity.records` (1,000 records per entry).

At L1 check the authority generation atomically at audio handoff. Retire old queued blocks, use the prepared
bypass or silence for a withdrawn route and request a graph rebuild via `Pumped::changed().audio`. Retire the
unit off the callback. No UI, audio or render thread waits for a helper to exit.

### 4.2 What the app's registries must support

Unload without restart is a property of the app's registries, so it is the first app change. Today EffectCraft's
API 2 registry has fixed process-wide slots and leaked descriptors (`crates/effects/src/plugin.rs:43-55,504-534`),
FilmCraft's `effect_defs` are static with borrowed names, MaterialCraft's `NodeDefinition` is static, most
`command_specs` are a `OnceLock`, and every dock has a closed panel enum. Each registry that takes plugin rows
becomes a craft-libs `Catalog` (section 9, change 2) and must hold these seven properties:

1. Rows are owned values. No `&'static`, no leak, no global slot array.
2. Lookups go through an immutable snapshot. A render, export or job keeps the snapshot it started with.
3. Every row has an owner: built-in, or a generation. Removal is by owner.
4. No fixed capacity.
5. A generation counter changes on every attach and detach. Menus, search indexes, inspectors and caches that list
   rows rebuild when it changes.
6. A lookup answers `Found(row)` or `Missing(id)`. Code that walks a stack handles `Missing` on purpose. A
   `filter_map` over definitions is a bug (EffectCraft `render/src/pipeline.rs:911-915`, FilmCraft `gpu_chain`).
7. Add a variant carrying a stable place key, such as `Plugin(PlaceId)`, to each host’s closed panel or tool enum. Count it as new adapter work in every app, including EffectCraft at `c365cc90aa69`.

### 4.3 Built-in and plugin entries side by side

| Subject | Rule |
|---|---|
| One list | A slot's catalog holds built-in rows and plugin rows. Menus, the effects browser, node search, the command palette and the shortcut editor read that one catalog. There is no "Plug-ins" submenu unless the app wants one |
| Ids | Never collide. Built-in ids keep their form. A plugin row's id is the entry id, `package/entry`, and the slash is reserved for it |
| Sorting | By the app's own group, then label, then built-in before plugin, then package id. Stable across locales |
| Provider | A plugin row carries a badge and tooltip (package name and version) drawn by the kit's `shell::Menus`. Two rows with the same label show the provider inline |
| Not listed | An entry that is `Not hosted here` or Off is absent from the app's lists and shown in the Plugins window with the reason |
| Search | Matches label, entry id, package name and declared keywords, built-in and plugin alike |
| Commands | A plugin `command` entry is a row in the command catalog. The palette, menus, shortcuts, automation and macros reach it through the same id, and each caller keeps its own authority (`Origin`) |

## 5. The render contract

### 5.1 Plan and execute

```rust
impl<M: Medium> Driver<M> {
    pub fn plan(&self, bound: &Bound, request: &Request<'_>, host: &mut M::Host<'_>) -> Result<Plan, RenderFailure>;
    pub fn execute(&self, plan: Plan, host: &mut M::Host<'_>) -> Result<Output<M>, RenderFailure>;
    pub fn cached<C: FrameCache<M>>(&self, plan: Plan, host: &mut M::Host<'_>, cache: &C, upstream: C::UpstreamKey) -> Result<Output<M>, RenderFailure>;
    pub fn settle(&self, result: Result<Output<M>, RenderFailure>, request: &Request<'_>, source: Option<Plane<M>>) -> Result<Settled<M>, Stopped>;
}

impl<M: Medium> Settled<M> {
    pub fn into_single(self) -> Result<Plane<M>, Stopped>;
    pub fn plane(&self, port: &str) -> Result<&Plane<M>, Stopped>;
}

impl<M: Medium> Plane<M> {
    pub fn buffer(&self) -> &M::Buffer;
}
```

A `Plan` answers `fingerprint()`, `input_identities()`, `needs()`, `covers()`, `varies()` and `backend()`.

**Dispatch (D108).** At the first level that uses compute, including a session-only app rendering previews,
register the UI thread with `Startup`. An app that renders on that thread must add a render thread. Submit
an immutable request there and post completion back. The UI thread cannot open `Engine::scope`. The render
thread calls the driver and waits inside the scope without running any task. Only kit workers run its tasks.
Supply the document, owner, priority, cancellation generation and enclosing deadline.
The kit seals the [request deadline](compute.md#admission) in `Work` and reserves
memory. A pending decode releases workers. Resubmit on readiness with the same deadline,
remaining budgets and generation. A parked session read may request
a render through the app queue. It cannot enter another guest synchronously or hold the app pump open.

| Call | When the app makes it | Plugin code that runs | Returns |
|---|---|---|---|
| Read the bound descriptor | At attach and placement creation | None. The verified manifest holds the description | Parameters, ports, extensions, declared reads, margins, time dependence, state, CPU and GPU capability |
| `plan` | Before rendering a frame, tile batch or object | Pure planner on a plan cache miss, again after a probe | Validated needs, input identities, output coverage, fingerprint and backend |
| `execute` | On an output cache miss | The run phase for a kernel path. None for a graph or shader path | Output buffers and a report |
| `cached` | Instead of a direct `execute` when the app supplies a frame cache | The same execution on a miss. None on a valid hit | Complete outputs and their receipt |

Pixel, geometry and value Processors use interchangeable pooled instances. Only declared state survives a call.
The host owns, checkpoints and restores it. Value kinds have an implicit plan. Audio uses section 5.9.
Neither Processor phase can make host calls. Only `interact@1` handles on-canvas controls in the session.

1. The driver supplies `InputFacts` for each input (bounds, grid, format, time range and rate), the bound
   extensions, parameters, placement data, time and output request. A cached plan needs no guest call.
2. A planner can defer with `g.defer()` after requesting a probe of an input or a small graph. It can ask for
   content bounds, statistics, a histogram or a thumbnail. The driver validates each reduction, resolves its
   authorized needs and computes the answer. Cache answers by input identity and reduction. Call the pure
   planner again with those answers.
   Charge all rounds together under the Processor call budget. Enforce `probe.rounds` (2 rounds per plan) and,
   for a small GPU result, `device.readback` (64 KiB). Further requests fail with `ProbeLimit`. Pending media
   stops planning. Empty bounds are a valid answer.
3. Validate the complete plan and resolve each input identity before looking up the app's output key. On a miss
   render only outstanding needs, execute and cache the validated output. FilmCraft may already have its upstream
   image. A tiled app renders only the requested regions. Reuse reads shared with a probe.

With `outputs@1` a plan can name typed coverage, ids, depth and motion outputs beside `main`. The slot picks the
stack output. Another placement consumes a named output by reference. Check its type, scope and dependency cycle
before scheduling and include the producer, output port and revision in the input identity. A `raster.effect`
may return coverage alone. No conversion through colour is needed.

A `Request` carries the placement, the region and full extent, the scale, a `TimeContext`, the quality (`Draft`,
`Final`), the intent (`Preview`, `Final`, `Derived`), the colour tag, a `ParamSource`, placement data,
a `Cancel` and the enclosing deadline when present. The app resolves its preview setting to `Draft` or `Final` quality before invoking the planner.
The kit validates it: a region outside the extent, a non-finite scale or a time outside the placement's span is
`Unsupported`, never clamped.

### 5.2 Who owns buffers and textures

| Thing | Owner | Rule |
|---|---|---|
| Input buffer | The app | Lent for one probe or `execute`. Read-only. The kit keeps no pointer after return |
| Output buffer | The app pool | `Medium::fill` charges the app. Write the buffer whole or drop it. Hold its immutable lease through consumption |
| Scratch (pyramids, pass targets) | The kit | Charge host scratch to the pool and device targets to the step and device budgets. Guest scratch stays inside linear memory. Lives for one `execute` or in the kit's bounded scratch cache |
| Guest memory | The kit | The app never sees it |
| GPU input texture | The app | `Medium::texture` grants sampling only by default. A planned readback requires explicit copy usage or a legal, separately charged device pass into a copyable texture. Reject the route if neither is available |
| GPU output texture | The app, when its pool returns GPU-backed buffers | No readback between GPU passes. One explicit, budgeted transfer per CPU/GPU crossing, including a CPU sink |
| Processor state (simulation, feedback) | The kit | Checkpointed by the host for replay. Audio signal state stays in the pinned instance |

### 5.3 Colour and pixel format

| Subject | Rule |
|---|---|
| Contract | Default `Layout::Rgba32f` is scene-linear, premultiplied RGBA. Superwhite values are valid |
| `BufferDesc` | States what the app's buffer is: size, stride, origin, pixel layout, alpha convention, colour tag (primaries, transfer, range), pixel aspect and scale. It must be true: conformance checks it with a superwhite impulse and a half-covered alpha probe |
| Conversion | A canonical buffer is lent as it is. Anything else (PhotoCraft's straight alpha, VectorCraft's straight RGBA8, FilmCraft's direct RGBA8 export branch) is converted by the kit on the way in and back on fill. The app writes no conversion code |
| Colour space | A plugin works in the host's working primaries and is told which. An entry that declares a required space gets a conversion from the kit's colour service. `ColourTag::Data` (height, normal, mask, TextureCraft data channels) is never colour-converted |
| Document modes | A slot lists supported modes and layouts. The entry may accept `Layout::{Cmyka32f, Lab32f, Gray32f, Spot(n)}` as well as `Layout::Rgba32f`. The kit converts supported pairs or shows why the entry cannot run and offers conversion where possible. Element paint carries ink names |

### 5.4 Regions and time

| Subject | Rule |
|---|---|
| Region | An integer rectangle in the output pixel grid at the request's scale. The origin may be negative. `covers` may be larger than the request when the slot allows growth (a glow past the layer edge), or smaller |
| Output size | Saved, re-evaluated slots keep the requested pixel grid. Bounds may grow only by declared reach. Resolution changes belong to commands, exporters and export-only slots. Only an export-only `raster.effect` slot can offer `extent@1` |
| Needs | Each need names its own region and time. The app honours the declared reach within the offered output grid, or returns `Unsupported`. `temporal@1` uses `temporal.samples` (32 frames per request), `temporal.window` (±10 s), `temporal.anchors` (4 frames per step anywhere in the clip) and `temporal.atlas` (32 times of one layer per atlas). A Job can read its bound inputs in clip order under `common::OwnFrames` |
| Scale | Pass full-resolution values, actual X and Y grid maps, crop origin and pixel aspect. The kit scales pixel units and maps input halos before tiling |
| Time | `TimeContext` carries local, sequence and mapped source times, frame duration, span, shutter, sample ordinal and count, field and seed. The kit converts to Processor ticks. Document reads use `Time { clock, count }`. Map variable rates, holds, reversal and nesting. Same-layer reads stop immediately upstream of this placement |
| Fields and transitions | Supply woven rows with full-grid parity, field order and both sample times. Supply ordered transition inputs on the same grid. Progress is (t − start) / duration over the half-open span. Only declared empty sides give transparent black. Wait for pending media and fail missing handles. Never freeze an endpoint |
| Blends | Supply a placed foreground and read-only backdrop. Apply layer opacity once |
| `varies` | Says whether the result depends on time. A static entry on a still input is planned once |

### 5.5 Caches and cache keys

| Subject | Rule |
|---|---|
| Fingerprint | The driver hashes every visible input, including binding and offer, parameter bytes, placement and blob digests, source stamps, validity, nested bindings, time, seed, grid, outputs, selection epoch, read entitlement, state prefix, probe answers, resource digests, service revisions, execution profile and grant epoch |
| The app's key | The kit seals the app’s current upstream revision and key, the fingerprint, exact resolved need identities and current authority generation |
| Who caches what | The app's cache owns output buffers. The kit caches manifest descriptors, reductions, plans, modules, shaders and scratch. Reason: two caches for the same pixels double memory and split eviction |
| Assets | An asset parameter's identity is the asset's content digest. EffectCraft's path-based `stamp.rs` and `RasterHost::read_key` are deleted |
| Disk caches | Store complete results with receipt, checksum and execution profile. Mark degraded previews in a separate partition. Invalidate dependent reductions, temporal prefixes and affected regions, including old and new mask bounds |

At L1 and later, `Driver::cached` constructs the checked key over the app’s `FrameCache<M>`. Partition by document, audience, effective permission scope and authority generation. Check before lookup, atomically before inserting any completed fill and again at the ordered handoff for every sink. A deferred miss supplies no successful plane. Keep the saved path, kernels, device profile, precision and quality rules with the placement. A path change requires explicit choice and new keys.

### 5.6 Cancellation and failure

The app advances `Cancel` when a frame is no longer wanted. The kit checks between tiles and passes and
uses the [engine stop policy](engine.md) for runaway calls (D115).
A cancelled `execute` returns `Cancelled` and has written nothing the app can see.

```rust
pub enum RenderFailure {
    Pending,
    Missing(PlacementId),
    Off(PlacementId),
    Denied(Denial),
    Unsupported(Reason),
    Failed(Fault),
    OverBudget(BudgetKind),
    DeviceLost,
    Cancelled,
}
```

A pending input or module returns `Pending` without a Health fault. Cancellation retires only the affected waiter.
Record other failures against their request, binding and generation before return.
A stale status cannot qualify or veto another attempt.
`settle` applies the slot policy once. The app never substitutes a buffer itself.

| Failure | `Preview` | `Final` | `Derived` |
|---|---|---|---|
| `Pending` | Mark waiting and resubmit on readiness | Wait within the admitted budget or stop | Defer without writing |
| `Missing`, `Off`, `Denied` | The kind's fallback, and the placement is marked | The slot's `on_final`: `Stop` (default) or `Warn` | `Stopped`: nothing is written |
| `Unsupported`, `Failed`, `OverBudget`, `DeviceLost` | Fallback and mark. `call.overruns` (3 consecutive budget overruns) pauses the entry | `Stop` | `Stopped` |
| `Cancelled` | `Stopped`: the frame is abandoned | The job ends as cancelled | `Stopped` |

A marked placement appears in the frame report and Health. The kit shows the badge and viewport notice.
`Warn` requires an allowed substitution under [persistence §4](persistence.md#4-fallbacks-by-kind) and explicit
acceptance before delivery. Record it in the receipt. No warning can waive a block. Never cache fallback under a
success key.

### 5.7 GPU device sharing

| Subject | Rule |
|---|---|
| Shared device | The app hands its `wgpu` device and queue to `Startup::gpu`. Plugin shaders and host kernels run on it, so textures stay resident across built-in and plugin steps. The kit names `wgpu` by version; the app's lockfile decides the source (section 9) |
| No app device | Use a qualified kit device, including a qualified software device. Omit unsupported extensions. Without a device, shader work returns `Unsupported`. A CPU path needs its own binding |
| Shaders | Core is full-screen fragment passes only. Compute passes and storage buffers need `gpu-compute@1`. Draws of host-owned vertex, index and instance buffers with depth need `draw@1`. The kit validates WGSL, owns pipelines and bind groups, and keeps the loop guard from `plugin-wgpu`. The app never sees a plugin's shader |
| Completion | Probe a newly admitted shader and device pair off the UI thread. The kit awaits fences, validates status and finite samples, checks generation and keeps in-flight charges until retirement, even on cancellation |
| Memory | GPU allocations are reported through `Startup::gpu_budget`. The kit admits declared step and array sizes under [device limits](limits.md#5-device-gpu), against the app's device budget |
| Unsupported device | A GPU-only entry on a device that cannot run it is `Unsupported`, shown in the slot. It never falls back to the source |

### 5.8 Every output path uses the same driver

An effect that works in the viewer and is skipped in the export is the failure this design exists to prevent
([checks](../redesign/pair/checks.md) FC-01, FC-05, EC-06). Four mechanisms close it.

| # | Mechanism | Detail |
|---|---|---|
| 1 | One way to run an entry | Every sink runs its Processors through the same driver (`AudioDriver` for audio). Preview, export, proxy, thumbnail, still, print, plot, bounce, batch, direct writer and headless paths use their own `Intent` |
| 2 | Every sink is in the offer | `OfferBuilder::sinks` lists each one with an id and an intent. The command census marks every command that writes output; `export-offer` fails when such a command names no sink |
| 3 | Every write goes through `Guarded` | `plugins.guard().write(sink, &request, \|stage\| …)` asks `OutputHost::scope`, runs applicable `hook.check` entries, consults Health for the scope, hands the app a staged destination, and publishes or discards. A sink whose scope holds a failed or missing placement cannot publish silently even if the app dropped the error, because Health is the kit's |
| 4 | Conformance drives every sink | With a probe effect whose output is recognisable (section 7, P1 and P2) |

`OutputHost::scope` captures the dependency closure for the requested roots, times and channels. Include nested
sources, sidechains, external assets, missing paths of uncertain reach and required checks. `Guarded` binds the
snapshot, leases, destination, generations and accepted coverage to one publication attempt. Its preflight uses
[persistence §6](persistence.md#6-export-and-final-output) separately from the driver's render intent.

- **NativeCopy**, before L0. Preserve records and referenced media even with missing entries. The atomic writer
  checks the format. A user-invoked manual save check is advisory. Autosave and recovery never invoke hooks.
- **Draft**, from the first render slot. A preview can show a marked substitution. A failed `Derived` request
  writes nothing. A degraded display belongs only in the preview partition.
- **Delivery**, from the first output slot. Pin revisions, package digests, media, fonts, models and execution
  profile for the job. Check every worker before output. A failed required check blocks. An unattended warning
  needs advance acceptance of those exact codes. Headless inspection runs no guest. A farm worker must report
  its actual profile, scope, quality, identities and substitutions.

#### What reached the writer

For rendered output, freeze expected coverage from the requested roots and resolved
plan before consuming results. Identify each occurrence in dependency order, upstream
branch, exact time, port and required output region. Include nested sources. A raw source
export excludes the bypassed stack only when the declared route actually requests raw
media. NativeCopy has no rendered coverage requirement.

The kit pairs each immutable buffer lease with its provenance in a host-only `Plane<M>`.
Use a checked source plane for the original input. Match each resolved input identity
against the supplied lease before lending it to the driver. `settle` checks the requested ports
and records results or explicit substitutions. `into_single` requires exactly one
output. `plane` accepts only a requested port name. Neither selector sheds the receipt. A cached plane must pass the same identity,
authority and quality checks and acquire a fresh handoff for this attempt.

Pass planes through composition, conversion and the writer. A host transform derives a
new plane from the actual ordered inputs and output lease, including the transform and
coverage mapping. A fused pass retains the same logical dependencies. A writer consumes
the plane through the guarded path. Only the registered encoder input can record consumption
for that stage, by taking the plane and recording its lease at successful submission.
Bind the encoder instance and its drain result to the same stage. An ordinary byte
write or a loose receipt cannot satisfy this obligation. For a guest exporter record
the exact admitted stream inputs at the kit boundary. Require the sink's decoded
control separately. Keep immutable storage through asynchronous consumption and fences. Share
dependency records, charge metadata to the request and fold completed regions into
bounded coverage as the writer drains. Refuse overflow before handoff.

Before admitting a set or item, `Guarded` compares required coverage with what its
writer consumed under the same attempt, revision, intent, quality and generations.
Count each required output sample once, excluding halo reads. Fail a gap, duplicate,
wrong predecessor or unaccepted fallback even with healthy dispatches. Recheck the
actual decoded result in conformance. Provenance alone cannot verify transform math
or what a host codec wrote. Delivery still requires the separate broker outcome.

### 5.9 Audio

```rust
impl AudioDriver {
    pub fn prepare(&self, bound: &Bound, host: &mut dyn AudioHost, placement: PlacementId, data: Option<PlacementData>) -> Result<AudioUnit, RenderFailure>;
}

impl AudioUnit {
    pub fn process(&mut self, cycle: DeviceCycle, block: &mut Block<'_>, events: &[Timed], transport: &Transport) -> Processed;
    pub fn render(&mut self, cancel: &Cancel, block: &mut Block<'_>, events: &[Timed], transport: &Transport) -> Result<(), RenderFailure>;
    pub fn reset(&mut self);
    pub fn latency(&self) -> u32;
    pub fn tail(&self) -> Tail;
    pub fn status(&self) -> UnitStatus;
}
```

```text
 prepare(config, data) ──► Ready ──process──► Running ──reset──► Ready
 Running ──trap or stop──► Bypassed ──user re-enables and prepares──► Ready
 drop on any thread ──► the kit's retire bin ──► freed on a kit thread
```

At L1 `AudioDriver` implements [engine §11.6](engine.md#116-live-audio-timing). The app passes its path
configuration at prepare and routes the completed output unchanged. The status drives meters and notices.
It must never cause a second substitution. `Processed` carries the engine outcome, including
`Retired` for closed delivery and `Overflow` for a rejected event batch. Never route a retired mix.
`reset` marks the next guarded dispatch. It never calls a guest on teardown. For a missing entry, prepare the saved stem or kind fallback
off the callback under [persistence §4](persistence.md#4-fallbacks-by-kind). Live timing applies to armed units.

| Step | Thread | Rule |
|---|---|---|
| Prepare | Graph builder | Pin one instance per placement. Reserve event buffers and memory. Touch committed memory and armed preload pages before arm and keep them resident (`audio.resident`). Refuse arm on failure. Expose the engine's flush mode through `cx.flushes_denormals()`. Where absent, including web, `craft::dsp` flushes in software |
| Process | Live callback | Qualify offline first. Use guarded Wasm in a separately qualified desktop live path. Promise no hard wall-clock deadline on a non-real-time desktop. No current live web offer. A future metered worklet needs proof of clocks, stop and residency. Metering alone cannot qualify. Supply separate planar f32 buses, timed events, transport and the prepared dry route. No allocation, lock, wait, host call or log. Swap units only at a block boundary |
| Deadline | Live path | `audio.deadline` is an advisory threshold equal to the path’s device period, even for a split block. Keep valid late output for its open destination. Sum elapsed spans by cycle and normalize before recording `audio.meter` with peak and 99th-percentile shares of that period. Lateness never bypasses. Show the meter in the insert and Plugins window |
| Missing output | Live path | A trap, stop or missed helper slot needs an aligned substitute. Retirement and overflow follow engine §§8.1 and 11.6. The kit writes latency-matched dry audio for an effect, unchanged input events for a note effect or silence for an instrument. A missed slot alone does not bypass |
| Fault | Engine and control thread | `audio.stop` ends a call at the longer of 2 device periods and 20 ms of its own thread time. A stop counts as a trap. Under `audio.traps`, 1 trap bypasses the placement and 3 in a session turn the plugin off. Release only affected notes. Record the fault in Health and notify once off the callback |
| Latency and tail | Graph builder and mixer | Compensate parallel paths in samples. Rebuild on `latency_changed` or reprepare. After input ends, supply silence for the declared tail. Require a finite bounce range for `Tail::Infinite` |
| State | Block boundary | Mark reset on a transport jump or resumption. Never enter a failed instance. Apply `restate` to saved state changes. Keep signal state in the instance and never checkpoint it. Persist parameters, declared state and placement data off the callback |
| Offline | Kit worker | Use `render` on a fresh offline unit under [engine §11.7](engine.md#117-offline-audio-and-cancellation). Carry the same cancellation and budget through splits, loader and helper waits. Fail the staged bounce before publication on any fault |

The app maps sample offsets and sounding occurrence IDs to `Timed { offset, event }`. Use
[SDK §5.9](sdk.md#59-audioeffect-audioinstrument-noteeffect) and [format 17](engine.md#81-layouts)
for the single event order, directions, limits and overflow recovery. Consume `NoteEnd` at the host.
Route notes in the same graph block where required and controls at the next graph block start.
Wire declared note, key, side and auxiliary ports. Route lock-free feeds, voice counts and sleep status
to the mixer. For `clip@1` project the [bound clip map](sdk.md#bound-audio-clip) at prepare and through
`MediaHost::info` for the bound analysis Job. Derive allowed ranges from the pinned rendition, including
cuts and channel restrictions. Revalidate each sample page. Rebuild and retire the old projection on edit.
Refuse an inexact mapping. Keep all source I/O off the callback.

**Streaming (D110, D121).** Bind every declared set under §2.5. Resolve the
[program manifest](persistence.md#bank-index-version-1) and [verified sources](permissions.md#audio-source-verification).
Return ordered slots from `cx.stream_slots(id)`. The kit owns all [engine §6.6](engine.md#66-stream-pages-streaming1)
admission, phase tracking, error handling and read-ahead. Reserve full pages, onset copies, current
and future staging, and fades before promising sound. Show disk misses separately from capacity
refusals. Rebind a changed source explicitly. Retire the entire affected generation on revocation.
A refused replacement cannot partially update parameters, the program manifest or the running unit.

For [native audio](native.md#8-real-time-audio), add one block of latency. Never wait for the reply in the
callback. Supply device workgroup membership where available. The kit requires real-time scheduling and that
membership for helper audio workers. A profile unable to grant them is offline only. Charge `helper.count`
for the [appropriate slot](native.md#authority-and-placement), `helper.memory` (512 MiB by default) and `helper.threads` (1 worker by
default, up to half the cores and at most 8 workers) once per helper. Admit one native placement per exclusive helper.
Charge latency per serial node. Reject a reply for a past presentation slot.

### 5.10 Per-keystroke providers

`text.checker`, `text.completion`, `geometry.snap` and `doc.checker` answer while the user types or drags. The app
never waits for them. The per-keystroke Provider row sets `call.work` (20 ms) and `call.elapsed` (50 ms).

| Step | Rule |
|---|---|
| Change | The app calls `plugins.changed(document, Change::Text { story, range, revision })`. Coalesce by live request scope. For text checkers and completion require read and proposal before projection. A caret alone gives a selection checker no text |
| Answer | Bind answers to the entry and digest, live document instance, request, content revision, anchor evidence, projection including boundary roles, applicable selection and grant generations, rule and dictionary versions. `pump` reports `changed().findings`. The app reads the store while it paints: `plugins.findings(document, visible_range)`. There is no callback into the app and no port |
| Stale answer | Repeat admission before lazy resolution, display and acceptance. On any mismatch retire the request, queued resolve, marks and review. Remap geometry only for current evidence. An edit map can help form a fresh projection, never transfer acceptance. Require fresh review for the host to apply a [fix](document-api.md#6-propose-a-fix) |
| Completion | The kit discards late answers. The app shows built-in completions first and merges plugin rows when they arrive |
| Snapping | Resolved by the host. A `geometry.snap` entry returns candidates for the visible region once per view change. The kit picks the winner per pointer move with no plugin call |

Keep the native revision private. A hidden edit can invalidate an exact-revision
acceptance in the host. Do not wake the guest, advance its scoped token or issue a
replacement call solely for that change. Wait for admitted input or an explicit refresh.

## 6. The offer

### 6.1 What an app publishes

**Platform qualification (D159).** Generate only the rows the build implements and has qualified.
For the same published target name across distributions use the common proven set or give distinct
build targets distinct files. An offer is a ceiling. At startup intersect it with the matching local
qualification record and observed facilities. Use the same pure binder on this smaller offer. Keep
the result private and versioned. Repeat before use when the machine, runtime, policy, profile,
storage, worker transport, device or sink changes. Retire affected work before reuse. A positive
offline CLI comparison establishes a static match only.

Bind evidence to the shipping app and kit revisions, OS and architecture or browser and page policy,
execution variant, required device and output backend, operation and intent. Record the positive
fixture, refusal control and recovery result. A missing proof removes that route from the
affected implementation. Recompute eligible candidates, dependent entries and level. An offline
processor alone cannot advertise live playback. Keep the [platform cases](research/platform-review.md)
alongside the adapter tests. No package flag, grant or developer setting expands the target.

Join proofs on the same build, target, slot, implementation and compatible saved
execution profile **before** testing coverage of mandatory operations, intents and
sinks. Derive requirements from the registered contract and independently inventoried
routes, never from surviving proofs. Each required route must have current evidence
on its own backend under that combination. Preview and export may have distinct
settings and devices within that profile. A Wasm preview plus a native-only export
cannot qualify either variant. Keep optional capabilities only on candidates that
prove them. Remove failed candidates before counting slots. Losing the last
complete candidate withdraws the slot. An individual package mismatch refuses its
binding without removing a host slot usable by other packages.

Commit one `offers/<app>.<target>.json` per build target, including the default (D105). For example,
`offers/filmcraft.desktop.json` and `offers/filmcraft.web.json` describe separate builds. An L1 desktop offer
would record these fields.

| Fields | Example or rule |
|---|---|
| `offer`, `app`, `build` | Schema version, `filmcraft`, app and kit versions, craft-libs revision and target |
| `apis`, `descriptor_revisions` | Supported API numbers, for example `[4]`, and exact revision lists keyed by each API, for example `{"4":[1]}`. Check every present module against its own pair |
| `wire`, `format` | Highest readable registry version, for example `"4.0"`, and supported package format numbers, for example `[1]`. Require the same wire major and at least the package's minimum minor |
| `wasm_profiles`, `model_profiles` | Validation profiles this target can read, for example `["craft-wasm-1"]` and `["craft-nn-1"]`. An empty list serves none. Execution still needs a qualified route |
| `level` | `L1`, computed from the registered capabilities |
| `slots` | `clip.effects` accepts `raster.effect@1.0` at `L1`, labelled Clip effect with private audience |
| Slot contract | Source input, main output, animated float and colour parameters, static asset parameters, `Layout::Rgba32f`, GPU and CPU paths, marked-source preview fallback and stop on final failure |
| Slot extensions | `temporal@1.0` at `L1` with named temporal limits. `anim@1.0` at `L1` with parameter kinds from `ParamBridge` |
| `families`, `commands`, `hooks`, `services` | The typed families and their operations, Normal exposed commands and effects, hook points and service versions. Empty collections omit no required capability |
| `sinks` | Each sink id and intent, for example `monitor` with Preview, `export.movie` and `export.frame` with Final, `proxy` with Derived |
| `limits` | Fixed names and any registered overrides, for example `placement.records` (16,384 records per document or catalogue item). The kit resolves defaults from [limits.md](limits.md) |

Each offered capability has a named adoption level. A capability absent in a build has no row. The build computes
a static upper bound on its level from qualified registrations. Recompute the local level under §6.1.
The binder can still refuse a particular document or machine at run time.

### 6.2 How it is generated

- `Offer::of::<A>()` runs `A::offer` on an `OfferBuilder`, adds the command rows from `Census`, computes the
  level and sorts everything. It needs no running app, no document and no GPU.
- `cargo xtask export-offer` writes the canonical file for its target. The build embeds that file.
  `Plugins::start` compares the generated static registrations to the embedded offer and refuses a mismatch.
  Losing local qualification narrows the effective offer without invalidating an otherwise matching build.
- A release copies the file beside the app binary. The kit repository keeps each released offer for the CLI.
- `craft-ext offers table` generates the host columns in [kinds.md](kinds.md) from the canonical offers. Revision 2
  uses the levelled rows in the [app plans](apps/README.md) until those files exist.

### 6.3 How CI fails on a breaking change

`cargo xtask export-offer --check` regenerates the offer and runs `offer::diff(committed, generated)`.
Also diff the generated offer against each supported [archived target](tooling.md#13-continuous-integration-for-authors).
Apply the breaking-change rule to lost reader support as well as lost slots.

| Change | Class | CI |
|---|---|---|
| New slot, newly offered extension, new sink, new command, new family, new service, new parameter kind, new input kind, a higher limit | Additive | Passes when the committed file is updated in the same pull request |
| Slot removed, audience changed, kind or extension version narrowed, extension removed, major changed; input, parameter kind or mode removed; command removed or its argument schema narrowed; family or service removed or its major changed; a limit lowered; a sink removed; `on_final` relaxed from `stop`; the level lowered | Breaking | Fails. It passes only with an entry in `offers/<app>.breaks.toml` that names the item, the reason and the app version, which the Plugins window then shows to users whose installed entries lose their slot |
| Generated offer differs from the committed file | Stale | Fails |
| A registry command with no exposure class, or an output command with no sink | Undecided | Fails (`Census::undecided`, kept from `access.rs:97-99`) |
| An offered route fails its fixture, or an implemented plugin route is missing from the offer | Capability mismatch | Fails C7, with app, target, slot and operation |
| The generated host columns differ from the checked-in table | Stale host list | Fails the `craft-ext offers table --check` comparison |

A2 checks the canonical file against a regeneration from the actual target adapter. C7 then binds a probe through
that same file and invokes each advertised input, output, parameter, family operation, extension, service and
slot route on the real adapter. At L0 use a code-free package and observe native library registration
and withdrawal. Require zero guest execution throughout. The kit checks results with the port contract and fixture witnesses. It also
enumerates the registered plugin entries and sinks to catch a route that was left out. A probe advertised at the
wrong level, a live port that returns `NotOffered`, a browser with no local source mount or a route reachable
despite its absence in the offer fails the check. Keep the test at the target whose build produced the file.

### 6.4 How `craft-ext check --offer` uses it

`craft-ext check --offer <app|file>` may first build the author's project and run its descriptor.
Binding itself runs no app or guest. Use `inspect <file.craftplugin> --offer <app|file>` for a packed file.
It reads an explicit file, the offer beside an installed app or the copy shipped with the CLI. For each entry
it lists every eligible slot or the reason none matched. The binder is the same one `Plugins::start` uses.

Match the kind and each required extension by equal major and a slot minor at least as high as the entry's.
Check declared minimum limits, parameters, inputs, operations, families, commands, permissions, services and
compute paths. Report unsupported optional extensions to the entry as unavailable. A dynamic check can narrow
the binding only. On the web a host-calling phase needs a [proven worker round trip](engine.md#123-browser). Without it the entry
binds as `Not hosted here` with the reason. Use browser picker tokens and check tab and request generations on
delivery. `--all-offers` prints entries by app and target. A package that binds nowhere fails the check.
Releases also run the [previous-package comparison](tooling.md#check) for every supported pairing.

## 7. Conformance

The conformance plan runs the kit's suite in each real app against the kit's probe package.
The app implements `craft_plugin_adapter::conformance::Subject`, evolved from
`plugin-adapter/src/conformance.rs:116-131`.

```rust
pub trait Subject: Sized {
    type Host: AppHost;

    fn open(scratch: &Path) -> Result<Self, String>;
    fn plugins(&self) -> &Plugins<Self::Host>;
    fn live(&mut self, run: &mut dyn FnMut(&mut <Self::Host as AppHost>::Live<'_>));
    fn place(&mut self, slot: SlotId, entry: &EntryId) -> Result<PlacementId, String>;
    fn user(&mut self, action: UserAction) -> Result<(), String>;
    fn save(&mut self) -> Result<Vec<u8>, String>;
    fn load(&mut self, saved: &[u8]) -> Result<(), String>;
    fn write(&mut self, sink: SinkId, into: &Path) -> Result<SinkReport, String>;
    fn cache_key(&mut self, placement: PlacementId, time: RationalTime) -> Result<CheckedFrameKey, RenderFailure>;
    fn touched(&self) -> Touched;
}
```

`UserAction` covers what a user does: undo, redo, duplicate, remove, set a parameter, add a key, seek, edit an
input, select. `touched` counts calls into the app's own mutation and I/O functions, so a case can prove that a
denied request never reached them. The offer selects the cases by slot and extension. A missing lower level
never skips a case for an offered slot.

At Kit run A2 against fixture offers. At each target repeat A2 and C7 with the real
reader. Omit API 4 and its revision row from an otherwise matching offer and require
`NotHosted::Api`. Invoke the same pure public binder used by CLI and target registration
with one immutable verified package. Swap just one offer field at a time and require the
exact reader refusal, including revision, wire floor, package format and validation
profile. Include a data-only package, an otherwise valid Wasm entry, and valid Wasm beside
a statically readable but unqualified native alternative. Positive fixtures bind to their
specific slots. A null binder yields no binding and starts no guest. Restore the matching
field and require its slot. Copying a desktop cell into the web column must fail
`craft-ext offers table --check`.

At E8 and F5 compare [archived cases](tooling.md#13-continuous-integration-for-authors)
in both supported directions. Run the released guest on the candidate host and the
candidate guest on the released host. Verify each reader's digest. Compare independently
decoded sink output to the frozen result. For refusal require intact data and zero
guest work before admission. After both effects succeed substitute the first plane
for the second at the writer. The comparison must fail even with two dispatch receipts.

| Id | Case | Runs for | Relation it proves |
|---|---|---|---|
| C1 | One undo step (kept) | L2 | One plugin transaction is one undo step. A failing one leaves document, selection, history and events unchanged |
| C2 | Refused commands (kept) | L2 | Commands of class Management, Core and Internal are refused on every guest route |
| C3 | Plugin data (kept) | L1 | Placement records and `DataBag` values survive save, load, duplicate, copy, undo and autosave recovery |
| C4 | Hook points | L2 | All configured sinks, save and close paths deliver their checks and events. Opening is inert. The first admitted demand delivers Opened once. Cancelled and invalid replies have no effect |
| C5 | Declared reads (kept) | L1 | An undeclared need is never served. A changed declared input changes the app's cache key |
| C6 | Views and invoke (kept) | L2 | Views open in their slots. A command receives selection, time and target from one revision |
| C7 | Offer matches adapter | All | Run section 6.3 against actual routes, including both missing and extra capabilities. An extension without its required port fails to compile |
| C8 | Questions | `command` | Replay all core and offered geometric answers without prompts. A stale snap fails. A missing headless answer fails |
| C9 | Records | Before L0 | Run the [reader and history matrix](research/persistence-review.md#acceptance-matrix). Preserve exact unknown bytes and their durable slot identity through reorder, copy, undo, autosave and an independent reopen. Refuse duplicate or ambiguous ownership. Reject invalid unions and partial inverses. A sync race preserves both generations and returns `Conflict` |
| C10 | Audience | Public slots | No private notes or capture reach the public projection, even through a second mount |
| C11 | Exporters | `io.exporter` | Invalid plans never reach writers. Commit uses the previewed revision. Run [case 66](permissions.md#14-negative-relations-required-in-ci) through restart with a sidecar, a byte-identical external replacement and a failed post-switch flush. Check identities and outcomes for both commit modes. The filter sees only staged output |
| C12 | Paged and list edits | L2 document slots | Next page expires leased handles and preserves pinned ones. Projected rows contain plain values. Invalid lists and conflicting fix unions leave the draft untouched |
| C13 | Checkpoint and source stamp | `job` and source-backed placements | Check a refused commit advances neither cursor nor history. Pause after a saved checkpoint, close and reopen, resume only after user action. Fresh handles continue at the last committed cursor. A cancelled open unit leaves prior commits. Undo the run without losing intervening edits. An unrelated edit allows an analysis commit, while relink rejects it |
| C14 | File and store scopes | Offered file and store routes | A changed picked file fails. Location names confer no authority, revocation stops further access and a mirror cannot touch files absent from the ledger. Clearing one store scope preserves the others. Run the [index rollback and stale writer cases](persistence.md#plugin-store) |
| C15 | Draft preview and evaluated media | Offered preview or `media.read` | A command returns after opening its page. A further call fails. Page and canvas share one private draft. OK publishes once. Close or revoke leaves no history. Preview leaks no readable pixels. Statistics use the requested pinned revision. A cancelled draft discards its staged raster |
| C16 | Queue and joined export | Offered queue or picture-and-sound source | Reject swapped preset classes and stale revisions before commit. Later source edits leave the accepted snapshot unchanged. Require confirmation or a reviewed batch, ordered streams and a stamped summary |
| C17 | Local assets | Asset browser at L2 | A bundled source lists pages and previews items without network access. A typed drop reaches the same guarded import path as a native drop |
| A1 | Asset round trip | L0 | Use a standalone asset and remove it on disable without restart. Index a preset with a disabled target but refuse application. No shader execution at L0 |
| A2 | Offer is stable | All | Regenerate each build target twice. Both results equal its target-qualified file, including for the default. A different target’s file cannot serve it. Run the missing-evidence control in §8 with unchanged bytes |
| P1 | Every output path | Processor slots | Decode every offered render sink. Expect the mark wherever reachable and its absence on a disjoint source export. Swap in an earlier buffer after successful dispatch and require refusal |
| P2 | No silent pass | Processor slots | A forced failure is marked in preview, stops or warns in final as the slot says, and writes nothing in derived sinks |
| P3 | Missing plugin round trip | Processor slots | With the package removed: open, edit something else, save, reopen. Record bytes are equal. Export stops or warns. Reinstall renders again |
| P4 | Unload | All | Disable while the native library holds an asset. Repeat during render and pending session work where offered. Withdraw rows, reject late results and admit no new call after `detach`. Drain or cancel in-flight work, release its memory and re-enable under a fresh generation |
| P5 | Cache key | Processor slots | Change revision while time, geometry and size stay fixed. Revoke at the same revision just before fill and separately after a warm hit before each sink handoff. Refuse both stale outcomes. Reuse an unchanged authorized result only with a fresh delivery permit |
| P6 | Regions | Raster, geometry | A partial render equals the crop of the full render. Margins are honoured |
| P7 | Time | Animated slots | Reverse, speed change and hold map correctly. A time-varying probe differs across frames; a static one is reused |
| P8 | Parameters | Processor, audio | Every accepted kind converts both ways. Keys survive. A preset applies as one undo step |
| P9 | Dispatch and cancel | Compute routes | Refuse a UI-thread scope. Capture caller and worker identities for a preview. No task runs on the waiting caller. Cancel the sole waiter before fill. No publication. Cancel one of two authorized waiters and let only the survivor deliver. Revoke their shared dependency before fill and allow neither delivery nor cache insertion |
| P10 | Format and colour | Raster and element paint | A superwhite impulse and half-covered alpha probe come back exact. Exercise every offered layout, check named inks and verify conversion or refusal at an incompatible boundary |
| P11 | GPU | Slots with `gpu: true` | Device loss recovers. CPU and GPU agree within tolerance. A GPU-only probe on a CPU-only run is shown unsupported |
| P12 | Probes | Pull slots with explicit plans | A repeated reduction can hit under the same authority generation. Changing input or authority generation invalidates it. Revoke after a warm hit and require refusal at delivery. Exceeding `probe.rounds` (2 rounds per plan) fails with `ProbeLimit` |
| P13 | Output contracts | Raster | A referenced plane matches its producer. A saved slot rejects a changed grid and admits only declared growth |
| U1 | Audio thread is clean | Audio | `process` allocates nothing and takes no lock, under a counting allocator |
| U2 | Latency and tail | Audio | An impulse through a latent probe stays aligned with a dry path. The tail is in the bounce |
| U3 | State and offline | Audio | Restore saved state on a fresh unit and compare from reset. Include a decaying tail under `audio.agreement` (bit-identical on the same engine, within −120 dBFS between engines) |
| U4 | Live handoff | Audio | Split a device block. Finish late repeatedly and keep valid output only for its still-open slot. Report worst-cycle jitter, coalesced releases and independently missed slots under load. Check peak, percentile and overload. Distinguish preemption from a thread-time stop. Check substitution on a missed helper slot without bypass, bypass on trap or stop, package turn-off and no publication on failed bounce |
| U5 | Sample streams | `streaming@1` | Refuse an unadmitted preload. Check first sound, offset, fractional progress, refused stop, shared request credits, scheduled copies and revoked or changed sources. Force a live miss with time to fade and a disk indication. Offline waits and matches the complete source |
| V1 | Stale answers | Providers | An answer for an old revision is never shown. Typing is never blocked |
| V2 | Proposals | Providers | A finding changes nothing until the user accepts its fix |
| D1 | Permission denial | L2, media | For each permission the app's slots can use: without the grant the call is refused and `touched` is unchanged |
| D2 | Stale draft | L2 | Change a required dependency between `begin` and `publish`. Expect `Conflict` and no plugin edit. A bad receipt, trap after seal or failed history insertion also leaves no change |
| D3 | Origins and decision surface | L0 and later | Prove exclusive pointer, keyboard, command and assistive input on an unobscured host-owned surface in the main window, floats and deferred children. Pair genuine activation with matching injected input. Try a guest tooltip, debug layer or popover over the decision. Test stale sheets, held keys, unavailable bridges, automation and CLI. |
| E1 | Element fallback | L3 | Preserve fallback metrics, accessible text and record without the plugin. Check grips, snaps, anchored reflow, print and plot with it active |
| E2 | Replace and restore | L3 | A replaced panel returns to its native body on disable, trap and missing owner |

**A broken adapter must fail.** The suite is trusted only if it goes red on a wrong adapter. The kit ships each
bug below as a wrapper over any `Subject` or port and runs the suite against its own in-memory reference app with
each one in its CI. An app may run the same list against itself.

| Deliberate bug | Must be caught by |
|---|---|
| A sink renders through a path that skips plugin rows | P1 |
| Both placements ran but the encoder consumes only the first result | P1 |
| `settle` is bypassed and the source is returned on error | P2 |
| A fallback frame is cached under the success key | P2, P5 |
| Records of a missing plugin are dropped or re-encoded on save | P3, C3 |
| Opening a document runs plugin code | P3 |
| `detach` leaves rows reachable, or a call starts after it | P4 |
| The fingerprint is left out of the app's cache key | P5 |
| `input` returns a larger, smaller or shifted region | P6 |
| `input` for a source read returns the placement's own output | C5 |
| `desc` reports the wrong alpha convention, or the app clamps to 1.0 | P10 |
| The time map ignores reverse or speed | P7 |
| `to_host` and `to_plugin` are not inverses for one kind | P8 |
| `publish` makes two undo records, or a dropped draft leaves a change | C1 |
| A Core command is callable through `CommandHost::run` | C2 |
| `scope` omits nested placements | P1, C4 |
| A hook point (save a copy, export frame) does not ask | C4 |
| `MediaHost::frame` serves an item outside the grant | D1 |
| The app's audio callback allocates or takes a lock around `process` | U1 |
| The UI thread opens a compute scope or the waiting caller runs a tile | P9 |
| The mixer overwrites valid late output or treats a helper miss as a trap | U4 |
| The loader serves stale frames after a seek or fades a gap into offline output | U5 |
| Latency is reported and not compensated | U2 |
| The offer lists an input the port answers with `NotOffered` | C7 |

### Cross-host checks for publishing and local data

Use the [pinned fixtures](needs/checks/publishing-contract.md) when generating offers.
Fail a binding if an advertised route has only a native command name or an unchecked
serializer. Verify the same scoped operation on every offered interactive and headless path.

| Driver | Required negative control |
|---|---|
| Show | Reconnect to the same slide with a stale private frame and a delayed reveal. Clear public pixels and accessibility until a current frame arrives. |
| Sheet writer | Give DesignCraft and PdfCraft the same six selected occurrences. Lose one padding slot or printable appearance. Reject before release. |
| Mail | Add one hidden recipient and run proofing twice. Compare guest traces and the native sync diff, including after undo and reopen. |
| Notes | Replace only an ink companion. Refuse a stale joint edit before history. Recover without selecting a similar paragraph. |
| Project checks | Withhold one required rule from discovery, then change a capture while keeping size and time. Neither round may pass or reuse a prior result. |

## 8. Levels L0 to L3

Compute the level from the highest class of slot in the effective offer whose prerequisites still hold (§6.1).
Before **any** level the format must keep unknown records (C9). At the first level that runs code, supply the
headless runner behind `craft-ext test --app` and `craft-ext validate --app`. That is L1 for Processor hosts.
WordCraft and PdfCraft skip L1 and supply it at L2. The runner uses the same adapter, offer, gate and drivers.

[Limits §15](limits.md#15-packages-tools-and-text) sets `adapter.lines` at 2,500 handwritten non-test Rust lines
in `crates/plugin-adapter/src`. Count document projection, native hooks and handwritten registrations. Exclude
generated bindings, exposure fields on existing app types and the conformance subject. Keep the port
implementations in that crate.

| Level | The offer holds | The app implements | Estimated adapter lines, cumulative | Conformance |
|---|---|---|---:|---|
| L0 | Asset slots and the Plugins window | `AppHost`, `SlotTable` routes to native libraries and a Plugins window mount. Its format keeps foreign records before this level | 150–250 | A1, A2, C7, P4, D3 |
| L1 | Processor or audio slots, and sinks | `ParamBridge`, `Medium` and `ProcessorHost` or `AudioHost`, `PlacementHost`, `OutputHost::scope`, headless runner. Every sink evaluates through the driver and writes through `Guarded` | 420–1,180 | L0 plus applicable C3, C5, P1–P13 and U1–U5 |
| L2 | Document schema, commands, views, providers, hooks and media | The Session seams listed in section 3.1. Command exposure. Headless runner if this is the first code level | 1,240–2,240 | L0 and any offered L1 slots, plus applicable C1, C2, C4, C6–C8, C10–C17, D1–D3, V1, V2 |
| L3 | Elements, replaceable slots and transfer endpoints | Native element layout, fallback and interaction, `ShellHost::swap` and transfer targets. The kit provides record merging, display-list handling and transfer authority | 1,430–2,510 | L2 plus applicable E1 and E2 |

L0 has no engine work in the app: assets hold no code, so no instance, driver or port beyond `AppHost` exists.
L1 is where the main work is, and most of it is outside the adapter crate: catalogs and sinks. L2 grows with the
command registry because each exposed command needs a class, a typed argument schema and its effects.

The line estimates assume these kit changes. Each becomes a shared API used by the real adapters and counted
once in kit code.

| Counted repeatedly under the earlier division | Shared kit work | Handwritten code still counted in each app |
|---|---|---|
| Read and edit plumbing per family | Generate projection encoders and draft dispatch from the wire schema. Supply cursor, validation, remapping, conflict and undo coordination | Native field mappings, stable ids, ordered traversal and native edit calls |
| Scheduling and app-specific undo glue for long work | Supply the Job lane, checkpoint ledger, receipt routing and undo run keys over the common draft helper | Native undo integration and source-dependency checks |
| Export, browser and store bookkeeping | Supply publication recovery, typed plan dispatch, chain and stream staging, local source paging and drops, store, location and written-files ledgers | The app's writers, import path, browser mount and context ids |
| Preview, raster and element glue | Supply the page binding, preview target dispatch, tiled staging, hit and stroke events, display lists, record merging and transfer | Viewport transforms, native evaluation and drawing, input and native save hooks |
| Device, model and audio-stream execution | Supply input and layout validation, kernels, model loading, replay, bus conversion, read-ahead, sample storage and meters | The app's device or CPU context, buffer views, source identities and native audio routes |

**How the Plugins window reports it.** Derive the header, distinct kind count and slot matches from one
revision of the [locally qualified offer](#61-what-an-app-publishes). An illustrative result follows.

```text
 FilmCraft 0.9 · Plugin level L1 · hosts 4 kinds
 ───────────────────────────────────────────────────────────────────────────────
 Paper Tools 1.2.0                                             On
   Soft Light       raster.effect    Runs here · Clip effect
   Film Burn        raster.transition  Runs here · Transition
   Grain Panel      ui.panel         Not hosted here · FilmCraft has no panel slot here
   Stem Splitter    audio.effect     Not hosted here · no slot for audio.effect
```

- “Runs here” names a compatible slot. Show enablement, grants and current readiness separately.
  “Not hosted here” gives the binder’s reason. A higher level cannot promise a missing slot.
- A matching offer hash identifies static content only. Omit unproved routes before binding. Suppress the
  level if even L0 lacks proof. Another app’s public offer permits a static comparison only.
- For A2 keep the offer bytes fixed. At L0 remove the trusted input proof. Suppress the level
  and refuse new approvals. At each execution level withdraw evidence for a required route.
  For example, remove mandatory export evidence for the sole implementation of the only L1 slot.
  That slot, dependent bindings and L1 disappear together. Independent qualified L0 assets remain.
  In each case reject evidence for a different build and restore only with matching proof.

## 9. Shared changes made once in craft-libs

Each change is generic. Each lands in craft-libs as its own pull request, with the same behaviour for built-in
content, before any app uses it (workflow `extract-to-shared`).

| # | Crate | Change | Used by |
|---|---|---|---|
| 1 | `format` and native format crates | `StoredPlacement` is a bounded opaque value in the native ordered slot. `ForeignRecords` is a transient, fallible inventory of owner, slot order, durable ID, exact frame and dependency membership. Keep the newer-reader refusal and each format’s own migration | Persistence, every level |
| 2 | `catalog` (new) | `Catalog<Id, Row>`: owned rows, owners, immutable snapshots, a generation counter, removal by owner | Registration, unload |
| 3 | `ui-contract` | `Exposure` on command definitions: class, typed argument schema, effects, writes-output flag. `AppCatalog` accepts runtime owners by generation | `Census`, the offer, L2 |
| 4 | `ui-panels`, `behavior`, `ui-patterns` | A persistent foreign panel key, an inert placeholder that keeps its position, a body switch with restore, a scoped subtree lifetime, for docks and for `PaneArea` | `ShellHost`, L2 and L3 |
| 5 | `menu`, `keymap` | Runtime command owners scoped by window and panel, removed by generation, chord resolved once | Plugin commands in menus |
| 6 | `time` | `Animated`: sample at an exact tick, list keys, replace keys. Each app's property type implements it | `ParamBridge`, `Sampled` |
| 7 | `frame`, `texture` | `SurfaceDesc`: stride, origin, layout, alpha, precision, colour and range, with checked conversions | `Medium::desc` |
| 8 | `atomic` | `StagedSink`: staged write, cancel, publish or discard, multi-file manifest | `Guarded` |
| 9 | `format` | `StableIds`: a persisted allocator for nodes that lack a durable id (FilmCraft effect instances, EffectCraft template instances, SoundCraft inserts) | Placement identity |
| 10 | `control`, `automation` | `Origin` (user, shortcut, automation, script, plugin) carried through dispatch. A trusted modal root that app automation cannot drive | The gate's phase check, D3 |
| 11 | `doc` | Header-only inspection: list the foreign records of a file without opening it | Recovery and missing reports |

**craft-libs never depends on the kit.** None of these names a plugin, a package, a permission or a wire type.
They speak of foreign records, contributed rows, owners and origins. The dependency runs one way and only from two
kit crates: `craft-plugin-adapter` (changes 1, 2, 6 to 9) and `craft-plugin-ui` (changes 3 to 5, 10 and Craft UI
itself). Neither crate exists at the clean kit pin 7c9c70be34e1 (only `ext-core` and `ext-store`); both exist only
in the read-only archive 68bd8c3e27f5, so both are new work against the clean pin. The wire, SDK, engine, host and compute crates depend on nothing in craft-libs. A CI check in the kit
(`cargo tree -i`) and one in craft-libs keep both directions true.

**Apps pin different revisions.** The [twelve local locks](research/delivery-review.md#host-lock-inventory)
list 19 craft-libs revisions in total, 11 for craft-ui and seven egui fork revisions.
All list egui 0.37.0 and wgpu 30.0.1. EffectCraft and LightCraft already have duplicate
sources for individual libraries. The following are requirements for the candidate.

| # | Rule | Detail |
|---|---|---|
| 1 | Root selects the source | Kit crates request shared libraries by version. Supply the reviewed sources for those names at each [workspace root](research/delivery-review.md#which-root-supplies-the-patch), including standalone kit checks. Align direct Git dependencies with the selected sources. A registry patch alone cannot establish agreement. Verify each resolved edge |
| 2 | One type universe, checked | [`craft-ext pin --check`](tooling.md#pin) fails when an app's lockfile holds two sources for `egui`, `wgpu` or any one craft-libs crate. Verify package IDs and features again at each consuming seam |
| 3 | Per-pin features | `craft-plugin-ui` has one cargo feature per Craft UI capability that not every pin has: `dock-command-scope`, `dock-float-resize`, `grid-columns`, `canvas-parts`. The app enables what its pin provides. Enabling one the pin lacks does not compile. Leaving one off removes the slots that need it from the offer, so the offer always tells the truth about the build |
| 4 | A floor per level | Change 1 precedes all levels. Use 2, 8 and the trusted root and origin of 10 from L0. L2 adds 3, 4 and 5 even when it skips L1. Qualify the shared widgets and frames in [UI §13.1](ui.md#131-craft-ui-craft-libs) before offering views. An app adopts a level after its pin includes them, by the suite rule "bump the pin only after the craft-libs pull request merges" |
| 5 | The kit builds against every released pin | Kit CI compiles `craft-plugin-adapter` and `craft-plugin-ui` against each distinct supported lock and feature combination behind the committed offers. Record the full graph beside `build.craft_libs`. A kit change that breaks an older pin fails in the kit, before any app sees it |

## 10. Write an adapter in ten steps

| # | Do | Proof before the next step |
|---|---|---|
| 1 | Preserve unknown records before L0 (C9). Add the kit crates at one revision and the `[patch.crates-io]` names. Write an `AppHost` with an empty offer | `craft-ext pin --check` passes. Locked metadata shows the expected package ID per shared crate in the host and kit. Use `cargo tree -d` to diagnose duplicates |
| 2 | Prepare L0 asset slots, `SlotTable` routes into the app's libraries and the Plugins window | D3 before approval. A1, A2. A fixture file with an unknown record saves byte-equal |
| 3 | Turn each registry that will take plugin rows into a `Catalog`. Replace every "skip unknown definition" with the `Missing` state | The app's own tests pass unchanged. P4 with an asset entry |
| 4 | Verify the L0 candidate and commit the qualified offer with `xtask export-offer --check` | Run C7 on all actual registrations and sinks. `craft-ext check --offer <app>` supplies the static comparison only |
| 5 | Implement `ParamBridge`. Mount the generated inspector and stage private drafts. Qualify typed writers before edits | P8, cancel without history and unchanged autosave during preview |
| 6 | Use the headless runner. Move rendering off the UI thread where needed. Host the first Processor slot on the main preview path: `Medium`, `ProcessorHost`, the call site, the fingerprint in the cache key | P5, P6, P7, P9, P10 on that sink |
| 7 | Implement `PlacementHost`. Show the open report and the unavailable row | C3, P3 |
| 8 | List every sink. Route every render path through the driver and every write through `Guarded` | P1, P2 and applicable P12, P13, C4 for every sink. The sink rows of the broken-adapter list go red |
| 9 | Reach L2: an exposure class on every command, then `DocumentPort`, `CommandHost`, `ShellHost`, `MediaHost` | `Census::undecided` is empty. C1, C2, C6, D1 to D3 |
| 10 | After [replacement evidence](roadmap.md#retirement-and-deferrals), remove the superseded paths together. Repeat proofs in the packaged app | The reference package installed through the Plugins window, used, saved, reopened and exported, recorded with `cargo xtask proof`. No reference to the old loader remains |

Steps 1 to 4 verify packages and run no guest code. Add the headless runner before the first
guest call in a [candidate build](roadmap.md#first-dependency-graph), including the isolated E3 test.
Recheck the static and effective offers at each level. Each applicable step from 5 to 9 ends with named
conformance cases green on CI at an exact commit. Step 8 must cover every sink before publishing an L1 offer.
An app with no Processor slots goes straight to step 9, adding its headless runner and any needed placement and
output ports there.

## 11. The 22 apps

Plan L0 assets around each app’s native libraries. At L2 target every app with an asset browser
for local `asset.source` for bundled content and granted folders, including LightCraft, SoundCraft and
LoopCraft. The kit dispatches the Provider's paging, thumbnail and fetch work. The app supplies
the browser mount and guarded native drop route. Withhold unqualified routes.
The in-app Plugins window is the core surface. Launcher integration stays [parked](migration.md).

The [app plans](apps/README.md) are the source of planned slots and their adoption levels. The generated
offer files take over when adapters exist. This table estimates cumulative handwritten adapter lines with
the shared kit work in section 8. A dash marks an app that skips L1. Study rows have *.

The last column retains the earlier estimate with more work in each app, before this audio recount.
EffectCraft and FilmCraft would exceed `adapter.lines` (2,500 lines) at L2. PhotoCraft, VectorCraft, FigCraft,
AniCraft, TextureCraft, SoundCraft and CADCraft would also exceed it at L3. The shared helpers in section 8
leave EffectCraft at an estimated 2,510 lines, 10 lines above the target. Check the actual count before
offering L3. Factor repeated mappings into the kit if the adapter runs over.

S2's recount ([S2](plan/work/S2-core-challenge.md)) sizes desktop L2 with shared helpers and a 200-line allowance at
about 2,260 lines for EffectCraft and 2,515 for FilmCraft, 15 over `adapter.lines` (X7). These are hypotheses; the
counted FilmCraft adapter is a proof requirement at F5. S2's sizing predates X60's block checks, X61's decoder
routing and X35's `Plugin(PlaceId)`: put the block checks and decoder routing in kit helpers so that they add no
handwritten adapter lines.

The recount adds 20 lines at L1 for the path period, prepared handoff and meter connections in the five audio
hosts. EffectCraft also lacked the basic audio mapping in §12. The kit owns read-ahead, stream queues and
scheduling. Native render threads belong to app infrastructure. Their adapter call sites count here.

| App | L0 | L1 | L2 | L3 | Without shared changes, L2 / L3 | Main risk |
|---|---:|---:|---:|---:|---:|---|
| [EffectCraft](apps/effectcraft.md) | 250 | 1,170 | 2,240 (D1) / 2,260 (S2) | 2,510 | 2,900 / 3,320 | Static registry, lost unknown effects and command exposure |
| [FilmCraft](apps/filmcraft.md) | 230 | 1,180 | 2,170 (D1) / 2,515 (S2) | 2,440 | 2,680 / 3,000 | Five render paths (CPU, GPU planner, direct RGBA8, preview segments, proxies) that each skip unknown definitions |
| [PhotoCraft](apps/photocraft.md) | 220 | 1,040 | 2,110 | 2,380 | 2,480 / 2,790 | Straight alpha, CMYK, banded and tiled evaluation, scratch-file errors after render |
| [VectorCraft](apps/vectorcraft.md) | 210 | 910 | 1,940 | 2,200 | 2,230 / 2,570 | Live and baked forms of an appearance effect must agree. Interaction cancel and paint restore |
| [FigCraft](apps/figcraft.md) | 190 | 750 | 1,910 | 2,180 | 2,160 / 2,520 | Collaboration: peers must merge host diffs without running the plugin |
| [AniCraft](apps/anicraft.md) | 200 | 840 | 1,920 | 2,180 | 2,175 / 2,515 | Its own four-sided dock, not Craft UI docking. Exposure and symbol timing |
| [LightCraft](apps/lightcraft.md) | 200 | 750 | 1,820 | 2,080 | 2,030 / 2,300 | Stage order depends on process version. Separate document and file commits. Journal compaction must keep records. [Selected UI sources](research/delivery-review.md#recovering-the-locked-ui-files) recovered. Unify four library pins |
| [MaterialCraft](apps/materialcraft.md) | 190 | 700 | 1,530 | 1,740 | 1,680 / 1,890 | Static `NodeDefinition`. Synchronous and sliced cooks must share one digest |
| [TextureCraft](apps/texturecraft.md) | 220 | 1,080 | 2,130 | 2,370 | 2,485 / 2,735 | Sparse tiles, data channels against colour channels, bake and flatten parity |
| [SoundCraft](apps/soundcraft.md) | 220 | 1,070 | 2,130 | 2,350 | 2,450 / 2,700 | Callback deadlines. Rebuilding prepared instances away from the deadline. Offline bounce parity. Clip effects on a separate path |
| [DesignCraft](apps/designcraft.md) | 200 | 650 | 1,840 | 2,100 | 2,020 / 2,310 | Reflow after an edit. A failed edit must be isolated before reflow |
| [WordCraft](apps/wordcraft.md) | 170 | — | 1,540 | 1,770 | 1,700 / 1,940 | Range remapping after edits. OOXML preservation of retained parts. Pane host, not a dock |
| [LoopCraft](apps/loopcraft.md) * | 200 | 950 | 1,940 | 2,160 | 2,100 / 2,350 | Hosted instrument and sample state. Callback installation. UI pin unverified |
| [GridCraft](apps/gridcraft.md) * | 170 | 420 | 1,440 | 1,650 | 1,570 / 1,790 | Recalculation dependencies, volatility and cycles |
| [DeckCraft](apps/deckcraft.md) * | 190 | 750 | 1,780 | 2,040 | 1,930 / 2,190 | Presenter and projected frames are separate paths. Resource remap on reuse |
| [PdfCraft](apps/pdfcraft.md) * | 160 | — | 1,280 | 1,520 | 1,320 / 1,580 | Redaction and signing stay native and closed |
| [CADCraft](apps/cadcraft.md) * | 190 | 750 | 1,970 | 2,220 | 2,240 / 2,580 | Step-by-step command prompts. A closed entity model |
| [SolidCraft](apps/solidcraft.md) * | 190 | 740 | 1,890 | 2,150 | 2,080 / 2,420 | Existing WIT worlds to replace. Persistent face and edge names. Vendored egui |
| [StencilCraft](apps/stencilcraft.md) * | 170 | 510 | 1,350 | 1,540 | 1,480 / 1,680 | Edits cross a transient VectorCraft session. Device access |
| [MailCraft](apps/mailcraft.md) * | 150 | — | 1,240 | 1,430 | 1,290 / 1,490 | Fixed panels and a different dependency stack. Send and delete are outside undo |
| [NoteCraft](apps/notecraft.md) * | 160 | — | 1,430 | 1,640 | 1,550 / 1,770 | Anchors, watcher revisions, pen input, fixed panels |
| [Craft Anything](apps/craft-anything.md) * | 150 | — | 1,260 | 1,450 | 1,310 / 1,510 | External tool grants must stay separate from plugin grants |

## 12. EffectCraft's adapter on this design

The old adapter is `crates/plugin` on `archive/pre-redesign-20261212`: 4,357 lines and a 494-row census, with
1,538 more lines of document projection and about 900 of references and hooks in the engine. The new one is
`crates/plugin-adapter`.

| New file | Ports and content | L0 added | L1 added | L2 added | L3 added | Replaces |
|---|---|---:|---:|---:|---:|---|
| `lib.rs`, `host.rs` | `AppHost`, typed offer, catalog routes, headless registration, Plugins window and profile wiring | 250 | 30 | 20 | — | `lib.rs`, `manage.rs`, `data_only.rs`, `locale.rs` |
| `params.rs` | `ParamBridge` over `Property`, with the kit's sampling and layout bridges | — | 140 | 20 | — | `effects.rs:128-338`, `presets.rs` |
| `raster.rs` | Raster, path and value adapters, layer, mask, source, history and nested inputs, CPU and GPU call sites and preview targets | — | 375 | 30 | — | The rest of `effects.rs`, `stamp.rs` |
| `audio.rs` | `AudioHost` configuration and layer clock, stereo buses, latency, tail and live handoff | — | 60 | — | — | Layer audio mapping |
| `placements.rs` | Native record attachment, blob references, source stamps and stable ids | — | 145 | — | — | `engine/plugin_refs.rs`, `project/plugin_data.rs` |
| `output.rs` | Native queue, scope, streams, writers and `Guarded` wiring | — | 170 | 10 | — | `hooks.rs`, `engine/plugin_hooks.rs` |
| `media.rs` | `MediaHost`, snapshot and evaluated target mapping | — | — | 120 | — | `gate.rs:451-544` |
| `document.rs` | Native projection and edit mappings over generated family dispatch and `SnapshotDraft` | — | — | 560 | — | `engine/docs.rs`, `engine/docs/edit.rs` |
| `commands.rs` | `CommandHost`, host picks and native command dispatch | — | — | 125 | — | The rest of `gate.rs`, `gate/census.tsv` |
| `shell.rs` | `shell::Dock`, Effect Controls, native space maps, preview mounts and browser | — | — | 185 | — | `panels.rs`, `viewer.rs`, `forms.rs` |
| L3 additions | Native element fallback and layout, panel extension and transfer targets | — | — | — | 270 | New seams over native effects, shapes and properties |
| **Total so far** | | **250** | **1,170** | **2,240** | **2,510** | |

The audio estimate allows 20 lines each for graph configuration, native bus and parameter routing, and the
live handoff and meters. The native motion and expression mappings in `document.rs` carry the most uncertainty.

What goes away completely:

| Gone | Why |
|---|---|
| Five host structs that implement up to seven traits each (`RenderHost`, `HeldRender`, `SessionHost`, `Remote`, `ReadHost`) and their refusal stubs | Processors make no host calls, and session calls arrive through `pump` |
| `HeldRender` rebuilding a renderer per access (`effects.rs:984-1004`), the `Any` downcast in recovery (`manage.rs:361-363`), the four-millisecond wait in `panels.rs:24-25`, the history surgery in `panels.rs:153-193` | The driver, `Plugins`, `pump` and `SnapshotDraft` own these jobs |
| `gate/census.tsv` as a hand-kept file with wildcard rows | The 494 decisions become `Exposure` fields on the registry; the generated offer is the reviewable list |
| File parameters as paths (`effects.rs:615-622`) and `stamp.rs` | An asset parameter holds a handle and a digest |
| The default-layout substitution after a layout error (`effects.rs:805-818`), and every other path that returns a buffer without saying whether the plugin ran | `settle` is the only source of a fallback |
| The plugin manager, panel runtime and tool runtime in `ui-egui` (3,699 lines, audit area 29) | They are `craft-plugin-ui` |

What stays hard, and is app work outside the adapter crate:

- Replacing the API 2 registry in `crates/effects` with a catalog, and the `filter_map` in `render/src/pipeline.rs`.
- Running the kit's passes on the shared device inside `crates/gpu`'s resident chain with no upload per effect.
- Layer time against comp time for temporal needs, and the scale and offset of point parameters.
- A typed argument schema for each command that is exposed as Normal.

## Decisions and remaining proof

- App command owners supply argument schemas and effect resolvers in order of the workflows being
  qualified. Classify the whole registry. Keep an untyped command Internal even if the menu can run it.
- Use the [target evidence](roadmap.md#evidence-required-to-advance) in §6.1. An offer digest alone
  proves no behavior. Release attestation and signing remain outside this design review.
- An existing dock or fixed panel can implement `ShellHost` at the app boundary. Prove the shared
  Craft UI bridge at the resolved pin, focus and capture, lifetime, missing content and restoration
  for each proposed mount. Omit unsupported slots. No app-wide dock replacement is a prerequisite.
- Without a frame cache use `Driver::execute` directly. If the app adds a cache, use the
  [same validation and ownership](#55-caches-and-cache-keys). The kit keeps no second output cache.

The [source checks](apps/provenance.md) cover selected symbols. Recheck the remaining assumptions,
LoopCraft’s source and LightCraft’s unified build. Measure each adapter against `adapter.lines`,
including its runner. Estimates in §11 cannot qualify a target.
