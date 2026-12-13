# Kinds

12 December 2026 · Design specification · Owns every contract named in
[spine Appendix A](00-spine.md#appendix-a-kind-names-version-1)

**Revision 2 (12 December 2026).** Applies D39, D43, D45, D51, D56 to D99 and every row of
[needs/CONTRADICTIONS.md](needs/CONTRADICTIONS.md) sections 2 to 5. Author signatures now live only in
[sdk.md](sdk.md) (D51); each kind keeps its registration line and a link. Host lists are regenerated from the 22 app
plans (D95). Every numeric limit is a [limits.md](limits.md) name (D56). Three asset kinds (`asset.mesh`,
`asset.bank`, `asset.font`) and five extensions (`anim@1`, `sound@1`, `chain@1`, `pick3d@1`, reserved `rays@1`) are
added. Section numbers are unchanged.

Nothing in this chapter is built yet. It specifies the shared contracts that let one entry run in several Craft apps:
how a kind is defined, versioned, extended and matched to an app's slots; the contract of each kind; the extensions
that carry the hard cases; how kinds combine into real products; and the [coverage and losses](research/api-scope.md) for 141 workflow
requirements from [requirements.md](research/requirements.md). It uses the spine's words exactly. Parameters and views come
from [ui.md](ui.md), documents from [document-api.md](document-api.md), saved records and fallbacks from
[persistence.md](persistence.md), grants from [permissions.md](permissions.md), host traits from
[adapter.md](adapter.md), plans and buffers from [compute.md](compute.md), limits from [limits.md](limits.md), and
every Rust name an author writes from [sdk.md](sdk.md). Where this chapter and [decisions.md](decisions.md) differ, the
decisions win; a "D" number refers to a row there.

App codes: EC EffectCraft · FC FilmCraft · PC PhotoCraft · VC VectorCraft · FG FigCraft · AC AniCraft · LC LightCraft
· MC MaterialCraft · TC TextureCraft · SC SoundCraft · LP LoopCraft · WC WordCraft · DC DesignCraft · GC GridCraft ·
DK DeckCraft · PD PdfCraft · CC CADCraft · SO SolidCraft · ST StencilCraft · MA MailCraft · NC NoteCraft · CA Craft
Anything. Every **Hosts** line and the host column of §3.2 are generated from the slot tables in [apps/](apps/), and
later from offer files (`craft-ext offers`, D95). An app's offer is the truth (D27): where a line here and an app plan
differ, the app plan wins, except where a decision after D55 rules otherwise. No offer is conditional: a slot is
offered at a named level or not offered.

## 1. How kinds work

### 1.1 The pieces

| Piece | Meaning | Owner | Example |
|---|---|---|---|
| Shape | One of the nine execution patterns. Fixes the context, the phases and whether host calls exist | Engine and SDK | Processor |
| Kind | A shared contract: inputs, outputs, phases, state, persistence, defaults. `family.role@major.minor` | `craft-plugin-wire` registry | `raster.effect@1.0` |
| Extension | A named, versioned addition to one or more kinds. An entry requires or uses it; a slot offers it | Registry | `temporal@1.0` |
| Slot | A place in one app that hosts one kind, with the extensions, limits and fallback it offers | App adapter, published in its offer | FC `clip.effects` |
| Binding | One entry matched to one slot, computed by the host, never by the plugin | `craft-plugin-host` | Glow → FC `clip.effects` |
| Placement | One use of a bound entry in a document | App document | Glow on clip 14 |

A kind is the unit of portability. An extension is the unit of power. The rule that keeps them apart: **the core of a
kind is what every host of that kind must do; an extension is something only some hosts can do.** An entry that uses
no extension still needs a [qualified binding](adapter.md#61-what-an-app-publishes) for its target. An extension never changes the meaning of the core.

### 1.2 Names

- Kind: `family.role@major.minor`. Families in v1: `raster`, `color`, `vector`, `mesh`, `cad`, `material`, `paint`,
  `motion`, `expr`, `table`, `audio`, `note`, `text`, `doc`, `geometry`, `cite`, `asset`, `data`, `io`, `ui`, `tool`,
  `hook`, `element`, plus the single-word kinds `command` and `job`. The name `device.script` is reserved for
  hardware controller scripts; it ships with the `devices` permission, after the core (D16, D69).
- Extension: `name@major.minor`, lower-case with hyphens. The registry lists which kinds each extension applies to.
  The same extension name on two kinds means the same thing on both (`temporal@1` on `raster.effect` and
  `raster.transition`).
- Write app-specific kinds and extensions as `app.<app>.<name>@major.minor` in manifests and offers. Only the
  named app offers it. §1.8 says how it becomes shared.
- Entry: `<package id>/<entry id>`, for example `com.example.paper/soft-light`. The entry id is the first argument of
  its builder method and never changes once shipped ([sdk.md §3.2](sdk.md#32-entry-ids)).

### 1.3 The registry

`craft-plugin-wire` holds one static definition per kind and per extension. The SDK, host drivers, `craft-ext check`,
the Plugins window and this chapter's tables are generated from it.

```rust
pub struct KindDef {
    pub id: KindId,
    pub version: Version,
    pub shape: Shape,
    pub context: Context,
    pub phases: &'static [Phase],
    pub ports: &'static [PortType],
    pub instances: Instances,
    pub state: StateClass,
    pub saved: SavedAs,
    pub fallback: FallbackRule,
    pub perf: PerfClass,
    pub default_permissions: &'static [Family],
}

pub struct ExtDef {
    pub id: ExtId,
    pub version: Version,
    pub kinds: &'static [KindId],
    pub adds_inputs: &'static [InputDef],
    pub adds_outputs: &'static [OutputDef],
    pub adds_phases: &'static [Phase],
    pub adds_operations: &'static [OperationId],
    pub offer_schema: SchemaRef,
}

pub enum Shape { Processor, Command, Provider, View, Tool, Job, Hook, Element, Asset }
pub enum Context { Compute, Session, JobLane, None }
pub enum Instances { Pooled, PinnedAudio, Session, PerJob, None }
pub enum PortType { Image, Coverage, Ids, Depth, Motion, Paths, Mesh, Topology, Values, Audio, Notes, Control }
pub enum StateClass { None, Stream, Cached, Session }
pub enum SavedAs { Nothing, Baked, Live, Owned, Data }
pub enum PerfClass { Interactive, Keystroke, Frame, Offline, RealTime, Event }
```

Reserve a name without an executable definition until a schema exists. The withheld,
deferred and reserved names in §3.2 cannot generate a stable author marker or enter a
release offer. A retired definition keeps its wire identity for old readers. Remove its
routes through offer policy, leaving the frozen schema untouched.

Declare applicability once on `ExtDef.kinds`. Generate the inverse kind index, SDK bounds,
driver checks and offer validation from that relation. A particular phase, layout, profile
or target can still be unavailable. Section 3.2 records the proposed shared relation.
The examples beside individual kinds cannot extend it.

### 1.4 Core and extensions in author code

An entry states its extensions as a type, `type Ext = (Req<Temporal>, Opt<AuxChannels>)`, in its `Entry` impl
([sdk.md §3.3](sdk.md#33-entry-what-every-code-entry-declares)). `Req<E>` means the entry cannot run without `E`;
`Opt<E>` means it runs without `E` and branches at run time. `cx.require::<E>()` compiles only when `Ext` holds
`Req<E>`; `cx.optional::<E>()` returns `None` where the slot did not offer `E`
([sdk.md §3.6](sdk.md#36-extensions-and-the-offer)). The manifest is generated from the type, so the declaration and
the code cannot disagree. A Processor learns the offered set in its plan context, so the cached plan already
reflects it; a session entry sees the same set in its context.

### 1.5 Offers, entries and binding

An app's offer lists slots. Each slot names one kind at a version, the extensions it offers, any default it lowers
(limits.md rule 5), its inputs, its fallback and its final-output policy. It is generated from the adapter's `offer`
call ([adapter.md §3.2](adapter.md#32-hosting-rastereffect-end-to-end)).

```json
{
  "app": "effectcraft",
  "slots": [
    {
      "slot": "layer.effects",
      "kind": "raster.effect@1.0",
      "extensions": {
        "temporal@1.0": {},
        "aux-channels@1.0": { "planes": ["depth", "motion"] },
        "outputs@1.0": {},
        "anim@1.0": {}
      },
      "limits": { "span.bytes": 67108864 },
      "fallback": "marked-source",
      "on_final": "stop"
    }
  ]
}
```

The following excerpt shows the matching entry fields. For a module with a descriptor export,
`craft-ext build` calls it once, on the author's machine, in the engine with no host call served, and `craft-ext pack` writes
the result into `plugin.json` (D1, D40). Hosts, installers and `craft-ext inspect` read only `plugin.json`; they never
run package code to describe a package, and there is no `describe` phase at run time.

```json
{
  "id": "retime", "version": 1, "variants": ["wasm"],
  "kind": "raster.effect@1.0",
  "requires": ["temporal@1.0"],
  "uses": ["aux-channels@1.0"],
  "paths": ["graph", "kernel"],
  "operations": { "required": [], "optional": [] },
  "needs": { "memory_max": 536870912 }
}
```

Validate the full descriptor against known schemas before binding, including optional uses.
A name reservation alone fails this check. Binding runs per entry, per app, at install and at every offer generation. It never runs guest code. For each slot of
the app, in this order:

| Step | Check | Fails as |
|---|---|---|
| 1 | Same kind id and major. Slot minor ≥ entry minor | `KindNotOffered`, `KindVersion` |
| 2 | Every `requires` extension offered for this kind and slot at the same major with sufficient minor | `ExtensionMissing(name)` |
| 3 | Every required operation in the slot offer, including document, command and declared service calls | `OperationMissing(op)` |
| 4 | Every required permission family available in this app and build. `network`, `local-service` and `devices` are refused in the core (D67, D69) | `PermissionUnavailable(family)` |
| 5 | Check required paths per candidate. A shader needs a qualified device. Native needs a qualified helper. Check the actual `native` grant separately before use | `ComputePath(path)` |
| 6 | Declared needs (`memory_max`, `span.bytes`, device memory, `vector.segments`) fit the slot's limits and the ceilings of [limits.md](limits.md) | `Limit(name)` |

Require all mandatory layouts and at least one supported colour alternative for a colour port.
Keep [candidates, optional extensions and operation availability](engine.md#24-binding-capability-negotiation) per candidate within each matching slot, or
`NotHosted` with the reasons when none matches. One entry binds to every matching slot: a `raster.effect` binds to PC's
Filter menu, Smart Filters and plugin adjustment layers at once. The Plugins window shows each reason in plain words
("Needs frames from other times, which PhotoCraft's filters do not offer"). Binding is recomputed per call only for
dynamic availability (a device lost, a grant revoked); the result can narrow, never widen. Admit memory at run
time against `memory.pool` or `memory.pool.web`. On refusal the [trusted host report](limits.md#1-rules) shows requested and free bytes.

For models check profile and helper revisions per slot. A static match still requires the [local
dependencies](engine.md#24-binding-capability-negotiation) to be ready before activation.
Asset entries bind as data. No asset supplies an executable variant.

### 1.6 State classes and placement data

| Class | Lives | Owner | Used by |
|---|---|---|---|
| None | No result may depend on residual instance bytes | — | Every Processor by default, Assets |
| Stream | Carried between ordered calls of one placement | Host. Raster effects and generators: up to `feedback.history` (8) previous outputs and declared state buffers, checkpointed by the host and restored on seek. Audio: the instance memory, never checkpointed | `feedback@1` effects, simulations, audio DSP, codecs |
| Cached | Derived data the host may drop and recompute | Host, keyed by exact computation dependencies in an authority-generation partition. Recheck on fill and handoff | Optical flow, analysis, thumbnails, snap sets |
| Session | One entry instance under its exact authority. Settings and store have separate lifetimes | Plugin | Views, providers, commands, hooks, tools |

A package's actor dispatches to separate session instances under D117. Every Job segment has its own
instance. Buffer and message handoffs go through the host.

**Placement data** (D32, D59 to D61). A placement may carry a typed, versioned value of at most `placement.value`
(16 MiB) and named blobs of up to `blob.bytes` (4 GiB) each, written in pages of `blob.page` (1 MiB). Both are saved in
the document with the placement ([persistence.md §2](persistence.md#2-the-placement-record)) and counted against
`data.document` (1 GiB per package per document); the user sees plugin data per document with sizes and Clear. Session
entries of the same package write them in a transaction (`tx.set_placement_data`,
`tx.placement_blob(placement, name)`), with `common::OwnData` in `type Access` (D60). A Processor reads the value with
`cx.data::<T>()` and binds a blob range in its plan with `g.blob(name, range)` as a buffer input; it never writes.
The host stamps data with its source (rendition fingerprint, source range, time map): split shares it, trim, slip and
move keep it valid, a retime keeps it valid when the entry declares source-keyed data, and relink or an upstream
change marks it stale. `cx.data_state()` returns `Fresh`, `Stale(reason)` or `Missing`, and the host badges a stale
placement. This is how a denoise profile, track data, a published sub-graph or a synth program reaches a pure
Processor. Painted masks use a native mask node, not a blob.

**Package store** (D65). Beside settings, a package has one store per scope, `cx.store(Scope::{User, Library,
Project})`, with an evictable `.cache()` up to `store.cache` and a kept `.index()` up to `store.index`. Data derived
from people (signatures, embeddings) lives only there and is declared by the entry (D97).

### 1.7 Performance classes and budgets

Hard limits are the call rows of [limits.md §3](limits.md#3-one-call-by-shape); this table names them and adds the
design targets the conformance suite measures. A slot may lower a default; an entry may declare a lower target it
promises to meet.

| Class | Meaning | Limit (limits.md) | Target |
|---|---|---|---|
| I · interactive | Echo inside one display frame, commit soon | View, Tool: `call.work` 100 ms, `call.elapsed` 500 ms | Local echo by next frame at the tested refresh rate, commit target 100 ms |
| K · per keystroke | Runs while the user types, never blocks typing | Provider per keystroke: `call.work` 20 ms, `call.elapsed` 50 ms (D99, X-108) | Findings for visible text ≤ 300 ms after a commit |
| P · per frame | Inside the viewer's frame budget | Processor preview: `call.work` 100 ms, `call.elapsed` 250 ms | `bench.plan` for warm planning, 2 ms tuning goal per 256 × 256 tile |
| O · offline | Long work with progress and cancel | Processor offline: 5 s / 15 s per call; Job: `job.unit` per unit, `job.cursor`, `job.elapsed` | Progress at least every 500 ms; cancel honoured within 100 ms |
| RT · real-time audio | Device cycle and scheduled blocks | `audio.deadline` measures against the advisory device period. A non-real-time desktop gives no hard deadline. Keep valid late output only for an open destination. Sum elapsed calls per cycle. CPU stops and traps follow [engine §11.6](engine.md#116-live-audio-timing) | Zero callback allocations |
| E · event time | Inside a save, export or change | Hook notify: 50 ms / 250 ms. Hook check: `hook.check.each` (250 ms), all checks of one event share `hook.check.total` (2 s) (D99) | A miss applies the moment's policy |

Outside live audio, three overruns in a row pause the entry (`call.overruns`). A Job that checkpoints has no total time or call cap (D58).

### 1.8 Adding a kind or an extension

Start with the [author's failing example](sdk.md#requesting-a-capability). Identify the first
result the host cannot supply.

| First gap | Smallest change to consider |
|---|---|
| The same inputs, validation, effects and errors already exist | Document the composition or add a typed SDK helper. Keep the [underlying operations](document-api.md#one-operation-per-effect) and charge their full work. |
| An adapter lacks a place to run existing code | Add a slot, projection or qualified implementation. A second inspector location needs no new View kind (D103). |
| An editor must perform a new indivisible action | Add a generated typed app operation for local semantics, or a family operation when hosts share the invariant. Bind it through `Access`. A multi-track extraction has to validate links together. |
| A kind needs another input, phase or result in some slots | Extend that kind under `Ext`. Reuse a compatible extension across kinds. A new data profile within an existing port goes in the port's offered schema. |
| The lifecycle, scheduling or fallback cannot fit any existing kind | Show a reference entry that breaks the closest contract and specify the new kind on an existing shape. A change to the engine, consent, limits or saved format needs its own review. |

**Promotion.** Follow [the proposal stages](tooling.md#11-versioning-and-compatibility-for-authors).
An adapter owns a single-host contract under `app.<app>.*`. Its reviewed schema enters the same
wire registry for validation even in apps that cannot offer it. The app plan lists these names.
Appendix A and §3.2 gate **shared** names. When two hosts demonstrate equivalent semantics,
extract just the common part. Keep local extras separate. A shared name requires both adapters
to pass the same public cases, including denial, loss and recovery. D100 records the initial
`cad.feature` exception. Reserved names cannot bind.

Keep an already released local ID in its original host under the normal deprecation rules.
An identical implementation may serve both IDs through their own checked bindings. Never
translate an old request into a grant for another host, accept two equivalent IDs in one entry,
or rewrite a placement on save. Publish a new descriptor for the shared contract. Existing
placements need an [explicit upgrade](persistence.md#one-upgrade-plan) with a supported
identity mapping. Without one, keep the old pin and preserve it inert if necessary.

### 1.9 What this keeps and changes from the archived kit

| Archived (API 3, `archive/pre-redesign-20261212`) | This chapter |
|---|---|
| `Effect` trait with `spec`, `layout`, `render`, `pass`, `overlay`, `drag`, `migrate`, `button` (`sdk/effect.rs:16-51`) | `Raster` trait whose `plan` builds a `Graph`, plus named kernels ([sdk.md §5.1](sdk.md#51-rastereffect)). `overlay` and `drag` move to the `interact@1` session part; use [host lane mappings and private `Migrate`](sdk.md#45-state-versions-and-migration). A `Button` names a command or Job via `action` |
| `Plugin::new()` builder and `export!` | Kept (D2), one method per kind role with the entry id first (D51). The descriptor comes from `craft-ext build` (D1, D40) |
| `EffectSpec` (id, params, `time_dependent`, `reads`, `shader`, `designer`) | The generated entry descriptor. `reads` becomes `Ext` and `Access`; `time_dependent` becomes `temporal@1`/`feedback@1`; `shader` becomes a plan shader node or `asset.shader`; `designer` becomes a sibling `ui.page` bound to the placement |
| `Layout` and `Plan`/`PlanPass`, 21 `HostKernel`s, pointwise fusion | Kept as the graph path. `PlanImage::SourceAt` becomes `temporal@1`, `Layer` becomes `layers@1`; the kernel library grows ([compute.md §4](compute.md#4-host-kernel-library)) |
| `Pixel = [f32; 4]` premultiplied | Kept as the default layout, `Layout::Rgba32f`; other layouts are declared (D93) |
| `Panel`, `Ui` builder | `View::ui` for four widget surfaces, `ParamEditor::ui` for one value, `Overlay::draw` and `Lane::draw` for marks (§2.8) |
| `Tool` | `tool.pointer` with the `Tool` trait of [ui.md §5.4](ui.md#54-tools-toolpointer1) |
| `command`, `command_on` | `command` with typed args and a typed access set; `command_on` becomes `.when(..)` |
| `Task` | `job` |
| `on(topics)`, `every`, `hook(HookKind)` with `Continue`/`Veto` | `hook.event` (one entry per event), `hook.timer`, `hook.check` with `Allow`/`Warn`/`Block` |
| `Contributes { presets, luts }` | Nineteen `asset.*` kinds |
| `params!` macro, `ParamKind` | `#[derive(Params)]` of [sdk.md §4.1](sdk.md#41-deriveparams) |

## 2. The catalogue

Every kind below has the same fields in the same order: **Purpose** (and the reference things it covers) ·
**Hosts** · **Contract** · **Author** (the registration line and the sdk.md section with the trait) · **Extensions** ·
**State** · **Saved** (persistence class and the fallback row in
[persistence.md §4](persistence.md#4-fallbacks-by-kind)) · **Permissions** · **UI** · **Performance** ·
**Obligations** · **Conformance**. Saved classes: N nothing, B baked into native content, L live placement, OO owned
object with a fallback, D data only. Hosts are app codes with the adapter level at which the slot is offered.

### 2.1 Shared Processor contract

All seventeen Processor kinds share these rules. Each kind section states only its differences.

**Phases.** The ordinary graph path has a plan and an optional kernel phase. Its static description (identity, parameters, ports,
extensions, kernels, shader interfaces) is in `plugin.json`, produced at build time (D1); no call describes an entry
at run time, and dynamic choice lists (layers, channels, fonts) are host-supplied sources named in the `Params`
derive. `plan` is pure: given evaluated parameters, time, requested region, input facts, offered extensions,
placement data and any probe answers, it builds a `Graph` or answers with a probe. `run` exists only for the entry's
own CPU kernels: the host calls a named kernel per tile or block with input and output buffers. No phase makes a host
call (`call.host_calls` is 0). Everything a Processor reads is named in its plan or handed to it as a kind input. Audio declares `layout` at build and has its own lifecycle (§2.5). Value kinds have an implicit plan (§2.4).
Private migration is outside evaluation. Plain `raster.effect@1` uses the registry profile `default@1`.
Materialize this [semantic profile](persistence.md#2-the-placement-record) even when no negotiation is needed.

**Input facts and probes (D8).** `plan` always receives what the host already knows about each input: bounds, pixel
grid, format, time range and rate. When a plan depends on an input's content (an emitter that needs the alpha
bounds, a look that needs the histogram), it answers with a **probe**: reductions from a fixed set (content bounds,
statistics, a histogram, a bounded thumbnail, the result of a small graph of host nodes). The host computes them,
caches them like any result and plans again with the answers. At most `probe.rounds` (2) rounds; a third fails the
placement with `ProbeLimit`, so an entry that needs more over-requests instead. Round sizes are in
[compute.md §3](compute.md#content-probes). Zero occupied pixels is a valid answer. Pending media stops planning.

**Instances (D9).** Pixel, geometry and value Processors use **pooled** instances: the host calls any instance of
the pool, one call per tile, frame or batch, under the [same authority](engine.md#64-compute-instances). A reused instance can retain bytes.
Results must depend only on supplied inputs and declared host-owned state. An audio Processor is one instance **pinned** to its placement, with its signal state in
its own memory (§2.5).

**Calls.** Plan when a render, audio graph or evaluation needs the placement and the plan cache misses. Partition by exact authority generation and use the complete dependencies in compute §10. Recheck admission at fill and delivery.

**Compute paths.** A plan mixes four paths per node ([spine §5](00-spine.md#5-compute-paths-and-their-costs)):

| Path | Plan node | Runs | Note |
|---|---|---|---|
| Graph | Host kernel library nodes; a family may publish its own node library (`cad` modelling nodes for `cad.feature`) | Host CPU and GPU twins, fused and tiled; global operations (blur pyramids, glow, flow) tiled by the host (D62) | [compute.md §4](compute.md#4-host-kernel-library). Inference is `inference.infer(g, &model, inputs)` under `inference@1` |
| Shader | A plan shader node naming `shaders/name.wgsl` | Host-owned wgpu pass, naga-validated. **Core profile: full-screen fragment passes only** (D39). `gpu-compute@1` adds compute passes, storage buffers and `Op::Sort`, `Op::Bin`, `Op::Scan`; `draw@1` adds draws of host-owned vertex, index and instance buffers with a depth attachment | Each shader names an interface (D23, D54, D96): `image` (pixels in a plan), `canvas` (drawing in a view) or `surface` (material shading in a lit viewport), [compute.md §5](compute.md#5-plugin-shaders). A software device must qualify independently. Withhold shader work without a qualified device |
| Kernel | A plan kernel node naming a registered kernel and its reach | Entry's Wasm function per tile, SIMD on, under guarded execution | Measure against `bench.guarded` and the optimization goal `bench.simd` in [compute](compute.md). |
| Native | A plan native node | Same kernel built for the host triple, in the helper over shared memory | Needs the `native` grant |

Preview and export run the same plan on the same path. A path is a project setting, never a silent fallback. The
author surface for all four is [sdk.md §5.1](sdk.md#51-rastereffect) and [§6](sdk.md#6-compute-for-authors).

**Raster buffers.** Exact, for every `raster.*`, `color.transform` on pixels, `paint.brush` and image ports of
`material.node`:

| Property | Rule |
|---|---|
| Layout (D93) | Default `Layout::Rgba32f`, premultiplied alpha, 16 bytes per pixel. An entry may declare other accepted layouts: `Cmyka32f`, `Lab32f`, `Gray32f`, `Spot(n)` planes. The host converts, or refuses with the reason and an offer to convert. Shader targets may be `rgba16f`, `r32f`, `rg32f`, `r32uint` inside a plan |
| Colour | Linear, in the document's working space, tagged on every input. Values above 1 and below 0 are kept. An entry may declare a space and the host converts in and out; data planes (masks, aux) are not colour managed |
| Alpha | Premultiplied at the boundary. A kernel may declare straight alpha; the host divides before and multiplies after |
| Non-finite values | The host replaces NaN and infinity in outputs with 0 and counts them in the Health ledger |
| Coordinates | Integer pixel rectangles at render scale, half-open, with an origin that may be negative. `cx.scale()` is the render scale; `cx.px(length)` converts a `Length` parameter from layer space |
| Output grid (D12) | In a slot the document saves and re-evaluates, the output keeps the pixel grid the host requested. Only commands, exporters and export-only slots change resolution (`extent@1`) |
| Region of definition | Default is the union of input regions (effect) or the layer bounds (generator). It may grow beyond the input bounds only by a declared reach. An infinite region is clipped by the host |
| Region of interest | Per input: derive from the requested output, checked sampling footprint and transforms up to the whole admitted input |
| Declared inputs (D80) | Beside the kind's inputs, an entry may declare `Coverage::Selection` (the active selection, with its epoch in the cache key), `Coverage::Mask`, `input::Source::PreEffect` (the layer before its effects), an `IdMatte` pick parameter, and placement data and blobs (§1.6). Each host advertises the input points it supports; an entry that requires an unsupported one does not bind |
| Extra outputs (D11, D46) | Beside `main`, a plan may name typed outputs through `outputs@1`: `coverage` (`coverage32f`), `ids` (`r32uint` with coverage), `depth` (`r32f` with validity), `motion` (`rg32f` with confidence), at most `outputs.count` (16). Another placement takes one by reference. A mask generator may make `coverage` its only output |
| Tiles | 256 × 256 by default, chosen by the host. Output for a pixel must not depend on tiling. Count all device reads under [the placement step](limits.md#5-device-gpu). Tiling never renews `device.texels` |
| Time | On the tick clock, 705,600,000 per second (D53), plus frame duration and, with `temporal@1`, shutter |
| Quality | `Draft` or `Final`. Draft may lower sample counts; it may not change meaning |
| Seed | `cx.seed()` is a per-placement `u64`; streams derived from it are deterministic per time |
| Determinism | CPU paths are bit-exact for finite outputs for the same digest and inputs. GPU paths are tolerance-bounded per kind |

**Other layouts (D22, D74, D96).** Fixed and versioned like the raster layout:

| Layout | Exact form | Used by |
|---|---|---|
| `path segments` | Contours in a fixed order; each contour is f64 cubic anchors, each anchor with in and out handles and an anchor kind (corner, smooth, symmetric), plus a closed flag. Per path: fill rule, document space, stable path id; the handle carries a topology revision. Quadratic and line input is converted to cubics by the host | `vector.*`, `geometry@1`, `motion.modifier` outlines; shared by VC, FG and EC shape paths |
| `curves64` | Exact f64 geometry: lines, arcs, conics and rational splines; surfaces read as trimmed spline faces, tessellated on request to a tolerance (D74) | `cad.feature` sketch curves, the `cad` family, CAM and translators |
| `colour values with space tag` | An array of colour values, each tagged with its space (RGB in a named working space, CMYK with profile, spot with ink identity and tint, grey) | `color.transform` on paint values, `asset.palette`, element paint with ink names (D93) |
| `mesh` | Positions `f32×3` around an f64 origin, normals, up to 8 UV sets, `u32` indices, typed attributes per vertex, corner or face, optional stable vertex ids | `mesh.effect`, `material.node` mesh sockets, `asset.mesh` |
| `f32 planar audio` | One plane per channel with an explicit channel layout tag | Audio kinds, `io.codec`, `sound@1` |
| `mosaic16` | Sensor mosaic under `raw@1`: CFA pattern, black and white levels, colour matrices (D80) | `raw@1` develop stages, raw `io.codec` decoders |

Volume buffers wait for a fixture (MC097) that shows bounded brick scheduling.

**Values medium.** `motion.modifier`, `expr.function` and `table.function` take and return value arrays (numbers,
vectors, colours, strings, booleans, errors) with no image buffers.

**Session parts.** A Processor entry runs no session code, with one exception: its `interact@1` part, which draws and
handles its on-canvas controls (D42). Its package may add session entries that act on its placements: a `job` that
writes placement data, a `ui.page` bound to the placement (D78), a `ui.inspector` section. They share placement data by
type, never memory.

### 2.2 Raster and colour Processors

#### `raster.effect@1`

- **Purpose.** One image in, one image out, live in a stack. Covers pixel filters, glows, distortions, stylise, grain,
  keyers, mask generators, denoisers, upscalers (in export-only slots), depth of field, temporal effects, retimers,
  smart filters, adjustment layers and RAW develop stages (Sapphire, Universe, Neat Video, Keylight, Twixtor, Nik,
  Topaz, Lenscare).
- **Hosts.** EC layer effects and adjustment layers · FC clip effects and adjustments · PC Filter menu, Smart Filters,
  plugin adjustment layer · LC develop stages at the input, scene and display points, plugin masks, export
  post-processing · VC raster effects · FG, DC and DK object and image effects · AC layer effects · MC and TC filter
  nodes · CC and ST raster previews. All at L1. A develop stage is a slot for this kind and `color.transform`, not a
  kind of its own (D16).
- **Contract.** Input `source` (the stack below this placement) at the placement time, plus any declared inputs
  (§2.1). Output `main`, on the requested pixel grid (D12). With `outputs@1` the plan may add typed extra outputs; a
  mask generator may make `coverage` its only output (D11). Phases `plan` and `run`. Called by the render pipeline on
  demand; pooled instances in the compute context; no callbacks.
- **Compound and history contracts.** Under `nest@1` an editor stages one typed value and the host
  registers its public controls atomically. Retain hidden settings across edits. Resolve fan-out once
  per occurrence. A transition can use the same image children. Under `temporal@1` recompute a finite
  fold from source images. Under `feedback@1` retain the declared state independently of coverage,
  tile order and repaint. See [the distinguishing tests](needs/checks/motion-contract.md#temporal-history).
- **Author.** `.effect("glow", Glow)` with `impl Raster<Inputs = Source>`, [sdk.md §5.1](sdk.md#51-rastereffect).
- **Extensions.** `temporal@1` other times, anchors, layer atlas, shutter · `feedback@1` causal state · `layers@1` other
  layers · `aux-channels@1` depth, motion, normals, ids · `geometry@1` and `scene@1` withheld (§3.2) · `outputs@1` typed extra outputs · `extent@1` new grid in export-only slots · `raw@1` develop
  input · `interact@1` on-canvas session part · `gpu-compute@1` · `draw@1` · `inference@1` · `nest@1` other entries
  as nodes · `sound@1` audio samples as input · `anim@1` keyframed parameters · `telemetry@1`.
- **State.** None; Stream with `feedback@1`; Cached for flow and analysis.
- **Saved.** L. Fallback: matching saved raster or input with a badge; final output rendition or block.
- **Permissions.** Bound inputs need none. `layers@1` and external masks need `media.read`.
  Plan and kernel code have no session calls. The [session handle](sdk.md#518-on-canvas-controls-interact1)
  may use `common::OwnData` for `tx.set_param` on this placement. Keep `common::OwnFrames` on a separate session entry. `native` only for a native path.
- **UI.** Generated inspector with keyframes (`anim@1`), presets, randomise and declared canvas handles. Custom rows
  by `ui.param`; a designer by a sibling `ui.page` bound to the placement.
- **Performance.** P for preview, O for export.
- **Obligations.** Host: supply exactly the requested region and times, convert layouts, cache, apply masks and
  blending of the placement outside the entry, render preview and export from one plan, badge stale placement data.
  Plugin: pure plan, tile invariance, honour reach, no output outside the requested region, the requested grid in a
  saved slot.
- **Conformance.** Tile 64 vs 256 vs whole frame equal · non-zero origin crop equals full render cropped · render
  scale 0.5 within tolerance of downsampled 1.0 · same digest and inputs give bit-exact finite CPU outputs on two qualified machines · plan with
  identical inputs can hit only within the same current authority generation and still needs a fresh handoff · a third probe round fails with `ProbeLimit` · a coverage output
  bound by another placement matches the producer's · a selection input re-plans when the selection epoch changes ·
  an undeclared layout is converted or refused with the reason · missing entry uses the saved rendition.

#### `raster.generator@1`

- **Purpose.** Makes an image from parameters, time and seed with no source: flares, noise, lightning, gradients,
  backdrops, particle renders, 3D renders (Optical Flares, Saber, Element 3D, Particular as a layer).
- **Hosts.** EC new layer · FC generated footage · PC Filter › Render and Generated fill layer · FG generated fill ·
  AC layer · MC and TC image source node. All at L1.
- **Contract.** As `raster.effect` with no source input. The host passes layer size and bounds. Region of definition
  defaults to layer bounds.
- **Author.** `.generator("aurora", Aurora)` with `impl Raster<Inputs = ()>`,
  [sdk.md §5.2](sdk.md#52-rastergenerator-rastertransition-rasterblend).
- **Extensions.** `temporal@1` (shutter), `feedback@1`, `layers@1`, `outputs@1`,
  `interact@1`, `gpu-compute@1`, `draw@1`, `inference@1`, `nest@1`, `sound@1`, `anim@1`.
- **State.** None, or Stream with `feedback@1`.
- **Saved.** L. Fallback: saved raster or a transparent placeholder with bounds; rendition or block.
- **Permissions.** None for bound inputs. `layers@1` needs `media.read`. A 3D renderer's models arrive as `asset.mesh` content or placement blobs written by a sibling
  importer (D83).
- **UI.** Generated; optional designer page.
- **Performance.** P, O.
- **Obligations.** Host: stable layer bounds and seed. Plugin: no read of anything but parameters and declared inputs.
- **Conformance.** Same seed and time give the same pixels · infinite region clipped correctly · changing seed changes
  output · missing entry shows the placeholder with bounds.

#### `raster.transition@1`

- **Purpose.** Mixes an outgoing and an incoming picture by progress: dissolves, wipes, light leaks, glitch
  transitions (S_Dissolve, Universe transitions, Film Impact, slide transitions).
- **Hosts.** EC overlapping layers · FC video cuts and clip edges · FG prototype transitions · DK slide transitions.
  All at L1.
- **Contract.** `Inputs = FromTo`: `from` (outgoing) and `to` (incoming), each at its own clip time, plus `progress`
  and `direction`. **Progress (D98)** is (t − start) ÷ duration: 0 on the first frame of the span and never 1 inside
  it. Test the end separately. Keep chronological ports. Reverse treatment uses the
  [D131 orientation rule](compute.md#time-and-stages) once. The host owns duration, handles and alignment.
  **A missing side (D98)** requires both an empty slot edge and `.empty_sides()`. A slot that
  needs both sides refuses a transition without handles before render.
- **Author.** `.transition("lens-dissolve", LensDissolve)` with `impl Raster<Inputs = FromTo>`,
  [sdk.md §5.2](sdk.md#52-rastergenerator-rastertransition-rasterblend).
- **Extensions.** `temporal@1`, `layers@1`, `outputs@1`, `gpu-compute@1`, `inference@1`, `nest@1`, `anim@1`.
- **State.** None.
- **Saved.** L. Fallback: saved segment or a native hard cut at the edit point; rendition or block.
- **Permissions.** None for the cut. `layers@1` needs `media.read`.
- **UI.** Generated; the host draws duration and alignment in its timeline.
- **Performance.** P, O.
- **Obligations.** Host: progress by the rule above; sides rendered by the host stack; empty sides only where
  declared. Plugin: at progress 0 output equals `from`, and the output evaluated at the end point equals `to`, within
  tolerance.
- **Conformance.** Progress is 0 on the first frame and below 1 on the last frame inside the span · end-point identity
  tested at the end point · asymmetric reverse kernel with chronological ports · a missing side in a slot that does not declare it
  empty is refused before render, never frozen · duration change does not plan with a stale progress.

#### `raster.blend@1`

- **Purpose.** A new blend mode: how a layer combines with its backdrop (custom light modes, film-like screens,
  spectral blends).
- **Hosts.** EC layer mode · FC opacity blend menu · FG layer compositing · AC · MC and TC two-input node with mask ·
  DC object compositing, all at L1 · PC blend menu at L3.
- **Contract.** `Inputs = SrcDst`: `src` (this layer, premultiplied) and `dst` (backdrop). Output is the blended
  colour before the host applies opacity and mask. The graph holds only point nodes and one point shader or point
  kernel.
- **Author.** `.blend("soft-burn", SoftBurn)`, [sdk.md §5.2](sdk.md#52-rastergenerator-rastertransition-rasterblend).
- **Extensions.** `anim@1`.
- **State.** None.
- **Saved.** L. Fallback: saved composition or normal source-over; rendition or block.
- **Permissions.** None.
- **UI.** Appears as a mode name in the host menu; generated parameters if any.
- **Performance.** P.
- **Obligations.** Host: apply opacity, mask and isolation groups itself. Plugin: transparent `src` returns `dst`.
- **Conformance.** Transparent source identity · opacity applied once by host · pointwise rule verified by shifting
  tiles.

#### `color.transform@1`

- **Purpose.** A pointwise colour change with declared spaces: grades, film looks, LUT application, emulsions,
  vision simulation, soft proofs (Magic Bullet Looks colour core, FilmConvert, Dehancer, CineMatch, Stark-class vision
  simulation).
- **Hosts.** EC working-space effect · FC grade insert and LUT selector · PC the three filter slots and Color Lookup ·
  LC profile browser and develop points · VC paint values · FG, DC object colour · AC · MC and TC nodes. All at L1.
- **Contract.** As `raster.effect`, restricted to pointwise nodes. Declares input space and output space and the
  layouts it accepts (D93). The input is pixels (the raster layout) or colour values (`colour values with space tag`),
  as the slot offers; vector and layout apps transform paint values (RGB, CMYK, spot, grey), not pixels (D22). The
  same pointwise plan serves both. A transform marked `lut_safe` may be baked by the host into a 33³ or 65³ LUT for
  delivery and for speed.
- **Author.** `.color_transform("kodak-2383", Look)` with `impl ColorTransform`,
  [sdk.md §5.3](sdk.md#53-colortransform).
- **Extensions.** `anim@1`.
- **State.** None.
- **Saved.** L. Fallback: saved colour result or identity in the input space, labelled; rendition or block.
- **Permissions.** None.
- **UI.** Generated with host colour wheels and curve editors.
- **Performance.** P.
- **Obligations.** Host: convert into the declared input space and out of the output space; refuse LUT export for a
  transform not marked `lut_safe`. Plugin: no neighbourhood reads.
- **Conformance.** Shuffled pixels give shuffled output · a colour value and a pixel of the same colour give the same
  result · LUT bake within ΔE 0.5 of direct · out-of-range values kept · a CMYK value is refused or converted as
  declared.

### 2.3 Vector, mesh, CAD, material and paint Processors

#### `vector.effect@1`

- **Purpose.** A live change to an object's geometry and paint: offset, roughen, halftone, stipple, scatter on path,
  live symmetry, pattern brushes on strokes (Phantasm, Stylism, AG Offset, MirrorMe, Stipplism).
- **Hosts.** VC appearance stack · FG outline stack · DC printable appearance · EC and AC shape contents · MC path
  operation · DK shape effects · CC, SO and ST path operators. All at L1.
- **Contract.** Borrow `Paths` in the `path segments` layout with stroke settings and paint references.
  Write `PathsMut` of at most `vector.segments` (1,000,000 segments; an author declares up to 16,000,000; instanced
  output does not count copies): replaced geometry with the source paint, or **painted pieces**, each with its own
  fill and stroke paint (D22). Repeat a sealed source in draw order under `vector.instances`.
  Preflight expanded work separately. A declared D80 input may supply the bound element's isolated
  pixels before any effect at a named scale (D111). Match the input point independently of `geometry@1`.
  Invalidate on a new raster stamp even for unchanged paths. Keep the seed and paint order on Expand.
- **Author.** `.vector_effect("halftone", Halftone)` with `impl Vector`,
  [sdk.md §5.4](sdk.md#54-vectoreffect-vectorgenerator-mesheffect-cadfeature).
- **Extensions.** `interact@1`, `anim@1`. Extra paths under `geometry@1` remain withheld (§3.2).
- **State.** None.
- **Saved.** L with Expand as Bake. Fallback: materialised geometry or original paths with a badge.
- **Permissions.** None.
- **UI.** Generated; handles through `interact@1`.
- **Performance.** I during edits, P in motion hosts.
- **Obligations.** Host: stable ids through the stack; expand produces exactly the rendered geometry. Plugin: keep
  path direction and ids where it does not create new paths; respect `vector.segments`.
- **Conformance.** Expand equals render · same seed same geometry · segment limit exceeded fails cleanly · painted
  pieces expand to objects with the same paint.

#### `vector.generator@1`

- **Purpose.** Makes paths from parameters: barcodes, QR codes, gears, box templates, hatches, spirographs, charts as
  art (Dynamic Barcodes, Calendar Wizard, box makers, SUPERHATCH as art).
- **Hosts.** As `vector.effect`: VC, FG, DC, DK, EC and AC shape contents, MC path source, CC, SO, ST. All at L1.
- **Contract.** As `vector.effect` with empty paths and no pre-effect grid. May read the frame bounds it fills.
- **Author.** `.vector_generator("qr", Qr)`,
  [sdk.md §5.4](sdk.md#54-vectoreffect-vectorgenerator-mesheffect-cadfeature).
- **Extensions.** `interact@1`, `anim@1`. Withhold `geometry@1` (§3.2).
- **State.** None.
- **Saved.** L, or B when inserted by a command. Fallback: materialised geometry or bounds with a marker.
- **Permissions.** None.
- **UI.** Generated.
- **Performance.** I.
- **Obligations.** As `vector.effect`.
- **Conformance.** Same parameters same paths · bounds respected.

#### `mesh.effect@1`

- **Purpose.** A live operation on a mesh: displace, decimate, remesh, UV unwrap, smooth, print-check repair
  (displacement previews, OD Tools, 3D Printing Essentials as live checks).
- **Hosts.** MC preview mesh · TC mesh stack · SO mesh bodies. All at L1.
- **Contract.** Input `mesh` in the `mesh` layout. Output a mesh of at most `mesh.vertices` (16,000,000 vertices).
  Declare `MeshEffect::TOPOLOGY_CHANGES` and validate correspondence per attribute domain.
  A mesh slot grants no host ray queries (D83).
- **Author.** `.mesh_effect("decimate", Decimate)` with `impl MeshEffect`,
  [sdk.md §5.4](sdk.md#54-vectoreffect-vectorgenerator-mesheffect-cadfeature).
- **Extensions.** `mesh-maps@1`.
- **State.** None.
- **Saved.** L. Fallback: saved mesh or input mesh with a badge.
- **Permissions.** None.
- **UI.** Generated; handles in the 3D view through `view3d@1` tools.
- **Performance.** I to O.
- **Obligations.** Host: attribute layout conversion. Plugin: declare topology changes; keep ids when it does not.
- **Conformance.** Identity parameters return the same mesh · vertex limit enforced · topology flag honoured.

#### `cad.feature@1`

- **Purpose.** A parametric modelling step in a feature tree: gears, standard parts, hole and fastener features,
  pattern and lattice generators, sheet-metal features (FMGears, Helical Gear, multi-helical gears, Toolbox-class
  standard parts). Added by D16; see [apps/solidcraft.md §4](apps/solidcraft.md#4-compute-integration).
- **Hosts.** SO feature tree (L1). [apps/cadcraft.md](apps/cadcraft.md) does not offer it in version 1, so CC does not
  host it (D46 names CC as the planned second host).
- **Contract.** Inputs are **named topology**: faces, edges, vertices, axes, planes and sketch profiles picked by the
  user and saved as persistent names (owning feature id, face or edge name, topology revision), plus the target body.
  The host resolves each name before `plan` and hands over facts (kind of face or edge, frame, extent), never a kernel
  pointer. Parameters are f64 quantities normalised to millimetres and radians, keeping the authored units and
  expressions. `plan` returns a graph of **exact host modelling operations** from the offered `cad` node library
  (sketch, extrude, revolve, sweep, loft, boolean, fillet, chamfer, shell, pattern, split), each with named results. A
  kernel may compute bounded sketch curves (a tooth profile) in `curves64` (D74); it never returns a solid or
  triangles, and the host never promotes a mesh to exact geometry. A probe here is a small graph of measurement nodes
  (distance, area, bounding box, face normal). The host evaluates the plan on a scratch copy, compares failing feature
  ids with the previous rebuild and rejects new or changed failures. **Topology names:** every face, edge and vertex the
  plan creates gets a name derived from the operation and its named inputs, stable across rebuilds while the inputs keep
  their names. When a rebuild changes topology, the host reports the evolution of each name to dependent features:
  **kept**, **split** (one name becomes several, with ordinals in a stable order), **merged** (several become one) or
  **lost**. A dependent reference to a split name is ambiguous, to a lost name missing, to an older revision stale; the
  host shows the three as different failures and never picks the closest face.
- **Author.** `.cad_feature("helical-gear", HelicalGear)` with `impl Feature` and declared `Picks`,
  [sdk.md §5.4](sdk.md#54-vectoreffect-vectorgenerator-mesheffect-cadfeature). There is one `cad.feature` trait,
  the SDK's (D74).
- **Extensions.** None in version 1.
- **State.** None; Cached exact results keyed by input shape, upstream feature ids, parameters, tolerances, kernel
  version, pin and configuration. Tessellation is cached separately by chord and angle error.
- **Saved.** L in the feature tree: the placement owns its parameters and persistent input names. Fallback: the last
  good exact result the host saved, marked stale, with downstream references kept; a rebuild that needs the feature
  stops with a named failure. A display mesh is a display-only fallback.
- **Permissions.** None for the feature. Inserting one is a `command` with `document.edit`; its picks are node
  questions (§2.7).
- **UI.** Generated inspector in the feature properties; picks shown in the viewport; ownership and a stale badge in
  the feature tree through the host.
- **Performance.** I for the edit of one feature on scratch; O for a full rebuild, with progress and cancel.
- **Obligations.** Host: resolve names before `plan`, own topology history, tolerances, body references and the
  kernel; report name evolution to dependants; adopt the rebuild in one undo step only after the scratch result
  validates. Plugin: pure plan; name every result it creates; no exact geometry from triangles.
- **Conformance.** Rebuild twice gives the same names · a split face reports ordinals in a stable order and a
  dependent pick on it fails as ambiguous · a lost edge fails as missing, never resolved to the nearest edge · units
  round-trip (inches in, inches shown) · missing entry keeps the last good result marked stale.

#### `material.node@1`

- **Purpose.** A node in a procedural texture graph: patterns, filters, warps, splatters, tile generators, blends
  (Dete Node Pack, MV nodes, FX-Map class, Shape Splatter, Filter Forge class nodes).
- **Hosts.** MC node editor palette · TC filter and generator stack. Both at L1.
- **Contract.** Named typed input and output sockets at the graph's resolution and precision. The socket list is
  D22's, matched by the SDK (D96): Colour and Grey (raster layout), Vector2 and Vector3 (tagged signed float data,
  never gamma corrected), Value, **Label** (`r32uint` identities, sampled nearest, never through a normalised grey
  socket), **Spline** (`path segments`) and **Mesh** (the `mesh` layout). Each output declares its **dependency set**:
  the inputs and parameters it reads, so the host cooks only what a requested output needs and invalidates per output.
  Validate dependencies against the graph. Require `Repeat` on periodic axes only. Seeded. Same plan model as raster. Sub-graphs are the
  host graph's own instances (`asset.template`), not nested entries. The `surface` shader interface (position,
  normal, tangent basis, coordinates and view in; typed material channels out) belongs to the material and paint
  kinds and falls back to a flat material (D96). Volume sockets wait for the MC097 fixture.
- **Author.** `.material_node("splatter", Splatter)` with `impl MaterialNode` and `#[derive(Ports)]`,
  [sdk.md §5.5](sdk.md#55-materialnode).
- **Extensions.** `mesh-maps@1` (baked maps), `gpu-compute@1`, `anim@1`. Typed extra outputs are core here.
- **State.** None.
- **Saved.** L in the graph. Fallback: saved per-port maps or typed missing-port values.
- **Permissions.** None.
- **UI.** Generated; ports drawn by the host graph.
- **Performance.** P on edit, O on export.
- **Obligations.** Host: resolve ports, keep port ids stable, tile seams. Plugin: seamless at tile wrap.
- **Conformance.** Seam test of [compute.md §8](compute.md#geometry-materials-strokes-and-values): a seam is compared
  against an unclipped repeated evaluation, with the first and last pixel centres one sample apart · same seed same
  maps · missing port propagates as missing · label sockets keep every identity bit · changing an input outside an
  output's dependency set does not recook it · a Vector3 socket round-trips three components.

#### `paint.brush@1`

- **Purpose.** A stroke maker in the host's paint tools: dab programs, bristle and particle engines, smudge and mixer
  engines, clone and projection, ink (Grutbrushes engines, ParticleShop, DynamicSketch, InkFlow, Warp Projection).
- **Hosts.** PC Brush, Pencil, Mixer, Eraser, History Brush · AC frames · TC paint layers. All at L1.
- **Contract.** One kind, two stages (D17); an entry implements either or both. Both run in the compute context. The
  **stroke stage** takes samples and returns samples (stabilisers, rulers, perspective guides). The **dab stage**
  takes samples and returns dabs (centre, size, angle, flow, colour, tip reference); the host stamps, blends and
  composites them with its own tip and blend code into the stroke's target, a `StrokeTarget::{Layer, Mask, Channel,
  Selection}` the host names (D81). A **sample** carries its time offset from press, position, pressure, optional tilt
  (two signed angles in radians), rotation and speed, with availability flags, so a mouse never looks like a pen at
  zero pressure; this shape is the one every chapter uses (D99, X-032). Samples arrive in order, in batches the host
  chooses. **Ordered stroke state:** each stage keeps a typed state value for the stroke, created at press and carried
  from batch to batch in sample order; output must not depend on how the host batches samples. **Fixed-step
  feedback:** dynamics and particles advance at a fixed step, with residual phase carried across batches; with
  `canvas-read@1` each step reads the preceding private draft after a barrier (smudge, wet pickup). With `pick3d@1` a
  3D brush receives the ordered surface hit or miss for each sample. Only an omitted
  stage uses host defaults. An empty emission from a present stage leaves a gap. **Overflow:** state bytes, dabs per batch and active particles are
  bounded; at a bound the stage returns `End` (commit the accepted part of the stroke) or `Cancel` (commit nothing),
  never a silent drop of accepted samples. One stroke is one undo step. Replay uses the frozen hits, target, tip, source, ordered samples
  and seed; replay never runs the stroke stage twice.
- **Author.** `.brush("bristle", Bristle)` with `impl Brush` and explicit `BrushStages`,
  [sdk.md §5.6](sdk.md#56-paintbrush).
- **Extensions.** `canvas-read@1`, `pick3d@1`.
- **State.** Stream within one stroke (the ordered stroke state), discarded at stroke end.
- **Saved.** B (committed paint). Fallback: committed strokes remain; a live stroke uses its saved output.
- **Permissions.** None.
- **UI.** Generated brush options in the host options bar; brush cursor from the tip.
- **Performance.** I at pen rate: ≤ 1 ms per 16 samples, latency under one frame.
- **Obligations.** Host: samples in order, all samples, the fixed step, composite dabs into the named target, undo.
  Plugin: deterministic per stroke; state only in the stroke state.
- **Conformance.** Replay from samples is bit-exact · the same samples in batches of 1, 7 and 64 give the same dabs ·
  a mouse stroke reports pressure and tilt absent · overflow ends or cancels as returned, never drops a sample ·
  cancelled stroke leaves nothing · stroke stays inside bounds · a mask target receives the stroke and the layer does
  not.

### 2.4 Value Processors

#### `motion.modifier@1`

- **Purpose.** Changes property values per unit (glyph, word, line, shape copy, point): text animators, shape
  animators, wigglers, staggered builds (TypeMonkey cores, Motype animators, text animator selectors).
- **Hosts.** EC text animators and shape copies · FC title glyph motion · FG motion tracks · AC · DK build steps. All at
  L1.
- **Contract.** Input: units with index, count, bounds and base values (transform, opacity, colour, plus offered
  properties), time, parameters. Output: per-unit deltas. Values medium. Called every frame. A single-phase
  Processor: the plan is implicit.
- **Author.** `.modifier("cascade", Cascade)` with `impl Modifier`, [sdk.md §5.7](sdk.md#57-motionmodifier).
- **Extensions.** `anim@1`. Withhold glyph and shape outlines under `geometry@1` (§3.2).
- **State.** None.
- **Saved.** L, or B as keys. Fallback: saved property samples or unmodified properties.
- **Permissions.** None.
- **UI.** Generated; range selector handles by the host.
- **Performance.** P: ≤ 1 µs per unit.
- **Obligations.** Host: units in reading order with stable indices. Plugin: pure.
- **Conformance.** Unit count change keeps earlier units stable · deltas are zero at default parameters.

#### `expr.function@1`

- **Purpose.** A named pure function callable from the host's expression or property-function evaluator: easing,
  physics, noise, inverse kinematics, wiggle variants (iExpressions, Ease and Wizz functions, Duik solvers,
  function graphs).
- **Hosts.** EC expression editor · FG Motion expressions · [AC sampled easing only](apps/anicraft.md#sampled-easing) · MC parameter functions · CC and SO parameter
  expressions. All at L1.
- **Contract.** Typed arguments (number, vector 2 and 3, colour, boolean, string, number arrays) to a typed value or
  an error. Time and seed arrive only as explicit arguments. Vectorised calls allowed: the host may pass arrays. An
  expression is an `ExpressionPlan { source, bindings, enabled }` in the host's language (D70); session code reads it
  with `expr.authored()`, `expr.evaluated(time)` and `expr.sample(times)` and edits it through the `motion` family
  ([document-api.md §7.1](document-api.md#71-motion)). An expression that calls a function of a missing package keeps
  its last valid bake for the requested occurrence and time or reports missing, with a diagnostic.
  The sampled ease slot consumes scalar calls at Apply. The native table survives removal. It cannot
  satisfy a request for an expression grammar or for live reevaluation.
- **Author.** `.expr_function("ease-out-back", ease_out_back)`: any plain Rust function whose argument and result types
  implement the value traits, checked at compile time ([sdk.md §5.8](sdk.md#58-exprfunction-and-tablefunction)). A compatible
  implementation can be registered separately for worksheets under another ID.
- **Extensions.** None.
- **State.** None.
- **Saved.** L: the expression text names the function. Fallback: last baked value with a diagnostic, base value
  editable.
- **Permissions.** None.
- **UI.** Listed in the host's function browser with argument help.
- **Performance.** P: thousands of calls per frame; one call ≤ 2 µs.
- **Obligations.** Host: no host state passed implicitly; cycle checks. Plugin: pure.
- **Conformance.** Same arguments same result on both runtimes · arrays equal scalar calls element by element · a
  missing package leaves the baked value and a diagnostic.

#### `table.function@1`

- **Purpose.** A named function in cell and table formulas: finance, statistics, distributions, engineering, lookup
  helpers (Analysis ToolPak class, ModelRisk distributions, Excel Labs functions, PyXLL-class functions).
- **Hosts.** GC cell formulas · DC authoring tables. Both at L1.
- **Contract.** Arguments are scalars, ranges as typed arrays with per-cell errors, or omitted; result is a scalar, an
  array with a validated rectangle (spill), or an error. Flags: `pure` (default), `volatile` (receives the recalc
  instant and seed as explicit inputs). Batch only independent ready calls. Keep omissions
  distinct from empty cells and stamp each result with its own invocation and generation. See
  [apps/gridcraft.md §4](apps/gridcraft.md#4-evaluation-integration). Bulk sheet compute where offered is a `job` on a
  `table.fork` snapshot (D89). DesignCraft offers document rows separately without a workbook fork (D138).
- **Author.** `.table_function("ease-back", ease_out_back)` with table types, [sdk.md §5.8](sdk.md#58-exprfunction-and-tablefunction).
- **Extensions.** `async@1` (`.pending()` requests host scheduling off the calc owner.
  One completion carries the ordinary scalar, rectangle or error. No guest callback).
- **State.** None.
- **Saved.** L: the formula names `package/function`. Fallback: retained typed values marked stale, else a named
  function error.
- **Permissions.** None.
- **UI.** Insert Function and formula bar help, generated from argument metadata.
- **Performance.** Recalculation: ≤ 2 µs per scalar call, arrays proportional.
- **Obligations.** Host: dependency edges from references only; spill arbitration. Plugin: no side effects.
- **Conformance.** Pure cache hit on identical arguments · volatile excluded from persistent cache · late async result
  of a retired generation discarded.

### 2.5 Audio and note Processors

The three audio kinds share one contract: a small core with negotiated extensions, thread-specific contexts, absolute
sample positions and note identities. The trait is one `Audio` with `layout`, `prepare`, `process`, `reset`,
`restate` and `voices` ([sdk.md §5.9](sdk.md#59-audioeffect-audioinstrument-noteeffect), D51). Live-audio rules
have one definition, in [engine.md §10–11](engine.md#10-budgets-and-stopping) (D85); this section cites them.
[apps/soundcraft.md](apps/soundcraft.md) maps the contract onto SoundCraft's mixer.

**Instances (D9).** An audio Processor is one instance **pinned** to its placement, never a pooled instance. Its
signal state (filter memory, delay lines, voices) lives in its own memory and is never checkpointed; what must
survive a save is placement data, written by session parts. A new placement generation swaps in only at a block
boundary.

**Contexts.** `layout` is a declaration read at build time. `prepare` runs on the graph-building thread, never the
audio thread, and may allocate; it reports latency and tail (`Tail`). `process` runs in a pre-grown instance on the live thread or a separate guarded offline worker: no allocation, no lock, no host
call. The host sets flush-to-zero where the engine can; engines agree within `audio.agreement` (−120 dBFS) and the
same engine is bit-identical. Parameter and placement-data changes arrive as events or resources at block boundaries.

**Budget (D109).** Treat `audio.deadline` as advisory. Keep valid late blocks for open slots and flag overloads on the peak and p99 meter.
Use aligned dry signal or silence only when output is absent. A missing helper slot affects that slot. A trap
or CPU-time stop bypasses the placement and counts toward `audio.traps`. Follow [engine §11.6](engine.md)
for the exact timing and recovery rules. Offline renders use the offline budget. A metered browser worklet
requires separate proof of the stop contract before offering live processing. A native audio processor is a
node with exactly one block of added latency, reported in the placement's latency. A native helper is a 64-bit
process with declared memory (`helper.memory`) and worker threads (`helper.threads`), admitted like any other (D86).

**DSP library.** An audio processor cannot call host services, so its maths comes from `craft::dsp`, linked into its
module: fast `tanh`, `exp`, `sin`, `log` and `pow`, a split FFT, a non-uniform partitioned convolver, resampling and an oversampler (D85).

**Ports (D10, D85).** A port is typed: **audio** buses (`f32 planar audio` with a channel layout), **note** ports
and **control** ports. `AudioLayout::note_input()` adds a note input to an effect (a note-triggered gate);
`AudioLayout::side_input()` adds an analysis input to a note effect. A control output written during block N reaches
its consumers from the start of block N + 1 in every host, so render order never changes the result. Hosts route
control outputs only with `control-out@1`.

**Events (D120).** Use [format 17](engine.md#81-layouts) and [SDK §5.9](sdk.md#59-audioeffect-audioinstrument-noteeffect)
for all twelve events. Consume `NoteEnd` only at the host. Preserve note identity, raw message
ownership, exact ramp phase and each direction's capacity through splits. `Transport` carries position,
play state, signature and tempo where available. A jump establishes a new position at the span start.
Latency and tail change only through a new `prepare`. True bypass belongs to the host.

**Large content (D121).** A sampler binds [ordered regions](persistence.md#bank-index-version-1)
before arm. [Engine §6.6](engine.md#66-stream-pages-streaming1) reserves pinned attacks, read-ahead,
staging and protected fades. Use sequential playback for continuous voices. Random pages use separate
readiness under the same budgets. A failed binding cannot replace a playing program.

#### `audio.effect@1`

- **Purpose.** Changes sound on a track, bus or clip: EQ, dynamics, delay, reverb, saturation, pitch, restoration in
  real time, meters and analysers, clip editors (FabFilter Pro-Q class, EchoBoy, Saturn, AutoTune, SPAN, Loudness
  meters, Melodyne).
- **Hosts.** SC track, aux, bus and master inserts, clip effects, offline selection process, analyser inserts · LP
  mixer inserts and analysers · FC clip, track and submix inserts · EC layer audio · AC soundtrack. All at L1.
- **Contract.** Main input and output audio bus with matching layout (mono to 7.1.4 in core). Events in. It may add a
  note input and, with `control-out@1`, control outputs. One pinned instance per placement. Offline renders call the
  same `process` after `cx.mode()` reported `RenderMode::Offline` at prepare. **A clip editor is an effect with `clip@1`** (D86): it is placed on a clip,
  uses [indexed analysis](sdk.md#bound-audio-clip) for random lookup, keeps edits across splits, moves and copies, and
  its UI is a `ui.lane` or `ui.page` in the `clip-editor` slot.
- **Author.** `.audio_effect("eq", ParamEq::default)`, [sdk.md §5.9](sdk.md#59-audioeffect-audioinstrument-noteeffect).
- **Extensions.** `sidechain@1` · `multi-out@1` · `spatial@1` · `clip@1` · `telemetry@1` · `control-out@1` ·
  `modulation@1` · `anim@1`.
- **State.** Stream in the instance (filter memory, delay lines). Placement data for large programs and clip edits.
- **Saved.** L. Fallback: matching frozen audio or silence on affected buses; rendition or block.
- **Permissions.** None for the processor. A sibling analysis `job` uses `common::OwnFrames` and `common::OwnData`
  (D60).
- **UI.** Generated with automation, gestures and controller learn; custom editor by `ui.panel` or `ui.inspector`
  with host `Spectrum`, `Meter` and `Plot` widgets.
- **Performance.** RT.
- **Obligations.** Host: call `prepare` again on rate, maximum block or layout change; compensate latency; render the tail;
  pass events in order. Plugin: no allocation in `process`; report latency truthfully; silence in, silence out when
  declared.
- **Conformance.** Null test at default parameters for declared-transparent effects · latency report matches measured
  impulse delay · zero allocations over 100,000 blocks · sample-accurate parameter step lands on the right sample ·
  block sizes 1, 17, 128 and 4,096 give the same output · a control output written in block N is read at N + 1 for
  both render orders · a late block stays audible and a trap bypasses the placement · a clip edit
  follows a split into both halves.

#### `audio.instrument@1`

- **Purpose.** Turns notes into sound: synths, samplers, drum machines, physical models (Serum, Kontakt, Omnisphere,
  Diva, Superior Drummer).
- **Hosts.** SC instrument tracks · LP channel rack. Both at L1.
- **Contract.** As `audio.effect` with a note input port and no main audio input. Polyphony is the entry's
  (`voices`). Several outputs with `multi-out@1`. Internal sequencers follow `Transport`. Show any added monitoring latency, including native transport, in the Plugins window.
- **Author.** `.instrument("wavetable", Wavetable::default)`,
  [sdk.md §5.9](sdk.md#59-audioeffect-audioinstrument-noteeffect).
- **Extensions.** `note-expression@1` · `multi-out@1` · `sidechain@1` · `streaming@1` · `modulation@1` ·
  `control-out@1` · `telemetry@1` · `anim@1`.
- **State.** Stream in the instance; the program (wavetables, sample maps, modulation matrix) is placement data and
  blobs, edited by session parts and delivered as resources.
- **Saved.** L. Fallback: frozen audio or silence; notes kept.
- **Permissions.** None for synthesis. `files` for a content root outside the package, which the user may save as a
  location (D64).
- **UI.** Custom editor as `ui.panel` or `ui.page` in the `instrument-window` slot (D35); host keyboard, drop targets
  and preset browser over `asset.bank`.
- **Performance.** RT.
- **Obligations.** Host: note ids unique among sounding notes; choke and all-notes-off honoured. Plugin: release
  only the note id released.
- **Conformance.** Two equal keys, release one, only its voice stops · all-notes-off silences within the tail ·
  program swap at a block boundary has no click beyond declared crossfade · a pending stream page fades the voice
  and never blocks `process`.

#### `note.effect@1`

- **Purpose.** Changes or makes events: arpeggiators, chord tools, scale quantisers, humanisers, step generators,
  scripted MIDI processors, LFOs and envelope followers as modulation sources (Scripter, BlueARP, Cthulhu, LFOTool,
  Formula Controller).
- **Hosts.** SC note-effect chain before the instrument · LP channel note chain. Both at L1.
- **Contract.** Note ports in and out, with exact sample offsets, tempo and bar position. No audio buses except an
  analysis input from `AudioLayout::side_input()`. With `control-out@1` it has control outputs: named control streams
  the host offers as modulation sources, applied from the start of the next block (D10).
- **Author.** `.note_effect("arp", Arp::default)`, [sdk.md §5.9](sdk.md#59-audioeffect-audioinstrument-noteeffect).
- **Extensions.** `note-expression@1`, `control-out@1`, `sidechain@1`, `anim@1`. Neither audio host admits user scripts.
- **State.** Stream.
- **Saved.** L. Fallback: input notes pass with a notice and a clean note reset.
- **Permissions.** None.
- **UI.** Generated; step and curve editors from the host.
- **Performance.** RT.
- **Obligations.** Host: route output events to the next unit in the same block. Plugin: every note-on it emits gets a
  matching note-off or choke.
- **Conformance.** Stop transport mid-note produces note-offs · output events sorted by offset · no orphaned notes
  after reset.

### 2.6 Providers

Providers run where the host asks. Text and document providers follow the Language Server Protocol's split: the host
owns the editor, the document and the marks; the provider answers typed requests bound to a revision. Mapping:
LSP `didChange` is the host's change notice; pull diagnostics is `check`; code actions are fixes on the finding;
`codeAction/resolve` is `resolve`. Positions are UTF-8 byte offsets inside one paragraph, joined to a host anchor;
the host converts to its native coordinates. **Lanes (D99, X-017):** user-started import and export, connector
pulls and long audits run in the Job lane with the Job budgets; probes, thumbnails and per-request answers run in the
Provider lane with the Provider budgets. Every provider trait is in [sdk.md §5.11](sdk.md#511-providers).

#### `text.checker@1`

- **Purpose.** Finds problems in prose and offers fixes: spelling, grammar, style, terminology, house rules, legal
  citation form, caption rules, code spelling (Grammarly, LanguageTool, ProWritingAid, BriefCatch, Antidote).
- **Hosts.** WC inline proofing and Review · MA compose · DK · NC · DC Story Review · FG copy review · GC text cells ·
  PD · CA · VC text · CC and SO annotations · EC text layers · FC captions and transcripts · AC. All at L2.
- **Contract.** After a visible committed edit or admitted selection change send only admitted paragraph slices, visible first, with scoped text, language
  runs, style roles (heading, quote, code, caption), computed labels (list numbers) and revision. The checker returns
  findings: rule id, severity (Error, Warning, Information, Hint, as LSP), message, byte range, related ranges, and up
  to `fix.alternatives` (8) fixes, each a list of text edits. A fix is a staged transaction the user reviews and the
  app applies; the entry never commits it (D30). Fixes may be lazy: the host calls `resolve` when the user opens the
  finding under the [original live scope](adapter.md#510-per-keystroke-providers). A newer revision cancels an older request. An offered [mixed-style rewrite](document-api.md#preserving-mixed-formatting)
  retains explicit slices. A suggestion cannot decide native tracked changes. Reads beyond the paragraph only with `workspace@1` or a
  whole-document scope.
- **Author.** `.text_checker("house-style", HouseStyle::load)` with `impl TextChecker`,
  [sdk.md §5.11](sdk.md#511-providers).
- **Extensions.** `workspace@1` (whole document and several documents) · `inference@1` (local model through the host
  service).
- **State.** Session (rule engine, caches); user word lists in private settings or the package store.
- **Saved.** N. Fallback: text passes; proofing shows the checker unavailable.
- **Permissions.** `document.read` (selection or whole document, text fields) and `document.propose`.
- **UI.** Host underlines, hover card, context menu, findings list, status count. Optional `ui.panel` for settings.
- **Performance.** K.
- **Obligations.** Host: drop stale findings on a new revision; apply an accepted fix as one transaction after
  rechecking the evidence. Plugin: ranges inside the paragraph; no fix outside the anchor.
- **Conformance.** Surrogate pair, decomposed accent and right-to-left run map back exactly · edit during a check
  discards the stale reply · accepted fix after a concurrent edit returns `StaleRevision` · 10,000-paragraph document
  checked visible-first within budget.

#### `text.completion@1`

- **Purpose.** Offers new text: rewrite in a tone, shorten, translate, summarise, continue at the caret, code
  completion (Writefull, DeepL, Copilot-class assistants, rust-analyzer completion).
- **Hosts.** WC caret and Rewrite Selection · MA · DK · NC · DC Story Editor · FG · GC text cells · CA · EC text
  layers · FC titles and captions · AC. All at L2.
- **Contract.** Request `Rewrite { selection, context, intent }` in core and `Inline { caret, before, after }` with `inline@1`.
  Return one final list of up to `fix.alternatives` (8) anchored proposals for diff or ghost display.
  There is no partial stream. Preserve language tags unless a separate language change is offered and reviewed. Provider lane, or the Job lane for long requests.
- **Author.** `.text_completion("rewrite", Rewriter::default)` with `impl TextCompletion`,
  [sdk.md §5.11](sdk.md#511-providers).
- **Extensions.** `inline@1` · `workspace@1` · `inference@1`.
- **State.** Session.
- **Saved.** N; accepted text is native. Fallback: no new suggestions.
- **Permissions.** `document.read` (selection) and `document.propose`.
- **UI.** Host diff card, ghost text, accept and reject.
- **Performance.** O for explicit long requests. K for `inline@1` within the keystroke budget.
- **Obligations.** Host: drop a proposal whose caret or selection moved. Plugin: proposals only inside the request.
- **Conformance.** Caret moved before reply drops it · cancel before acceptance leaves no text.

#### `doc.checker@1`

- **Purpose.** Checks a document's structure and objects and offers fixes: preflight, accessibility, design lint,
  formula audit, broken links, naming rules, loudness compliance (PitStop, axe for Designers, PAC, Spreadsheet
  Detective, Design Lint, FlightCheck).
- **Hosts.** Every app except PC, SC and LP, at L2: EC project and queue preflight, FC delivery report, LC Problems
  filter and pre-export check, DC preflight, FG inspect, GC audit, MC and TC graph findings, WC accessibility and
  inspection, PD preflight and accessibility, and the others' audit panels.
- **Contract.** `check(scope)` where scope is `Whole`, `Changed { since }` (with `live@1`) or `Moment { profile }`
  (from `hook.check`). Reads through declared document projections, including the `page` family's print facts,
  structure tree and marks (D90); contrast and other pixel facts are host statistics (`cx.stats`), never pixels.
  Returns findings on node anchors, at most `fix.findings` (128) per page, each with fixes
  ([document-api.md §6](document-api.md#6-propose-a-fix)). A fix is a **staged transaction** of node, family or
  app-command edits, structural edits included (a tag-tree repair, a re-parented layer), of at most `fix.edits` (32
  steps, a list edit counting one) per alternative; the user reviews it and the app applies it as one undo step. Apply
  All is the host's reviewed union of alternatives (D57). The entry never commits a fix and needs no edit grant (D30).
- **Author.** `.doc_checker("a11y", Accessibility::default)` with `impl DocChecker`, typically
  `type Access = (common::Structure,)`, [sdk.md §5.11](sdk.md#511-providers).
- **Extensions.** `live@1` · `workspace@1` (several documents, compare) · `inference@1` on admitted projections.
- **State.** Session; Cached projection digests.
- **Saved.** N, or a report file. Fallback: native checks stay; plugin checks show unavailable; Block only when a
  delivery policy requires the result.
- **Permissions.** `document.read` and `document.propose`. Require `media::Stats` under `media.read`
  for picture statistics. The checker cannot read pixels.
- **UI.** Host findings list (shared with native checks), overlays on anchors, status count.
- **Performance.** K with `live@1`, O for full audits.
- **Obligations.** Host: one findings list per document, stale removal, fix review. Plugin: anchors only from the
  admitted projection.
- **Conformance.** Changed evidence returns `StaleRevision` · unmappable target returns `StaleAnchor` · Apply All commits once or not at all · a structural
  fix applies as one undo step and undoes whole · findings stable across two identical runs.

#### `geometry.snap@1`

- **Purpose.** Adds snap targets including custom object snaps, smart guides, point-cloud snaps, dimension
  anchors, isometric grids (CAD object snaps, Nifty Dogbone picks, VectorScribe smart points, CloudWorx snaps).
- **Hosts.** CC, SO, ST, VC, FG, DC, DK, AC, EC composition guides, FC monitor guides. All at L2.
- **Contract.** The host asks for candidates per view region and document revision, never per pointer move (D99,
  X-107). `candidates(query)` returns up to `snap.items` (4,096) points with position,
  label and referenced nodes. The host caches points, ranks hits and rechecks references on
  acceptance. Guest pick filters, priorities and continuous curve targets remain unsupported.
- **Author.** `.snap("iso-grid", IsoGrid::default)` with `impl Snap`, [sdk.md §5.11](sdk.md#511-providers).
- **Extensions.** `view3d@1` (3D candidates).
- **State.** Session; Cached sets per revision and region.
- **Saved.** N. Fallback: native snapping.
- **Permissions.** `document.read` (visible geometry in the queried region).
- **UI.** Host markers, tooltips and toggles in the snap menu.
- **Performance.** I: a query ≤ 8 ms; zero calls per pointer sample.
- **Obligations.** Host: requery on revision or view change only. Plugin: bounded set.
- **Conformance.** Pointer motion over a cached region makes no calls · revision change invalidates · a reply over
  `snap.items` is refused.

#### `cite.source@1`

- **Purpose.** Supplies local source records for citations and bibliographies (Zotero, EndNote, Citavi, Paperpile,
  Pandoc citeproc).
- **Hosts.** WC References · DC references and index · DK · NC. All at L2.
- **Contract.** `Library<Cite>::search` pages item identities. `fetch(item: &ItemId)` returns
  one typed record with provenance for that library snapshot. L2 lookup alone promises no
  insertion. Where supported, the host owns occurrence order, per-citation locators, style,
  locale, formatting and reviewed refresh of clusters and bibliography. A separate L3 field
  needs its own placement and fallback contract. Never infer it from library access.
- **Author.** `.cite_source("zotero-file", ZoteroFile::default)` with `impl Library<Cite>`,
  [sdk.md §5.11](sdk.md#511-providers).
- **Extensions.** None.
- **State.** Session (open library index); a kept index in the package store.
- **Saved.** N for the lookup. Keep accepted records and rendered text with the host document.
- **Permissions.** `files` (the picked library file or folder, read by range). `network` is refused in the core (D67).
- **UI.** Host citation search dialog; optional `ui.panel`.
- **Performance.** I to insert, O to refresh.
- **Obligations.** Keep item identities stable. Refresh once under host review, preserving distinct locators.
- **Conformance.** Refresh twice gives the same text · missing provider keeps saved text.

#### `asset.source@1`

- **Purpose.** A searchable shelf of local things to drop in: stock media, icons, materials, blocks, loops, sample
  packs, fonts metadata (Iconify, Brandfetch-class local packs, Substance assets, Loopcloud-class local libraries, CAD
  block libraries).
- **Hosts.** Every app with an asset browser, at L2 (D95): all except PC and PD. VC, LC, SC and LP offer it although
  their plans gave network as the reason not to; a local source needs no network.
- **Contract.** `search(query)` returns a page of items with name, tags, type and size. The host derives
  thumbnails from admitted content or uses a placeholder. `fetch(item)` returns a typed drop (image, audio, path set, mesh, material graph, template, text). The host
  imports the drop through its native import path. Sources are the package's own content, a picked folder read as a
  content root (`FolderRef::list(page)`), or a saved location (D64).
- **Author.** `.asset_source("icons", IconShelf::default)` with `impl Library<Asset>`,
  [sdk.md §5.11](sdk.md#511-providers).
- **Extensions.** None.
- **State.** Session; Cached thumbnails; a kept index in the package store.
- **Saved.** N; dropped content is native (B). Fallback: imported assets stay.
- **Permissions.** None for bundled content; `files` for a picked folder. `network` is refused in the core (D67).
- **UI.** Host browser panel with virtual grid, search and drag.
- **Performance.** I: a page ≤ 50 ms; thumbnails off the UI thread.
- **Obligations.** Host: paging, drag and drop, import. Plugin: stable item ids.
- **Conformance.** 100,000-item library pages without loading all · drop type matches the declared type.

#### `data.connector@1`

- **Purpose.** Brings outside data in as a refreshable table: file and folder queries, CSV, JSON, XML, local
  databases in files, catalogues, GIS attributes (Power Query, EasyCatalog sources, Spreadsheet Server,
  XL-Connector).
- **Hosts.** GC Get Data · WC mail merge · DC data merge · DK · NC · FG variables · EC template rows · FC transcript
  logs and template data · VC · AC · PD · CC, SO and ST data links · MA · CA. All at L2.
- **Contract.** A `Connector { schema, pull }` (D99, X-018): a `Source` parameter struct (including a recorded step
  list as a repeating group); `schema(cx, source)` returns typed columns. `pull(cx, source, request, rows)` fills a `RowSink`
  with keyed rows from one source revision. Honor cancel between pages. Reject duplicate keys across
  pages before exposing the completed snapshot. Run in the Job lane. The host binds the
  snapshot to a native table or to linked text ranges (`DataLink`, `TextRange`, D88) and keeps it as the offline value.
  Refresh is the user's Refresh, or unattended only through a saved location (D64).
- **Author.** `.connector("folder-csv", FolderCsv::default)` with `impl Connector`,
  [sdk.md §5.11](sdk.md#511-providers).
- **Extensions.** None.
- **State.** Session.
- **Saved.** L: query plus snapshot. Fallback: committed rows marked offline; Warn on use, Block a fresh-data request.
- **Permissions.** `files`. `network` is refused in the core (D67); credentials are always host-held when it opens.
- **UI.** Host step editor with preview grid built from `ui.page`.
- **Performance.** O.
- **Obligations.** Host: atomic range update, row keys kept for compare and update. Plugin: deterministic pull for
  the same source revision.
- **Conformance.** Cancel mid-pull leaves the old snapshot · schema change reported before writing · a linked text
  range refreshes in one undo step.

#### `io.importer@1`

- **Purpose.** Reads a foreign file into native objects or media: project formats, vector formats, mesh formats,
  notebooks, caption files, tracking data (BRAW Studio as a project import, Mesh Importer, MIF, SynthEyes import,
  Obsidian importer).
- **Hosts.** All 22 apps at L2: open, place, import.
- **Contract.** There is no `sniff` call (D99, X-015): the host chooses an importer from the manifest's formats and
  magic bytes, or from the user's explicit choice, without running the entry. `import` reads the picked file by range
  (`FileRef::read(range)`, `file.read` per read, no copy; a moved file fails `FileError::Changed`) and builds a staged
  draft through family operations, or declares a media source served by an `io.codec` entry of the same package and
  reports its stream identities and timestamps (D72). Large pixels go through `cx.raster_writer` as a `RasterSource`
  (D77). In SolidCraft only, `cad::ImportBody` stages a [checked boundary](document-api.md#711-cad)
  through the same draft. A failed face invalidates the body. Never pass kernel state to the importer.
  Return a report of what could not be kept. Job lane.
- **Author.** `.importer("obj", ObjImporter::default).formats(..)` with `impl Importer`,
  [sdk.md §5.11](sdk.md#511-providers).
- **Extensions.** `batch@1`.
- **State.** None between imports.
- **Saved.** B. Fallback: imported content stays native.
- **Permissions.** The picked file and construction in the confirmed import draft are kind inputs.
  Additional linked files each need authorized `files` access. No ambient document edit.
- **UI.** `ui.page` in the import page slot for options.
- **Performance.** O; memory bounded by `memory.declared`.
- **Obligations.** Host: one undo step for the import; preview of the report. Plugin: read only admitted sources.
- **Conformance.** Truncated file fails with a report, no partial commit · fuzzed input never traps the app · a file
  changed during import fails `FileError::Changed`.

#### `io.exporter@1`

- **Purpose.** Writes the work in another format or to a delivery target: image sequences, animated formats, web
  animation, mesh and texture sets, caption files, render-queue output modules, publish folders (GifGun, ProEXR
  export, Bodymovin, SurF, Collection Publisher to a folder), and planners whose output the host writes: imposition,
  CAM posts, planar nesting.
- **Hosts.** Every app except LP, at L2: export, save a copy, render queue, publish.
- **Contract.** **Inputs** (D21, D72), as the slot defines: a document projection, rendered frames, rendered samples,
  **`Streams`** (picture and sound together, in presentation order), a **resolved page display list** (with plot
  display lists of elements), a **reviewed-operation list** (CAM operations the user approved, with setup and stock),
  a **`cad::Toolpath`** from a CAM entry, a **scene snapshot**, or, with `chain@1`, another exporter's staged output.
  **Outputs:** bytes to a host-streamed staged writer with no per-file cap (`output.file`); a **`MuxPlan`** of encoded
  packets for the host container writer; or a **`FamilyPlan`** (D75) the host's own writer executes:
  `FamilyPlan::Imposition(page::Imposition)` for the PDF writer, `FamilyPlan::Toolpath(cad::Toolpath)` (a
  post-processor is an exporter that takes a toolpath and writes the machine's text: the plugin is the post), or
  `FamilyPlan::Placement(vector::Placement)` with explicit unplaced quantities for the cut writer. The host previews a
  plan (`PreviewSource::Plan`) and validates it before its writer runs. An exporter may write web files as data; the
  host runs none of them (D98). **Publication (D76, D161, D169).** Use one
  [qualified publication](permissions.md#output) on the destination volume. Default to
  `Publish::AllOrNone`. Recover only attributable, unchanged objects under guarded mutation.
  Leave uncertain outcomes blocked for reconciliation. `Publish::PerItem` gives a per-item outcome
  instead, for long batches. The result is a [broker receipt](sdk.md#file-outcomes) per file, readable
  by the publishing entry under the [receipt policy](permissions.md#who-can-observe-a-result). The review states file count and estimated bytes (`output.review`); the host keeps
  `disk.reserve` free. The entry never holds the destination. Job lane.
- **Author.** `.exporter("lottie", Lottie::default)` with `impl Exporter`, [sdk.md §5.11](sdk.md#511-providers).
- **Extensions.** `batch@1` (many items, one processing result per item) · `chain@1` (filter another exporter's output).
- **State.** None.
- **Saved.** N; settings as `asset.preset`. Fallback: Block the selected exporter; keep its settings.
- **Permissions.** None: the destination is the user's pick in the host export dialog, or a saved location (D64).
  `document.read` when it reads beyond the slot's projection.
- **UI.** `ui.page` in the export page slot; "show in folder" is the host's button on a receipt.
- **Performance.** O.
- **Obligations.** The host validates and executes a family plan with its own writer. Cancel discards
  pending stages and preserves completed items. The plugin writes only to the staged writer or plan.
- **Conformance.** Cancel during staging publishes nothing · an external replacement survives failed recovery
  · a `PerItem` exporter reports each item · report lists every dropped feature · an invalid family plan is refused
  before the writer runs · unplaced quantities in a placement plan are reported, never dropped.

#### `io.codec@1`

- **Purpose.** Encodes or decodes media streams inside the host pipeline: camera formats, camera raw, EXR variants,
  texture compression, audio formats, image formats (MediaReactor, Exr-IO, BRAW, NVIDIA Texture Tools class encoders).
- **Hosts.** EC, FC, PC, VC, FG, AC, LC, MC, TC, DC, DK, CC, SO, ST. All at L2. SC waits for a playback-grade codec
  contract in its plan.
- **Contract.** Two parts (D99, X-016). **Session setup** runs in the Provider context: `open` returns stream info
  (size, rate, duration, colour tags, planes, and the channel layout by name), and seek planning maps a time to the
  nearest decodable point at or before it. **Buffer work** is pure, with no host call: packets in and frames or samples
  out travel through fixed-size rings the host owns, and a full or empty ring makes the codec return, never allocate
  (D21). The decoder returns frames in presentation order with both timestamps, so the codec, not the host, undoes
  timestamp reordering. The encoder takes
  presentation order and may emit packets in decode order with both timestamps. A camera raw decoder outputs the
  `mosaic16` layout with checked sensor metadata (D80). Only the decoder receives the authorized
  byte source. Bind setup to direction, source generation, options, timestamps and stream layout.
  On end of input call `flush` with `Drain::Decoded` for frames or `Drain::Encoded` for packets.
  On `OutputFull` consume the available output and resume without resending input. Require
  observable progress with nonempty capacity. Refuse `NeedInput` at end, a direction mismatch,
  a missing required plane, bad lengths or timestamps and repeated output after `Drained`.
  Publish only a completely drained stream. A seek retires prior ring contents, resets stream
  state and decodes forward from the chosen point. Never deliver held pre-seek frames.
  A changed source, failed decode, cancellation or stale generation invalidates the stage and
  outstanding buffers. A thumbnail proves nothing about full decode.
- **Author.** `.codec("braw", Braw)` with `impl Codec`, [sdk.md §5.11](sdk.md#511-providers).
- **Extensions.** None; native code goes through the `native` path.
- **State.** Stream per open stream.
- **Saved.** N. Fallback: valid saved rendition or unavailable source; Block a missing encoder.
- **Permissions.** None; `native` for vendor SDKs.
- **UI.** Generated encoder options.
- **Performance.** P for playback decode (one 4K frame within the frame budget), O for encode.
- **Obligations.** Host: byte-range reads off the render thread. Plugin: deterministic output for the same input.
- **Conformance.** Seek to any frame equals sequential decode · a stream with reordered frames decodes in
  presentation order · flush returns every held frame · channel layout round-trips by name · a full output ring
  returns `OutputFull` with no allocation · fuzzed streams never trap the app.

#### `io.preview@1`

- **Purpose.** Thumbnails and quick previews for files and project items the app cannot read natively, and proofs of
  staged output.
- **Hosts.** EC, FC, PC, VC, FG, AC, LC, MC, TC, DC, DK, CC, SO, ST. All at L2. ST uses it for its virtual sheet and
  fold proofs.
- **Contract.** `preview(cx, setup, src, size, out)` fills an image no larger than `size`. The source is a file's byte source or a
  host-staged item (an export or a sheet staged for review), so a proof viewer is the same contract (D99, X-053).
  Session setup and pure buffer work, as `io.codec`. Provider lane.
- **Author.** `.preview("blend-thumbs", BlendThumbs)` with `impl FilePreview`,
  [sdk.md §5.11](sdk.md#511-providers).
- **Extensions.** None.
- **State.** None; Cached by the host.
- **Saved.** N. Fallback: native thumbnail or placeholder.
- **Permissions.** None.
- **UI.** None.
- **Performance.** ≤ 50 ms per thumbnail.
- **Obligations.** Host: cache by content digest. Plugin: bounded memory.
- **Conformance.** Size respected · fuzzed input never traps · a staged proof matches the staged output.

#### `ui.decorations@1`

- **Purpose.** Badges and marks on items in host lists, answered as data the host draws: sync and review state on
  layers and clips, validation badges on cells and sheets, standards badges on CAD layers, stale-feature warnings in a
  feature tree, node diagnostics, issue badges in bookmarks, message and page row status, grid badges in a photo
  library (D33). It is a Provider, not a view, because thousands of rows must be answered as data, never mounted.
- **Hosts.** EC, FC, FG, AC, LC, MC, TC, WC, GC, PD, CC, SO, MA, NC, CA. All at L2.
- **Contract.** The host asks with a batch of visible item ids of one item type (layer, clip, track, cell, row, node,
  page, message) and the document revision; the provider answers per item up to `decorations.item` (4) decorations,
  each an icon (host icon set or a package icon), a tone token, a tooltip and an optional count. The host draws at
  most two per item with an overflow mark, caches answers per item and revision, and asks again only for items that
  changed or newly scroll into view. Clicking a decoration may run a command of the same package with the item as its
  target (manifest data). Items outside the entry's `document.read` scope are never in a batch.
- **Author.** `.decorations("sync-state", SyncBadges::default).targets(..)` with `impl Decorations`,
  [sdk.md §5.11](sdk.md#511-providers).
- **Extensions.** None.
- **State.** Session; Cached answers per item and revision, kept by the host.
- **Saved.** N. Fallback: native badges stay; plugin decorations are absent.
- **Permissions.** `document.read`, scoped to the listed item types.
- **UI.** Host-drawn badges in the item-badge slot, tooltip on hover, overflow count.
- **Performance.** I: a batch of 256 items ≤ 8 ms; zero calls while scrolling over cached rows.
- **Obligations.** Host: batch visible ids, cache by revision, cap and order badges, draw them. Plugin: answer only
  for the ids given.
- **Conformance.** Scrolling a 100,000-row list asks only for visible batches · a change to one item re-asks only for
  that item · more than two decorations show an overflow mark · an item outside the read scope is never sent.

### 2.7 Command

#### `command@1`

- **Purpose.** One named action that reads and edits the document in one transaction: keyframe assistants, rig
  builders, path operations, organisers, batch renamers, layout tools, CAD commands, mail actions (Ease and Wizz,
  Duik builders, Express Tools, Kutools, VectorFirstAid, Lee Mac tools).
- **Hosts.** All 22 apps at L2: menus, toolbar, palette, context menus, shortcuts, quick actions, macros, user buttons
  bound to a command with arguments (D98), the agent bridge.
- **Contract.** `run` on the session with typed arguments from a generated form, a macro step, a button, a script or
  the agent bridge. The context gives the document snapshot, selection, family reads (paged: `query.project::<T>()`
  for plain values, `query.page()` for leased handles, D57) and one transaction. Edits take lists (`tx.set_many`,
  `tx.keys_set`, `tx.keys_shift`, `tx.keys_scale`, `tx.keys_remove`, `tx.rows_write`, `tx.items_patch`,
  `tx.move_rows`); one list is one step of `draft.steps`, charged by bytes against `draft.bytes`. Whole layers and
  masks are passed by reference as a `RasterSource` from `cx.render(graph)` or `cx.raster_writer`, charged to document
  storage (D77). Destinations include a new document (D98). Placement, enablement (`when`, evaluated by the host with
  no call) and default shortcut are manifest data. One undo step at most.
  **Questions (D18, D45, D52, D81).** While it runs, a command may ask the user typed questions, one at a time,
  outside its transaction. Four types are core and every `command` host serves them: **choice** (one of a listed set;
  keywords are choices), **node** (pick a node of a declared type through the host's own picking), **text** and
  **number**. Three are geometric and need `prompts@1`: **point** (a position in document space, snapped by the host),
  **distance** and **angle** (typed or picked from a base point). Any `prompts@1` question may carry keyword options,
  at most `prompt.keywords` (8). A point in an app with no canvas has no meaning, so an entry that requires
  `prompts@1` does not bind there. The host shows the question in its own UI and returns an answer or Cancelled.
  Record only [eligible inert answers](permissions.md#commands-and-batches) with the step. A macro or a test replays them without prompting. A geometric answer records its value, the coordinate frame it was given in and, when it came from a snap,
  the snap kind and the nodes it referenced (with their `entity@1` generation in CAD hosts), so a snapped intersection
  is re-resolved against those nodes on replay and fails `StaleAnswer` when they are gone. A headless run with an
  unanswered question fails `AnswerMissing`. A command asks the host for a pick; it never drives a plugin tool (D99,
  X-014).
  **Motion (D127–128).** `anim@1` lets the host automate a placement. A session command separately
  declares reads and edits on admitted curves. Retain leased key targets across pages, persist only
  inert links and validate the final set of keys and neighbours atomically. A host Job returns a
  `JobTicket<T>` for later status reads. See [SDK §7](sdk.md#7-document-access).
  **Host flows.** A command may start a host flow and read its state, never hold its keys: signing
  (`cx.host_flow(Flow::Sign)`, `page.signing_state()`, D90), a render (`tx.enqueue(RenderRequest)` with
  `RenderNotice` carrying a frozen `RenderStamp` and `RenderEvent` ([SDK §7.10](sdk.md#710-the-render-queue)), D72; the user confirms the start unless a reviewed
  `batch@1` run covers it), an external edit (`cx.edit_in(file_type, EditMode)`, D92) and a page bound to its draft
  (`cx.open_page(page, Bind::Draft(draft.id()))` as its last act, D102).
- **Author.** `.command("stagger", Stagger)` with `impl Command`,
  [sdk.md §5.10](sdk.md#510-session-entries-and-command).
- **Extensions.** `preview@1` (staged live preview while a dialog, page or question is open; Cancel restores) ·
  `prompts@1` (point, distance and angle) · `batch@1` · `scripts@1` (deferred under O4) · `workspace@1` · `inference@1`.
- **State.** Session.
- **Saved.** B. Fallback: accepted edits remain; a macro step naming the command is reported unavailable.
- **Permissions.** Derived from `type Access`: usually `document.read` and `document.edit` with selection scope.
  Questions need no grant: the answer is the user's act.
- **UI.** Host menu item, palette row, generated form from the arguments; host prompt line and pick cursor for
  questions; optional sibling `ui.page` in the `dialog` slot (D36).
- **Performance.** I.
- **Obligations.** Host: validate and commit once, record only eligible step values for macros. Plugin: no edits
  outside the transaction; no question inside it.
- **Conformance.** Empty selection makes no history · failure mid-transaction leaves no change · macro replay equals
  interactive run and asks nothing · a cancelled question leaves no change · a recorded snapped point re-resolves
  against its nodes, and fails `StaleAnswer` when one is deleted · a headless run with no recorded answer fails
  `AnswerMissing` · a 50,000-key shift is one list step.

### 2.8 Views

The [UI runtime](ui.md#1-model-in-one-page) schedules seven surfaces on demand. Follow the
[SDK traits](sdk.md#512-views). Panels, inspectors, pages and status items implement `View::ui`.
A `ParamEditor` receives widgets and one value draft with no session context. Overlays and lanes
draw retained marks through `ViewCx`. They have no widget builder. Each surface has session state
and host presentation state. Keep keys stable. The host never waits on a turn and schedules at
most one per display frame within the View budget. Document operations require declared access.

**Previews (D78).** Only a widget slot admitting `Preview` can show `ui.preview(..)`.
The host draws pixels directly to the screen. Display grants no pixel read. Use `Child` only
on a page bound to the containing placement. A panel's staged preview lives until it is committed, cancelled or the document
changes. Use `cx.stage`, `cx.commit_pending` and `cx.cancel_pending` (SDK §5.12). The command
extension `preview@1` applies only to command drafts.

#### `ui.panel@1`

- **Purpose.** A dockable panel or task pane: tool panels, libraries, retouch panels, scopes, token managers, review
  lists, editors (TK9, Motion Tools Pro, Tokens Studio, EasyCatalog panel, Excalibur).
- **Hosts.** All 22 apps at L2 (dock panel or task pane); LP after its docking change.
- **Contract.** Mounted when visible; `ui` runs on events, watched projections, timers and job progress events.
  Reaches the document through its access set and commands of its package. A panel may seek the main viewer (D98).
- **Author.** `.panel("retouch", Retouch::default)` with `impl View`.
- **Extensions.** `taps@1` (viewer output and audio buses at a reduced rate) · `view3d@1` (its own `draw@1` render).
- **Saved.** N; layout kept by the workspace. Fallback: placeholder or built-in body.
- **UI.** Full widget set, canvas, host specialist widgets.
- **Conformance.** Idle panel makes zero calls for 60 s · placeholder shown when missing · layout restored.

#### `ui.inspector@1`

- **Purpose.** A section in the host's properties area for a target kind: extra properties, object metadata, smart
  properties, element editors.
- **Hosts.** All 22 apps at L2.
- **Contract.** Shown when the selection matches the manifest's `targets` rule (host-evaluated). The view gets the
  target projection. Rows may bind directly to properties and never call the plugin.
- **Author.** `.inspector("specs", Specs::default).targets(..)`.
- **Extensions.** None.
- **Saved.** N. Fallback: native fields and the generic parameter editor.
- **UI.** Widget set; height capped by the slot.
- **Conformance.** Selection change remounts with the new target · bound row edits make no plugin call.

#### `ui.param@1`

- **Purpose.** A custom editor cell for one parameter or a compound of parameters: flare designers in a row, EQ
  curves, gradient maps, falloff curves.
- **Hosts.** All 22 apps at L2, wherever generated parameters appear.
- **Contract.** `ParamEditor` of [ui.md §2.8](ui.md#28-custom-parameter-editors-uiparam1): receives a draft value,
  begins, sets and commits; the host owns label, keyframe button (`anim@1`), reset and mixed state.
- **Author.** `.param_editor("falloff-editor", FalloffEditor::default)`, referenced from the parameter's derive.
- **Extensions.** None.
- **Saved.** N. Fallback: generic editor.
- **UI.** Widget set and canvas inside the cell.
- **Conformance.** A drag is one undo step · trap falls back to the generic editor.

#### `ui.page@1`

- **Purpose.** A page in a host frame: export and import option pages, preferences, welcome cards, modal dialogs and
  wizards, designer windows, and full-window **workspaces** that hold a self-contained editor with a real preview
  (Nik window, Mocha workspace, Particular designer, Looks).
- **Hosts.** At L2 check the offered frame for each page (D35). SC and LP plan `instrument-window`.
  SC, LP and FC plan `clip-editor`. LP offers only those two frames. Other hosts may offer export, import,
  preferences, welcome, `dialog` and `workspace` individually.
- **Contract.** A `View` with the page's projection, in any frame the host owns; a `ui.panel` is the docked view. A
  dialog is a `ui.page` in the `dialog` slot, and there is no dialog kind (D36). In a dialog the host owns the button
  row, Escape and Cancel. **Binding (D78):** a page may be bound to a command's draft
  (`cx.open_page(page, Bind::Draft(draft.id()))` as the command's last act) or to a placement (`Bind::Placement(id)`); the page and the canvas show
  the same pending state, and OK commits once. In a workspace the host owns the window chrome and transport; the page
  may hold `Preview`, `FrameViewer`, `Viewer3d`, `Spectrogram` and `PianoRoll` widgets and canvas tools scoped to
  them.
- **Author.** `.page("designer", Designer::default).slot(PageSlot::Workspace)`.
- **Extensions.** `taps@1` · `view3d@1`.
- **Saved.** N. Fallback: native page or an unavailable row.
- **UI.** Full widget set.
- **Conformance.** Cancel restores the preview state · OK on a bound page commits once · workspace closes cleanly
  mid-gesture.

#### `ui.status@1`

- **Purpose.** A compact status item: word counts, proofing counts, loudness, selection statistics, sync state.
- **Hosts.** Every app except LP, at L2.
- **Contract.** A `View` within the status slot's width ([ui.md §6.1](ui.md#61-slot-types)); host feeds draw meters
  without calls.
- **Author.** `.status("readability", Readability::default)`.
- **Extensions.** `taps@1`.
- **Saved.** N. Fallback: host status stays.
- **UI.** Text, icon, meter, popover.
- **Conformance.** Width cap enforced · hidden item gets no turns.

#### `ui.overlay@1`

- **Purpose.** Passive marks over the canvas: guides, measurements, precedent arrows, finding marks, flare position
  guides. Badges on items in host lists are `ui.decorations` (§2.6). Editable points belong to a `tool.pointer` or a
  Processor's `interact@1` part, never to an overlay (D42).
- **Hosts.** Every app except LP, at L2.
- **Contract.** A retained list of marks in a document space, with token colours. Updated when watched data changes.
  Never part of render or export. A region may carry a tooltip the host draws (D99, X-043); there are no other hits,
  no capture and no keys.
- **Author.** `.overlay("dims", Dimensions::default)` with `impl Overlay`.
- **Extensions.** `view3d@1`.
- **Saved.** N. Fallback: discarded.
- **UI.** Display list items; tooltip regions.
- **Conformance.** Overlay absent from export · pan and zoom make no calls · a click on a mark reaches the host tool,
  not the overlay.

#### `ui.lane@1`

- **Purpose.** A row in a timeline, track list or layer list: analysis curves, beat markers, transcript rows, clip
  editors docked under a clip, lip-sync poses.
- **Hosts.** EC, FC, FG Motion, AC, TC, SC, DC (layers and Track Changes rows), DK. All at L2.
- **Contract.** `Lane::draw` receives a `LaneSpan` and `Marks`. The host projects the row in
  time and owns its header, height, collapse, solo and mute. With `clip@1` marks follow the
  bound clip. Use a bound page for interactive note editing.
- **Author.** `.lane("beats", BeatLane::default)` with `impl Lane`.
- **Extensions.** `taps@1` · `clip@1`.
- **Saved.** N. Fallback: native lane or inert row.
- **UI.** Retained marks in timeline space.
- **Conformance.** Scroll and zoom make no calls · lane follows clip moves.

### 2.9 Tool

#### `tool.pointer@1`

- **Purpose.** A tool the user picks and drags in a viewport: pens, reshape tools, warp tools, pick tools, gizmos,
  spline tools for trackers, CAD grips, selection tools, colour pickers (InkScribe, VectorScribe, Reform, Warp
  Projection, Motion Tracker pick, KineFlex, MagicPicker).
- **Hosts.** Every app with a canvas, at L2: all except LP and CA.
- **Contract.** The `Tool` trait of [ui.md §5.4](ui.md#54-tools-toolpointer1) and
  [sdk.md §5.13](sdk.md#513-toolpointer): gesture phases with ordered samples (all samples for pen tools),
  host-snapped positions and a staged transaction; the host shows staged edits as a private preview and commits once
  at the end. **Pointer contract (D81):** `PointerEvent::Hover` without a button; hits name a part,
  `Hit { node, contour, index, part }` with `Part::{Body, Anchor, HandleIn, HandleOut, Segment(t)}`; a stroke names its target,
  `StrokeTarget::{Layer, Mask, Channel, Selection}`; `PointerEvent::Tick` arrives at a fixed rate while the pointer
  rests in an active stroke on a host offering ticks. App-state topics (`AppState::{Foreground, Background, Brush}`) give the current colours and brush. With
  `pick3d@1` the host answers a surface query under the pointer. With `show@1` a tool may be admitted during a show.
- **Author.** `.tool("width", WidthTool::default)` with `impl Tool`.
- **Extensions.** `view3d@1` (rays and picks in 3D views) · `pick3d@1` · `show@1`.
- **State.** Session (tool state); gesture state discarded on cancel.
- **Saved.** B. Fallback: gesture cancelled; earlier commits stay.
- **Permissions.** Require declared operations for document reads and edits on the captured target.
  Measuring gesture coordinates alone requires neither. An own-placement tool can use `common::OwnData`.
- **UI.** Tool palette, options bar, cursor, handles.
- **Performance.** I at input rate: an update turn ≤ 8 ms.
- **Obligations.** Host: one undo step per gesture; cancel restores; hover and ticks never open a transaction.
  Restate each update from base except an ordered stroke, which appends only the next admitted samples to the host prefix (D126).
- **Conformance.** Cancel leaves nothing · 240 samples per second processed without dropping the end · snap results
  come from the host · hover makes no edit · a hit on a handle names `HandleIn` or `HandleOut`.

### 2.10 Job

#### `job@1`

- **Purpose.** Long work with progress and cancel: trackers, solvers, bakers, analysis, merges, transcription,
  nesting, batch runs, report builders, library scans (Mocha analysis, Neat profile, sbsbaker, Deepnest, HDR merge,
  Mixed In Key, Excire).
- **Hosts.** All 22 apps at L2.
- **Contract (D58, D106).** Each run has one undo group. Each segment has its own instance
  and authority, so panels stay live. Apply `job.unit` and `job.elapsed` between boundaries.
  Limit active runs to `job.concurrent`. At each nonfinal boundary, `cx.checkpoint(&cursor)`
  commits the unit and eligible cursor together within `job.cursor`. Release leases and
  reacquire the target even on continuation. `Done` or `DoneWith(report)` ends the final
  unit without a cursor, subject to any required review. Pause takes effect at a checkpoint.
  Only a paused or interrupted run with an [eligible cursor](permissions.md#job-units-pause-and-resume)
  can resume on user action. Recheck grants and stamps, start a fresh instance and read
  `cx.cursor::<T>()?` once. Opening a document starts nothing.
  **Inputs:** frozen snapshot reads, paged; the frames of the inputs bound to its own placement,
  in order, under `common::OwnFrames` (D60, D82); placement data and blobs of its own package under `common::OwnData`;
  files by range (`FileRef`) and folders by page (`FolderRef`), or a saved `Location` from `cx.location(name)` (D63,
  D64); the package store (D65); pixels on request under `media.read` (`cx.pixels`, `cx.stats`, D79); a
  `table.fork` snapshot and separately offered [native trials](document-api.md#private-formula-trials)
  in GC (D89, D144), `inference@1` service calls. **Outputs:** placement data, `RasterSource` layers
  (D77), staged files published after the transaction commits with an outcome per file (D26, D76). **Staleness
  (D61):** a result commits when the source stamp at commit equals the stamp at start, whatever else was edited;
  otherwise the host refuses it and keeps the run's checkpoint.
- **Author.** `.job("track", PlanarTrack::default)` with `impl Job`,
  [sdk.md §5.14](sdk.md#514-job-and-placement-data).
- **Extensions.** `batch@1` (item list, per-item receipts, resume, unattended runs) · `clip@1` · `workspace@1` ·
  `inference@1` (host service calls).
- **State.** Session for the run, in its own instance; the cursor at each checkpoint.
- **Saved.** B results, placement data, or files. Fallback: pending work stops; committed units stay.
- **Permissions.** From `type Access`: often `common::OwnFrames` and `common::OwnData` alone (a plain consent line, no
  family), or `document.read`, `media.read` and `document.edit` for anything else; `files` for outputs outside the
  slot.
- **UI.** Host job list with progress, Pause, Resume and Cancel; job progress in views.
- **Performance.** O.
- **Obligations.** Host: never block the UI; drop results for closed documents; refuse a commit whose stamp changed.
  Check cancellation and report progress each unit. Propagate a failed checkpoint.
- **Conformance.** Finish a single unit without a checkpoint. Cancel first drops the open unit.
  Commit first preserves it even if the acknowledgement is lost. Offer Keep or undo the group.
  `JobEnd::Partial(result)` can name only already committed work. Cancel ends recovery.
  Test resume after interruption with fresh handles and a refused commit after relink.

### 2.11 Hooks

Hook traits are in [sdk.md §5.15](sdk.md#515-hooks). One entry listens to one event (D99, X-010).

#### `hook.event@1`

- **Purpose.** Runs on an app event: after open, save, export, selection change, committed change in a scope, item
  added, recalculation settled, asset or font missing, show started, player steps, render queue events (Snapshot on
  Export, TinyPNG on export, InCatalog triggers, Folder Watch, frame scripts).
- **Hosts.** All 22 apps at L2.
- **Contract.** `on(cx, event, reply)` after the event commits, with a typed payload, within the Hook notify row of limits.md
  §3. It may read or edit in its own admitted transaction. Neither event nor timer hooks can build checker fixes or start delegated Jobs (D152). Events come from a closed list in the
  registry; coalesced for change events, never for ordered ones. **Opened (D99, X-011):** opening runs nothing (D24),
  so the Opened event of a document arrives at the first admitted demand of the session for an entry already on, never
  as part of the open. Withhold `reactor@1` until a typed draft phase exists (§3.2). **Replies (D19):** an
  event may define a typed, bounded reply: an ordered list of actions from that event's own vocabulary (an AniCraft
  player step offers go to frame, play, stop and set a loop variable), at most the event's declared count. The host validates and
  applies the list in order; if the step that raised the event is cancelled first, the host drops the reply. An event
  with no vocabulary has an empty action type.
  **Exception for player steps (D133).** A host can suspend its own uncommitted player operation at
  a key start. Use only [the typed reply](sdk.md#515-hooks) in a fresh, player-scoped invocation.
  No reactor, generic session edits or host calls. Count hook budgets across the entire operation.
  A miss stops that operation with a diagnostic. Persist the document binding separately from the
  subscription. Discard pending replies on restart, seek, rebind or revoke.
- **Author.** `.on("relink", events::AssetMissing, Relink::default)`; a second event is a second entry.
- **Extensions.** `reactor@1` withheld and `scripts@1` deferred.
- **State.** Session.
- **Saved.** N. Fallback: report unavailable subscription.
- **Permissions.** Access set; `background` to run with no view open.
- **UI.** Notifications.
- **Performance.** E.
- **Obligations.** Host: deliver once per event per generation. Plugin: idempotent handling.
- **Conformance.** Opening a document calls nothing; the first admitted demand delivers Opened once · bulk edit
  coalesces change events · a reply longer than the event's bound is refused whole · a reply to a cancelled step is
  dropped · actions apply in reply order.

#### `hook.timer@1`

- **Purpose.** Periodic work: backups, folder refresh, library sync, reminders (TPG LR Backup, Folder Watch polling,
  MailCraft Snooze).
- **Hosts.** EC, FC, PC, VC, FG, AC, LC, MC, TC, DC, DK, CC. All at L2.
- **Contract.** `tick(cx)` every declared interval, at least `timer.min` (1 s), never overlapping its previous tick.
  A timer that uses a saved location runs only after the user starts it in the current session (D64).
- **Author.** `.every("backup", Duration::from_secs(600), Backup::default)`.
- **Extensions.** None.
- **State.** Session.
- **Saved.** N. Fallback: ticks stop.
- **Permissions.** `background`.
- **UI.** None.
- **Performance.** E.
- **Obligations.** Host: skip, never queue, missed ticks. Plugin: bounded work per tick.
- **Conformance.** A slow tick skips the next one · revoke stops ticks.

#### `hook.check@1`

- **Purpose.** A gate at a named moment: before save, before export, before close, before send, before print
  (brand checks, PitStop as an export gate, recipient checks).
- **Hosts.** Every app except LP, at L2.
- **Contract.** `check(cx, moment)` returns `Allow`, `Warn(findings)` or `Block(reason, findings)`. Each check has
  `hook.check.each` (250 ms); all checks of one event share `hook.check.total` (2 s) (D99, X-012). The [wall deadlines](limits.md#3-one-call-by-shape) include queueing. A missed deadline
  applies the moment's policy (advisory: Allow with a notice; required: Block). Before an irreversible host action
  (send, publish), the host consumes the answer as advisory data: the check's context has no transaction, no question
  and no confirmation route, and only the host asks the user and acts (D19).
- **Author.** `.check("brand", &[Moment::BeforeExport], BrandGate::default)`.
- **Extensions.** None.
- **State.** Session.
- **Saved.** N. Fallback: Warn for advisory checks, Block when policy requires a result.
- **Permissions.** `document.read`.
- **UI.** Host shows warnings and blocks with the findings list.
- **Performance.** E.
- **Obligations.** Host: the user can always override Warn; Block is overridable only by policy. Plugin: no edits.
- **Conformance.** Deadline miss follows policy · two slow checks on one event share `hook.check.total` · Block names a
  reason · a check before send has no edit or question route.

### 2.12 Elements

An element is content the plugin owns inside the document. It has three parts: **data** (typed, versioned, saved by
the host), a **render** part that runs in the compute context and turns data plus resolved references into a
rendition, and an optional **session** part for interaction and editing. The host saves a fallback rendition with
every change, so the document opens, lays out, prints and plots without the plugin. Opening runs nothing: saved
renditions show until the next evaluation, and only for entries the user already turned on (D24). The traits are in
[sdk.md §5.16](sdk.md#516-elements).

All elements share the rendition format (D20). Offer interactive parts only where the
entry has the corresponding event contract. A chart can draw a label without receiving edit events.

| Part | Meaning |
|---|---|
| Display list | One list with a target, `Target::{Screen, Print, Plot}` (D99, X-038): the host asks for print or plot when it needs device-precision vectors, line weights and plot styles with no screen-only marks; an element that gives only the screen list is used for all three |
| Hits | Hit regions for selection and tooltips, tested by the host with no call |
| Grips | Named handles (id, position, kind). An admitted `Element::edit` receives the grip event and returns new data |
| Snaps | Named snap points (name, position, kind: end, mid, centre, insertion, custom) that the host's snapping uses with no call |
| Anchored | Geometry tied to host anchors (a text frame's position after layout, another node's edge). The host re-evaluates it after layout and after remote edits without calling the entry |
| Measured | The measured fallback: size, ascent, descent, baseline and accessible text, versioned with the data, so the host lays out and reflows the element without running it. Persistence saves all five (D99, X-035) |

An event returns new data; the host commits it as one edit. References (nodes, ranges, anchors) are declared in data;
the host re-renders when they change. Element paint carries ink names (D93).

#### `element.object@1`

- **Purpose.** A live object: diagrams with connectors, associative dimensions, barcodes, trap layers, CAD custom
  entities, live text-on-curve, generated layers, point-cloud references, CAM operations (Autoflow, SmartBalloons,
  ARCTEXT, AutoCAD Architecture objects, CloudWorx).
- **Hosts.** EC, FC, PC (smart object source), VC, FG, AC, MC, TC, WC, DC, GC, DK, PD, CC, SO, NC. All at L3. SC and
  LP clip editors are `audio.effect` with `clip@1`, not elements (D86).
- **Contract.** As above. Render output is a rendition in object space, with grips, named snap points, the display
  list, anchored geometry and a measured fallback.
- **Author.** `.object("connector", Connector).editor("connector-page")`.
- **Extensions.** `entity@1` (CAD and geometric) · `baseline@1` (inline in text) · `show@1` · `view3d@1`.
- **State.** Data saved; Cached renditions.
- **Saved.** OO. Fallback: saved rendition (display lists, bounds, measured fallback); select, move, delete and copy by
  the host.
- **Permissions.** None for its own object. Inserting one is a `command` with `document.edit`.
- **UI.** Inspector rows from its data (it derives `Params`); grips; double-click opens the editor page.
- **Performance.** I; render ≤ 2 ms per object; regeneration of 10,000 objects ≤ 1 s.
- **Obligations.** Host: re-render on reference change; re-evaluate anchored geometry after layout and remote edits;
  save the rendition with every commit. Plugin: render pure.
- **Conformance.** Document with 1,000 objects opens without the plugin and loses nothing · reference moved
  re-renders once · anchored geometry follows a reflow with no entry call · plotting without the plugin uses the
  saved plot list · copy into another document carries data and rendition.

#### `element.field@1`

- **Purpose.** Inline content that recomputes: citations, cross-references, calculated variables, merge fields,
  equations inline, page numbers in custom formats, plugin-owned metadata values (Zotero fields, MathType inline,
  DataPoint, Lee Mac fields).
- **Hosts.** EC source text, FC lower thirds, VC, FG, AC, LC per-photo metadata values (searchable, with a text
  fallback), WC, DC, DK, PD, CC, SO, NC. All at L3.
- **Contract.** Render returns a styled text run (or an inline object with `baseline@1`) with spoken text and the
  measured fallback. Refresh happens on reference change, on demand, or at a moment (save, print). Text that must stay
  editable and linked to data is a host placeholder range (`TextRange` with a `DataLink`, D88), not a field.
- **Author.** `.field("cite", CiteField)`.
- **Extensions.** `baseline@1`.
- **State.** Data.
- **Saved.** OO. Fallback: saved styled text and measured fallback; Warn for static output, Block required live
  fields.
- **Permissions.** None.
- **UI.** Inline; editor on double-click.
- **Performance.** I; E on refresh at save.
- **Obligations.** Host: reflow after text changes, using the measured fallback when the entry is missing. Plugin:
  deterministic text for the same data.
- **Conformance.** Copy as plain text keeps the text · refresh all is one undo step · reflow without the plugin keeps
  the saved advance, ascent, descent and baseline.

#### `element.widget@1`

- **Purpose.** An interactive object in a shared document: polls, timers, checklists, voting, form controls,
  prototype behaviour, show-time quizzes (lil poll, FigJenda, Interactive Input Fields, ClassPoint local parts).
- **Hosts.** FG, AC (frame scripts), WC (content controls), GC (sheet controls), DK, NC. All at L3.
- **Contract (D87).** Widget state is records (D25) with one sub-record per author, merged by author; it is not pure
  event replay. An event updates the acting author's sub-record; render reads the merged records. Anyone who opens the
  document sees the saved fallback; the widget runs only where its package is installed and on, and opening runs
  nothing (D24). A peer can inspect the first applied vote before responding. Hiding it in
  the view cannot provide private simultaneous reveal. Refuse that requirement (D112, FG091).
- **Author.** `.widget("poll", Poll)`.
- **Extensions.** `shared@1` · `show@1`.
- **State.** Data.
- **Saved.** OO. Fallback: saved display list, interactions absent.
- **Permissions.** None.
- **UI.** In-canvas.
- **Performance.** I.
- **Obligations.** Host: one small edit per event; merge sub-records per author. Plugin: update only the acting
  author's sub-record.
- **Conformance.** Merge independently committed choices, then undo one. An inert peer shows the
  right accessible tally or explicitly stale artwork. Open and receive run no entry.
- **Shared profile (D134).** Require `shared@1` and name the record profile in the offer. Opaque records
  require [freshness validation](persistence.md#shared-widget-recovery). The optional `public-choice@1`
  record profile fixes one immutable set of distinct option keys and plain labels per placement.
  One author has at most one current choice. Reject foreign keys, duplicates, changing the question
  under existing answers and an oversized table or summary. A new round needs a new placement.
  The host builds its own labelled count view without the package. No private vote, close barrier,
  synchronized timer, identity directory or arbitrary guest reducer is implied.

#### `element.chart@1`

- **Purpose.** A chart type bound to data: waterfall, Mekko, Gantt, Sankey, bullet, small multiples, CAD schedules
  as charts (think-cell, Mekko Graphics, Zebra BI, Peltier charts).
- **Hosts.** EC data graphic layer, FC data graphic, VC, FG, AC, WC, DC, GC, DK, CC, SO. All at L3.
- **Contract.** Data holds a dataset binding (a table range, a connector snapshot, a `DataLink`, or embedded rows),
  chart parameters, stable series IDs and roles and the last good dataset (D20). Keep roles
  through reorder, insertion and rename. Render stale data with a warning when the source fails.
  `Chart::render` draws a host-bound chart. Only native mappings with stable series and point
  keys can retain host label edits. Withhold guest mark editing and arbitrary chart creation
  until the SDK defines keyed edits and insertion. Never retarget an override by position.
  The host refreshes on source change. A link to a sibling app's range is refreshed by the host with no plugin code;
  the `transfer` value is consume-once and never refreshes (D88).
- **Author.** `.chart("waterfall", Waterfall)` with `impl Chart`.
- **Extensions.** `show@1`.
- **State.** Data; Cached render.
- **Saved.** OO. Fallback: saved drawing with the last-good data.
- **Permissions.** None: the binding is resolved by the host.
- **UI.** Inspector from parameters. Native handles only where mapped.
- **Performance.** I: render ≤ 16 ms for 10,000 points.
- **Obligations.** Host: resolve bindings, keep series ids and roles, keep the last-good data. Plugin: deterministic
  layout.
- **Conformance.** Source edit re-renders · series reorder keeps styling and roles · reject ambiguous native label remaps · a deleted source renders the last-good data marked stale.

### 2.13 Assets

Assets have no code. They bind to slots as data. Installation grants no authority to a consumer.
Apply each through the host's normal checks, including review of a macro's underlying operations. Each file is at most `package.member` (256 MiB); larger weights are a model pack (`.craftmodel`, up
to `model.pack`) and large sample content a sound pack or content root (D66, D86). Common fields: **State** none ·
**Permissions** none · **Performance** none · **Obligations** host validates schema and size, refuses active content ·
**Conformance** malformed file rejected at install; deduplicate repeated delivery of one action, preserve two intentional snippet inserts with fresh IDs. Missing assets follow their fallback row
in [persistence.md §4](persistence.md#4-fallbacks-by-kind). Hosts are from the app plans, all at L0 unless marked.
The file forms are in [sdk.md §5.17](sdk.md#517-assets-entries-without-code).

| Kind | Content | Hosts | Saved |
|---|---|---|---|
| `asset.preset` | One payload (D99, X-074): parameters, optional opaque state, optional stages, with schema version and a target (one entry, or a host feature: develop settings, export settings, CSL style for a `cite.source`, preflight profile for a `doc.checker`, plot styles, mail rules, graphic styles). Applied with `PresetMode::{Merge, Replace}` | All 22 | D, copied on apply |
| `asset.lut` | `.cube`, `.3dl` or `.csp` with domain, size and input and output colour tags (D99, X-042) | EC, FC, PC, FG, LC, MC, TC, DC | D, embedded on use |
| `asset.palette` | Named colours with space, spot and ink identity | EC, FC, PC, VC, FG, AC, MC, TC, WC, DC, GC, DK, PD, CC, SO, ST, NC, CA | D |
| `asset.gradient` | Stops with positions, midpoints and interpolation space | EC, FC, PC, VC, FG, AC, MC, TC, DC, DK, ST | D |
| `asset.brush` | Tips, dynamics, textures; `.abr` subset through the host reader | PC, VC, AC, TC | D |
| `asset.pattern` | Tileable raster or vector, with scale and repeat | EC, FC, PC, VC, FG, AC, MC, TC, DC, CC, ST | D |
| `asset.template` | A document or fragment with typed slots (text, colour, media, choice) and protected ranges (D98); motion templates; material graphs; symbol libraries and reusable graph instances (symbols are templates, D16) | All 22 | D, copied |
| `asset.theme` | UI colour tokens within host contrast limits; document themes | UI tokens: FC, WC, PC, VC, LC, DK, PD, the 7 checkouts that link the user theme library. Other hosts first need one. Document themes: see each app plan | D |
| `asset.workspace` | Panel layouts by stable panel keys | All except SC and LP | D |
| `asset.keymap` | Shortcut sets by command id | All 22 | D |
| `asset.shader` | WGSL plus a parameter table, naming one interface (D23, D54, D96). `image`: the host derives a `raster.effect`, `raster.generator` or `raster.transition`. `canvas`: a shader canvas in views. `surface`: material shading in a lit viewport, the host owning the vertex stage, with a flat-material fallback | EC, FC, FG, AC, MC, TC, DC, DK at L0; PC, VC, LC at L1 | As derived kind; `surface` is D |
| `asset.dictionary` | Word lists, term rules, hyphenation, with language tags; keyword vocabularies with a vocabulary profile and merge rules (D73) | EC, FC, VC, FG, AC, LC, WC, DC, DK, CC, SO, MA, NC, CA | D |
| `asset.snippet` | Text, rich text, expression text, graph fragments, block libraries, user scripts with a language tag | EC, FC, FG, AC, MC, TC, WC, DC, GC, DK, CC, SO, ST, MA, NC, CA | D, inserted |
| `asset.macro` | A typed list of command steps with saved arguments, typed stops and conditions (D94), replayed by the host. Script programs are not macros | EC, FC, PC, VC, FG, AC, TC, SC, WC, DC, GC, DK, PD, CC, ST, MA, NC, CA | D |
| `asset.model` | Graph and weights for `inference@1` only (D83, D123). A model in the `craft-nn-1` profile with input and output tensor schema and licence, validated at check and install with its memory stated (D66) | EC, FC, FG, AC, LC, MC, TC, SC, LP, WC, DC, DK, SO, ST, MA, NC, CA at L0 and PC at L1 | D |
| `asset.mesh` | 3D geometry in the `mesh` layout, with optional timed sequences (D83) | EC, MC, TC, SO (new in revision 2; the app plans add the rows) | D |
| `asset.bank` | A [version 1 preset index](persistence.md#bank-index-version-1) for instruments and effects | SC, LP (new) | D |
| `asset.font` | A font the package registers for the session through the host font resolver (D91) | EC, FC, AC, PC, VC, FG, WC, DC, GC, DK, PD, NC | D, embedded where the format allows |
| `asset.locale` | Strings for the package's entries | All except LP | D |

Large content (sample libraries, scans, camera originals) is not an asset: it stays outside, read by range through
`files` or a saved location, or streamed with `streaming@1`.

## 3. Kinds and extensions added by this chapter

### 3.1 Decisions on the uncovered needs

Each need the requirements study left without a contract gets the smallest fitting form.

| Need (requirements ref) | Decision | Form | Reason |
|---|---|---|---|
| Clip-level audio analysis and editing, Melodyne-class (K54, H28) | `audio.effect` + `clip@1`, with a `job` for analysis and a `ui.lane` or `ui.page` in the clip-editor slot. A clip editor is an effect, not an element (D86) | Extension | The render is an ordinary audio processor; only its input (prepared clip data) and its placement (on a clip, following splits) differ |
| CAD custom entities (K86, H39) | `element.object` + `entity@1`; grips and named snap points are core parts of every element (D20); `geometry.snap` for app-wide snaps | Extension | An entity is an owned object with more representations, not a new execution pattern |
| Exact parametric features (K88; SO) | `cad.feature`: named topology in, a plan of exact host modelling operations out | Kind (D16) | No other kind takes named topology or plans exact solids |
| Self-contained editor surfaces with a real preview (U08, U15; H02, H04, H08, H16, H27) | `ui.page` in the `workspace` slot, host widgets `Preview`, `FrameViewer`, `Viewer3d`, `Spectrogram`, `PianoRoll`, and pages bound to a draft or placement (D78) | Host widget and slot | The preview must be the host's own render; a plugin-drawn copy would drift from export |
| Expression and formula functions (K19, K77) | `expr.function` and `table.function`; separate `.expr_function` and `.table_function` IDs may share the Rust function; `async@1` for pending results; expressions reach plugins as `ExpressionPlan` (D70) | Kinds plus extension | Keep value types, pending results and saved evaluation fallback specific to each evaluator |
| Scripting (K101, H30, H38) | `scripts@1` after the core on `command` and `hook.event`: the entry is an interpreter, the user script is an `asset.snippet` or document text with a language tag. Macros are typed steps apart from scripts (D94) | Extension | A language runtime is an ordinary sandboxed entry; the user's script can do only what the entry was granted |
| Compound effects that nest other effects (K14, H02) | `nest@1`: `Op::Entry` places an entry of the same package or a host built-in effect as a plan node, with `Published` inner parameters; raster kinds only (D84). Audio racks are host chains (K60) | Extension | The host stays the composer; no plugin calls another plugin |
| Batch and per-item receipts (K73, K94, K102, H14, H37) | `batch@1` on `io.importer`, `io.exporter`, `command` and `job` (D99, X-005); item reports and separate broker receipts per file (D186) | Extension and document API | Batching is a way of running existing kinds |
| Scene and geometry reads (R08–R13; H01, H03–H05, H11) | `scene@1`, `geometry@1`, `layers@1`, `aux-channels@1` for Processors; the `scene` and `vector` families for session kinds; `asset.mesh` for 3D geometry (D83) | Extensions | Withhold scene and geometry inputs while bindings are missing. Session reads cannot substitute in a processor plan |
| Named outputs (W02; H10, H08) | `outputs@1`: typed extra outputs (coverage, ids, depth, motion) taken by reference; a mask generator may output coverage only (D11) | Extension | A keyer's matte and a tracker's mask are more outputs of the same processor |
| Animatable parameters (D43) | `anim@1`: a slot offers it when its parameters can be keyframed or automated | Extension | ui.md's keyframe button relies on it |
| Audio-driven pictures (D72) | `sound@1`: a window of audio samples as a buffer input to a pixel Processor | Extension | Audio-reactive effects read sound without a session |
| Modulators and audio-driven parameters (K59, B16) | Control ports on audio kinds (D10), routed with `control-out@1`; `modulation@1` to receive host offsets | Port type and extensions | The host owns links, depth and display; a next-block rule keeps render order out of the result |
| Meters and analysers (K57, K09) | `telemetry@1` for a processor's own data; `taps@1` for viewer and bus taps | Extensions | Never delays audio or playback |
| RAW develop stages (K17) | `raster.effect` + `raw@1` at qualified LC and PC points. Ordinary LC scene transforms bind separately; camera raw decode is an `io.codec` emitting `mosaic16` (D80) | Extension and slots | A develop stage is a slot, not a kind (D16) |
| Constraints and reactors (K87, H38) | `hook.event` + `reactor@1` | Withheld extension | Needs a typed draft phase. A postcommit edit cannot share the triggering undo step |
| Command questions (K84, U21) | `command` core questions (choice, node, text, number) + `prompts@1` (point, distance, angle, keyword options), answers recorded (D18, D45, D81) | Core and extension | Every command host can ask a choice and a node pick; geometric picks need a canvas |
| 3D picks for painting and tools (D81) | `pick3d@1`: the host answers a surface query under the pointer | Extension | Painting on a mesh needs the hit surface, not the screen |
| Exporter filters (D75) | `chain@1`: an exporter takes another exporter's staged output | Extension | Watermark, metadata policy and resize steps stay separate entries |
| Show-time and playback behaviour (K28, K119) | `show@1` on elements and tool admission (D87) | Extension | Same element, live in show mode |

### 3.2 Additions and the extension list

**Kinds: 65.** This chapter specifies every kind: 17 Processor, 12 Provider, 1 Command, 7 View, 1 Tool, 1 Job, 3
Hook, 4 Element and 19 Asset kinds. Revision 2 adds three asset kinds: `asset.mesh` (D83), `asset.bank` (D86) and
`asset.font` (D91). **Reserved:** `device.script` (hardware controller scripts), with the `devices` permission
(D16, D69). Names from earlier drafts that are not kinds: a dialog is a `ui.page` in the `dialog` slot (D36), a
develop stage is a slot for `raster.effect` and `color.transform`, every viewport tool is a `tool.pointer`, a brush
engine is a `paint.brush`, a MIDI effect is a `note.effect`, a preflight rule is a `doc.checker` with `asset.preset`
profiles, a symbol is an `asset.template`, an expression function is an `expr.function` and a clip editor is an
`audio.effect` with `clip@1`.

**Shared extensions, version 1.** This table lists 45 names, including one reserved name. Appendix A
points here. A shared extension missing from this table cannot be offered. The hosts column is the registry's proposal for
each app; it lists only apps that host the kinds the extension applies to, and drops offers an app plan refuses.
An app publishes only offers it can honor (D95). Apply the [SDK availability rules](sdk.md#36-extensions-and-the-offer) first.
Withhold `scene@1` and `geometry@1` across all processors pending the
[missing projections](needs/checks/effectcraft-workflows.md#bindings-that-still-need-evidence).
Withhold `reactor@1` pending a typed phase. Scripts remain outside the core under O4.
A target in this table alone cannot support an author claim.

| Extension | Applies to | Adds | Hosts | Reference users |
|---|---|---|---|---|
| `temporal@1` | `raster.effect`, `raster.generator`, `raster.transition` | Reads of the bound input at other times: at most `temporal.samples` (32) samples per plan inside `temporal.window` (±10 s), plus up to `temporal.anchors` (4) `temporal.anchor(g, input, time)` reads; shutter interval and samples; `time_map`; `Op::LayerAtlas` of up to `temporal.atlas` (32) frames (D82) | EC, FC, AC | Twixtor, echo, deflicker, RSMB |
| `feedback@1` | `raster.effect`, `raster.generator` | Causal stream state: a state buffer and persistent shader targets carried frame to frame, at most `feedback.history` (8) frames; advance once per complete step before host mix, seek by replay from a verified checkpoint or origin (D83, D130) | EC, FC, AC | Particular, Feedback, Plexus growth |
| `layers@1` | Raster kinds | `NodeRef<kind::Layer>` parameters resolved under `media.read` at a time, with the choice of source, masks or effects applied | EC, FC, AC, PC | Displacement maps, Set Matte |
| `geometry@1` | Raster and vector kinds, `motion.modifier` | Withheld. Mask paths and coverage, shape paths, glyph outlines with glyph ids, `asset.mesh` geometry, of the bound and referenced layers at a time | EC, FC, AC, VC, FG | Plexus, 3D text extrusion, mask-aware glows |
| `aux-channels@1` | Raster kinds | Typed non-colour planes: depth, motion vectors, normals, position, object id, `IdMatte` with coverage; colour management off | EC, PC | Cryptomatte, Lenscare depth |
| `scene@1` | `raster.effect`, `raster.generator` | Withheld. Camera, lights and 3D layer transforms at each sample time and a depth output the host composites with its own 3D | EC | Element 3D, Particular, Real Lens Flares |
| `outputs@1` | Raster kinds | Typed outputs beyond `main` (D11), at most `outputs.count` (16): coverage, ids, depth, motion. The slot picks the stack output; another placement takes one by reference | EC, FC, PC, MC | Keyers, trackers, AOV splitters |
| `extent@1` | `raster.effect` | An output grid that differs from the requested grid, in export-only slots (D12) | LC, FC (export stages) | Upscalers at export, lens reprojection |
| `raw@1` | `raster.effect` | [Sensor or camera point](compute.md#raw-stages) with exact input and output interpretation. Ordinary scene stages need no RAW extension | LC, PC | Sensor denoise before host demosaic, camera-space correction |
| `interact@1` | Processor kinds with a canvas | Session-side handles and drags for the placement, beyond declared handles (D42) | EC, FC, PC, LC, VC | Flare position, corner pins, mesh warp |
| `gpu-compute@1` | `raster.effect`, `raster.generator`, `raster.transition`, `material.node` | Storage buffers that persist across passes, a GPU result of at most `device.readback` (64 KiB) fed to a later planning request, and host `Op::Sort`, `Op::Bin` and `Op::Scan` (D83). Not for Jobs: a Job renders through `cx.render` (X-007) | EC, FC, PC, LC, MC, TC | Particle sims, histograms |
| `draw@1` | `raster.effect`, `raster.generator`, or `ui.panel` and `ui.page` paired with `view3d@1` (D78) | Draws of host-owned vertex, index and instance buffers with a depth attachment (D34) | EC | Instanced particles, Element 3D-class renderers |
| `rays@1` | Raster kinds | Reserved: ray queries against host acceleration structures (D83). No host offers it | None | Path tracers, ambient occlusion |
| `inference@1` | `raster.effect`, `raster.generator`, `raster.transition` plans only. `command`, `job`, `text.checker`, `text.completion`, `doc.checker` in permitted session phases | `inference.infer(g, &model, inputs)` emits `Op::Infer`. `cx.services().infer(&model, inputs)` submits a gated call. Require declared assets and helpers within `nn.*` (D123) | EC, FC, PC, FG, AC, LC, MC, TC, SC, LP, WC, DC, DK, SO, ST, MA, NC, CA. Check [per-host routes](needs/checks/model-contract.md#workflow-checks) | Use a separate Job for speech and separation |
| `nest@1` | Raster kinds | `Op::Entry`: an entry of the same package or a host built-in effect as a plan node, at most `nest.depth` (4) deep; `Compound` binds stable child ids, named images and `Published` lanes to declared targets. One main image per child ([D129](compute.md#nested-effects)) | EC, FC, PC | S_Effect builder, Looks |
| `anim@1` | Every kind with parameters | Keyframes and automation on the entry's parameters; the host owns the keyframe button and curves (D43) | EC, FC, FG, AC, DK, SC, LP | Any animatable effect |
| `sound@1` | Pixel Processors | `sound.sound(g, source, window)`: a window of audio samples as a buffer input (D72) | EC, FC | Audio spectrum, beat-driven effects |
| `telemetry@1` | Raster and audio kinds | Small records from the processor to its own views, drop-oldest, at display rate | SC, LP, FC, EC | Meters, analyser EQ, tracker status |
| `sidechain@1` | Audio kinds | `key_input()` on effects and instruments, `side_input()` on note effects | SC, LP, FC | Compressors, vocoders |
| `multi-out@1` | `audio.effect`, `audio.instrument` | Extra output buses | SC, LP | Drum machines, multi-out samplers |
| `note-expression@1` | `audio.instrument`, `note.effect` | Per-note `NoteExpression` including pitch, separate `Pressure` and voice info | SC, LP | MPE synths |
| `spatial@1` | `audio.effect` | Matched surround or ambisonic layouts. Withhold moving objects until a typed event binds | SC, FC | Atmos panners, upmixers |
| `clip@1` | `audio.effect`, `ui.lane`, `job` | Bound source scan in a Job, local time and beat maps, indexed results and split-aware placement data (D86, D122) | SC, LP, FC | Melodyne, VocAlign |
| `control-out@1` | Audio kinds | Routing of control output ports (D10), read from the next block | SC, LP | LFO tools, envelope followers |
| `modulation@1` | `audio.effect`, `audio.instrument` | `Event::Modulation` offsets per parameter and per voice, separate from the base value | SC, LP | Any modulatable synth |
| `streaming@1` | `audio.instrument` | Bound `StreamSlot` regions, checked starts, seeks, stops and random pages. Live starvation fades. Offline waits or fails (D121) | SC, LP | Large sampled instruments |
| `mesh-maps@1` | `material.node`, raster kinds in TC, `mesh.effect` | Baked mesh maps with provenance: curvature, occlusion, position, normal, thickness, id | TC, MC | Smart masks, edge wear |
| `canvas-read@1` | `paint.brush` | Read the preceding private step within the pickup footprint. The host stamps dabs | PC, TC | Mixer brushes, smudge |
| `pick3d@1` | `paint.brush`, `tool.pointer` | The surface hit under the pointer: position, normal, UV and part (D81) | TC | Projection painting, mesh picks |
| `async@1` | `table.function` | Pending state, completion by generation, cancellation | GC | Monte Carlo functions |
| `inline@1` | `text.completion` | Ghost text at the caret while typing | WC, MA | Code completion |
| `live@1` | `doc.checker` | Incremental checks on committed changes in a watched scope | DC, FG, WC, GC | Live preflight, design lint |
| `workspace@1` | Text and doc providers, `command`, `job` | Frozen, authorized members as one input. One native write destination, separate reviewed files (D151) | CA, CC, DC, GC, SO, WC | Compare, book-wide checks |
| `preview@1` | `command` | Staged live preview while its dialog, page or question is open; Cancel restores; OK commits once | All 22 | Filter dialogs |
| `prompts@1` | `command` | Point, distance and angle questions with frame and snap references, keyword options up to `prompt.keywords` (8) (D45, D81) | CC, SO, ST | Express Tools, Lee Mac |
| `batch@1` | `io.importer`, `io.exporter`, `command`, `job` (D99, X-005) | Item list, processing result per item, eligible checkpoint recovery, inert answers, current approval for headless runs | All 22 | Templater, PitStop Server, Image Processor |
| `chain@1` | `io.exporter` | Takes another exporter's staged output as its input (D75) | EC, FC, PC, LC, DC | Watermark, metadata policy, resize |
| `scripts@1` | `command`, `hook.event` | Runs a user script in the entry's interpreter; consent shows the script source and the entry's grants | None in core | Scripter, LISP consoles |
| `reactor@1` | `hook.event` | Withheld. Requires a typed draft with declared order, loop guard and one undo step | SO, VC | Associative text, parametric rules |
| `taps@1` | `ui.panel`, `ui.page`, `ui.status`, `ui.lane` | `cx.tap(spec)` on viewer output and audio buses at a reduced rate; needs `media.read` | EC, FC, PC, LC, SC | Scopes, vectorscopes |
| `view3d@1` | `tool.pointer`, `ui.overlay`, `geometry.snap`, `element.object`, `ui.panel`, `ui.page` | 3D view space: rays, picks on faces, edges and vertices, 3D handles | MC, TC, SO, CC, EC | Gizmos, UV tools |
| `entity@1` | `element.object` | Display representations per view and scale, explode to native geometry, style tables, ids with a generation; block insertions map grips, snaps and plot lists with no entry call | CC, SO | Walls, doors, ARCTEXT |
| `baseline@1` | `element.object`, `element.field` | Inline placement in a text line with ascent, descent and baseline | WC, DC, DK, NC | MathType inline |
| `shared@1` | `element.widget` | Ordered per-author records (D134) | FG, DK, NC for opaque records. FG and DK for public choice | Public polls, learning cards |
| `show@1` | `element.widget`, `element.object`, `element.chart`, `tool.pointer` | Audience-bound `ShowEvent` state in renders, one notification per admitted widget event and separate pointer admission (D147) | DK, FG, AC where offered | Quizzes, timers, presenter ink |

**Host widgets** for [ui.md](ui.md) section 3.5:

| Widget | What it shows | Plugin calls |
|---|---|---|
| `Preview` | `ui.preview(&Preview { source, overrides, region, scale })` with `PreviewSource::{Placement, Entry, Stack, Item, Plan, Child}`, on the GPU, with before and after split (D78) | None while playing; a turn on parameter change |
| `FrameViewer` | Frames of a clip with a host transport, zoom and pan; tools scoped to it | Gestures only |
| `Viewer3d` | Meshes, paths and points in 3D with host orbit, lights and picking | Picks only |
| `Spectrogram` | Time-frequency view of audio with selection by brush, lasso and box | Selection commits |
| `PianoRoll` | Notes with per-note lanes, selection and drag, in clip time | Commits only |

**Slots.** `workspace` (full-window `ui.page`), `clip-editor` (lanes and pages under one clip: SC, LP, FC) and
`instrument-window` (`audio.instrument` editors: SC, LP) are in spine §7 (D35). Dialogs use the `dialog` slot (D36).

**Document API features** this chapter relies on ([document-api.md](document-api.md)): `Publication` and `Receipt`
(D76); `table.fork` (D89); `tx.set_placement_data` and placement blobs (D59, D60); `tx.keys_shift` (X-083);
`ExpressionPlan` (D70); recorded question answers in macro steps (D18); `TextRange` and `DataLink` (D88); the
`page` family's print facts, structure, marks and signing state (D90).

## 4. Composition: building real products

A product is one package of entries that share code, presets, locales and placement data and never call each other;
the host composes them. G denotes graph, S shader, K Wasm kernel and N native.
These rows describe the ingredients a product would need. Apply [availability](#32-additions-and-the-extension-list)
per entry. Rows 2, 3 and 10 need withheld inputs for their full results. A separate host grant
cannot supply a missing projection.

| # | Product (reference class) | Entries by kind | Extensions | Path | Permissions |
|---|---|---|---|---|---|
| 1 | Glow (Sapphire Glow) | `raster.effect` glow; `asset.preset` ×40 | `anim@1` | G (threshold, blur pyramid, screen) + S for streaks | None |
| 2 | Particle system (Particular) | `raster.effect` and `raster.generator` particles; `ui.page` designer in `workspace` with `Preview`; `asset.preset` ×200 | `feedback@1`, `scene@1`, `layers@1`, `geometry@1`, `outputs@1` (depth), `gpu-compute@1`, `draw@1` where offered | S (compute; draws with `draw@1`) | `document.read` for scene data, `media.read` for extra layers, `common::OwnData` for designer edits |
| 3 | 3D renderer (Element 3D) | `raster.generator` scene; `ui.page` scene setup with `Viewer3d`; `asset.mesh` models; `io.importer` for OBJ and glTF into placement blobs | `scene@1`, `geometry@1`, `outputs@1` (depth, ids), `draw@1`, `gpu-compute@1` | S | `document.read` for scene data, `common::OwnData` for edits. The importer receives the picked file. Separate file reads require `files` |
| 4 | Optical-flow retimer (Twixtor) | `raster.effect` retime; `raster.effect` motion blur | `temporal@1`, `aux-channels@1` where offered, `outputs@1` (vectors) | G (host optical flow) + K | None |
| 5 | Planar tracker (Mocha) | `job` track writing placement data; `ui.page` workspace with `FrameViewer`; `tool.pointer` spline scoped to the viewer; `command` apply as keys, corner pin or mask; `raster.effect` insert | `batch@1`, `preview@1` | K (SIMD) in the job, G for the insert | `common::OwnFrames` and `common::OwnData` for the job; `document.edit` for the apply command |
| 6 | Keyer (Keylight) | `raster.effect` key | `outputs@1` (matte as coverage), `interact@1` | G + S | None |
| 7 | Denoiser (Neat Video) | `raster.effect` denoise; `job` profile writes placement data; `ui.page` profile editor with `Preview` | `temporal@1`, `gpu-compute@1` | S + K, N optional | `common::OwnFrames` and `common::OwnData` for the profile job |
| 8 | Film look and LUT pack (FilmConvert) | `color.transform` look, `raster.effect` grain and halation, `asset.lut` ×60, `asset.preset` ×60 | — | G (LUT3D, blur) + S | None; the LUT part installs with no prompt |
| 9 | Rigging toolkit (Duik) | `command` ×30 (bones, IK, controllers); `expr.function` ×12 (IK, springs); `motion.modifier` (follow-through); `ui.panel`; `tool.pointer` pose | `preview@1`, `anim@1` | Values | `document.read`, `document.edit` |
| 10 | Title template pack (Motion Bro titles) | `asset.template` ×80; `motion.modifier` ×6; `raster.generator` ×4 backgrounds; `asset.font` ×4 | `geometry@1` | G + values | None |
| 11 | Transition pack (Film Impact) | `raster.transition` ×30; `asset.shader` ×20 | `temporal@1` for motion-blur transitions | S | None |
| 12 | Retouching panel (Beauty Retouch) | `ui.panel`; `command` ×12 (frequency separation, dodge and burn layers); `asset.macro` ×6 | `preview@1` | App commands, `RasterSource` layers | `document.read`, `document.edit` |
| 13 | Luminosity-mask panel (TK9) | `ui.panel` with `Preview`; `command` ×20 (channel maths into masks via the image family); `asset.macro` | `preview@1` | G for mask previews | `document.read`, `document.edit` |
| 14 | Brush pack with an engine (Grutbrushes plus a bristle engine) | `asset.brush` ×120; `paint.brush` bristle (dab stage) and stabiliser (stroke stage) | `canvas-read@1` | K | None |
| 15 | RAW preset pack (VSCO-class) | `asset.preset` ×100 targeting develop settings; `raster.effect` film negative | `raw@1` | G | None |
| 16 | HDR merge (Photomatix) | `job` merge; `ui.page` options in the `dialog` slot; `raster.effect` tone map | `batch@1` | K + G | `media.read`, `document.edit` (new derivative) |
| 17 | Vector live-effect suite (Phantasm) | `vector.effect` sampled dots, `color.transform` point adjustments, `raster.effect` images, `asset.preset` | D111 pre-effect point for dots | K + graph | None |
| 18 | Dieline tool (Esko Studio) | `vector.generator` box templates; `command` set path roles; `ui.panel` flat proof and `doc.checker` dieline rules | No live check or 3D fold in VC | K | `document.read`, `document.edit`, `document.propose` |
| 19 | Design-token manager (Tokens Studio) | `ui.panel`; `command` apply set and swap mode; `io.importer` and `io.exporter` token JSON; `doc.checker` unused and broken aliases | `workspace@1` | Values | `document.read`, `document.edit`, `document.propose` |
| 20 | Accessibility checker (axe, PAC) | `doc.checker` with `common::Structure` and host contrast statistics; `color.transform` vision simulation; `ui.panel` report; `hook.check` before export | `live@1`, `workspace@1` | Values + G | `document.read`, `document.propose` |
| 21 | Writing assistant (Grammarly) | `text.checker`; `text.completion` tone rewrite; `ui.panel` side cards; `asset.dictionary`; `asset.model` | `inference@1`, `inline@1` | Host inference | `document.read`, `document.propose` |
| 22 | Reference manager (Zotero) | `cite.source` lookup with host insertion, formatting and refresh where offered | — | Values | `files` for picked library. No grant to edit clusters |
| 23 | Equation editor (MathType) | `element.object` equation; `element.field` inline equation; `ui.page` editor; `command` insert; `asset.font` math font | `baseline@1` | Values (layout in render through `cx.fonts()`) | `document.edit` for insert |
| 24 | Data connector with functions (Power Query plus XLL functions) | `data.connector` folder and file sources; `table.function` ×25; `ui.page` step editor with preview grid | `async@1` | Values | `files` |
| 25 | Chart pack (think-cell) | `element.chart` ×12 with native placement and parameter inspector | `show@1` | Values | Bound series only. Guest insertion and mark edits missing |
| 26 | Preflight suite (PitStop) | `doc.checker` with staged fixes the app applies; `hook.check` before export; `asset.preset` profiles ×20; `command` batch fixes; `job` report | `live@1`, `batch@1` (command, job) | Values | `document.read`, `document.propose`, `document.edit` (batch fix command) |
| 27 | Parametric EQ (Pro-Q) | `audio.effect` EQ; `ui.inspector` editor with `Spectrum` and curve canvas | `sidechain@1`, `telemetry@1`, `modulation@1`, `anim@1` | K (SIMD in the callback) | None |
| 28 | Wavetable synth (Serum) | `audio.instrument`; `ui.page` in `instrument-window`; `command` import wavetable into placement data; `asset.bank` | `note-expression@1`, `multi-out@1`, `modulation@1`, `telemetry@1` | K | `files::Open` for the picked wavetable and `common::OwnData` for the bound placement |
| 29 | Sampler with a large library (Kontakt) | `audio.instrument`, `ui.page` editor and `asset.bank`. Neither audio host offers instrument scripts | `streaming@1`, `multi-out@1`, `note-expression@1` | K | A session entry needs `common::OwnData` for `tx.bind_streams` and the supplying file grants for external samples |
| 30 | Pitch-correction clip editor (Melodyne) | `audio.effect` render; `job` note analysis into placement data; bound `ui.page` with `PianoRoll` and optional `ui.lane` marks; `command` correct to scale | `clip@1`, `telemetry@1` | K + host FFT | `common::OwnFrames` and `common::OwnData` for the job (X-068) |
| 31 | CAD toolset (Express Tools) | `command` ×40; `element.object` entities; `geometry.snap`; explicit rebuild command while reactors are withheld; `asset.snippet` block library | `prompts@1`, `entity@1` | Values | `document.read`, `document.edit` |
| 32 | Material node pack (Dete Node Pack) | `material.node` ×10; `asset.snippet` graph fragments; `asset.preset` | `mesh-maps@1` | G + S | None |
| 33 | Texture baker (sbsbaker) | `job` over scoped meshes, `ui.page` settings, `io.exporter` map set | `batch@1` | Bounded guest computation or classified TC `bake.run` | `document.read`, `document.edit` for map adoption, `files` outside the slot |
| 34 | Gear generator (FMGears, Helical Gear) | `cad.feature` gear; `command` insert, asking node picks for the axis and seat face; `ui.inspector` gear table; `asset.preset` standard modules | — | K (tooth profile) + G (`cad` modelling nodes) | None for the feature; `document.edit` for the insert command |
| 35 | Imposition (Quite Imposing-class) | `io.exporter` returning `FamilyPlan::Imposition` over the resolved page display list; `ui.page` in the export page slot with `Preview` of `PreviewSource::Plan`; `asset.preset` sheet layouts | — | Values | None: the host's PDF writer executes the plan |

## 5. Traceability: the 141 workflow kinds

Every workflow kind of [requirements.md Part 1](research/requirements.md#part-1--catalogue-of-plugin-kinds), mapped to
the kinds and extensions that implement it. Status: **Covered** only where a named contract in some chapter backs
it; **Loss**: covered with the named loss; **After core**: the contract is here, the permission it needs ships after
the core; **Not covered** with the reason.

| K | Workflow kind | Implemented by | Status |
|---|---|---|---|
| K01 | Pixel filter | `raster.effect` | Covered |
| K02 | Generator | `raster.generator` | Covered |
| K03 | Transition | `raster.transition` | Covered |
| K04 | Temporal and feedback effect | `raster.effect` + `temporal@1` or `feedback@1` | Covered; still-image hosts report the extension missing |
| K05 | Retime, interpolation, motion blur | `raster.effect` + `temporal@1`, `aux-channels@1`, `outputs@1`; host optical flow | Loss: flow quality is the host kernel's unless the author ships shader or native flow |
| K06 | Keyer, matte, roto | `raster.effect` + `outputs@1` (coverage taken by reference), `interact@1`; roto as `tool.pointer` + `command` writing masks | Covered |
| K07 | Tracker, stabiliser, solve | `job` + `ui.page` workspace with `FrameViewer` + `tool.pointer` + `command`; track data as placement data | Covered |
| K08 | Colour grade, LUT, film look | `color.transform` + `asset.lut` + `asset.preset` | Covered |
| K09 | Scopes, monitors, proof views | `ui.panel` + `taps@1` + host `Scope`, soft proof as `color.transform` in proof slots | Loss for scopes of private drafts (D119) |
| K10 | Particles and simulation | `raster.effect` or `raster.generator` + `feedback@1`, `scene@1`, `layers@1`, `geometry@1`, `gpu-compute@1` (with `Op::Sort/Bin/Scan`), `draw@1`; Newton-class as `job` + `command` | Loss. Scene and geometry inputs withheld. Instanced mesh draws need `draw@1`, offered only by EC; elsewhere sprites and points through compute |
| K11 | 3D and camera-aware effect | `raster.generator` or `raster.effect` + `scene@1`, `geometry@1`, `outputs@1`, `draw@1`; `asset.mesh` geometry | Loss. Scene and geometry inputs withheld. Vertex draws and depth need `draw@1`, offered only by EC; ray queries wait for the reserved `rays@1` (D83) |
| K12 | Deep, AOV, Cryptomatte | `raster.effect` + `aux-channels@1` | Loss. Flat planes and ID coverage only, no deep sample lists |
| K13 | Restoration, denoise, upscale, inpaint | `raster.effect` + `temporal@1`, `inference@1` with an `asset.model` or `.craftmodel` pack; `job` for profiles; upscale as a `command` making a derivative or `extent@1` in export-only slots | Loss: refuse outside-profile graphs and unproved tile joins (D123) |
| K14 | Compound effect builder | `raster.effect` or `raster.transition` + `nest@1`, `Compound` and `Published` (D129), `ui.page` workspace with `NodeGraph` and `Preview` under `common::OwnData` | Loss: declared image children only. No independent child clock, feedback or peer package. Outer transitions mix the two sides |
| K15 | Adjustment layer, smart filter | `raster.effect` bound to the host stack slots | Covered |
| K16 | Selection and mask generator | Live: `raster.effect` with a coverage-only output and `Coverage::{Selection, Mask}` inputs (D80); baked: `command` (image family masks and channels) + `ui.panel`; `asset.macro` | Covered |
| K17 | RAW develop stage and recipe | Stage: `raster.effect` + `raw@1`. Recipe: `command` on develop settings + `batch@1` | Covered |
| K18 | Multi-image merge and sheet | `job` + `batch@1` making one derivative | Covered |
| K19 | Expression function and library | `expr.function`; library as `asset.snippet` | Covered |
| K20 | Keyframe assistant | `command` (motion family) + `ui.panel` | Covered |
| K21 | Rig and controller | `command` + `expr.function` (`ExpressionPlan`, D70) + `motion.modifier` + `tool.pointer` | Loss: requires an expression grammar (EC, FG, MC, CC, SO). AC samples eases only |
| K22 | Shape and text animator | `motion.modifier` | Loss. Unit deltas work on paper, additional outlines lack an input binding |
| K23 | Title and motion template | `asset.template` + optional `raster.generator`, `motion.modifier` | Covered |
| K24 | Caption, subtitle, transcript | `io.importer`, `io.exporter`, `job` + `inference@1` with a speech model in `craft-nn-1` (D66), `ui.panel`, `command` | Loss: existing captions can be edited. Fresh speech requires a qualified front end, split decoding and time alignment |
| K25 | Timeline edit tool | `command` (timeline family) + `tool.pointer` + `job` | Covered |
| K26 | Marker, cue, audio-driven timing | `job` analysis + `command` mapping to markers, keys or steps | Covered |
| K27 | Frame, exposure, symbol tool | `command` + `ui.panel` | Covered |
| K28 | Playback script and interaction | `element.widget` + `show@1`; records per author (D87) | Loss: the widget runs only where its package is installed and on; others see the saved fallback |
| K29 | Vector live effect | `vector.effect` | Covered |
| K30 | Path operation | `command` (vector family) | Covered |
| K31 | Vector drawing and editing tool | `tool.pointer` | Covered |
| K32 | Pattern, symmetry, scatter, hatch | `vector.generator` or `vector.effect` live; `command` baked | Covered |
| K33 | Object generator | `vector.generator`, `command`, `element.object` | Covered |
| K34 | Guides, grids, dimensions, labels | `command` for guides; `element.object` (+ `entity@1` in CAD) for associative dimensions; `ui.overlay` | Covered |
| K35 | Styles, variables, tokens, components | `ui.panel` + `command` + `io.importer`, `io.exporter` + `doc.checker` | Loss: edits are app commands until two apps share a styles family; no plugin network for sync (D67) |
| K36 | Packaging, dieline, fold | `vector.generator` + `command` + `doc.checker` | Loss: VectorCraft lacks fold adjacency and textured scene bindings |
| K37 | Trapping, separations, inks | `job` + `element.object` trap layer + `ui.panel` + `doc.checker` | Loss: no certified trap from a process preview |
| K38 | Map and GIS | `io.importer` + `command` + `element.object` + `data.connector` | Loss: no plugin network for remote map services (D67) |
| K39 | Font and glyph tool | `command` (vector family glyph outlines) + `cx.fonts()` + `element.object`; `asset.font` for package fonts (D91, X-008) | Loss: system-wide font activation is host-only |
| K40 | Diagram and connector | `element.object` + `tool.pointer` + `command` + `io.importer` | Covered |
| K41 | Material graph node | `material.node` | Covered |
| K42 | Texture, mask, smart material | `material.node` or `raster.effect` + `mesh-maps@1`. MaterialCraft graph packs use `asset.template`, TextureCraft layer subtrees use `asset.snippet` | Covered |
| K43 | Baker | `job` over authorized meshes or TC `bake.run` | Loss: no shared ray service or editable cage-correction binding |
| K44 | Brush, brush engine, paint tool | `asset.brush`, `paint.brush` stroke and dab stages + `canvas-read@1` | Loss: the host stamps dabs. No arbitrary tile writer or independent material lanes per dab |
| K45 | Mesh, UV, geometry operation | `mesh.effect` with validated remaps | Loss: replacing an in-use mesh with painted UVs needs host reprojection |
| K46 | Viewport shader and 3D preview | `asset.shader` with the `surface` interface | Loss: no painted-channel samplers or light list |
| K47 | Graph authoring aid | `command` (graph family) | Covered |
| K48 | Texture-set and layer-stack operation | `command` over a scoped stack | Loss: texture set, tile and instance policy still require app operations with verified schemas |
| K49 | Material publish and export preset | `io.exporter` + `asset.preset` | Covered |
| K50 | Audio effect | `audio.effect` | Covered |
| K51 | Instrument | `audio.instrument` + `note-expression@1`, `multi-out@1`, `streaming@1` | Covered |
| K52 | MIDI and note effect | `note.effect` for compiled transforms | Loss. No user script in the callback |
| K53 | Piano-roll and pattern tool | `command` (audio family notes) + `preview@1` | Covered |
| K54 | Clip-attached processor | `audio.effect` + `clip@1` + `job` and a bound `ui.page` | Covered |
| K55 | Offline audio process, restoration | Host offline render of an admitted `audio.effect` | Loss. A Job cannot adopt new editable audio buffers |
| K56 | Audio analysis | `job` returning typed artifacts + `command` mapping | Covered |
| K57 | Meter and analyser | `audio.effect` + `telemetry@1` + view with `Meter`, `Spectrum` | Covered |
| K58 | Spatial and surround | `audio.effect` + `spatial@1` | Loss. Matched surround or ambisonic layouts only. [Moving objects](needs/checks/audio-workflows.md#three-distinctions-that-change-the-test) lack a typed trajectory event and delivery route |
| K59 | Modulator and automation source | `note.effect` + `control-out@1`; targets through `modulation@1` | Loss: visual hosts do not offer modulation links in v1 |
| K60 | Chain host, rack, modular | Racks are host chains of installed entries; raster compounds use `nest@1` | Loss: no audio `nest@1` (D84); children are installed entries, never foreign plugins (D86) |
| K61 | Routing, sync, external I/O | `audio.effect` + `sidechain@1`, `multi-out@1` | Loss: hardware ports and network sync are host-only |
| K62 | Slicer and sample tool | `job` + `command` + `ui.panel` with `Waveform`; zone maps into instrument placement data | Covered |
| K63 | Text checker | `text.checker` | Covered |
| K64 | Rewrite, translate, generate | `text.completion` + `inference@1` | Loss: no plugin network for cloud models (D67) |
| K65 | Citation and reference manager | `cite.source` with host references | Loss. No guest cluster formatter or desktop library link (D67) |
| K66 | Field, live object, equation, form | `element.field`, `element.object` + `baseline@1`; math fonts as `asset.font` through `cx.fonts()` (D91) | Covered |
| K67 | Template, snippet, content library | `asset.template`, `asset.snippet`, `asset.source` | Covered |
| K68 | Structure builder | `command` + `element.field` generated ranges | Covered |
| K69 | Compare, diff, history | `job` + `workspace@1` + `ui.panel` + `command` | Covered |
| K70 | Comment, review, approval | `command` + `ui.panel` on host annotations; review files through `io.importer` and `io.exporter` | Loss: no plugin network for service sync (D67) |
| K71 | Redaction and sanitise | `job` + `doc.checker` + `page.marks()`; the removal is a host action with a report (D90) | Covered |
| K72 | Accessibility checker and aid | `doc.checker` + `live@1`, `media::Stats` for contrast and a separate `color.transform` | Loss: structure and annotation support varies by host. See FigCraft T24 |
| K73 | Data merge, variable publishing | `data.connector` + `element.field` + `job` + `batch@1`; `TextRange` with `DataLink` (D88) | Loss: database servers need `native`; no plugin network (D67) |
| K74 | Find and replace engine | `command` + `asset.preset` saved queries + `ui.panel` | Covered |
| K75 | OCR and handwriting | `cx.recognise(raster)` host service where the host has a recognition model (PD); elsewhere `job` + `inference@1` + `asset.model` (D91) | Loss: raster words do not recognize stroke order or produce editable math |
| K76 | Signing, encryption, rights | Not a kind (§7); a `command` starts `cx.host_flow(Flow::Sign)` and reads `page.signing_state()` (D90) | Not covered as plugin code, by decision |
| K77 | Formula function | `table.function` + `async@1` | Loss: no plugin network for market data (D67) |
| K78 | Data connector and query | `data.connector` (`Connector { schema, pull }`) | Loss: database servers need `native`; no plugin network (D67) |
| K79 | Chart type | `element.chart` | Loss. Host-bound rendering without guest mark edits |
| K80 | Solver, simulation, statistics | `job` + `table.fork` + `table::Trials` (D144) | Loss: private native trials exclude dynamic dependencies, iterative models and other entries |
| K81 | Audit and dependency trace | `doc.checker` + `ui.overlay` | Covered |
| K82 | Range and table utility | `command` + `batch@1` | Covered |
| K83 | Metadata, attribute, keyword | `command` + `ui.inspector` + `batch@1` | Covered |
| K84 | CAD command | `command` questions + `prompts@1`, answers recorded | Covered |
| K85 | Object snap, pick filter, grip | `geometry.snap` and element grips | Loss. No guest pick filters |
| K86 | Custom entity | `element.object` + `entity@1` | Covered |
| K87 | Constraint, rule, reactor | Native constraint or explicit rebuild | Loss. No guest draft reactor |
| K88 | Feature generator, standard parts | `cad.feature` (named topology in, exact host operations out) + `command` insert with node picks | Covered |
| K89 | Nesting and sheet layout | `job` with committed checkpoints and Keep on cancellation, `io.exporter` returning `FamilyPlan::Placement` with unplaced quantities (D75) | Covered |
| K90 | CAM, toolpath, cut plan | `job` prepares candidates. An `io.exporter` returns `FamilyPlan::Toolpath` or `FamilyPlan::Placement`. A post consumes the reviewed `cad::Toolpath` and stages bytes (D75) | Loss: machine connection is host-only |
| K91 | BOM, schedule, extraction | `command` + `element.object` table + `io.exporter` | Covered |
| K92 | Point cloud and scan | `element.object` + `entity@1` + `FileRef::read(range)` (D63) | Loss: level-of-detail streaming runs in the plugin; no host point-cloud engine |
| K93 | Discipline toolset | A package of `command`, `element.object`, `hook.event`, `doc.checker` and assets | Loss. Composition inherits K87 and K127 |
| K94 | Design automation, configurator | `job` + `batch@1` + `ui.page` | Covered |
| K95 | Preflight rule and profile | `doc.checker` + `hook.check` + `asset.preset` | Covered |
| K96 | Imposition | `io.exporter` returning `FamilyPlan::Imposition`, previewed as `PreviewSource::Plan` (D148) | Loss. Native sheet output only. No editable imposed document follows from the plan |
| K97 | PDF page and document tool | `command` + `batch@1` | Covered |
| K98 | Plot, print, RIP | `asset.preset` page setups and plot styles; element plot display lists; `command` starts the host print | Loss: devices are host-only |
| K99 | Colour management, profiles | `command` + `color.transform` + `asset.palette` | Loss: measuring devices are host-only |
| K100 | Command and action | `command` | Covered |
| K101 | Macro, recorder, script runner | `asset.macro` typed steps (D94) | Loss. Script execution deferred under O4 |
| K102 | Batch and headless run | `batch@1` on importers, exporters, commands and Jobs | Covered |
| K103 | Event hook, reactor, scheduled task | `hook.event`, `hook.timer`, `hook.check` | Loss. No in-draft rules or delegated Job starts |
| K104 | Organiser | `command` + `job` + `batch@1` | Covered |
| K105 | Search, select similar, duplicates | `command` + `ui.panel`; indexes in the package store (`cx.store(..).index()`, D65) | Covered |
| K106 | Report, statistics, inventory | `job` + `io.exporter` + `ui.panel` | Covered |
| K107 | Catalogue and collection action | `command` + `batch@1` | Covered |
| K108 | Message-context action | `command` + `ui.panel` | Loss: no plugin network for CRM and ticket services (D67) |
| K109 | Mail rule, auto-reply, calendar | `asset.preset` for local classification, `hook.event` for an admitted trigger | Loss. Only detached local effects. No invitation, automatic reply, sync or remote meeting service (D149) |
| K110 | Dock panel | `ui.panel` | Covered |
| K111 | Inspector and property section | `ui.inspector` | Covered |
| K112 | Viewport tool | `tool.pointer` | Covered |
| K113 | Overlay, decoration, HUD | `ui.overlay`; item badges as `ui.decorations` | Covered |
| K114 | Dialog, wizard, form | `ui.page` in the dialog slot; generated forms | Covered |
| K115 | Toolbar, menu, shortcut set | Manifest placements; `asset.keymap` | Covered |
| K116 | Theme, workspace, preference set | `asset.theme`, `asset.workspace`, `asset.preset` | Covered |
| K117 | Colour picker, palette, swatch | `ui.panel` with canvas + `asset.palette` | Covered |
| K118 | Collaborative widget | `element.widget` + `shared@1`, records per author (D134) | Loss: public single choice can use native totals. Arbitrary merged artwork can be stale |
| K119 | Show-time and presenter | `element.widget` + `show@1` (`ShowEvent::{Visit, Reveal}`, tool admission) | Loss: no audience input from phones (`network`, `local-service`, D67) |
| K120 | Alternate viewer, navigator | `ui.panel` | Loss: cannot replace the main canvas, by decision |
| K121 | Importer | `io.importer` | Covered |
| K122 | Exporter | `io.exporter` | Covered |
| K123 | Codec and format | `io.codec` | Loss: each direction, layout, calibration and codec must qualify. Native requires a separate helper proof |
| K124 | Render-queue output, publish | `io.exporter` in the queue slot; `tx.enqueue(RenderRequest)` with stamped `RenderNotice` records (D186); `hook.event` after export | Loss: no plugin network for upload (D67) |
| K125 | Live link, round trip | Host `transfer` between Craft apps; host "Edit in" through `cx.edit_in(file_type, EditMode)` (D92); `io.exporter` and `io.importer` with stable ids | Covered |
| K126 | Preset pack | `asset.preset` | Covered |
| K127 | Asset library and browser | Local `asset.source` + `ui.panel` (D95) | Loss: no plugin network for online catalogues (D67) |
| K128 | Data-only content pack | `asset.*`, including `asset.font`, `asset.mesh`, `asset.bank` | Loss: multi-GB libraries live outside the package, in a content root or sound pack |
| K129 | Lint and findings provider | `doc.checker`, `text.checker` | Covered |
| K130 | Measure and readout | `ui.status`, `ui.overlay`, `command` | Covered |
| K131 | Control surface, controller script | `hook.event` on device events + `command` + `scripts@1`; `device.script` reserved | After core: needs `devices` (D69) |
| K132 | Hardware device I/O | Not a kind (§7) | Not covered: devices belong to the host |
| K133 | Companion and remote app | Not a kind (§7) | Not covered: host-owned remote protocol |
| K134 | External service connector | `data.connector`, `asset.source`, `command` with `network` | Not covered: the broker contract is fixed and refused until the owner opens it (D67) |
| K135 | AI and ML model runner | `asset.model` + `inference@1` (`craft-nn-1`) | Loss: no generic model runner, native bypass or audio insert service |
| K136 | Agent, MCP, scripting bridge | Host-owned (§7); every `command` appears there with its descriptor | Covered by the host |
| K137 | Pipeline and vault integration | `hook.event`, `hook.check`, `command`, `io.exporter` | Loss: no plugin network for server check-in (D67) |
| K138 | Foreign plugin host | — | Not covered: no old-plugin compatibility (owner) |
| K139 | Network sync, co-authoring | Not a kind (§7) | Not covered: host service |
| K140 | Language tooling, code generation | `text.checker`, `text.completion` + `workspace@1`, reviewed project patch | Loss. No general source editor, external language process or unreviewed writes |
| K141 | Plugin developer tooling | `craft-plugin-test`, `craft-ext` | Not a kind: SDK requirement |

[D123](needs/checks/model-contract.md) moves K24 and K75 to Loss. The [geometry review](needs/checks/geometry-contract.md) moves K36, K43–46
and K48 to Loss. Count the stated limits on K09, K72 and K118 as losses too.
D144 moves K80 to Loss. D180 narrows K12, K22, K52 and K55. Count K96 as a loss for the editable document in [DC019](needs/checks/designcraft-workflows.md).
D181–182 narrow K79, K85, K87, K93, K101 and K103. Count a composition's required losses too.
The totals are **74 covered** including K136 by the host, **59 with a named loss**, 1 after core (K131), 6 not covered
(K76, K132, K133, K134, K138, K139) and 1 outside the kind list (K141). Revision 2 re-marked K14, K21 (to Loss), K24, K66, K125 (to Covered), K134 (to Not covered), and
re-based K16, K39, K71, K72, K75, K80, K89, K90, K92 and K96 on the decisions that now define them.

## 6. Cross-app portability

● means the app plan hosts the kind, with the overrides of D66, D86 and D95. Rows with the same hosts are grouped.
`n` is the number of hosts. `cad.feature` runs in one app (SO). `table.function`, `material.node`,
`audio.instrument` and `note.effect` stay in two apps; the other code kinds target three or more. Asset kinds are
in §2.13.

| Kind | EC | FC | PC | VC | FG | AC | LC | MC | TC | SC | LP | WC | DC | GC | DK | PD | CC | SO | ST | MA | NC | CA | n |
|---|:-:|:-:|:-:|:-:|:-:|:-:|:-:|:-:|:-:|:-:|:-:|:-:|:-:|:-:|:-:|:-:|:-:|:-:|:-:|:-:|:-:|:-:|--:|
| `raster.effect` | ● | ● | ● | ● | ● | ● | ● | ● | ● |   |   |   | ● |   | ● |   | ● |   | ● |   |   |   | 13 |
| `raster.generator` | ● | ● | ● |   | ● | ● |   | ● | ● |   |   |   |   |   |   |   |   |   |   |   |   |   | 7 |
| `raster.transition` | ● | ● |   |   | ● |   |   |   |   |   |   |   |   |   | ● |   |   |   |   |   |   |   | 4 |
| `raster.blend` | ● | ● | ● |   | ● | ● |   | ● | ● |   |   |   | ● |   |   |   |   |   |   |   |   |   | 8 |
| `color.transform` | ● | ● | ● | ● | ● | ● | ● | ● | ● |   |   |   | ● |   |   |   |   |   |   |   |   |   | 10 |
| `vector.effect`, `vector.generator` | ● |   |   | ● | ● | ● |   | ● |   |   |   |   | ● |   | ● |   | ● | ● | ● |   |   |   | 10 |
| `mesh.effect` |   |   |   |   |   |   |   | ● | ● |   |   |   |   |   |   |   |   | ● |   |   |   |   | 3 |
| `cad.feature` |   |   |   |   |   |   |   |   |   |   |   |   |   |   |   |   |   | ● |   |   |   |   | 1 |
| `material.node` |   |   |   |   |   |   |   | ● | ● |   |   |   |   |   |   |   |   |   |   |   |   |   | 2 |
| `paint.brush` |   |   | ● |   |   | ● |   |   | ● |   |   |   |   |   |   |   |   |   |   |   |   |   | 3 |
| `motion.modifier` | ● | ● |   |   | ● | ● |   |   |   |   |   |   |   |   | ● |   |   |   |   |   |   |   | 5 |
| `expr.function` | ● |   |   |   | ● | ● |   | ● |   |   |   |   |   |   |   |   | ● | ● |   |   |   |   | 6 |
| `table.function` |   |   |   |   |   |   |   |   |   |   |   |   | ● | ● |   |   |   |   |   |   |   |   | 2 |
| `audio.effect` | ● | ● |   |   |   | ● |   |   |   | ● | ● |   |   |   |   |   |   |   |   |   |   |   | 5 |
| `audio.instrument`, `note.effect` |   |   |   |   |   |   |   |   |   | ● | ● |   |   |   |   |   |   |   |   |   |   |   | 2 |
| `text.checker` | ● | ● |   | ● | ● | ● |   |   |   |   |   | ● | ● | ● | ● | ● | ● | ● |   | ● | ● | ● | 15 |
| `text.completion` | ● | ● |   |   | ● | ● |   |   |   |   |   | ● | ● | ● | ● |   |   |   |   | ● | ● | ● | 11 |
| `doc.checker` | ● | ● |   | ● | ● | ● | ● | ● | ● |   |   | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | 19 |
| `geometry.snap` | ● | ● |   | ● | ● | ● |   |   |   |   |   |   | ● |   | ● |   | ● | ● | ● |   |   |   | 10 |
| `cite.source` |   |   |   |   |   |   |   |   |   |   |   | ● | ● |   | ● |   |   |   |   |   | ● |   | 4 |
| `asset.source` | ● | ● |   | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● |   | ● | ● | ● | ● | ● | ● | 20 |
| `data.connector` | ● | ● |   | ● | ● | ● |   |   |   |   |   | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | 16 |
| `io.importer` | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | 22 |
| `io.exporter` | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● |   | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | 21 |
| `io.codec`, `io.preview` | ● | ● | ● | ● | ● | ● | ● | ● | ● |   |   |   | ● |   | ● |   | ● | ● | ● |   |   |   | 14 |
| `ui.decorations` | ● | ● |   |   | ● | ● | ● | ● | ● |   |   | ● |   | ● |   | ● | ● | ● |   | ● | ● | ● | 15 |
| `command`, `ui.panel`, `ui.inspector`, `ui.param`, `ui.page`, `job`, `hook.event` | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | 22 |
| `ui.status`, `ui.overlay`, `hook.check` | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● |   | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | 21 |
| `ui.lane` | ● | ● |   |   | ● | ● |   |   | ● | ● |   |   | ● |   | ● |   |   |   |   |   |   |   | 8 |
| `tool.pointer` | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● |   | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● |   | 20 |
| `hook.timer` | ● | ● | ● | ● | ● | ● | ● | ● | ● |   |   |   | ● |   | ● |   | ● |   |   |   |   |   | 12 |
| `element.object` | ● | ● | ● | ● | ● | ● |   | ● | ● |   |   | ● | ● | ● | ● | ● | ● | ● |   |   | ● |   | 16 |
| `element.field` | ● | ● |   | ● | ● | ● | ● |   |   |   |   | ● | ● |   | ● | ● | ● | ● |   |   | ● |   | 13 |
| `element.widget` |   |   |   |   | ● | ● |   |   |   |   |   | ● |   | ● | ● |   |   |   |   |   | ● |   | 6 |
| `element.chart` | ● | ● |   | ● | ● | ● |   |   |   |   |   | ● | ● | ● | ● |   | ● | ● |   |   |   |   | 11 |

**The most valuable portable kinds** (same bytes in three or more apps), ranked by reach times plugin value:

| Rank | Kind | Apps | Why it matters | Proof to run first |
|---|---|---|---|---|
| 1 | `raster.effect` | 13 | The largest plugin catalogue (Sapphire, Universe, Nik, Topaz) reaches every image app | One grain effect in EC, FC, PC, LC and DK (B01) |
| 2 | `text.checker` | 15 | One house-style checker covers documents, mail, slides, labels and captions | One checker in WC, MA, DK, FG, FC (B02) |
| 3 | `color.transform` | 10 | Looks and LUT packs grade the same in every app and export as LUTs | One look in LC, FC, EC (B03) |
| 4 | `doc.checker` | 19 | Preflight, accessibility and brand rules once for the suite | One accessibility checker in WC, DC, FG |
| 5 | `command` on a shared family | 22 | Rename, align, ease, ripple work wherever the family exists | Prefix names in EC, PC, VC ([document-api.md §1](document-api.md#1-one-document-three-ways-to-work)) |
| 6 | `element.chart` | 11 | One chart type in workbooks, slides, documents and layouts, live across apps | GC range driving a DK chart (B04) |
| 7 | `data.connector` | 16 | One source feeds tables, merges and catalogues | One CSV folder source in GC, WC, DC |
| 8 | `vector.effect` and `vector.generator` | 10 | Live vector effects across vector, layout, design, CAD and motion | One halftone in VC, FG, DC |
| 9 | `io.importer` and `io.exporter` | 22 and 21 | A format written once serves every app with the family | One SVG importer in VC, FG, DC |
| 10 | `text.completion` | 11 | One rewrite provider for every text surface | One local-model rewriter in WC, MA, DK |
| 11 | `asset.*` | 22 | Zero-prompt content: presets, LUTs, palettes, templates, fonts | One palette pack in the 18 listed palette hosts |

## 7. What is deliberately not a kind

The host owns these. A plugin may ask for them through a host flow or see their results; it never implements them.

| Not a kind | Why | Plugin-facing edge |
|---|---|---|
| Consent, grants, the Plugins window | Trust cannot be delegated to the code being trusted | None; consent sheets are never replaceable |
| Saving, autosave, undo history | The app's atomic writer and history are the only source of truth | Transactions, placement data and blobs |
| Sending mail, posting, uploading | Outward actions need the user's explicit act in host UI | A `command` may prepare a draft; a `hook.check` before send answers as advisory data with no transaction or confirmation route (D19); the host sends |
| Signing, encryption, sensitivity labels | Keys never enter a guest | `cx.host_flow(Flow::Sign)` and `page.signing_state()` (D90) |
| Licence checks | The host verifies a `.craftlicence` | `cx.entitlement()` (D68) |
| Printing, plotting, cutting, device output, hardware I/O | Drivers and devices are platform code | `asset.preset` setups; element plot display lists; `io.exporter` family plans the host's writer executes; `device.script` reserved (D69) |
| Network sockets | No plugin network; the broker contract is fixed and refused (D67) | None in the core |
| Launching programs | Plugins never name executables or arguments | Host "Edit in": `cx.edit_in(file_type, EditMode)` (D92) |
| System-wide font activation | A side effect outside the document | `asset.font` registers for the session; `cx.fonts()` resolves (D91) |
| Foreign plugin hosting (VST, AU, OFX, 8bf) | Excluded across all runtimes, including scanning, wrappers and export as a foreign plugin (D163) | None |
| Agent and automation bridge, companion remote protocol | One host-owned bridge for the suite | Commands appear with their typed descriptors |
| Collaboration sync and presence | A host service shared by all documents | Read-only presence; `shared@1` merges per author |
| Colour management engine, text recognition, inference runtime, text shaping | Host services (D91, D123) | Graph nodes and service calls (`inference.infer`, `cx.recognise`, `cx.fonts()`); speech recognition is a plugin model on `inference@1` |
| Scheduling, threads, GPU devices | One scheduling authority | Plans and declared budgets |
| Replacing the main canvas, viewer or timeline | The editor's core surface must stay the host's | `ui.page` workspaces, `ui.panel` viewers, a panel may seek the main viewer (D98) |

**Assets, not code.** Presets, LUTs, palettes, gradients, brushes (tips and dynamics), patterns, templates, themes,
workspaces, keymaps, shaders with a declared interface, dictionaries, snippets, macros, models, meshes, banks, fonts
and locales are data. So are CSL styles, preflight profiles, plot styles, mail rules and token files: each is an
`asset.preset` whose target is the entry or host feature that reads it. A package of only assets installs with no
prompt and runs no code.

## 8. Versioning and conformance

### 8.1 Version rules

| Change | Kind version | Extension version |
|---|---|---|
| Ignorable field with a frozen default appended to a record marked open in the registry under [engine §7.5](engine.md#75-control-message-encoding) | Minor | Minor |
| Any field added to a fixed record, including every compute request | Major | Major |
| Additional phase or capability | Separate extension with its own minimum | Minor for compatible additions invisible to old consumers, otherwise major |
| New capability that changes meaning, or anything an old entry must handle | New extension, or major | Major |
| Removed or renamed field, changed unit, changed buffer layout, changed default | Major | Major |
| New host-kernel node in the graph library | Library minor; entries using it declare the minimum | — |

- An entry declares the kind at `@major.minor`; a slot offers `@major.minor`. Binding needs equal majors and slot
  minor ≥ entry minor. The same rule holds for each extension.
- Under the [proposed O2 window](tooling.md), retain a kind major for 24 months after its successor
  ships. Keep older placements inert when their exact driver or eligible binding is unavailable.
- Moving a feature from an extension into the core is a major of the kind. Until then the extension stays.
- Extension names are never reused for a different meaning. Keep retirement status separate from the
  frozen registry definition. A reserved name such as `rays@1` binds nothing.
- A kind major never converts saved state implicitly. Use [host lane maps and optional pure private conversion](persistence.md#one-upgrade-plan).

### 8.2 Conformance suite

`craft-plugin-test` holds the suite; `craft-ext test` runs the entry side; the adapter's CI runs the host side. The
structure is generated from the registry, so a kind or extension without cases fails the registry check.

```text
conformance/
  <kind>/
    host/        cases an adapter must pass for every slot of this kind
    entry/       cases an entry must pass against the fake host
    fallback/    the persistence.md §4 row, missing, off, failed, other digest
    perf/        budget measurements for the kind's class
  ext/<extension>/host/ and ext/<extension>/entry/
  shared/
    processor/   tile invariance, region, determinism, cache key, no host calls, probe rounds, output grid
    audio/       allocation, latency, block sizes, note identity, deadline, late block, trap, next-block control
    session/     revocation, stale snapshot, one transaction, cancel, recorded answers, staleness stamp
    job/         unit budget, checkpoint, resume with fresh handles, partial result
    view/        idle cost, key stability, placeholder
```

The shared audio cases follow §2.5. A late block retains its result. A trap bypasses the placement and
counts against `audio.traps`. Every case needs a fresh
worker per case, shuffled order, a known-bad entry that must fail it (a broken restore, an out-of-region write, an
allocation in `process`), and results recorded against the exact package digest, kit revision and app revision.
Each kind section in §2 lists its first cases; the suite holds all of them. A slot is offered only after its host
cases pass in that app's CI.

## Decisions after the first review

D100 permits SolidCraft alone to host `cad.feature` in v1. [Persistence §4](persistence.md#4-fallbacks-by-kind)
governs saved geometry and dependent output. D103 permits staged read-back and an app-specific paper-space
slot. No visual host offers modulation links. [Appendix A](00-spine.md#appendix-a-kind-names-version-1)
lists kinds and points to §3.2 for extensions.
