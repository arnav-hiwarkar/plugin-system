# The adapter

12 December 2026 · Design, not yet built · Chapter of `docs/system/`, under [the spine](00-spine.md)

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
| Scope | The set of placements one output job will render |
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
| Permissions | The gate, grants, consent sheets, the activity log, the file, clipboard and transfer brokers | Nothing at run time. It receives `Authorized<T>` only. It marks every command with an exposure class |
| Parameters | Schema, generated inspector, validation, unit and space conversion, uniform packing, hashing, presets, migration | Converts one value each way. Samples its own animated property. Owns interpolation |
| Rendering | Read the manifest, plan, resolve probes, tile, run Wasm, shaders and host kernels, convert formats, enforce budgets, cancel, record failures, apply fallbacks | Builds a request, resolves inputs, lends buffers from its pool, folds the fingerprint into its cache key, calls the driver from every sink |
| Audio | Prepared units, pinned instances, event queues, overrun handling, persistent state, the retire bin | Prepares off the audio thread, calls `process` per block, compensates latency, renders the tail, stores state |
| Documents | The common node model, families, schema checks, transactions, diff validation, stale-revision refusal | Projects its document as nodes. Stages edits in a private draft. Publishes once |
| Undo | One transaction per plugin action, gesture merge keys. It never touches history itself | One native undo step per publish. Full rollback on failure |
| UI | The view runtime, widgets, the inspector, canvas, overlays, the Plugins window, consent, placeholders | Names its slots. Gives dock, inspector, menu and status anchors. Maps viewport spaces |
| Persistence | The placement record, its codec, the missing report, migration, data quotas | Stores the record on its node or in a bundle sidecar. Enumerates placements. craft-libs keeps records it cannot read |
| Export | Preflight, `hook.check`, the Health ledger, staged publication results | Lists every sink. Wraps each write in `Guarded`. Reports the scope |
| Jobs | The job lane, progress, cancel, budgets, dropping late results | Tells the kit when a document closes. Serves bounded media reads |
| Errors | Typed failures, the ledger, logs, suspension after repeats, user-facing text | Never substitutes a result. Shows the kit's notices in its slots. Maps its own errors to `HostError` |

## 2. The host traits

### 2.1 Shape

An app implements `AppHost` and then only the ports its slots and extensions need.
Each port is implemented in exactly one place, and that place fixes its thread.

| Implemented on | Lifetime and thread | Traits |
|---|---|---|
| The adapter object `A` | The whole app session. `Send + Sync`. Any thread | `AppHost`, `ParamBridge`, `MediaHost` |
| A marker type `M` | Static. No state | `Medium` |
| `A::Live<'a>` | One `pump`. The app thread. Borrows the app's session and UI state mutably | `PlacementHost`, `DocumentPort`, `CommandHost`, `ShellHost`, `PromptHost`, `OutputHost`, `FamilyWriter<F>` |
| The app's render or audio context | One driver call. The thread that made the call | `ProcessorHost<M>`, `FactHost<M, E>`, `TemporalHost<M>`, `AudioHost` |

Three rules hold for every port.

1. **No port without a slot, no slot without a port.** A slot is declared through an `OfferBuilder` method whose
   `where` clause names the port. The builder stores the accessor. The kit has no other way to reach a port, so
   offering a slot the app cannot serve does not compile. The same rule holds for every extension that needs a
   port. The kit never calls a port outside the bound offer.
2. **Every plugin request arrives as `Authorized<T>`** ([permissions.md](permissions.md) section 4). It has private
   fields, no constructor outside the kit, no `Clone` and no deserialiser. `args()` reads the resolved arguments.
   A port cannot be called with an unchecked request, in a test or by mistake.
   A package's session entries share one session instance per profile. The gate checks each call against
   the entry that made it.
3. **The app thread never waits for a plugin.** Session work reaches the app only inside `pump`. Processor work
   runs inside the app's own render or audio call. No port blocks on a session actor.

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
`[[entry]]` rows from `Craft.toml`. The packer writes the description to `plugin.json`. The host reads it there.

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

The kit generates sealed `Serves` implementations from [kinds §3.2](kinds.md#32-additions-and-the-extension-list).
It checks the kind and limits against the registry schema. For example, a slot offering
`temporal@1` requires `for<'r> M::Host<'r>: TemporalHost<M>`. A `command` slot offering `prompts@1` requires
`for<'a> A::Live<'a>: PromptHost`. A raw slot id or a JSON field cannot install an accessor.
`anim@1` uses the parameter bridge for the kinds the app can keyframe or automate. An entry declares
`type Ext = (Req<Temporal>, Opt<AuxChannels>)` to require one extension and use another when available.

| Builder method | Declares | `where` clause |
|---|---|---|
| `assets(slot)` | A library that takes an Asset kind | None |
| `processor::<M>(slot)` | A slot for a pull-style Processor | `A: ParamBridge`, `A::Live: PlacementHost`, `M::Host: ProcessorHost<M>` |
| `audio::<H>(slot)` | A slot for an audio kind and its graph-building context | `A: ParamBridge`, `A::Live: PlacementHost`, `H: AudioHost` |
| `document(schema, families)` | The node schema and family versions | `A::Live: DocumentPort` |
| `commands(registry)` | Exposed app commands and the slot for `command` entries, including core questions | `A::Live: CommandHost + DocumentPort` |
| `views(slots)` | View, tool and lane slots | `A::Live: ShellHost` |
| `elements(slots)` | Saved elements and their layout, interaction and output slots | `A::Live: PlacementHost + DocumentPort + ShellHost + OutputHost` |
| `sinks(sinks)` | Every output path | `A::Live: OutputHost` |
| `media::<M>(limits)` | `media.read` with its limits | `A: MediaHost<M>` |
| `io(slots)` | Import, export and codec slots | `A::Live: OutputHost` plus `FamilyWriter<F>` for each plan type `F` offered |
| `providers(slots)`, `hooks(points)`, `services(list)`, `limits(limits)` | Other Provider slots, hook points, host services, sizes | Kit drivers. A hook with an action vocabulary also requires the app's typed action handler |

Only registered extensions can be offered. D43 adds `anim@1` to that registry.
An app-specific contract starts as `app.<app>.<name>@1` in that adapter and moves to the shared registry at
the second host. A change required of every entry needs a new kind major.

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

`pump` replaces `AppQueue::serve` (`plugin-host/src/forward.rs:48-154`). It runs queued app-thread work within
`budget`, returns what changed and whether more is waiting. The kit calls `wake` when work arrives, so nothing
polls. Reason for a pump instead of callbacks: the app keeps sole ownership of its session and hands it over for a
bounded time at a point it chose.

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
trait live in two other crates. `Lent` borrows the app's memory. `Fill` lets the kit write straight into a buffer
the app allocated, so output is app-owned with no copy out. `input_facts` supplies metadata for every input.
For each authorized need, `identity` returns the content identity at the requested time, stage, port and region
without rendering it. `FactHost<M, E>::facts` answers typed questions for extensions that need them (camera,
placement transform, mask outline) and replaces `SceneHost` and `RasterHost::masks` (`plugin-host/src/host.rs:117-161`).

| Kinds | `M::Buffer` in the app | Kit layout |
|---|---|---|
| `raster.effect`, `raster.generator`, `raster.transition`, `raster.blend` | Frame, layer image or tile | `rgba32f premultiplied linear`, or a typed plane by role. Convert other formats at the boundary |
| `color.transform` | Image or paint values | Raster pixels or `colour values with space tag` |
| `paint.brush` | Ordered stroke samples, dabs and optional canvas tiles | Samples to samples, samples to dabs or both. Tiles require `canvas-read@1` |
| `material.node` | Named sockets | Colour, Grey, Vector2, Vector3, Value, Label, Spline or Mesh. Dependencies per output |
| `vector.effect`, `vector.generator` | Path set | `path segments` |
| `mesh.effect` | Mesh | Vertex and index buffers |
| `cad.feature` | Named topology | A plan of exact modelling operations the host executes |
| `motion.modifier`, `expr.function`, `table.function` | None. The kit's `Values` medium | Value arrays. The app passes `NoInputs` |

A graph node is therefore not a separate trait: it is a processor whose `Need::Port` names a port. A transition is a
processor with two named inputs. The driver that uses them, and the full render contract, are in section 5.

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

An app whose undo is snapshot-based (EffectCraft, PhotoCraft, AniCraft, MaterialCraft) gets `begin` and `publish`
from the kit's `SnapshotDraft<U: UndoGroup>` and writes only `read` and `stage`.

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

Every `command` host serves choice (including keywords), node pick, text and number through `CommandHost::ask`.
For point, distance and angle the slot offers `prompts@1` through the viewport port in section 2.8. The kit sends
one typed question at a time outside `edit`. The app shows it in host UI and answers the ticket with a value or
cancellation. No draft lock or undo group spans a question. Recheck scope, grants and revision on resume.

Record each answer with its question and step. For all three geometric answers keep the coordinate frame and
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
private, even when the same entry is mounted in both.

| Slot | What the app provides |
|---|---|
| Dock | A docked `ui.panel` with a persistent place key |
| `dialog`, `workspace` | A `ui.page` inside a host-owned modal frame or full-window editor |
| `clip-editor` | A `ui.lane` with `clip@1` or a `ui.page` under one clip, in clip time |
| `instrument-window` | A `ui.page` for one `audio.instrument` placement, with the host's preset and input controls |
| Item badges | `ui.decorations` is a Provider. The host requests visible items in batches and draws the returned marks |

### 2.9 `PlacementHost`: persistence hooks

Purpose: let the kit see every placement in a document and rewrite one record. The record format and the rules
for missing plugins are in [persistence.md](persistence.md). This replaces the duplicated reference records in
EffectCraft's engine (`engine/src/plugin_refs.rs:25-78`, `project/src/plugin_data.rs:1-41`).

```rust
pub trait PlacementHost {
    fn each(&self, document: DocumentId, visit: &mut dyn FnMut(PlacementView<'_>));
    fn rewrite(&mut self, change: Authorized<Rewrite>) -> Result<(), EditError>;
    fn bag(&mut self, _place: Authorized<DataPlace>) -> Result<&mut DataBag, EditError> {
        Err(EditError::NotOffered)
    }
}
```

Before any level, preserve unknown records byte for byte on save, copy and recovery. Raise the format version
before writing the first placement. A format that cannot carry records uses a sidecar in a portable bundle,
bound to the unchanged source digest and native owners. For a multi-file document under sync, journal the base
revision and member digests. Guard the switch to the complete new generation. Recover one whole generation.
Return `Conflict` and keep both versions if a member changed. Refuse in-place commit without that guard.

The kit exposes mergeable values and animation by stable parameter and key id. For opaque entry state, the app's
ordering picks one whole replacement. Placement data is a separate typed, versioned blob of at most 16 MiB.
It also merges whole. Only session entries of the same package may write it in a transaction. Processor phases
read it as an immutable input. A change invalidates the plan and dependent results.

For `element.object`, `element.field`, `element.widget` and `element.chart`, store a measured fallback with size,
baseline and accessible text. Lay it out without calling the entry. Map grips and named snap points into the
host's spaces. Re-evaluate anchored geometry after layout and include the resolved display list in print and plot.
Keep stable series roles, editable marks and last-good data for `element.chart`.

### 2.10 `OutputHost`: export, import and job hooks

Purpose: tell the kit what an output job will render, and serve `io.exporter`, `io.importer` and `io.codec`
entries. Jobs themselves need no port: the kit runs them, shows them in the app's status slot and cancels them when
the app calls `document_closing`.

```rust
pub trait OutputHost {
    fn scope(&self, sink: SinkId, request: &SinkRequest) -> Result<Scope, OutputError>;
    fn export_source(&mut self, read: Authorized<ExportRead>) -> Result<ExportSource, OutputError>;
    fn import(&mut self, result: Authorized<Imported>) -> Result<Receipt, EditError>;
}

pub trait FamilyWriter<F>: OutputHost {
    fn write_plan(&mut self, plan: Authorized<FamilyPlan<F>>, sink: &mut StagedSink) -> Result<ExportReport, OutputError>;
}
```

The `io.exporter` slot names its source and result types. `export_source` supplies a document projection,
rendered frames or samples, a resolved page display list, a reviewed-operation list or a scene snapshot at one
revision. The exporter writes bytes to a staged sink or returns a typed family plan. The kit validates the plan
before `FamilyWriter<F>::write_plan` runs the app's own writer for imposition, a CAM post or planar placement.
Report losses and unplaced quantities. Neither path gives the entry the destination. Publish the staged group
atomically only on success.
Cancel or failure discards it. A job that also edits a document publishes files only after the transaction commits,
with a result per file. The two steps have separate outcomes.

An `io.codec` uses bounded streaming buffers with backpressure, seek, timestamp reordering, channel layout and
a final flush. Its output follows the same staging and cancellation rules.

A `hook.event` point may register a typed action handler with a fixed vocabulary and count limit. The kit validates
the entire reply before the app applies its actions in order inside `pump`. Drop a stale or cancelled step's reply.
An event without a vocabulary accepts no actions. A `hook.check` answers Allow, Warn or Block under the moment's
deadline policy. Before an irreversible action such as send or publish, the host consumes the check as advisory
data. The entry gets no transaction, question or confirmation route. Only the host asks the user and acts.

### 2.11 `MediaHost<M>`: assets and media reads

Purpose: serve `media.read`: frames, samples and managed assets of items other than a call's own input, for jobs,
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

### 2.12 Threads and guarantees, per port

| Port | Called on | The kit guarantees before the call | The app guarantees back |
|---|---|---|---|
| `AppHost` | `attach`, `detach`: app thread, inside `pump`. `wake`, `notify`: any kit thread; they only post | Every entry in a batch is verified, bound to a slot this app offered, enabled and granted. A batch is all or nothing. `detach(g)` is called once, when no call of generation `g` is in flight | After `attach` each entry is listed where its slot says. After `detach` no row of that generation is reachable from a new lookup. Neither needs a restart |
| `ParamBridge` | Static functions, on the app thread (inspector, presets, edits) and render threads (`plan`) | `spec.kind` is one `accepts` took. `value` is in range and in canonical units. A kind with `Fit::No` makes the entry `Not hosted here`, naming the parameter. `Static` hides the keyframe control | `to_plugin(to_host(v)) == v` for every accepted kind. Keys are stored by stable `ParamId`, never by position or label. Sampling uses the app's own interpolation at the exact time asked |
| `Medium`, `ProcessorHost<M>`, `FactHost<M, E>`, `TemporalHost<M>` | The caller of `plan` or `execute`, sequential within one call. Parallel calls use separate host values. No `Send` needed | Every `Need` was declared by the entry, offered by the slot, and inside the region, time window and size limits the plan published. No input is asked twice. An output is written whole or dropped | `input` returns exactly the region and time asked, described truthfully by `desc`. A source read returns the stack below this placement, never its own output. `Empty` means "nothing there", never "could not read". A lent buffer does not change during the call |
| `AudioHost` | The app's graph-building thread, never the audio thread | `prepare` allocates everything a unit will ever need. `process` allocates nothing, takes no lock, makes no host call. A unit dropped on any thread is freed on a kit thread | `config` is the real sample rate, maximum block, channel layout and offline flag. The app re-prepares when one changes, applies the latency, renders the tail, saves persistent placement data separately from signal state |
| `DocumentPort` | App thread, inside `pump` | Reads and edits passed the schema the app published. A draft is published at most once, only at the revision it began at, only after the kit validated its actual diff | A dropped draft leaves document, selection, history and events unchanged. A published draft is one native undo step and one change set. The receipt names the new revision and the changed node ids |
| `CommandHost` | App thread, inside `pump` | `ask` carries a core question outside a draft. For `run`, the command class is Normal. Its typed arguments passed the registry's schema. Its effect resolver ran and every effect is covered by the entry's grants. Nested commands were expanded and checked first | `run` executes the same code path as the menu item, against the draft, with no dialog, no file I/O and no second undo record. `context` returns selection, time and targets captured at one revision |
| `PromptHost` | UI thread, inside `pump` | Only a bound `prompts@1` question for a live invocation | Resolve geometry in the captured frame, record snaps and complete or cancel the ticket once |
| `ShellHost` | The app's UI thread, inside `pump` | The slot is in the offer and accepts this view kind. A place key is never reused. `swap` is called only after the user chose the replacement in the Plugins window, for a slot marked replaceable | A placed view keeps its key across layout save and restore and shows the kit's placeholder when its owner is gone. `space` is the exact mapping the app draws with. `swap` keeps the native chrome and returns a `Restore` that puts the native body back in one call |
| `PlacementHost` | App thread, inside `pump`. `each` runs after open, after every publish and before save | A record handed to `rewrite` decodes, fits the quota and belongs to that placement. The app is never asked to parse a record | The record follows the app’s own node in the format or bundle sidecar, so copy, duplicate, undo and autosave carry it. `each` visits every placement, disabled and missing ones included. `rewrite` is one undo step. Opening a document calls no plugin |
| `OutputHost`, `FamilyWriter<F>` | App thread, inside `pump` or inside `Guarded::write` | `Guarded` asked every applicable `hook.check` entry and consulted Health before the app's writer runs. An imported result passed the neutral scene schema and the offer's size limits | `scope` lists every placement the job can touch, nested content included. Every sink in the offer writes through `Guarded` and nothing else writes output (section 5.8) |
| `MediaHost<M>` | Kit job and session threads, never the app thread. The app serves from an immutable snapshot | The item is one the entry may read. Frame side, bytes, sample count and rate are inside `MediaLimits`. At most `MediaLimits::parallel` reads run at once | A read at a revision returns that revision's content or `MediaError::Stale`. It honours `cancel` within one decode step. `AssetStamp` is a content digest, never a path, size or mtime |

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
| `UndoGroup`, `SnapshotDraft<U>` | `plugin-adapter/src/undo.rs`, extended | The 8-line undo contract, plus `begin` and `publish` for snapshot-based apps |
| `Guarded<A>` | `plugin-adapter/src/guarded.rs` | The one writer for save and every sink: scope, `hook.check`, Health, staged write, typed result |
| `DataBag` | `plugin-adapter/src/data.rs` | Plugin data per place with the kit's quotas. The hand-written base64 goes; bytes ride in the craft-libs foreign record |
| `Offer::of::<A>()` | New, from `Offer` and `AppCap` | The offer generator and `offer::diff` (section 6) |
| `Census` | `plugin-adapter/src/access.rs` (`AccessTable`) | The command exposure classifier: reads each command's class, effects and schema from the registry; fails on an undecided command; emits the offer's command rows |
| `Health` | `plugin-host/src/plugin.rs:485-522` (failure memo) | Records every failed, missing and suspended placement. `Guarded` and the Plugins window read it. The app cannot clear it |
| `shell::Dock`, `shell::Menus` | `plugin-ui`, new module | `ShellHost::place` and `remove` over Craft UI docking; menu, palette and keymap rows from one generation |
| `conformance` | `plugin-adapter/src/conformance.rs` | The suite and the `Subject` trait (section 7) |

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
        .extension::<Temporal>(TemporalLimits { max_samples: 32, max_distance_frames: 16 })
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
        BufferDesc::raster(image.width(), image.height(), PixelLayout::RGBA32F_PREMULTIPLIED)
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
            .clip_source(self.clip, self.clip.media_time(source.time), source.region)
            .map(Input::Owned)
            .map_err(InputError::host)
    }
}

impl Renderer {
    fn plugin_effect(&mut self, clip: &Clip, effect: &EffectInstance, row: &EffectRow, upstream: Image, job: &FrameJob) -> Result<Image, Stopped> {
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
        let mut inputs = ClipInputs { renderer: self, clip, upstream: &upstream };
        let planned = driver.plan(row.bound(), &request, &mut inputs);
        let rendered = planned.and_then(|plan| {
            let key = inputs.renderer.cache.key(clip, job).with(plan.fingerprint()).with(plan.input_identities());
            if let Some(hit) = inputs.renderer.cache.get(&key) {
                return Ok(hit);
            }
            let image = driver.execute(plan, &mut inputs)?.into_single();
            inputs.renderer.cache.put(key, image.clone());
            Ok(image)
        });
        driver.settle(rendered, &request, Some(upstream))
    }
}
```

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

The count, blank lines included: core and registration 55, buffers and parameters 61, render 63, placements and
startup 23. **202 lines.** `raster.generator` adds a second `Slot` and an arm that passes no upstream (about 15
lines). `raster.transition` adds a slot and a `Need::Port` arm for the second clip (about 30).

What this did not need: no wire code, no instance pooling, no tiling, no format conversion, no permission check, no
inspector, no keyframe UI, no consent, no failure memo, no placeholder, no hot-reload code. In EffectCraft's old
adapter the same job is `effects.rs` (1,148 lines) plus parts of `manage.rs`.

What the app still changes outside the adapter crate, once: its effect registry becomes a `Catalog` (section 4.2);
every place that filters out an unknown definition asks the catalog instead (FilmCraft's `EffectInstance::def`,
`has_standard_effects` and `gpu_chain`, [checks FC-01](../redesign/pair/checks.md)); its inspector mounts the kit's
generated rows and unavailable row; its format stores the foreign record (section 9, change 1).

## 4. Registration and lifecycle from the app's side

### 4.1 Events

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
| Next evaluation | On render, playback or recalculation checks the pinned bindings, current grants and resources. Only entries already on may run | Relevant driver ports | Issue fresh demand. Deliver deferred open events only to admitted entries |
| Enable | Shows the consent sheet when the entry asks for a permission, stores the grant, attaches a new generation holding the entry | `attach(n)` | Have the row appear in menus and search with no restart |
| Hot reload, update | Verifies and compiles the new digest. Attaches eligible new rows first. Keeps saved placements on their exact pins. Drains unused generations | `attach(n+1)`, `detach(n)` when unused | Rebuild lists on the catalog's generation change |
| User upgrades a placement | Checks the target binding and grants, runs the entry's pure migration and validates the result before replacing the pin and state | `rewrite` | One undo step. Failure keeps the original |
| Disable, uninstall, suspend, revoke | Marks the entry Off, cancels its session calls, issues no new calls, drains | `ShellHost::remove`, `detach(n)` | Keep its placements in the document, shown as off |
| Device lost | After `device_lost`, drops GPU caches and recompiles lazily | None | Call it once per loss |
| Document close | After `document_closing`, cancels jobs and calls bound to the document and drops its table | `ShellHost::remove` | Call it before dropping the session |
| Shutdown | Stops accepting calls, cancels, joins actors, flushes logs and state, drains everything | `detach` per generation | Call `shutdown` before destroying its catalogs |
| Crash recovery | Entries that were running native or unsandboxed code during a crash start Off with a notice (kept from `lifecycle.rs:649-685`) | None | Nothing |

**The safe point.** The app does not compute it. Every `Bound` handle, job and `AudioUnit` holds a lease on its
generation. A generation is detached inside `pump` when its lease count is zero. While it drains:

- New lookups do not see it. Calls already running finish on it.
- An `Intent::Final` output job keeps its lease until it ends, so an export finishes on the code it began with.
- Interactive calls still running after 10 s (design limit) are cancelled and return `Cancelled`.
- Its audio units fade to bypass over 10 ms and report `Off`; `Pumped::changed().audio` tells the app to rebuild.

### 4.2 What the app's registries must support

Unload without restart is a property of the app's registries, so it is the first app change. Today EffectCraft's
API 2 registry has 1,024 process-wide slots and leaked descriptors (`crates/effects/src/plugin.rs:43-55,504-534`),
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
7. A closed enum of panels or tools gains one open variant that carries a place key, as EffectCraft's
   `PanelKind::Plugin` already does (`ui-egui/src/dock.rs:59`).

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
    pub fn settle(&self, result: Result<M::Buffer, RenderFailure>, request: &Request<'_>, source: Option<M::Buffer>) -> Result<M::Buffer, Stopped>;
}
```

A `Plan` answers `fingerprint()`, `input_identities()`, `needs()`, `covers()`, `varies()` and `backend()`.

| Call | When the app makes it | Plugin code that runs | Returns |
|---|---|---|---|
| Read the bound descriptor | At attach and placement creation | None. The verified manifest holds the description | Parameters, ports, extensions, declared reads, margins, time dependence, state, CPU and GPU capability |
| `plan` | Before rendering a frame, tile batch or object | Pure planner on a plan cache miss, again after a probe | Validated needs, input identities, output coverage, fingerprint and backend |
| `execute` | On an output cache miss | The run phase for a kernel path. None for a graph or shader path | Output buffers and a report |

Pixel, geometry and value Processors use interchangeable pooled instances. Only declared state survives a call.
The host owns, checkpoints and restores it. Value kinds have an implicit plan. Audio uses section 5.9.
Neither Processor phase can make host calls. Only `interact@1` handles on-canvas controls in the session.

1. The driver supplies `InputFacts` for each input (bounds, grid, format, time range and rate), the bound
   extensions, parameters, placement data, time and output request. A cached plan needs no guest call.
2. A `PlanReply` from `plan.probe` asks for content bounds, statistics, a histogram, a bounded thumbnail or a
   small graph result. The driver validates each `Reduction`, resolves authorized needs and has the host compute
   it. Cache the answers by input identity and reduction, then call the pure planner again with those answers.
   Charge all rounds together. Allow eight queries and 64 KiB of answers per round, eight host nodes per graph
   and two rounds at most. A third probe fails with `ProbeLimit`. Over-request when two rounds will not suffice.
   Pending media stops planning. Empty bounds are a valid answer.
3. Validate the complete plan and resolve each input identity before looking up the app's output key. On a miss
   render only outstanding needs, execute and cache the validated output. FilmCraft may already have its upstream
   image. A tiled app renders only the requested regions. Reuse reads shared with a probe.

With `outputs@1` a plan can name typed coverage, ids, depth and motion outputs beside `main`. The slot picks the
stack output. Another placement consumes a named output by reference. Check its type, scope and dependency cycle
before scheduling and include the producer, output port and revision in the input identity. A `raster.effect`
may return coverage alone. No conversion through colour is needed.

A `Request` carries the placement, the region and full extent, the scale, a `TimeContext`, the quality (`Draft`,
`Preview`, `Final`), the intent (`Preview`, `Final`, `Derived`), the colour tag, a `ParamSource`, placement data
and a `Cancel`. The app resolves its preview setting to `Draft` or `Final` quality before invoking the planner.
The kit validates it: a region outside the extent, a non-finite scale or a time outside the placement's span is
`Unsupported`, never clamped.

### 5.2 Who owns buffers and textures

| Thing | Owner | Rule |
|---|---|---|
| Input buffer | The app | Lent for one probe or `execute`. Read-only. The kit keeps no pointer after return |
| Output buffer | The app | Allocated by `Medium::fill` from the app's pool, so the app's memory accounting sees it. Written whole or dropped |
| Scratch (pyramids, pass targets) | The kit | Charged to the call budget. Lives for one `execute` or in the kit's bounded scratch cache |
| Guest memory | The kit | The app never sees it |
| GPU input texture | The app | Lent through `Medium::texture`. Sampled only |
| GPU output texture | The app, when its pool returns GPU-backed buffers | No readback between GPU passes. One explicit, budgeted transfer per CPU/GPU crossing, including a CPU sink |
| Processor state (simulation, feedback) | The kit | Checkpointed by the host for replay. Audio signal state stays in the pinned instance |

### 5.3 Colour and pixel format

| Subject | Rule |
|---|---|
| Contract | Raster is scene-linear, premultiplied RGBA `f32`. Values above 1.0 are valid and never clamped |
| `BufferDesc` | States what the app's buffer is: size, stride, origin, pixel layout, alpha convention, colour tag (primaries, transfer, range), pixel aspect and scale. It must be true: conformance checks it with a superwhite impulse and a half-covered alpha probe |
| Conversion | A canonical buffer is lent as it is. Anything else (PhotoCraft's straight alpha, VectorCraft's straight RGBA8, FilmCraft's direct RGBA8 export branch) is converted by the kit on the way in and back on fill. The app writes no conversion code |
| Colour space | A plugin works in the host's working primaries and is told which. An entry that declares a required space gets a conversion from the kit's colour service. `ColourTag::Data` (height, normal, mask, TextureCraft data channels) is never colour-converted |
| Document modes | A slot lists the modes it offers. An entry that cannot run in the current mode (a CMYK document) is shown as unavailable in that document. It is never skipped |

### 5.4 Regions and time

| Subject | Rule |
|---|---|
| Region | An integer rectangle in the output pixel grid at the request's scale. The origin may be negative. `covers` may be larger than the request when the slot allows growth (a glow past the layer edge), or smaller |
| Output size | Saved, re-evaluated slots keep the requested pixel grid. Bounds may grow only by declared reach. Resolution changes belong to commands, exporters and export-only slots. Only an export-only `raster.effect` slot can offer `extent@1` |
| Needs | Each need names its own region and time. Margins are the plugin's to state and the app's to honour. The slot caps them (`max_margin`, `temporal@1` sample and distance limits); a plan over the cap is `Unsupported` |
| Scale | Pixel-unit parameters are scaled by the kit. The app passes full-resolution values |
| Time | The app owns time. `TimeContext` carries the placement's local time as an exact rational, the frame duration, the placement's span, the sequence time and the shutter. A need at another time is in local time; the app maps it through its own time map (reverse, speed change, hold, nested sequence) |
| `varies` | Says whether the result depends on time. A static entry on a still input is planned once |

### 5.5 Caches and cache keys

| Subject | Rule |
|---|---|
| Fingerprint | Covers the package digest, entry id and version, compute version, the canonical bytes of every parameter the plan read at the times it read them, the time itself only when `varies` says so, region, scale, quality, colour tag, backend class, bound extensions, requested outputs, placement data digest, input facts, probe answers, the needs, the state checkpoint and, for an entry with read grants, the grant epoch |
| The app's key | Its own upstream key, the fingerprint, and the identity of each need it resolved, computed the way it already does for built-in effects |
| Who caches what | The app's cache owns output buffers. The kit caches manifest descriptors, reductions, plans, modules, shaders and scratch. Reason: two caches for the same pixels double memory and split eviction |
| Assets | An asset parameter's identity is the asset's content digest. EffectCraft's `stamp.rs` (path, length, mtime, 500 ms memo) and `RasterHost::read_key` are deleted |
| Disk caches | FilmCraft preview segments, LightCraft previews and proxies are `Derived` sinks whose keys include the fingerprint. A cache hit never stands in for a permission: the grant epoch is in the key, so a revoked entry's cached buffer is not found |

### 5.6 Cancellation and failure

The app owns `Cancel`. The kit checks it between tiles and passes, abandons late results and delegates runaway
calls to the runtime's watchdog ([compute section 14](compute.md#14-performance-contract)). A cancelled `execute`
returns `Cancelled` and has written nothing the app can see.

```rust
pub enum RenderFailure {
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

No driver method returns the input as its output. A failure is a value the app must handle, and the kit records it
in Health before returning, so it is known even if the app drops it. `settle` is the only way to turn a failure
into a buffer. It applies the slot's declared policy for the request's intent:

| Failure | `Preview` | `Final` | `Derived` |
|---|---|---|---|
| `Missing`, `Off`, `Denied` | The kind's fallback, and the placement is marked | The slot's `on_final`: `Stop` (default) or `Warn` | `Stopped`: nothing is written |
| `Unsupported`, `Failed`, `OverBudget`, `DeviceLost` | Fallback and mark. Three in a row suspend the placement | `Stop` | `Stopped` |
| `Cancelled` | `Stopped`: the frame is abandoned | The job ends as cancelled | `Stopped` |

"Marked" means the placement is in the frame's report and in Health; the kit shows the badge in the inspector row
and the viewport notice. `Warn` means the export finishes and its result lists the placements that used a fallback.
A fallback buffer is never stored in the app's cache under the success key.

### 5.7 GPU device sharing

| Subject | Rule |
|---|---|
| Shared device | The app hands its `wgpu` device and queue to `Startup::gpu`. Plugin shaders and host kernels run on it, so textures stay resident across built-in and plugin steps. The kit names `wgpu` by version; the app's lockfile decides the source (section 9) |
| No app device | The kit runs shaders on its own device, real or software, and `Medium::texture` is not used. A slot may declare `gpu: false`; then every plan is CPU or software |
| Shaders | Core is full-screen fragment passes only. Compute passes and storage buffers need `gpu-compute@1`. Draws of host-owned vertex, index and instance buffers with depth need `draw@1`. The kit validates WGSL, owns pipelines and bind groups, and keeps the loop guard from `plugin-wgpu`. The app never sees a plugin's shader |
| Memory | GPU memory the kit allocates is reported to the app's budget through `Startup::gpu_budget` |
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

### 5.9 Audio

```rust
impl AudioDriver {
    pub fn prepare(&self, bound: &Bound, host: &mut dyn AudioHost, placement: PlacementId, data: Option<PlacementData>) -> Result<AudioUnit, RenderFailure>;
}

impl AudioUnit {
    pub fn process(&mut self, block: &mut Block<'_>, events: &[Event], transport: &Transport) -> Processed;
    pub fn reset(&mut self);
    pub fn latency(&self) -> u32;
    pub fn tail(&self) -> Tail;
    pub fn status(&self) -> UnitStatus;
}
```

```text
 prepare(config, data) ──► Ready ──process──► Running ──reset──► Ready
 Running ──suspend policy, trap or entry off──► Suspended(why) ──prepare──► Ready
 drop on any thread ──► the kit's retire bin ──► freed on a kit thread
```

| Step | Thread | Rule |
|---|---|---|
| `prepare` | Graph-building thread | Pins one instance to the placement, grows memory to its declared maximum, allocates event and state buffers and activates the unit. Swap generations only at a block boundary |
| `process` | Audio thread | Separate planar `f32` input and output buses. No allocation, lock, wait, host call or log. Link FFT, resampling and oversampling from `craft::dsp`. Parameter changes, notes and transport arrive with sample offsets. Control outputs with `control-out@1` apply at the next block start |
| Latency | `prepare`, then `latency_changed` | Reported in samples. The app delays parallel paths. A change is reported off the audio thread and the app rebuilds |
| Tail | After input ends | `tail()` is a sample count or `Infinite`. The app keeps calling `process` with silence for that long, in playback and in bounce |
| State | Instance memory | Signal state stays in the pinned instance. Never checkpoint it. Save parameters and declared placement data through the host off the audio thread. Restore at preparation |
| Budget | Audio thread | Count each missed block deadline. Only a runaway is interrupted. The slot's default policy suspends after three overruns in 10 s or one over twice the graph budget |
| Suspension or trap | Audio thread | Ramp to latency-matched dry for an effect or silence for an instrument over 64 samples. Release owned notes. Record the failure in Health and mark the track |
| Offline render | Bounce thread | Set `AudioConfig::offline`. Bound the block count and job budget. Use the same algorithm and compensated output as playback. A failed block stops a final bounce |

A plugin runs on the audio thread only through a prepared unit. Its views run on the session actor and send
parameter changes as events. Live desktop Wasm is guarded. Web audio uses an install-time metered module in the
audio worklet. A native processor is a node with exactly one block of added latency. Include it in compensation.
The callback never waits for the helper. A late block follows [native section 8](native.md#8-real-time-audio).

### 5.10 Per-keystroke providers

`text.checker`, `text.completion`, `geometry.snap` and `doc.checker` answer while the user types or drags. The app
never waits for them.

| Step | Rule |
|---|---|
| Change | The app tells the kit what changed: `plugins.changed(document, Change::Text { story, range, revision })`. The kit debounces (150 ms default for checkers, none for completion), coalesces to the latest revision, and sends the provider only the scoped projection its grant covers |
| Answer | Answers land in a kit-held store keyed by provider, document, anchor and revision. `pump` reports `changed().findings`. The app reads the store while it paints: `plugins.findings(document, visible_range)`. There is no callback into the app and no port |
| Stale answer | Dropped unless the document API can remap its anchors ([document-api.md](document-api.md)). A fix is a staged transaction, including structural edits. The user reviews it and the app applies it. The entry never commits it |
| Completion | Has a deadline (50 ms design limit). A late answer is discarded. The app shows its built-in completions first and merges plugin rows when they arrive |
| Snapping | Resolved by the host. A `geometry.snap` entry returns candidates for the visible region once per view change. The kit picks the winner per pointer move with no plugin call |

## 6. The offer

### 6.1 What an app publishes

```json
{
  "offer": 1,
  "app": "filmcraft",
  "build": { "app": "0.9.0", "kit": "4.0.0", "craft_libs": "51ae85bca957", "target": "desktop" },
  "level": "L1",
  "slots": [
    {
      "slot": "clip.effects", "kind": "raster.effect@1.0", "label": "Clip effect", "audience": "private",
      "extensions": {
        "temporal@1.0": { "max_samples": 32, "max_distance_frames": 16 },
        "anim@1.0": { "kinds": ["float", "int", "bool", "angle", "colour", "point", "choice"] }
      },
      "inputs": ["source"], "outputs": 1,
      "params": { "animated": ["float", "int", "bool", "angle", "colour", "point", "choice"], "static": ["asset"] },
      "modes": ["rgb-linear"], "gpu": true, "max_margin": 4096,
      "fallback": "marked-source", "on_final": "stop"
    }
  ],
  "families": {},
  "commands": [],
  "services": ["fft@1", "resample@1", "colour@1", "image-codec@1"],
  "sinks": [
    { "id": "monitor", "intent": "preview" }, { "id": "export.movie", "intent": "final" },
    { "id": "export.frame", "intent": "final" }, { "id": "proxy", "intent": "derived" }
  ],
  "hooks": [],
  "limits": { "frame_side": 16384, "frame_bytes": 1073741824, "media_parallel": 2, "record_bytes": 16777216 }
}
```

The level is computed from the slots (section 8). It is not written by hand, so an app cannot claim a level its
offer does not support. Commands of class Management, Core and Internal are not in the offer.

### 6.2 How it is generated

- `Offer::of::<A>()` runs `A::offer` on an `OfferBuilder`, adds the command rows from `Census`, computes the
  level and sorts everything. It needs no running app, no document and no GPU.
- `cargo xtask export-offer` writes it to `offers/<app>.json` in the app's repository. The file is committed.
  The build embeds it; `Plugins::start` refuses to run if the live offer differs, so a stale file cannot ship.
- A release copies the file beside the app binary. The kit repository keeps each released offer for the CLI.

### 6.3 How CI fails on a breaking change

`cargo xtask export-offer --check` regenerates the offer and runs `offer::diff(committed, generated)`.

| Change | Class | CI |
|---|---|---|
| New slot, newly offered extension, new sink, new command, new family, new service, new parameter kind, new input kind, a higher limit | Additive | Passes when the committed file is updated in the same pull request |
| Slot removed, audience changed, kind or extension version narrowed, extension removed, major changed; input, parameter kind or mode removed; command removed or its argument schema narrowed; family or service removed or its major changed; a limit lowered; a sink removed; `on_final` relaxed from `stop`; the level lowered | Breaking | Fails. It passes only with an entry in `offers/<app>.breaks.toml` that names the item, the reason and the app version, which the Plugins window then shows to users whose installed entries lose their slot |
| Generated offer differs from the committed file | Stale | Fails |
| A registry command with no exposure class, or an output command with no sink | Undecided | Fails (`Census::undecided`, kept from `access.rs:97-99`) |

### 6.4 How `craft-ext check --offer` uses it

`craft-ext check --offer <app|file>` compares the manifest with the offer without running the app or package.
It reads an explicit file, the offer beside an installed app or the copy shipped with the CLI. For each entry
it lists every eligible slot or the reason none matched. The binder is the same one `Plugins::start` uses.

Match the kind and each required extension by equal major and a slot minor at least as high as the entry's.
Check declared minimum limits, parameters, inputs, operations, families, commands, permissions, services and
compute paths. Report unsupported optional extensions to the entry as unavailable. A dynamic check can narrow
the binding only. On the web a session entry making host calls needs a worker that can block. Without one it
binds as `Not hosted here` with the reason. `--all-offers` prints entries by app.
A package that binds nowhere fails the check.

## 7. Conformance

An adapter proves itself by running the kit's suite in its own tests against the real app, with the kit's probe
package. The suite is `craft_plugin_adapter::conformance`, evolved from the seven cases in
`plugin-adapter/src/conformance.rs:116-131`. The app implements one trait, down from 18 methods to 10:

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
    fn cache_key(&mut self, placement: PlacementId, time: RationalTime) -> u64;
    fn touched(&self) -> Touched;
}
```

`UserAction` covers what a user does: undo, redo, duplicate, remove, set a parameter, add a key, seek, edit an
input, select. `touched` counts calls into the app's own mutation and I/O functions, so a case can prove that a
denied request never reached them. The offer selects the cases by slot and extension. A missing lower level
never skips a case for an offered slot.

| Id | Case | Runs for | Relation it proves |
|---|---|---|---|
| C1 | One undo step (kept) | L2 | One plugin transaction is one undo step. A failing one leaves document, selection, history and events unchanged |
| C2 | Refused commands (kept) | L2 | Commands of class Management, Core and Internal are refused on every guest route |
| C3 | Plugin data (kept) | L1 | Placement records and `DataBag` values survive save, load, duplicate, copy, undo and autosave recovery |
| C4 | Hook points (kept) | L2 | All sinks and save and close paths deliver their configured checks and events. Open runs nothing. A cancelled event has no effect and an invalid action list is rejected whole |
| C5 | Declared reads (kept) | L1 | An undeclared need is never served. A changed declared input changes the app's cache key |
| C6 | Views and invoke (kept) | L2 | Views open in their slots. A command receives selection, time and target from one revision |
| C7 | Claimed slots (kept, was claimed profiles) | All | Every slot answers all inputs, parameter kinds, modes, extensions and family calls it lists. An extension without its required port fails to compile |
| C8 | Questions | `command` | Replay all core and offered geometric answers without prompts. A stale snap fails. A missing headless answer fails |
| C9 | Records | Before L0 | Unknown records round-trip byte for byte. Concurrent parameter edits merge, opaque blobs stay whole, a sync race preserves both generations and returns `Conflict` |
| C10 | Audience | Public slots | No private notes or capture reach the public projection, even through a second mount |
| C11 | Exporters | `io.exporter` | Cancel publishes nothing. An invalid family plan never reaches the writer |
| A1 | Asset round trip | L0 | An asset entry appears in the app's library, is usable, and leaves on disable with no restart |
| A2 | Offer is stable | All | Two generations of the offer are equal and equal the committed file |
| P1 | Every output path | Processor slots | The probe's mark is present in the output of every sink in the offer |
| P2 | No silent pass | Processor slots | A forced failure is marked in preview, stops or warns in final as the slot says, and writes nothing in derived sinks |
| P3 | Missing plugin round trip | Processor slots | With the package removed: open, edit something else, save, reopen. Record bytes are equal. Export stops or warns. Reinstall renders again |
| P4 | Unload | All | Disable during a render: running calls finish or cancel, no call starts after `detach`, rows are gone, the old generation's memory is freed, re-enable works |
| P5 | Cache key | Processor slots | Changing a parameter, time, input, digest or grant changes the key. Changing nothing does not |
| P6 | Regions | Raster, geometry | A partial render equals the crop of the full render. Margins are honoured |
| P7 | Time | Animated slots | Reverse, speed change and hold map correctly. A time-varying probe differs across frames; a static one is reused |
| P8 | Parameters | Processor, audio | Every accepted kind converts both ways. Keys survive. A preset applies as one undo step |
| P9 | Cancel | Processor slots | Cancel mid-run returns promptly and leaves the target and cache untouched |
| P10 | Format and colour | Raster | A superwhite impulse and a half-covered alpha probe come back exact |
| P11 | GPU | Slots with `gpu: true` | Device loss recovers. CPU and GPU agree within tolerance. A GPU-only probe on a CPU-only run is shown unsupported |
| P12 | Probes | Pull slots with explicit plans | A repeated reduction hits the cache. Changing its input invalidates it. A third probe fails with `ProbeLimit` |
| P13 | Output contracts | Raster | A referenced plane matches its producer. A saved slot rejects a changed grid and admits only declared growth |
| U1 | Audio thread is clean | Audio | `process` allocates nothing and takes no lock, under a counting allocator |
| U2 | Latency and tail | Audio | An impulse through a latent probe stays aligned with a dry path. The tail is in the bounce |
| U3 | State and offline | Audio | Save and restore reproduce the output. Offline equals realtime for the deterministic probe |
| U4 | Overrun | Audio | Count a single miss. Repeated misses suspend by policy. A runaway stops and a failed bounce publishes nothing |
| V1 | Stale answers | Providers | An answer for an old revision is never shown. Typing is never blocked |
| V2 | Proposals | Providers | A finding changes nothing until the user accepts its fix |
| D1 | Permission denial | L2, media | For each permission the app's slots can use: without the grant the call is refused and `touched` is unchanged |
| D2 | Stale draft | L2 | A user edit between `begin` and `publish` gives `Conflict` and no change |
| D3 | Origins | L2 | Automation, CLI and synthetic input cannot enable an entry or approve consent |
| E1 | Element fallback | L3 | Preserve fallback metrics, accessible text and record without the plugin. Check grips, snaps, anchored reflow, print and plot with it active |
| E2 | Replace and restore | L3 | A replaced panel returns to its native body on disable, trap and missing owner |

**A broken adapter must fail.** The suite is trusted only if it goes red on a wrong adapter. The kit ships each
bug below as a wrapper over any `Subject` or port and runs the suite against its own in-memory reference app with
each one in its CI. An app may run the same list against itself.

| Deliberate bug | Must be caught by |
|---|---|
| A sink renders through a path that skips plugin rows | P1 |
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
| Latency is reported and not compensated | U2 |
| The offer lists an input the port answers with `NotOffered` | C7 |

## 8. Levels L0 to L3

The offer is the source of truth. The kit computes the level from the highest class of slot present.
Before **any** level the format must keep unknown records (C9). At the first level that runs code, supply the
headless runner behind `craft-ext test --app` and `craft-ext validate --app`. That is L1 for Processor hosts.
WordCraft and PdfCraft skip L1 and supply it at L2. The runner uses the same adapter, offer, gate and drivers.

Count handwritten non-test Rust in `crates/plugin-adapter/src`, including document projection. Exclude generated
bindings, exposure fields on existing app types and the conformance subject. The target for a second app hosting
existing kinds is under 2,500 lines.

| Level | The offer holds | The app implements | Est. adapter lines, cumulative | Conformance |
|---|---|---|---:|---|
| L0 | Asset slots only | `AppHost` with `assets` slots. `SlotTable` routes to its preset, LUT, palette, theme and template libraries. A menu item that opens the Plugins window. Its format keeps foreign records (section 9, change 1) | 150 to 250 | A1, A2, C7, P4 |
| L1 | Processor or audio slots, and sinks | `ParamBridge`, `Medium` and `ProcessorHost` or `AudioHost`, `PlacementHost`, `OutputHost::scope`. Its registries become catalogs. Every sink evaluates through the driver and writes through `Guarded`. Headless runner | 700 to 1,300 | L0 plus C3, C5 and applicable P1 to P13 and U1 to U4 |
| L2 | A document schema, commands, views, providers, hooks, media | `DocumentPort`, `CommandHost`, `ShellHost`, `MediaHost`. An exposure class on every command. Headless runner if this is the first code level | 1,500 to 2,600 | L0 and any offered L1 slots, plus applicable C1, C2, C4, C6 to C8, C10, C11, D1 to D3, V1, V2 |
| L3 | Element slots, replaceable slots, transfer endpoints | `ShellHost::swap`, element layout, interaction, fallbacks and plot lists, transfer endpoints | 200 to 500 more per feature | L2 plus E1, E2 |

L0 has no engine work in the app: assets hold no code, so no instance, driver or port beyond `AppHost` exists.
L1 is where the main work is, and most of it is outside the adapter crate: catalogs and sinks. L2 grows with the
command registry because each exposed command needs a class, a typed argument schema and its effects.

**How the Plugins window reports it.** The header of the window, in every app, reads from the embedded offer:

```text
 FilmCraft 0.9 · Plugin level L1 · hosts 4 kinds · verified build
 ───────────────────────────────────────────────────────────────────────────────
 Paper Tools 1.2.0                                             On
   Soft Light       raster.effect    Runs here · Clip effect
   Film Burn        raster.transition  Runs here · Transition
   Grain Panel      ui.panel         Not hosted here · FilmCraft has no panel slot yet (level L2)
   Stem Splitter    audio.effect     Not hosted here · no slot for audio.effect
```

- "Runs here" names the slot's label from the offer. "Not hosted here" gives the binder's reason, and names the
  level when a higher level would host it.
- "Verified build" means the build embeds a conformance stamp for this offer's hash. Without it the header reads
  "unverified build" and nothing else changes.
- The launcher's Plugins tab shows the same table across installed apps, from the offers beside their binaries.

## 9. Shared changes made once in craft-libs

Each change is generic. Each lands in craft-libs as its own pull request, with the same behaviour for built-in
content, before any app uses it (workflow `extract-to-shared`).

| # | Crate | Change | Used by |
|---|---|---|---|
| 1 | `format`, and each `*-format` crate (`ecproj`, `fcproj`, `pcraft`, `vectorcraft`, `figcraft`, `anicraft`, `designcraft`, `scraft`) | `ForeignRecords`: bounded opaque records on a node, round-tripped byte for byte, with newer-reader refusal. One schema migration per format | Persistence, every level |
| 2 | `catalog` (new) | `Catalog<Id, Row>`: owned rows, owners, immutable snapshots, a generation counter, removal by owner | Registration, unload |
| 3 | `ui-contract` | `Exposure` on command definitions: class, typed argument schema, effects, writes-output flag. `AppCatalog` accepts runtime owners by generation | `Census`, the offer, L2 |
| 4 | `ui-panels`, `behavior`, `ui-patterns` | A persistent foreign panel key, an inert placeholder that keeps its position, a body switch with restore, a scoped subtree lifetime, for docks and for `PaneArea` | `ShellHost`, L2 and L3 |
| 5 | `menu`, `keymap` | Runtime command owners scoped by window and panel, removed by generation, chord resolved once | Plugin commands in menus |
| 6 | `time` | `Animated`: sample at an exact tick, list keys, replace keys. Each app's property type implements it | `ParamBridge`, `Sampled` |
| 7 | `frame`, `texture` | `SurfaceDesc`: stride, origin, layout, alpha, precision, colour and range, with checked conversions | `Medium::desc` |
| 8 | `atomic` | `StagedSink`: staged write, cancel, publish or discard, multi-file manifest | `Guarded` |
| 9 | `format` | `StableIds`: a persisted allocator for nodes that lack a durable id (FilmCraft effect instances, EffectCraft template instances, SoundCraft inserts) | Placement identity |
| 10 | `control`, `automation` | `Origin` (user, shortcut, automation, script, plugin) carried through dispatch. A trusted modal root that app automation cannot drive | The gate's phase check, D3 |
| 11 | `doc` | Header-only inspection: list the foreign records of a file without opening it | Launcher, recovery, missing reports |

**craft-libs never depends on the kit.** None of these names a plugin, a package, a permission or a wire type.
They speak of foreign records, contributed rows, owners and origins. The dependency runs one way and only from two
kit crates: `craft-plugin-adapter` (changes 1, 2, 6 to 9) and `craft-plugin-ui` (changes 3 to 5, 10 and Craft UI
itself). The wire, SDK, engine, host and compute crates depend on nothing in craft-libs. A CI check in the kit
(`cargo tree -i`) and one in craft-libs keep both directions true.

**Apps pin different revisions.** The twelve local apps pin twelve craft-libs revisions and eight egui fork
revisions, all egui 0.37.0 and wgpu 30.0.1 ([research/ui-audit.md](research/ui-audit.md), "Resolved UI
dependencies"). The kit copes with five rules.

| # | Rule | Detail |
|---|---|---|
| 1 | Names, not revisions | Kit crates name `egui`, `wgpu` and every craft-libs crate by version only, as the kit's `Cargo.toml` already does for `egui` and `wgpu`. The app's workspace `[patch.crates-io]` points each name at the app's own pin. The app's lockfile then holds one source per crate and the types are the same types |
| 2 | One type universe, checked | `craft-ext pin --check` fails when an app's lockfile holds two sources for `egui`, `wgpu` or any craft-libs crate |
| 3 | Per-pin features | `craft-plugin-ui` has one cargo feature per Craft UI capability that not every pin has: `dock-command-scope`, `dock-float-resize`, `grid-columns`, `canvas-parts`. The app enables what its pin provides. Enabling one the pin lacks does not compile. Leaving one off removes the slots that need it from the offer, so the offer always tells the truth about the build |
| 4 | A floor per level | Change 1 precedes all levels. L0 and L1 need 2 and 8. L2 needs 3, 4, 5 and 10, even when it skips L1. An app adopts a level after its pin includes them, by the suite rule "bump the pin only after the craft-libs pull request merges" |
| 5 | The kit builds against every released pin | Kit CI compiles `craft-plugin-adapter` and `craft-plugin-ui` against each distinct `build.craft_libs` in the committed offers. A kit change that breaks an older pin fails in the kit, before any app sees it |

## 10. Write an adapter in ten steps

| # | Do | Proof before the next step |
|---|---|---|
| 1 | Preserve unknown records before L0 (C9). Add the kit crates at one revision and the `[patch.crates-io]` names. Write an `AppHost` with an empty offer | `craft-ext pin --check` passes. `cargo tree -d` shows one source for `egui`, `wgpu` and craft-libs |
| 2 | Reach L0: asset slots, `SlotTable` routes into the app's libraries, a menu item for the Plugins window | A1, A2. A fixture file with an unknown record saves byte-equal |
| 3 | Turn each registry that will take plugin rows into a `Catalog`. Replace every "skip unknown definition" with the `Missing` state | The app's own tests pass unchanged. P4 with an asset entry |
| 4 | Commit the offer and add `xtask export-offer --check` to CI | `craft-ext check --offer <app>` binds the probe package |
| 5 | Implement `ParamBridge`. Mount the kit's generated inspector at the app's inspector anchor | P8 |
| 6 | Add the headless runner. Host the first Processor slot on the main preview path: `Medium`, `ProcessorHost`, the call site, the fingerprint in the cache key | P5, P6, P7, P9, P10 on that sink |
| 7 | Implement `PlacementHost`. Show the open report and the unavailable row | C3, P3 |
| 8 | List every sink. Route every render path through the driver and every write through `Guarded` | P1, P2 and applicable P12, P13, C4 for every sink. The sink rows of the broken-adapter list go red |
| 9 | Reach L2: an exposure class on every command, then `DocumentPort`, `CommandHost`, `ShellHost`, `MediaHost` | `Census::undecided` is empty. C1, C2, C6, D1 to D3 |
| 10 | Remove the app's old plugin system in the same change set. Prove it in the running app | The reference package installed through the Plugins window, used, saved, reopened and exported, recorded with `cargo xtask proof`. No reference to the old loader remains |

Steps 1 to 4 need no engine work and run no plugin code. Each applicable step from 5 to 9 ends with named
conformance cases green on CI at an exact commit. Step 8 must cover every sink before publishing an L1 offer.
An app with no Processor slots goes straight to step 9, adding its headless runner and any needed placement and
output ports there.

## 11. The 22 apps

Every app hosts at L0 the Asset kinds that match libraries it already has: `asset.preset`, `asset.theme`,
`asset.keymap`, `asset.workspace` and `asset.locale` everywhere; `asset.lut`, `asset.palette`, `asset.gradient`,
`asset.brush`, `asset.pattern`, `asset.template`, `asset.shader`, `asset.dictionary`, `asset.snippet`,
`asset.macro` and `asset.model` where that library exists. The launcher is not in the table: it hosts only the
Plugins window, with an empty offer.

Ports: **B** `ParamBridge`, **M** `Medium` and `ProcessorHost`, **U** `AudioHost`, **P** `PlacementHost`, **O**
`OutputHost`, **R** `MediaHost`, **D** `DocumentPort`, **C** `CommandHost`, **S** `ShellHost`. Every app has
`AppHost`. Lines are estimates for the adapter crate at L1 and at L2. Rows marked * are from earlier studies, not
from local source.

| App | Kinds at L1 | Kinds added at L2 | Ports | Est. lines L1 / L2 | Main risk |
|---|---|---|---|---:|---|
| EffectCraft | `raster.effect`, `raster.generator`, `raster.transition`, `color.transform`, `motion.modifier`, `expr.function` | `command`, `ui.panel`, `ui.inspector`, `ui.param`, `ui.overlay`, `ui.lane`, `tool.pointer`, `job`, `hook.event`, `hook.timer`, `hook.check`, `io.importer`, `io.exporter` | B M P O R D C S | 1,200 / 2,500 | Static effect registry (1,024 slots, leaked descriptors). Unknown effects vanish in a `filter_map`. 706 commands to classify |
| FilmCraft | `raster.effect`, `raster.generator`, `raster.transition`, `color.transform`, then `audio.effect` | `command`, `ui.panel`, `ui.inspector`, `ui.lane`, `ui.overlay`, `tool.pointer`, `job`, `hook.event`, `hook.timer`, `hook.check`, `io.exporter`, `io.codec` | B M U P O R D C S | 1,100 / 2,300 | Five render paths (CPU, GPU planner, direct RGBA8, preview segments, proxies) that each skip unknown definitions |
| PhotoCraft | `raster.effect` (smart and destructive filters), `raster.generator`, `color.transform`, `paint.brush` | `command`, `ui.panel`, `ui.inspector`, `tool.pointer`, `job`, `io.importer`, `io.exporter`, `hook.event`, `hook.timer`, `hook.check` | B M P O R D C S | 1,000 / 2,100 | Straight alpha, CMYK, banded and tiled evaluation, scratch-file errors after render |
| VectorCraft | `vector.effect`, `vector.generator`, `raster.effect` | `command`, `ui.panel`, `ui.inspector`, `tool.pointer`, `geometry.snap`, `io.importer`, `io.exporter` | B M P O D C S | 900 / 2,000 | Live and baked forms of an appearance effect must agree. Interaction cancel and paint restore |
| FigCraft | `raster.effect`, `vector.generator` | `command`, `ui.panel`, `ui.inspector`, `ui.overlay`, `tool.pointer`, `doc.checker`, `io.exporter` | B M P O D C S | 700 / 1,900 | Collaboration: peers must merge host diffs without running the plugin |
| AniCraft | `raster.effect`, `motion.modifier`, `expr.function` | `command`, `ui.panel`, `ui.lane`, `tool.pointer`, `io.exporter`, `hook.event`, `hook.timer`, `hook.check` | B M P O D C S | 800 / 1,900 | Its own four-sided dock, not Craft UI docking. Exposure and symbol timing |
| LightCraft | `color.transform` or `raster.effect` in develop stage slots | `command`, `ui.panel`, `ui.inspector`, `job`, `io.exporter`, `hook.event`, `asset.source` | B M P O R D C S | 700 / 1,700 | Stage order depends on process version. File moves cannot be in an atomic draft. Journal compaction must keep records. Its craft-libs pin was not readable locally |
| MaterialCraft | `material.node`, `raster.generator` | `command`, `ui.panel`, `ui.inspector`, `io.exporter` | B M P O D C S | 650 / 1,500 | Static `NodeDefinition`. Synchronous and sliced cooks must share one digest |
| TextureCraft | `raster.effect` (channel filter), `raster.generator`, `paint.brush` | `command`, `ui.panel`, `ui.inspector`, `tool.pointer`, `job`, `io.exporter` | B M P O D C S | 1,100 / 2,200 | Sparse tiles, data channels against colour channels, bake and flatten parity |
| SoundCraft | `audio.effect`, `audio.instrument`, `note.effect` | `command`, `ui.panel`, `ui.inspector`, `ui.lane`, `job`, `io.exporter`, `io.codec` | B U P O R D C S | 1,000 / 2,200 | Callback deadlines. Rebuilding prepared instances away from the deadline. Offline bounce parity. Clip effects on a separate path |
| DesignCraft | `raster.effect`, `vector.effect` | `doc.checker`, `text.checker`, `command`, `ui.panel`, `ui.inspector`, `tool.pointer`, `data.connector`, `io.exporter`, `hook.check` | B M P O D C S | 600 / 1,800 | Reflow after an edit. A failed edit must be isolated before reflow |
| WordCraft | None | `text.checker`, `text.completion`, `cite.source`, `command`, `ui.panel`, `ui.inspector`, `io.importer`, `io.exporter`, `hook.check` | P O D C S | none / 1,500 | Range remapping after edits. OOXML preservation of retained parts. Pane host, not a dock |
| LoopCraft * | `audio.effect`, `audio.instrument`, `note.effect` | `command`, `ui.panel`, `ui.lane` | B U P O D C S | 900 / 1,900 | Hosted instrument and sample state. Callback installation. UI pin unverified |
| GridCraft * | `table.function` | `command`, `ui.panel`, `data.connector`, `io.importer`, `io.exporter` | B P O D C S | 400 / 1,400 | Recalculation dependencies, volatility and cycles |
| DeckCraft * | `raster.effect`, `raster.transition` | `command`, `ui.panel`, `ui.inspector`, `doc.checker` | B M P O D C S | 700 / 1,700 | Presenter and projected frames are separate paths. Resource remap on reuse |
| PdfCraft * | None | `doc.checker`, `command`, `ui.panel`, `io.exporter`, `hook.check` | P O D C S | none / 1,100 | Redaction and signing stay native and closed |
| CADCraft * | `vector.generator`, `vector.effect` (planned second host for `cad.feature` after SolidCraft) | `command`, `geometry.snap`, `tool.pointer`, `ui.panel`, `io.importer`, `io.exporter` | B M P O D C S | 700 / 2,000 | Step-by-step command prompts. A closed entity model |
| SolidCraft * | `mesh.effect`, `cad.feature` | `command`, `ui.panel`, `ui.inspector`, `tool.pointer`, `io.importer`, `io.exporter` | B M P O D C S | 700 / 1,900 | Existing WIT worlds to replace. Persistent face and edge names. Vendored egui |
| StencilCraft * | `vector.effect`, `vector.generator` | `command`, `ui.panel`, `doc.checker`, `io.exporter` | B M P O D C S | 500 / 1,300 | Edits cross a transient VectorCraft session. Device access |
| MailCraft * | None | `text.checker`, `text.completion`, `command`, `ui.panel`, `hook.event` | D C S | none / 1,200 | Fixed panels and a different dependency stack. Send and delete are outside undo |
| NoteCraft * | None | `text.checker`, `command`, `ui.panel`, `tool.pointer`, `io.importer`, `io.exporter` | P O D C S | none / 1,400 | Anchors, watcher revisions, pen input, fixed panels |
| Craft Anything * | None | `command`, `ui.panel`, `ui.inspector`, `asset.source`, `data.connector` | D C S | none / 1,200 | External tool grants must stay separate from plugin grants |

The table estimates the first slots in each app. [App plans](apps/README.md) detail the rest, including
`ui.page`, `ui.decorations` and the L3 elements, replacement and transfer.

## 12. EffectCraft's adapter on this design

The old adapter is `crates/plugin` on `archive/pre-redesign-20261212`: 4,357 lines and a 494-row census, with
1,538 more lines of document projection and about 900 of references and hooks in the engine. The new one is
`crates/plugin-adapter`.

| New file | Ports and content | Est. lines | Replaces |
|---|---|---:|---|
| `lib.rs`, `host.rs` | `AppHost`, the offer, `SlotTable` routes for effects, presets, LUTs, panels and commands | 250 | `lib.rs` 23, `manage.rs` 638, `data_only.rs` 127, `locale.rs` 44 |
| `params.rs` | `ParamBridge` over `Property` | 220 | `effects.rs:128-338`, `presets.rs` 75 |
| `raster.rs` | `Medium`; `ProcessorHost` for source, layer, mask, auxiliary and history needs; `facts` for camera and placement; the CPU and GPU chain call sites | 400 | The rest of `effects.rs` (about 940), `stamp.rs` 44 |
| `placements.rs` | `PlacementHost` | 140 | `engine/plugin_refs.rs`, `project/plugin_data.rs` |
| `output.rs` | `OutputHost`; the sink list (queue movie, image sequence, GIF, WebM, WAV, AIFF, save frame, control PNG, Lottie, timeline); `Guarded` wiring | 170 | `hooks.rs` 192, `engine/plugin_hooks.rs` |
| `media.rs` | `MediaHost` | 120 | `gate.rs:451-544` |
| `document.rs` | `DocumentPort::read` and `stage` over `SnapshotDraft`; the `motion` family's lowering to engine commands | 800 | `engine/docs.rs` 749, `engine/docs/edit.rs` 789 |
| `commands.rs` | `CommandHost` | 130 | The rest of `gate.rs`, `gate/census.tsv` |
| `shell.rs` | `ShellHost`: `shell::Dock`, the Effect Controls anchor, viewer space maps | 270 | `panels.rs` 1,218, `viewer.rs` 236, `forms.rs` 58 |
| **Total** | | **2,500** | About 6,800 lines and 494 census rows |

The L1 subset (`host`, `params`, `raster`, `placements`, `output`) is about 1,200 lines. The largest and least
certain number is `document.rs`.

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

## Spine change requests

Requests 1, 2 and 4 are settled by D27 and spine sections 10 and 13. Section 9 here lists the shared changes.
D16 and D36 settle request 3 on kinds and slots. D8 settles request 5 on probes. D9 settles native audio and
D29 fixes when the headless runner ships. No spine requests remain.

## Open

1. Typed argument schemas for app commands. Nine of the twelve local apps carry only parameter text. A command
   without a schema stays Internal. Who writes the schemas, and in what order per app?
2. The conformance stamp. How does a release build prove the suite passed for the offer it embeds: a CI-signed
   stamp, a plain hash, or nothing beyond "unverified build"?
3. Apps without Craft UI docking (AniCraft's own dock, MailCraft's and NoteCraft's fixed panels, SolidCraft's
   vendored egui). Does each write `ShellHost` by hand, or move to Craft UI docking first?
4. Web builds. One offer with per-target limits, or `offers/<app>.web.json`? GPU slots, limits and sinks differ.
5. `StagedSink` adoption. Will each app's owners accept moving every writer onto it, or does sink coverage stay
   a conformance rule only?
6. Apps with no frame cache. Does the kit offer an optional result cache, or must each such app add its own?
7. The ten study apps and LightCraft's pin are unverified. Their rows in section 11 need a source pass before
   any plan depends on them.
