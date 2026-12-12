# Kinds

12 December 2026 · Design specification · Owns every contract named in [spine Appendix A](00-spine.md#appendix-a-kind-names-version-1)

Nothing in this chapter is built yet. It specifies the shared contracts that let one entry run in several Craft apps:
how a kind is defined, versioned, extended and matched to an app's slots; the contract of each kind; the extensions
that carry the hard cases; how kinds combine into real products; and the proof that the 141 workflow kinds of
[requirements.md](research/requirements.md) are covered. It uses the spine's words exactly. Parameters and views come
from [ui.md](ui.md), documents from [document-api.md](document-api.md), saved records and fallbacks from
[persistence.md](persistence.md), grants from [permissions.md](permissions.md), host traits from
[adapter.md](adapter.md), plans and buffers from [compute.md](compute.md), and engine numbers from
[engine-perf.md](research/engine-perf.md). Where this chapter and [decisions.md](decisions.md) differ, the decisions
win; a "D" number refers to a row there. The SDK chapter fixes the final Rust names; the names here follow the
archived kit's style. Entries register with the existing `Plugin` builder (`Plugin::new().effect(..).panel(..)`),
one method per shape family, type-checked against the kind trait, and the module ends with
`craft_plugin::export!(plugin)` (D2). There is no `#[entry]` attribute in version 1.

App codes: EC EffectCraft · FC FilmCraft · PC PhotoCraft · VC VectorCraft · FG FigCraft · AC AniCraft · LC LightCraft
· MC MaterialCraft · TC TextureCraft · SC SoundCraft · LP LoopCraft · WC WordCraft · DC DesignCraft · GC GridCraft ·
DK DeckCraft · PD PdfCraft · CC CADCraft · SO SolidCraft · ST StencilCraft · MA MailCraft · NC NoteCraft · CA Craft
Anything. Host lists come from the requirements study and the 22 chapters in [apps/](apps/). Where an app chapter's
slot table differs from a list here, the app chapter wins for that app.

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
no extension runs on every host of its kind. An extension never changes the meaning of the core.

### 1.2 Names

- Kind: `family.role@major.minor`. Families in v1: `raster`, `color`, `vector`, `mesh`, `cad`, `material`, `paint`,
  `motion`, `expr`, `table`, `audio`, `note`, `text`, `doc`, `geometry`, `cite`, `asset`, `data`, `io`, `ui`, `tool`,
  `hook`, `element`, plus the single-word kinds `command` and `job`. The name `device.script` is reserved for
  hardware controller scripts; it ships with the `devices` permission, after the core (D16).
- Extension: `name@major.minor`, lower-case with hyphens. The registry lists which kinds each extension applies to.
  The same extension name on two kinds means the same thing on both (`nest@1` on `raster.effect` and `audio.effect`).
- App-specific contract: `app.<app>.<role>@major` for a kind and `app.<app>.<name>@major` for an extension. Only the
  named app offers it. §1.8 says how it becomes shared.
- Entry: `<package id>/<local id>`, for example `com.example.paper/soft-light`. The local id never changes once shipped.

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
    pub extensions: &'static [ExtId],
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
pub enum Instances { Pooled, PinnedAudio, Session, None }
pub enum PortType { Image, Coverage, Ids, Depth, Motion, Paths, Mesh, Topology, Values, Audio, Notes, Control }
pub enum StateClass { None, Stream, Cached, Session }
pub enum SavedAs { Nothing, Baked, Live, Owned, Data }
pub enum PerfClass { Interactive, Keystroke, Frame, Offline, RealTime, Event }
```

### 1.4 Core and extensions in author code

An entry states its extensions as a type, the same way the document API states operations (`type MarkNames = (..)`
in [document-api.md §1](document-api.md#1-one-document-three-ways-to-work)). `Req<E>` means the entry cannot run
without `E`. `Opt<E>` means it runs without `E` and branches at run time. The manifest is generated from this type, so
the declaration and the code cannot disagree.

```rust
pub struct Retime;

impl Raster for Retime {
    type Params = RetimeParams;
    type Inputs = Source;
    type Ext = (Req<Temporal>, Opt<AuxChannels>);

    fn plan(&self, cx: &PlanCx<'_, Self>, plan: &mut Plan<'_>) -> Result<PlanReply> {
        let frames = cx.require::<Temporal>().window(cx.time(), -2..=2)?;
        let vectors = cx.optional::<AuxChannels>().and_then(|aux| aux.plane(Plane::Motion));
        let flow = match vectors {
            Some(v) => plan.input_plane(v),
            None => plan.node(host::optical_flow(frames[1], frames[3])),
        };
        let out = plan.node(host::warp_blend(&frames, flow, cx.params().phase));
        plan.output(out)
    }
}
```

`cx.require::<E>()` compiles only when `Self::Ext` contains `Req<E>`. `cx.optional::<E>()` compiles only for `Opt<E>`
and returns `None` when this slot did not offer `E`. A Processor learns the offered set in `PlanCx`, so the plan, which
is cached data, already reflects it. A session entry sees the same set in its context.

### 1.5 Offers, entries and binding

An app's offer lists slots. Each slot names one kind at a version, the extensions it offers with their limits, its
inputs, its fallback and its final-output policy. It is generated from the adapter's `offer` call
([adapter.md §3.2](adapter.md#32-hosting-rastereffect-end-to-end)).

```json
{
  "app": "filmcraft",
  "slots": [
    {
      "slot": "clip.effects",
      "kind": "raster.effect@1.0",
      "extensions": {
        "temporal@1.0": { "max_samples": 64, "max_distance_frames": 120 },
        "aux-channels@1.0": { "planes": ["depth", "motion"] },
        "outputs@1.0": { "max": 4 }
      },
      "limits": { "max_edge": 16384, "gpu_bytes": 2147483648 },
      "fallback": "marked-source",
      "on_final": "stop"
    }
  ]
}
```

The entry descriptor carries the matching half. It is never written by hand. `craft-ext build` runs the module's
descriptor export once, on the author's machine, in the engine with no host call served, and `craft-ext pack` writes
the result into `plugin.json` (D1). Hosts, installers and `craft-ext inspect` read only `plugin.json`; they never run
package code to describe a package, and there is no `describe` phase at run time.

```json
{
  "id": "com.example.motion/retime",
  "kind": "raster.effect@1.0",
  "requires": ["temporal@1.0"],
  "uses": ["aux-channels@1.0"],
  "paths": ["graph", "kernel"],
  "permissions": { "required": [], "optional": [] }
}
```

Binding runs per entry, per app, at install and at every offer generation. It never runs guest code. For each slot of
the app, in this order:

| Step | Check | Fails as |
|---|---|---|
| 1 | Same kind id and major. Slot minor ≥ entry minor | `KindNotOffered`, `KindVersion` |
| 2 | Every `requires` extension offered at the same major with minor ≥ | `ExtensionMissing(name)` |
| 3 | Every required operation in the app's document and command offer (session kinds) | `OperationMissing(op)` |
| 4 | Every required permission family available in this app and build (`network` refused until the broker ships) | `PermissionUnavailable(family)` |
| 5 | Every compute path the entry needs is available: shader needs a wgpu device or the software device; native needs a qualified helper and the `native` grant | `ComputePath(path)` |
| 6 | Declared minimum limits fit the slot's limits | `Limit(name)` |

The result for the app is a list: `Bound { slot, unavailable_optional: Vec<ExtId> }` for each matching slot, or
`NotHosted { reason }` when none matches. One entry binds to every matching slot: a `raster.effect` binds to PC's
Filter menu, Smart Filters and plugin adjustment layers at once. The Plugins window shows each reason in plain words
("Needs frames from other times, which PhotoCraft's filters do not offer"). Binding is recomputed per call only for
dynamic availability (a device lost, a grant revoked); the result can narrow, never widen.

### 1.6 State classes

| Class | Lives | Owner | Used by |
|---|---|---|---|
| None | Nothing survives a call | — | Every Processor by default, Assets |
| Stream | Carried between ordered calls of one placement | Host. Raster and vector: a state buffer checkpointed by the host every N frames and restored on seek. Audio: the pre-grown instance memory, never checkpointed | `feedback@1` effects, simulations, audio DSP, codecs |
| Cached | Derived data the host may drop and recompute | Host, keyed by content: package digest, entry, parameters, input identities, time, region, quality | Optical flow, analysis, thumbnails, snap sets |
| Session | The plugin's actor state for one app session, plus private settings storage with a quota | Plugin | Views, providers, commands, jobs, hooks, tools |

Separately from state, a placement may carry **placement data**: a typed, versioned blob of at most 16 MiB (D32) saved
in the document with the placement ([persistence.md §2](persistence.md#2-the-placement-record)). Only session parts of
entries in the same package write it, through `cx.placement::<E>().set_data(..)`, in a transaction. Processor phases
read it as an input. This is how a denoise profile, track data, a compound sub-graph or a synth program reaches a pure
Processor without the Processor ever writing to the document.

### 1.7 Performance classes and budgets

The budgets are design targets the conformance suite measures. Hard limits stay in
[permissions.md §13](permissions.md#13-resource-limits). A slot may set a lower budget; an entry may declare a lower
one it promises to meet.

| Class | Meaning | Budget |
|---|---|---|
| I · interactive | Echo inside one display frame, commit soon | Session reply ≤ 16 ms when the user waits on echo, ≤ 100 ms to commit |
| K · per keystroke | Runs while the user types, never blocks typing | ≤ 20 ms per paragraph call; findings for visible text ≤ 300 ms after a commit |
| P · per frame | Inside the viewer's frame budget | `plan` ≤ 1 ms; CPU kernel ≤ 2 ms per 256 × 256 tile; the placement total is measured against the slot's frame share |
| O · offline | Long work with progress and cancel | Progress at least every 500 ms; cancel honoured within 100 ms |
| RT · real-time audio | One audio block | A deadline for the block: `process` p99 ≤ 25 % of block duration, zero allocations. Each missed deadline is counted; the slot's suspend policy (default three overruns in 10 s, or one over twice the budget, [compute.md §8](compute.md#audio)) suspends the placement and reports it. Only a runaway call is interrupted |
| E · event time | Inside a save, export or change | `hook.check` 2 s; `reactor@1` 50 ms; a miss applies the moment's policy |

### 1.8 Adding a kind or an extension

1. **Start app-specific.** An app that needs a contract no kind covers ships it as `app.<app>.<role>@1` (or an
   extension `app.<app>.<name>@1`) in its own adapter. It uses an existing shape driver from the kit, so the engine,
   gate, persistence and UI need no change. Its schema is part of the app's offer.
2. **Promote at the second host.** When a second app needs the same contract, the kit adds it to the registry as a
   kind or an extension. Prefer an extension of an existing kind; a new kind needs a reference plugin no extension
   can express, two hosts, conformance cases and a fallback row in persistence.md.
3. **Alias for one major.** The app id stays an accepted alias of the promoted id for one major. `craft-ext check`
   warns on the alias. Saved placements record the promoted id on their next save.
4. **Record it.** The spine's Appendix A lists kinds. §3.2 of this chapter lists extensions. A kind or extension
   missing from those lists cannot be offered.

### 1.9 What this keeps and changes from the archived kit

| Archived (API 3, `archive/pre-redesign-20261212`) | This chapter |
|---|---|
| `Effect` trait with `spec`, `layout`, `render`, `pass`, `overlay`, `drag`, `migrate`, `button` (`sdk/effect.rs:16-51`) | `Raster` trait with `plan` and named kernels. `layout` becomes `plan`; `render` and `pass` become registered kernels; `overlay` and `drag` move to the `interact@1` session part; `migrate` moves to the `Params` derive; `button` becomes a `Trigger` parameter handled by a sibling command |
| `Plugin::new()` builder and `export!` | Kept (D2). The descriptor comes from `craft-ext build` running the module's descriptor export with no host call served (D1) |
| `EffectSpec` (id, params, `time_dependent`, `reads`, `shader`, `designer`) | The generated entry descriptor. `reads` becomes `Ext`; `time_dependent` becomes `temporal@1`/`feedback@1`; `shader` becomes a plan shader node or `asset.shader`; `designer` becomes a sibling `ui.page` |
| `Layout` and `Plan`/`PlanPass`, 21 `HostKernel`s, pointwise fusion | Kept as the graph path. `PlanImage::SourceAt` becomes `temporal@1`, `Layer` becomes `layers@1`; the kernel list grows (§2.1) |
| `Pixel = [f32; 4]` premultiplied | Kept as the core raster layout |
| `Panel`, `Ui` builder | `View` with the same `ui(&mut self, ui)` style, for the seven View kinds (`ui.decorations` is a Provider) |
| `Tool` | `tool.pointer` with the `Tool` trait of [ui.md §5.4](ui.md#54-tools-toolviewport1-toolbrush1-toolselection1-toolgizmo1) |
| `command`, `command_on` | `command` with typed args and a typed operation set |
| `Task` | `job` |
| `on(topics)`, `every`, `hook(HookKind)` with `Continue`/`Veto` | `hook.event`, `hook.timer`, `hook.check` with `Allow`/`Warn`/`Block` |
| `Contributes { presets, luts }` | Sixteen `asset.*` kinds |
| `params!` macro, `ParamKind` | `#[derive(Params)]` of [ui.md §2](ui.md#2-parameters) |

## 2. The catalogue

Every kind below has the same fields in the same order: **Purpose** (and the reference things it covers) ·
**Hosts** · **Contract** · **Author** · **Extensions** · **State** · **Saved** (persistence class and the fallback row
in [persistence.md §4](persistence.md#4-fallbacks-by-kind)) · **Permissions** · **UI** · **Performance** ·
**Obligations** · **Conformance**. Saved classes: N nothing, B baked into native content, L live placement, OO owned
object with a fallback, D data only.

### 2.1 Shared Processor contract

All seventeen Processor kinds share these rules. Each kind section states only its differences.

**Phases.** A Processor has at most two phases at run time. Its static description (identity, parameters, ports,
extensions, kernels, shader interfaces) is in `plugin.json`, produced at build time (D1); no call describes an entry
at run time, and dynamic choice lists (layers, channels, fonts) are host-supplied sources named in the `Params`
derive. `plan` is pure: given evaluated parameters, time, requested region, input facts, offered extensions,
placement data and any probe answers, it returns a plan or a probe. `run` exists only for the entry's own CPU
kernels: the host calls a named kernel per tile or block with input and output buffers. No phase may make a host
call. Everything a Processor reads is named in its plan or handed to it as a kind input. The audio kinds replace
`plan` with `activate` (§2.5); the value kinds have an implicit plan (§2.4).

**Input facts and probes (D8).** `plan` always receives what the host already knows about each input: bounds, pixel
grid, format, time range and rate. When a plan depends on an input's content (an emitter that needs the alpha
bounds, a look that needs the histogram), it answers with a **probe**: a short list of reductions from a fixed set,
which are content bounds, statistics, a histogram, a thumbnail of bounded size and the result of a small graph. The
host computes them, caches them like any result and calls `plan` again with the answers. Two probe rounds at most; a
third probe fails the placement with `ProbeLimit`, so an entry that needs more over-requests instead. Each round holds
at most eight queries and 64 KiB of answers; a small graph has at most eight host-library nodes and no entry code
([compute.md §3](compute.md#content-probes)). Zero occupied pixels is a valid answer. Pending media stops planning.

**Instances (D9).** Pixel, geometry and value Processors use **pooled** instances: the host calls any instance of
the pool, one call per tile, frame or batch, and an instance keeps nothing between calls except declared state the
host owns and checkpoints. An audio Processor is one instance **pinned** to its placement, with its signal state in
its own memory (§2.5).

**Calls.** The host calls `plan` when a render, audio graph or evaluation needs the placement and the plan cache
misses. The plan is cached by package digest, entry, parameter values, input identities, time, region, quality and
probe answers.

**Compute paths.** A plan mixes four paths per node ([spine §5](00-spine.md#5-compute-how-plugins-get-native-speed)):

| Path | Plan node | Runs | Note |
|---|---|---|---|
| Graph | `host::blur(..)`, `host::convolve(..)` and the rest of the host kernel library; a family may publish its own node library (`cad::extrude(..)` for `cad.feature`) | Host CPU and GPU twins, fused and tiled | The archived 21 kernels plus: FFT and inverse, optical flow, distance transform, median, morphology, bilateral, guided filter, LUT3D, resample with filters, warp by field, ray cast against a mesh, inference (`inference@1`) |
| Shader | `plan.shader("name", inputs, extra)` naming `shaders/name.wgsl` | Host-owned wgpu pass, naga-validated, ≤ 16 passes, feedback targets, mips. Core profile (D34): full-screen fragment and compute passes, no vertex stage, no depth. `draw@1` adds draws of host-owned vertex, index and instance buffers with a depth attachment | Each shader names an interface (D23): `image` (pixels in a plan), `canvas` (drawing in a view) or `surface` (material shading in a lit viewport), [compute.md §5](compute.md#5-plugin-shaders). A software device runs it where no GPU exists |
| Kernel | `plan.kernel("name", inputs, reach)` | Entry's Wasm function per tile, SIMD on, on the fast engine | Target within 1.5× native |
| Native | `plan.native("name", ..)` | Same kernel built for the host triple, in the helper over shared memory | Needs the `native` grant |

Preview and export run the same plan on the same path. A path is a project setting, never a silent fallback.

**Raster buffers.** Exact, for every `raster.*`, `color.transform` on pixels, `paint.brush` and image ports of
`material.node`:

| Property | Rule |
|---|---|
| Pixel format | `rgba32f`, premultiplied alpha, 16 bytes per pixel. Shader targets may be `rgba16f`, `r32f`, `rg32f` inside a plan. The host converts app formats at the boundary |
| Colour | Linear, in the document's working space, tagged on every input. Values above 1 and below 0 are kept. An entry may declare `colour = Space(s)` and the host converts in and out; `colour = Data` turns colour management off (masks, aux planes) |
| Alpha | Premultiplied at the boundary. A kernel may declare `alpha = Straight`; the host divides before and multiplies after |
| Non-finite values | The host replaces NaN and infinity in outputs with 0 and counts them in the Health ledger |
| Coordinates | Integer pixel rectangles at render scale, half-open, with an origin that may be negative. `cx.scale()` is the render scale; `cx.px(length)` converts a `Length` parameter from layer space |
| Output grid (D12) | In a slot the document saves and re-evaluates, the output keeps the pixel grid the host requested. Only commands, exporters and export-only slots change resolution (`extent@1`) |
| Region of definition | `plan.rod(rect)`; default is the union of input regions (effect) or the layer bounds (generator). It may grow beyond the input bounds only by a declared reach. `Rod::Infinite` is clipped by the host |
| Region of interest | Per input: the requested region grown by a declared `Reach { left, right, top, bottom }`, or `Reach::Whole` |
| Extra outputs (D11) | Beside `main`, a plan may name typed outputs: `coverage` (`coverage32f`), `ids` (`r32uint` with coverage), `depth` (`r32f` with validity), `motion` (`rg32f` with confidence), through `outputs@1`. Another placement takes one as an input by reference. A `raster.effect` may also make `coverage` its only output (a mask generator) |
| Tiles | 256 × 256 by default, chosen by the host. Output for a pixel must not depend on tiling |
| Time | `Time` in rational ticks at 705,600,000 per second (divisible by every common frame and sample rate), plus frame duration and, with `temporal@1`, shutter |
| Quality | `Draft` or `Final`. Draft may lower sample counts; it may not change meaning |
| Seed | `cx.seed()` is a per-placement `u64`; `cx.rng(stream)` derives a deterministic stream per time |
| Determinism | CPU paths are bit-exact for the same digest and inputs. GPU paths are tolerance-bounded per kind |

**Other layouts (D22).** Fixed and versioned like the raster layout:

| Layout | Exact form | Used by |
|---|---|---|
| `path segments` | Contours in a fixed order; each contour is f64 cubic anchors, each anchor with in and out handles and an anchor kind (corner, smooth, symmetric), plus a closed flag. Per path: fill rule, document space, stable path id; the handle carries a topology revision. Quadratic and line input is converted to cubics by the host | `vector.*`, `geometry@1`, `motion.modifier` outlines; shared by VC, FG and EC shape paths |
| `colour values with space tag` | An array of colour values, each tagged with its space (RGB in a named working space, CMYK with profile, spot with ink identity and tint, grey) | `color.transform` on paint values, `asset.palette` |
| `mesh` | Positions `f32×3` around an f64 origin, normals, up to 8 UV sets, `u32` indices, typed attributes per vertex, corner or face, optional stable vertex ids | `mesh.effect`, `material.node` mesh sockets |
| `f32 planar audio` | One plane per channel with an explicit channel layout tag | Audio kinds, `io.codec` |

Volume buffers wait for a fixture (MC097) that shows bounded brick scheduling.

**Values medium.** `motion.modifier`, `expr.function` and `table.function` take and return value arrays (numbers,
vectors, colours, strings, booleans, errors) with no image buffers.

**Shared author surface.**

```rust
pub trait Raster: Send + Sync + 'static {
    type Params: Params;
    type Inputs: RasterInputs;
    type Ext: ExtSet;
    fn plan(&self, cx: &PlanCx<'_, Self>, plan: &mut Plan<'_>) -> Result<PlanReply>;
    fn kernels(&self, _k: &mut Kernels<Self>) {}
}

pub type TileKernel<E> = fn(&TileCx<'_, E>, &[Tile<'_>], &mut TileMut<'_>) -> Result<()>;

pub struct PlanReply(ReplyKind);

pub struct InputFacts {
    pub bounds: IRect,
    pub grid: Grid,
    pub format: Format,
    pub time: TimeRange,
    pub rate: Rate,
}

pub trait Reduction: Copy + 'static {
    type Answer: ProbeAnswer;
}

pub struct ContentBounds;
pub struct Statistics { pub channels: Channels }
pub struct Histogram { pub channel: Channel, pub bins: u16, pub range: [f32; 2] }
pub struct Thumbnail { pub max_edge: u16 }
pub struct SmallGraph(pub ProbeGraph);

impl Reduction for ContentBounds { type Answer = Option<IRect>; }
impl Reduction for Statistics { type Answer = Stats; }
impl Reduction for Histogram { type Answer = Bins; }
impl Reduction for Thumbnail { type Answer = ImageRef; }
impl Reduction for SmallGraph { type Answer = Value; }

impl<E: Raster> PlanCx<'_, E> {
    pub fn facts(&self, input: InputId) -> &InputFacts;
    pub fn answer<R: Reduction>(&self, input: InputId, reduction: R) -> Option<R::Answer>;
}

impl Plan<'_> {
    pub fn output(&mut self, main: Node) -> Result<PlanReply>;
    pub fn named_output(&mut self, port: OutputPort, value: Node) -> Result<()>;
    pub fn probe(&mut self, queries: &[Query]) -> Result<PlanReply>;
}
```

`PlanReply` has a private field: only `Plan::output` (a complete plan) and `Plan::probe` (a probe round) make one, so
a plan that forgets its output does not compile. `Query::new(input, reduction)` pairs an input with a reduction.

```rust
fn plan(&self, cx: &PlanCx<'_, Self>, plan: &mut Plan<'_>) -> Result<PlanReply> {
    let source = cx.inputs().source;
    let Some(occupied) = cx.answer(source, ContentBounds) else {
        return plan.probe(&[Query::new(source, ContentBounds)]);
    };
    let src = plan.input_region(source, occupied.unwrap_or(IRect::EMPTY));
    let particles = plan.kernel("emit", &[src], Reach::uniform(cx.px(cx.params().spread)));
    plan.output(particles)
}
```

`Inputs` is `()` for a generator, `Source` for an effect, `Ab` for a transition and `SrcDst` for a blend. The builder
method checks the pairing at compile time: `.effect` accepts only `Inputs = Source`.

**Session parts.** A Processor entry has no session code. Its package may add session entries that act on its
placements: a `job` that writes placement data, a `ui.page` designer, a `ui.inspector` section, or `interact@1`
overlay code. They share placement data by type, never memory.

### 2.2 Raster and colour Processors

#### `raster.effect@1`

- **Purpose.** One image in, one image out, live in a stack. Covers pixel filters, glows, distortions, stylise, grain,
  keyers, mask generators, denoisers, upscalers (in export-only slots), depth of field, temporal effects, retimers,
  smart filters, adjustment layers and RAW develop stages (Sapphire, Universe, Neat Video, Keylight, Twixtor, Nik,
  Topaz, Lenscare).
- **Hosts.** EC layer effects and adjustment layers · FC clip effects · PC Filter menu, Smart Filters, plugin
  adjustment layer · LC develop slots and local adjustments, export stages · FG and DC object effects · VC and DK
  image objects · AC layer effects · MC and TC filter nodes. A develop stage is a slot for this kind and
  `color.transform`, not a kind of its own (D16).
- **Contract.** Input `source` (the stack below this placement) at the placement time. Output `main`, on the
  requested pixel grid (D12). With `outputs@1` the plan may add typed extra outputs (coverage, ids, depth, motion) that
  other placements take by reference; a mask generator may make `coverage` its only output (D11). Phases `plan` and
  `run`. Called by the render pipeline on demand; pooled instances in the compute context; no callbacks.
- **Author.**

```rust
Plugin::new().effect("glow", Glow)

impl Raster for Glow {
    type Params = GlowParams;
    type Inputs = Source;
    type Ext = ();
    fn plan(&self, cx: &PlanCx<'_, Self>, plan: &mut Plan<'_>) -> Result<PlanReply> {
        let p = cx.params();
        let r = cx.px(p.radius);
        let src = plan.input(cx.inputs().source, Reach::uniform(r * 3.0));
        let hot = plan.node(host::threshold(src, p.threshold));
        let wide = plan.node(host::blur(hot, r));
        let out = plan.node(host::blend(BlendMode::Screen, src, wide, p.strength));
        plan.output(out)
    }
}
```

- **Extensions.** `temporal@1` other times and shutter · `feedback@1` causal state · `layers@1` other layers ·
  `geometry@1` masks, shapes, glyphs, meshes · `aux-channels@1` depth, motion, normals, IDs · `scene@1` camera and
  lights · `outputs@1` typed extra outputs · `extent@1` new grid in export-only slots · `raw@1` develop-stage input ·
  `interact@1` on-canvas session code · `gpu-compute@1` · `draw@1` geometry draws with depth · `inference@1` ·
  `nest@1` other entries as nodes · `telemetry@1`.
- **State.** None; Stream with `feedback@1`; Cached for flow and analysis.
- **Saved.** L. Fallback: matching saved raster or input with a badge; final output rendition or block.
- **Permissions.** None. `native` only for a native path.
- **UI.** Generated inspector with keyframes, presets, randomise and declared canvas handles. Custom rows by
  `ui.param`; a designer by a sibling `ui.page`.
- **Performance.** P for preview, O for export.
- **Obligations.** Host: supply exactly the requested region and times, convert formats, cache, apply masks and
  blending of the placement outside the entry, render preview and export from one plan. Plugin: pure plan, tile
  invariance, honour reach, no output outside the requested region, the requested grid in a saved slot.
- **Conformance.** Tile 64 vs 256 vs whole frame equal · non-zero origin crop equals full render cropped · render
  scale 0.5 within tolerance of downsampled 1.0 · same digest gives bit-exact CPU output on two machines · plan with
  identical inputs is cached and not called again · a third probe round fails with `ProbeLimit` · a coverage output
  bound by another placement matches the producer's · missing entry uses the saved rendition.

#### `raster.generator@1`

- **Purpose.** Makes an image from parameters, time and seed with no source: flares, noise, lightning, gradients,
  backdrops, particle renders, 3D renders (Optical Flares, Saber, Element 3D, Particular as a layer).
- **Hosts.** EC new layer · FC generator clip · PC Filter › Render and Generated fill layer · FG generated fill · AC
  layer · MC and TC image source node · DK slide background.
- **Contract.** As `raster.effect` with `Inputs = ()`. The host passes layer size and bounds. Region of definition
  defaults to layer bounds.
- **Author.** `Plugin::new().generator("aurora", Aurora)` with `impl Raster for Aurora { type Inputs = (); .. }`.
- **Extensions.** `temporal@1` (shutter), `feedback@1`, `layers@1`, `geometry@1`, `scene@1`, `outputs@1`,
  `interact@1`, `gpu-compute@1`, `draw@1`, `inference@1`, `nest@1`.
- **State.** None, or Stream with `feedback@1`.
- **Saved.** L. Fallback: saved raster or a transparent placeholder with bounds; rendition or block.
- **Permissions.** None. Picked model files for a 3D renderer use `files` through a `FileRef` parameter.
- **UI.** Generated; optional designer page.
- **Performance.** P, O.
- **Obligations.** Host: stable layer bounds and seed. Plugin: no read of anything but parameters and declared inputs.
- **Conformance.** Same seed and time give the same pixels · infinite region clipped correctly · changing seed changes
  output · missing entry shows the placeholder with bounds.

#### `raster.transition@1`

- **Purpose.** Mixes an outgoing and an incoming picture by progress: dissolves, wipes, light leaks, glitch
  transitions (S_Dissolve, Universe transitions, Film Impact, slide transitions).
- **Hosts.** FC clip transitions · EC overlapping layers · DK slide transitions · FG prototype transitions · AC scene
  cuts.
- **Contract.** `Inputs = Ab`: `a` (outgoing) and `b` (incoming), each at its own clip time, plus `progress` in 0..1
  and `direction`. The host owns duration, handles, alignment and what a missing side is (transparent, or frozen last
  frame by slot policy).
- **Author.** `Plugin::new().transition("lens-dissolve", LensDissolve)`.
- **Extensions.** `temporal@1`, `layers@1`, `outputs@1`, `gpu-compute@1`, `nest@1`.
- **State.** None.
- **Saved.** L. Fallback: saved segment or a native hard cut at the edit point; rendition or block.
- **Permissions.** None.
- **UI.** Generated; the host draws duration and alignment in its timeline.
- **Performance.** P, O.
- **Obligations.** Host: progress is 0 at the first frame and 1 at the last; sides are rendered by the host stack.
  Plugin: at progress 0 output equals `a`, at 1 equals `b`, within tolerance.
- **Conformance.** End-point identity · swapped sides with reversed direction · missing `b` handled by slot policy ·
  duration change does not call `plan` with a stale progress.

#### `raster.blend@1`

- **Purpose.** A new blend mode: how a layer combines with its backdrop (custom light modes, film-like screens,
  spectral blends).
- **Hosts.** EC layer mode · FC · PC blend menu (L3) · FG layer compositing · MC two-input node with mask · DC object
  compositing.
- **Contract.** `Inputs = SrcDst`: `src` (this layer, premultiplied) and `dst` (backdrop). Output is the blended
  colour before the host applies opacity and mask. Declare `separable` and `pointwise` flags; a pointwise blend may be
  a single WGSL function `craft_blend(s: vec4<f32>, d: vec4<f32>) -> vec4<f32>`.
- **Author.** `Plugin::new().blend("soft-burn", SoftBurn)`.
- **Extensions.** `gpu-compute@1`.
- **State.** None.
- **Saved.** L. Fallback: saved composition or normal source-over; rendition or block.
- **Permissions.** None.
- **UI.** Appears as a mode name in the host menu; generated parameters if any.
- **Performance.** P.
- **Obligations.** Host: apply opacity, mask and isolation groups itself. Plugin: transparent `src` returns `dst`.
- **Conformance.** Transparent source identity · opacity applied once by host · pointwise flag verified by shifting
  tiles.

#### `color.transform@1`

- **Purpose.** A pointwise colour change with declared spaces: grades, film looks, LUT application, emulsions,
  vision simulation, soft proofs (Magic Bullet Looks colour core, FilmConvert, Dehancer, CineMatch, Stark-class vision
  simulation).
- **Hosts.** EC, FC, PC, LC (develop slots), FG, DC, DK, VC (paint values), MC, TC, PD (proof view).
- **Contract.** As `raster.effect`, restricted to pointwise nodes: pointwise host kernels, a WGSL
  `craft_color(c: vec4<f32>) -> vec4<f32>`, or a per-pixel kernel. Declares input space and output space. The input is
  pixels (the raster layout) or colour values (`colour values with space tag`), as the slot offers; vector and layout
  apps transform paint values (RGB, CMYK, spot, grey), not pixels (D22). The same pointwise plan serves both. A
  transform marked `lut_safe` may be baked by the host into a 33³ or 65³ LUT for delivery ("export this look as a
  LUT") and for speed.
- **Author.** `Plugin::new().color("kodak-2383", Look)` with `impl ColorTransform for Look { fn plan(..) }`, whose
  `PointPlan` accepts only pointwise nodes.
- **Extensions.** `nest@1` (chains of transforms).
- **State.** None.
- **Saved.** L. Fallback: saved colour result or identity in the input space, labelled; rendition or block.
- **Permissions.** None.
- **UI.** Generated with host colour wheels and curve editors.
- **Performance.** P.
- **Obligations.** Host: convert into the declared input space and out of the output space; refuse LUT export for a
  transform not marked `lut_safe`. Plugin: no neighbourhood reads.
- **Conformance.** Shuffled pixels give shuffled output · a colour value and a pixel of the same colour give the same
  result · LUT bake within ΔE 0.5 of direct · out-of-range values kept.

### 2.3 Vector, mesh, CAD, material and paint Processors

#### `vector.effect@1`

- **Purpose.** A live change to an object's geometry and paint: offset, roughen, halftone, stipple, scatter on path,
  live symmetry, pattern brushes on strokes (Phantasm, Stylism, AG Offset, MirrorMe, Stipplism).
- **Hosts.** VC appearance stack · ST · FG outline stack · DC printable appearance · EC and AC shape contents · MC path
  operation.
- **Contract.** Input `paths`: a `PathSet` in the `path segments` layout (§2.1: f64 cubic contours, fill rule,
  document space, stable path ids, topology revision), with stroke settings and paint references. Output a `PathSet`,
  bounded to 1,000,000 segments: replaced geometry with the source paint, or **painted pieces**, each with its own
  fill and stroke paint (halftone dots, stipple), D22. Re-run when the source changes. Seeded. Expandable by the host
  to plain objects.
- **Author.** `Plugin::new().vector_effect("halftone", Halftone)` with `impl Vector for Halftone { type Inputs = Paths;
  fn plan(..) }`. A vector plan uses host path kernels (offset, boolean, flatten, simplify, stroke-to-path) and kernels
  over `PathSet` buffers.
- **Extensions.** `feedback@1` (growth sims), `geometry@1` (other objects' paths), `interact@1`, `nest@1`.
- **State.** None.
- **Saved.** L with Expand as Bake. Fallback: materialised geometry or original paths with a badge.
- **Permissions.** None.
- **UI.** Generated; handles on canvas.
- **Performance.** I during edits, P in motion hosts.
- **Obligations.** Host: stable ids through the stack; expand produces exactly the rendered geometry. Plugin: keep
  path direction and ids where it does not create new paths; respect the segment cap.
- **Conformance.** Expand equals render · same seed same geometry · cap exceeded fails cleanly · painted pieces expand
  to objects with the same paint.

#### `vector.generator@1`

- **Purpose.** Makes paths from parameters: barcodes, QR codes, gears, box templates, hatches, spirographs, charts as
  art (Dynamic Barcodes, Calendar Wizard, box makers, SUPERHATCH as art).
- **Hosts.** VC, FG, DC, ST, EC and AC shape contents, MC path source.
- **Contract.** As `vector.effect` with no path input; may read the frame bounds it fills.
- **Author.** `Plugin::new().vector_generator("qr", Qr)`.
- **Extensions.** `geometry@1`, `interact@1`, `nest@1`.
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
- **Hosts.** MC preview mesh · TC mesh stack · SO mesh bodies.
- **Contract.** Input `mesh`: positions `f32×3`, normals, up to 8 UV sets, indices `u32`, per-vertex and per-face
  attributes, optional stable vertex ids. Output a mesh, at most 16,000,000 vertices. Declares `topology_changes`. Host
  path kernels: ray cast, BVH build, normals, tangents.
- **Author.** `Plugin::new().mesh_effect("decimate", Decimate)` with `impl MeshProcessor for Decimate`.
- **Extensions.** `feedback@1`, `gpu-compute@1`, `mesh-maps@1`.
- **State.** None.
- **Saved.** L. Fallback: saved mesh or input mesh with a badge.
- **Permissions.** None.
- **UI.** Generated; overlay in the 3D view through `view3d@1` tools.
- **Performance.** I to O.
- **Obligations.** Host: attribute layout conversion. Plugin: declare topology changes; keep ids when it does not.
- **Conformance.** Identity parameters return the same mesh · vertex cap enforced · topology flag honoured.

#### `cad.feature@1`

- **Purpose.** A parametric modelling step in a feature tree: gears, standard parts, hole and fastener features,
  pattern and lattice generators, sheet-metal features (FMGears, Helical Gear, multi-helical gears, Toolbox-class
  standard parts). Added by D16; see [apps/solidcraft.md §4](apps/solidcraft.md#4-compute-integration).
- **Hosts.** SO feature tree (L1). CC 3D solids is the second host D16 names; [apps/cadcraft.md](apps/cadcraft.md)
  closes the kind in version 1 and keeps exact feature plans in SolidCraft, so CC binds only when it opens a solid
  slot.
- **Contract.** Inputs are **named topology**: faces, edges, vertices, axes, planes and sketch profiles picked by the
  user and saved as persistent names (owning feature id, face or edge name, topology revision), plus the target body.
  The host resolves each name before `plan` and hands over facts (kind of face or edge, frame, extent), never a kernel
  pointer. Parameters are f64 quantities normalised to millimetres and radians, keeping the authored units and
  expressions. `plan` returns a graph of **exact host modelling operations** from the offered `cad` node library
  (sketch, extrude, revolve, sweep, loft, boolean, fillet, chamfer, shell, pattern, split), each with named results. A
  kernel may compute bounded sketch curves (a tooth profile) as exact segments and knots; it never returns a solid or
  triangles, and the host never promotes a mesh to exact geometry. A probe here is a small graph of measurement nodes
  (distance, area, bounding box, face normal). The host evaluates the plan on a scratch copy, compares failing feature
  ids with the previous rebuild and rejects new or changed failures. **Topology names:** every face, edge and vertex the
  plan creates gets a name derived from the operation and its named inputs, stable across rebuilds while the inputs keep
  their names. When a rebuild changes topology, the host reports the evolution of each name to dependent features:
  **kept**, **split** (one name becomes several, with ordinals in a stable order), **merged** (several become one) or
  **lost**. A dependent reference to a split name is ambiguous, to a lost name missing, to an older revision stale; the
  host shows the three as different failures and never picks the closest face.
- **Author.**

```rust
Plugin::new().feature("helical-gear", HelicalGear)

#[derive(Topology)]
pub struct GearInputs {
    #[pick(Edge::Linear, Axis)]
    pub axis: Named,
    #[pick(Face::Planar)]
    pub seat: Named,
    pub target: BodyRef,
}

impl CadFeature for HelicalGear {
    type Params = GearParams;
    type Inputs = GearInputs;
    type Ext = ();
    fn plan(&self, cx: &FeatureCx<'_, Self>, plan: &mut FeaturePlan<'_>) -> Result<PlanReply> {
        let p = cx.params();
        let inputs = cx.inputs();
        let profile = plan.kernel("tooth_profile", Curves::bounded(4_096));
        let sketch = plan.node(cad::sketch_on(inputs.seat, profile));
        let tooth = plan.node(cad::sweep_helical(sketch, inputs.axis, p.width, p.helix_angle));
        let teeth = plan.node(cad::pattern_circular(tooth, inputs.axis, p.teeth));
        plan.name(teeth.faces(), "tooth")?;
        let gear = plan.node(cad::boolean_union(inputs.target, teeth));
        plan.output(gear)
    }
}
```

- **Extensions.** None in version 1.
- **State.** None; Cached exact results keyed by input shape, upstream feature ids, parameters, tolerances, kernel
  version, pin and configuration. Tessellation is cached separately by chord and angle error.
- **Saved.** L in the feature tree: the placement owns its parameters and persistent input names. Fallback: the last
  good exact result the host saved, marked stale, with downstream references kept; a rebuild that needs the feature
  stops with a named failure. A display mesh is a display-only fallback. Persistence.md §4 has no row yet (see the
  requests at the end).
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
- **Hosts.** MC node editor palette · TC filter and generator stack.
- **Contract.** Named typed input and output sockets at the graph's resolution and precision. Socket profiles are
  exact (D22): Colour and Grey (raster layout), Vector2 and Vector3 (tagged signed float data, never gamma
  corrected), Value, **Label** (`r32uint` identities, sampled nearest, never through a normalised grey socket),
  **Spline** (`path segments`) and **Mesh** (the `mesh` layout). Each output declares its **dependency set**: the
  inputs and parameters it reads, so the host cooks only what a requested output needs and invalidates per output.
  Tiling-safe: edge mode `Repeat` is required at graph edges. Seeded. Same plan model as raster; a socket is a
  `Need::Port`. Volume sockets wait for the MC097 fixture.
- **Author.** `Plugin::new().node("splatter", Splatter)` with
  `impl Node for Splatter { type Ports = SplatterPorts; .. }`; `#[derive(Ports)]` names the ports.
- **Extensions.** `mesh-maps@1` (baked maps in TC), `nest@1` (sub-graphs), `gpu-compute@1`, `outputs@1` is core here.
- **State.** None.
- **Saved.** L in the graph. Fallback: saved per-port maps or typed missing-port values.
- **Permissions.** None.
- **UI.** Generated; ports drawn by the host graph.
- **Performance.** P on edit, O on export.
- **Obligations.** Host: resolve ports, keep port ids stable, tile seams. Plugin: seamless at tile wrap.
- **Conformance.** Wrap seam test (opposite edges match) · same seed same maps · missing port propagates as missing ·
  label sockets keep every identity bit · changing an input outside an output's dependency set does not recook it.

#### `paint.brush@1`

- **Purpose.** A stroke maker in the host's paint tools: dab programs, bristle and particle engines, smudge and mixer
  engines, clone and projection, ink (Grutbrushes engines, ParticleShop, DynamicSketch, InkFlow, Warp Projection).
- **Hosts.** PC Brush, Pencil, Mixer, Eraser, History Brush · TC paint layers · VC raster and ink brushes · AC frames
  · NC and PD ink.
- **Contract.** One kind, two stages (D17); an entry implements either or both. The **stroke stage** takes samples
  and returns samples (stabilisers, rulers, perspective guides). The **dab stage** takes samples and returns dabs
  (centre, size, angle, flow, colour, tip reference); the host stamps, blends and composites them with its own tip
  and blend code. A sample carries time offset from press, position, pressure, optional tilt (two signed angles in
  radians), rotation and speed, with availability flags, so a mouse never looks like a pen at zero pressure. Samples
  arrive in order, in batches the host chooses. **Ordered stroke state:** each stage keeps a typed state value for
  the stroke, created at press and carried from batch to batch in sample order; output must not depend on how the
  host batches samples. **Fixed-step feedback:** dynamics and particles advance at a fixed step (spacing in model units
  or a fixed time step), with residual phase carried across batches; with `canvas-read@1` each step reads the
  preceding private draft after a barrier (smudge, wet pickup). **Overflow:** state bytes, dabs per batch and active
  particles are bounded; at a bound the stage returns `End` (commit the accepted part of the stroke) or `Cancel`
  (commit nothing), never a silent drop of accepted samples. One stroke is one undo step and replays bit-exact from
  its recorded samples and seed; replay never runs the stroke stage twice.
- **Author.**

```rust
pub trait StrokeStage: Send + Sync + 'static {
    type Params: Params;
    type State: StrokeState;
    fn begin(&self, cx: &BrushCx<'_, Self::Params>) -> Self::State;
    fn samples(&self, cx: &BrushCx<'_, Self::Params>, state: &mut Self::State, batch: &[Sample], out: &mut Samples<'_>) -> Result<Step>;
}

pub trait DabStage: Send + Sync + 'static {
    type Params: Params;
    type State: StrokeState;
    type Ext: ExtSet;
    fn begin(&self, cx: &BrushCx<'_, Self::Params>) -> Self::State;
    fn dabs(&self, cx: &BrushCx<'_, Self::Params>, state: &mut Self::State, steps: &FixedSteps<'_>, out: &mut Dabs<'_>) -> Result<Step>;
}

pub struct Sample {
    pub at: Time,
    pub position: Point,
    pub pressure: Option<f32>,
    pub tilt: Option<Tilt>,
    pub rotation: Option<f32>,
    pub speed: f32,
}

pub struct Tilt { pub x: f32, pub y: f32 }
pub enum Step { Continue, End, Cancel }

Plugin::new().brush("bristle", Brush::dabs(Bristle))
Plugin::new().brush("lazy-bristle", Brush::stroke(Lazy).then(Bristle))
```

  `Dabs::push` returns `Full` at the bound; a stage that keeps pushing after `Full` fails the stroke as `Cancel`.
- **Extensions.** `canvas-read@1`.
- **State.** Stream within one stroke (the ordered stroke state), discarded at stroke end.
- **Saved.** B (committed paint). Fallback: committed strokes remain; a live stroke uses its saved output.
- **Permissions.** None.
- **UI.** Generated brush options in the host options bar; brush cursor from the tip.
- **Performance.** I at pen rate: ≤ 1 ms per 16 samples, latency under one frame.
- **Obligations.** Host: samples in order, all samples, the fixed step, composite dabs, undo. Plugin: deterministic
  per stroke; state only in the stroke state.
- **Conformance.** Replay from samples is bit-exact · the same samples in batches of 1, 7 and 64 give the same dabs ·
  a mouse stroke reports pressure and tilt absent · overflow ends or cancels as returned, never drops a sample ·
  cancelled stroke leaves nothing · stroke stays inside bounds.

### 2.4 Value Processors

#### `motion.modifier@1`

- **Purpose.** Changes property values per unit (glyph, word, line, shape copy, point): text animators, shape
  animators, wigglers, staggered builds (TypeMonkey cores, Motype animators, text animator selectors).
- **Hosts.** EC text animators and shape copies · FC titles · FG motion tracks · AC · DK build animations.
- **Contract.** Input: units with index, count, bounds and base values (transform, opacity, colour, plus offered
  properties), time, parameters. Output: per-unit deltas. Values medium. Called every frame.
- **Author.** `Plugin::new().modifier("cascade", Cascade)` with
  `impl Modifier for Cascade { fn modify(&self, cx: &ModCx<'_, Self>, units: &Units<'_>, out: &mut Deltas<'_>) -> Result<()> }`.
  This is a single-phase Processor: the plan is implicit.
- **Extensions.** `geometry@1` (glyph and shape outlines).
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
- **Hosts.** EC expression editor · FC · FG Motion expressions · AC · MC parameter functions · LP formula controller.
- **Contract.** Typed arguments (number, vector 2 and 3, colour, boolean, string, number arrays) to a typed value or
  an error. Time and seed arrive only as explicit arguments. Vectorised calls allowed: the host may pass arrays.
- **Author.**

```rust
fn ease_out_back(t: f64, overshoot: f64) -> f64 {
    let c = overshoot + 1.0;
    1.0 + c * (t - 1.0).powi(3) + overshoot * (t - 1.0).powi(2)
}

Plugin::new().function("ease_out_back", ease_out_back).help("fn.ease_out_back")
```

  `.function` accepts any plain Rust function whose argument and result types implement the value traits, checked at
  compile time; no attribute is involved (D2). It registers the function as `expr.function` and, when every argument
  and result type is a table type, as `table.function`: one function, two kinds.
- **Extensions.** None.
- **State.** None.
- **Saved.** L: the expression text names the function. Fallback: saved samples, or an evaluation error with the
  base value editable.
- **Permissions.** None.
- **UI.** Listed in the host's function browser with argument help.
- **Performance.** P: thousands of calls per frame; one call ≤ 2 µs.
- **Obligations.** Host: no host state passed implicitly; cycle checks. Plugin: pure.
- **Conformance.** Same arguments same result on both runtimes · arrays equal scalar calls element by element.

#### `table.function@1`

- **Purpose.** A named function in cell and table formulas: finance, statistics, distributions, engineering, lookup
  helpers (Analysis ToolPak class, ModelRisk distributions, Excel Labs functions, PyXLL-class functions).
- **Hosts.** GC cell formulas · DC authoring tables · NC tables.
- **Contract.** Arguments are scalars, ranges as typed arrays with per-cell errors, or omitted; result is a scalar, an
  array with a validated rectangle (spill), or an error. Flags: `pure` (default), `volatile` (receives the recalc
  instant and seed as explicit inputs). Batches of independent calls share one call. See
  [apps/gridcraft.md §4](apps/gridcraft.md#4-evaluation-integration).
- **Author.** The same `.function` as above, with table types: `fn irr(values: Range<f64>, guess: Option<f64>)
  -> Result<f64, CellError>` registered by `Plugin::new().function("irr", irr)`.
- **Extensions.** `async@1` (pending, then value, off the calc owner).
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

The three audio kinds share one contract, taken from the CLAP model ([prior-art.md](research/prior-art.md#clap)):
a small core with negotiated extensions, thread-specific contexts, absolute sample positions, note identities.
[apps/soundcraft.md](apps/soundcraft.md) owns ports, event schemas, transport, voice ownership and suspension in
detail; this section is the kind contract they rest on.

**Instances (D9).** An audio Processor is one instance **pinned** to its placement, never a pooled instance. Its
signal state (filter memory, delay lines, voices) lives in its own memory and is never checkpointed; what must
survive a save is placement data, written by session parts. A new placement generation swaps in only at a block
boundary.

**Contexts.** `activate` runs on the graph-building thread, never the audio thread, and may allocate through
`Prepare`. `process` runs on the audio thread in a pre-grown instance on the guarded engine (the fast engine for
offline renders): no allocation, no lock, no host call, flush-to-zero set by the host. Parameter and placement-data
changes arrive as events or resources at block boundaries. Save and load of the entry's state happen in session parts
as placement data; the instance never serialises itself on the audio thread.

**Budget (D9).** The budget of a `process` call is a deadline for the block. A miss is counted, and the slot's
suspend policy suspends a placement that keeps missing (§1.7); only a runaway call is interrupted. On the web the
processor runs inside the audio worklet from a module metered at install. A native audio processor is a node with
exactly one block of added latency, because the audio callback never waits on another process; the host reports the
block in the placement's latency.

**DSP library.** An audio processor cannot call host services, so its FFT, resampling and oversampling come from
`craft::dsp`, a library linked into its module and run on the same engine as the rest of `process`.

**Ports (D10).** A port is typed. Audio kinds have three port types: **audio** buses (`f32 planar audio` with a
channel layout), **note** ports (note events with identities) and **control** ports (one value stream per block or
per sample). Control outputs and note ports are port types on these kinds, never kinds of their own. A control
output written during block N reaches its consumers from the start of block N + 1 in every host, so the order in
which the host renders placements never changes the result. Hosts route control outputs only with `control-out@1`.

```rust
pub trait Audio: Send + 'static {
    type Params: Params;
    type Ports: AudioPorts;
    type Ext: ExtSet;
    fn activate(&mut self, cfg: &AudioConfig, pre: &mut Prepare<'_>) -> Result<Activation>;
    fn process(&mut self, block: &mut Block<'_, Self>) -> Status;
    fn reset(&mut self);
}

pub struct AudioConfig { pub rate: f64, pub min_block: u32, pub max_block: u32, pub layouts: Layouts, pub offline: bool }
pub struct Activation { pub latency: u32, pub tail: Tail }
pub enum Tail { None, Samples(u32), Infinite }
pub enum Status { Continue, ContinueIfNotQuiet, Tail, Sleep, Error }

pub struct Block<'a, E: Audio + ?Sized> {
    pub frames: u32,
    pub inputs: Buses<'a>,
    pub outputs: BusesMut<'a>,
    pub events: Events<'a>,
    pub notes_out: NoteSink<'a>,
    pub controls_in: Controls<'a, E::Ports>,
    pub controls_out: ControlsMut<'a, E::Ports>,
    pub transport: &'a Transport,
    pub params: &'a ParamBlock<E::Params>,
    pub data: &'a Resources,
}
```

`#[derive(AudioPorts)]` names the entry's ports; `controls_out` exists only for ports the type declares, and a
value written to it is read by consumers at the next block.

`Events` are sorted by sample offset: `Note::On/Off/Choke { id, key, channel, velocity }`, `Param { id, value }`
(sample-accurate), `Midi` (raw 1.0 messages), `Transport` changes. `Transport` always exists: playing, tempo, time
signature, bar and beat position, sample position; tempo is `None` in a host without a tempo map. Latency and tail
change only through re-activation. True bypass is the host's.

#### `audio.effect@1`

- **Purpose.** Changes sound on a track, bus or clip: EQ, dynamics, delay, reverb, saturation, pitch, restoration in
  real time, meters and analysers (FabFilter Pro-Q class, EchoBoy, Saturn, AutoTune, SPAN, Loudness meters).
- **Hosts.** SC track and bus inserts, clip effects · LP mixer inserts · FC clip and track audio · EC layer audio · AC
  soundtrack.
- **Contract.** Main input and output audio bus with matching layout (mono to 7.1.4 in core). Events in. It may
  declare note input ports (a note-triggered gate) and, with `control-out@1`, control output ports. Phases
  `activate`, `process`, `reset`. One pinned instance per placement. Offline renders call the same `process` with
  `offline = true`.
- **Author.** `Plugin::new().audio_effect("eq", ParamEq::default())`.
- **Extensions.** `sidechain@1` · `multi-out@1` · `spatial@1` (layouts to 9.1.6, ambisonics, object metadata) · `clip@1`
  (clip-attached random access) · `telemetry@1` (meters to its views) · `control-out@1` (modulation sources) ·
  `modulation@1` (host modulation offsets) · `nest@1` (racks).
- **State.** Stream in the instance (filter memory, delay lines). Placement data for large programs.
- **Saved.** L. Fallback: matching frozen audio or silence on affected buses; rendition or block.
- **Permissions.** None.
- **UI.** Generated with automation, gestures and controller learn; custom editor by `ui.panel` or `ui.inspector`
  with host `Spectrum`, `Meter` and `Plot` widgets.
- **Performance.** RT.
- **Obligations.** Host: re-activate on rate, block or layout change; compensate latency; render the tail; pass events
  in order. Plugin: no allocation in `process`; report latency truthfully; silence in, silence out when declared.
- **Conformance.** Null test at default parameters for declared-transparent effects · latency report matches measured
  impulse delay · zero allocations over 100,000 blocks · sample-accurate parameter step lands on the right sample ·
  block sizes 1, 17, 128 and 4,096 give the same output · a control output written in block N is read at N + 1 for
  both render orders · repeated deadline misses suspend the placement by the slot's policy and report it.

#### `audio.instrument@1`

- **Purpose.** Turns notes into sound: synths, samplers, drum machines, physical models (Serum, Kontakt, Omnisphere,
  Diva, Superior Drummer).
- **Hosts.** SC instrument tracks · LP channel rack.
- **Contract.** As `audio.effect` with a note input port and no main audio input. Polyphony is the entry's. Several
  outputs with `multi-out@1`. Internal sequencers follow `Transport`. No added latency when played live: an instrument
  that reports latency is flagged in the Plugins window.
- **Author.** `Plugin::new().instrument("wavetable", Wavetable::default())`.
- **Extensions.** `note-expression@1` · `multi-out@1` · `sidechain@1` · `streaming@1` · `modulation@1` ·
  `control-out@1` · `telemetry@1` · `nest@1`.
- **State.** Stream in the instance; the program (wavetables, sample maps, modulation matrix) is placement data,
  edited by session parts and delivered as resources.
- **Saved.** L. Fallback: frozen audio or silence; notes kept.
- **Permissions.** None for synthesis. `files` (picked content folder) when the library lives outside the package.
- **UI.** Custom editor as `ui.panel` or `ui.page` in the `instrument-window` slot (D35); host keyboard, drop targets
  and preset browser.
- **Performance.** RT.
- **Obligations.** Host: note ids unique among sounding notes; choke and all-notes-off honoured. Plugin: release
  only the note id released.
- **Conformance.** Two equal keys, release one, only its voice stops · all-notes-off silences within the tail ·
  program swap at a block boundary has no click beyond declared crossfade.

#### `note.effect@1`

- **Purpose.** Changes or makes events: arpeggiators, chord tools, scale quantisers, humanisers, step generators,
  scripted MIDI processors, LFOs and envelope followers as modulation sources (Scripter, BlueARP, Cthulhu, LFOTool,
  Formula Controller).
- **Hosts.** SC MIDI inserts · LP channel and pattern processors.
- **Contract.** Note ports in and out, with exact sample offsets, tempo and bar position. No audio buses unless
  `sidechain@1` adds an analysis input. With `control-out@1` it has control output ports: named control streams the
  host offers as modulation sources, applied from the start of the next block (D10).
- **Author.** `Plugin::new().note_effect("arp", Arp::default())` with `impl Audio for Arp`.
- **Extensions.** `note-expression@1`, `control-out@1`, `sidechain@1`, `scripts@1` (user scripts with a per-block
  time cap).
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
the host converts to its native coordinates.

#### `text.checker@1`

- **Purpose.** Finds problems in prose and offers fixes: spelling, grammar, style, terminology, house rules, legal
  citation form, caption rules, code spelling (Grammarly, LanguageTool, ProWritingAid, BriefCatch, Antidote).
- **Hosts.** WC inline proofing and Review · MA compose · DK, NC, DC Story Review, FG copy review, GC text cells, PD,
  CA, EC and FC text layers and captions.
- **Contract.** After each committed edit the host sends changed paragraphs, visible first, each with text, language
  runs, style roles (heading, quote, code, caption) and revision. The checker returns findings: rule id, severity
  (Error, Warning, Information, Hint, as LSP), message, byte range, related ranges, up to eight fixes, each a list of
  `TextFix`. A fix is a staged transaction the user reviews and the app applies; the entry never commits it (D30).
  Fixes may be lazy: the host calls `resolve` when the user opens the finding. A newer revision cancels an older
  request. Session context. Callbacks: `document.read` projections beyond the paragraph only with `workspace@1`
  or a whole-document scope.
- **Author.**

```rust
pub trait TextChecker: Send + 'static {
    type Ext: ExtSet;
    fn check(&mut self, cx: &mut CheckCx<'_>, para: &Paragraph<'_>) -> Result<Vec<TextFinding>>;
    fn resolve(&mut self, _cx: &mut CheckCx<'_>, _f: &TextFinding) -> Result<Vec<Fix<TextFix>>> {
        Ok(Vec::new())
    }
    fn learn(&mut self, _cx: &mut CheckCx<'_>, _l: Learn) -> Result<()> {
        Ok(())
    }
}

Plugin::new().checker("house-style", HouseStyle::load()?)
```

- **Extensions.** `workspace@1` (whole document and several documents) · `inference@1` (local model through the host
  service).
- **State.** Session (rule engine, caches); user word lists in private settings.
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
- **Hosts.** WC caret and Rewrite Selection · MA · DK · NC · DC Story Editor · FG · GC text cells · PD · CA · EC text
  layers.
- **Contract.** Request `Rewrite { selection, context, intent }` in core; `Inline { before, after }` with `inline@1`.
  Reply: up to eight proposals, each a `TextFix` list shown as a diff or ghost text; partial proposals may stream
  through `cx.partial(..)`. Language tags are kept. Session context or job lane for long requests.
- **Author.** `Plugin::new().completion("rewrite", Rewriter)` with
  `fn complete(&mut self, cx: &mut CompleteCx<'_>, req: CompletionRequest<'_>) -> Result<Vec<Proposal>>`.
- **Extensions.** `inline@1` · `workspace@1` · `inference@1`.
- **State.** Session.
- **Saved.** N; accepted text is native. Fallback: no new suggestions.
- **Permissions.** `document.read` (selection) and `document.propose`.
- **UI.** Host diff card, ghost text, accept and reject.
- **Performance.** O streamed; K for `inline@1` (first token ≤ 150 ms or nothing shown).
- **Obligations.** Host: drop a proposal whose caret or selection moved. Plugin: proposals only inside the request.
- **Conformance.** Caret moved before reply drops it · partial stream then cancel leaves no text.

#### `doc.checker@1`

- **Purpose.** Checks a document's structure and objects and offers fixes: preflight, accessibility, design lint,
  formula audit, broken links, naming rules, loudness compliance (PitStop, axe for Designers, PAC, Spreadsheet
  Detective, Design Lint, FlightCheck).
- **Hosts.** Every app except PC (EC queue preflight, DC preflight, FG inspect, GC audit, MC graph findings, WC
  accessibility and inspection, and the planned apps).
- **Contract.** `check(scope)` where scope is `Whole`, `Changed { since }` (with `live@1`) or `Moment { profile }`
  (from `hook.check`). Reads through declared document projections. Returns `DocResults`
  ([document-api.md §6](document-api.md#6-propose-a-fix)): findings on node anchors, each with fixes. A fix is a
  **staged transaction** of node, family or app-command edits, structural edits included (a PDF tag-tree repair, a
  re-parented layer); the user reviews it and the app applies it as one undo step. The entry never commits it and
  needs no edit grant (D30). Session context; long audits run in the job lane.
- **Author.** `Plugin::new().doc_checker("a11y", Accessibility)` with
  `impl DocChecker for Accessibility { type Ops = (common::Structure, page::Contrast); type Ext = (Opt<Live>,); fn check(..) }`.
- **Extensions.** `live@1` · `workspace@1` (several documents, compare) · `batch@1` (headless over files).
- **State.** Session; Cached projection digests.
- **Saved.** N, or a report file. Fallback: native checks stay; plugin checks show unavailable; Block only when a
  delivery policy requires the result.
- **Permissions.** `document.read` and `document.propose`.
- **UI.** Host findings list (shared with native checks), overlays on anchors, status count.
- **Performance.** K with `live@1`, O for full audits.
- **Obligations.** Host: one findings list per document, stale removal, fix review. Plugin: anchors only from the
  admitted projection.
- **Conformance.** Fix on a changed node returns `StaleAnchor` · `apply all` commits once or not at all · a structural
  fix applies as one undo step and undoes whole · findings stable across two identical runs.

#### `geometry.snap@1`

- **Purpose.** Adds snap targets and pick filters: custom object snaps, smart guides, point-cloud snaps, dimension
  anchors, isometric grids (CAD object snaps, Nifty Dogbone picks, VectorScribe smart points, CloudWorx snaps).
- **Hosts.** CC, SO, ST, VC, FG, DC, EC composition guides.
- **Contract.** The host asks for candidates per view region and document revision, never per pointer event:
  `candidates(query)` returns points (end, mid, centre, intersection, quadrant, custom label), lines and curves with
  priorities. The host caches them and hit-tests every pointer sample itself.
- **Author.** `Plugin::new().snap("iso-grid", IsoGrid)` with
  `fn candidates(&mut self, cx: &mut SnapCx<'_>, q: &SnapQuery) -> Result<SnapSet>`.
- **Extensions.** `view3d@1` (3D candidates).
- **State.** Session; Cached sets per revision and region.
- **Saved.** N. Fallback: native snapping.
- **Permissions.** `document.read` (visible geometry in the queried region).
- **UI.** Host markers, tooltips and toggles in the snap menu.
- **Performance.** I: a query ≤ 8 ms; zero calls per pointer sample.
- **Obligations.** Host: requery on revision or view change only. Plugin: bounded set (≤ 4,096 items per query).
- **Conformance.** Pointer motion over a cached region makes no calls · revision change invalidates.

#### `cite.source@1`

- **Purpose.** Supplies citation items and formats citations and bibliographies (Zotero, EndNote, Citavi, Paperpile,
  Pandoc citeproc).
- **Hosts.** WC References · DC references and index · DK · NC.
- **Contract.** `search(query)` returns a page of items; `items(ids)` returns CSL-JSON-shaped records; `format(request)`
  takes ordered clusters, a style (an `asset.preset` holding a CSL style) and locale, and returns formatted cluster
  text and bibliography entries. The host writes clusters as `element.field` placements and refreshes all of them in
  one transaction.
- **Author.** `Plugin::new().cite_source("zotero-file", ZoteroFile)` with `search`, `items`, `format`.
- **Extensions.** None.
- **State.** Session (open library index).
- **Saved.** OO via `element.field` clusters with plain-text fallback.
- **Permissions.** `files` (the picked library file or folder). `network` after the broker.
- **UI.** Host citation search dialog; optional `ui.panel`.
- **Performance.** I to insert, O to refresh.
- **Obligations.** Host: stable cluster ids and locators; renumbering is one undo step. Plugin: deterministic
  formatting for the same items and style.
- **Conformance.** Refresh twice gives the same text · missing provider keeps saved text.

#### `asset.source@1`

- **Purpose.** A searchable shelf of things to drop in: stock media, icons, materials, blocks, loops, fonts metadata
  (Iconify, Brandfetch-class local packs, Substance assets, Loopcloud-class local libraries, CAD block libraries).
- **Hosts.** Every app except PC.
- **Contract.** `list(query)` returns a page of items with name, tags, type and size; `thumbnail(item, size)` fills an
  image; `fetch(item)` returns a typed drop (image, audio, path set, mesh, material graph, template, text). The host
  imports the drop through its native import path.
- **Author.** `Plugin::new().asset_source("icons", IconShelf)`.
- **Extensions.** None.
- **State.** Session; Cached thumbnails.
- **Saved.** N; dropped content is native (B). Fallback: imported assets stay.
- **Permissions.** None for bundled content; `files` for a picked folder; `network` after the broker.
- **UI.** Host browser panel with virtual grid, search and drag.
- **Performance.** I: a page ≤ 50 ms; thumbnails off the UI thread.
- **Obligations.** Host: paging, drag and drop, import. Plugin: stable item ids.
- **Conformance.** 100,000-item library pages without loading all · drop type matches the declared type.

#### `data.connector@1`

- **Purpose.** Brings outside data in as a refreshable table: file and folder queries, CSV, JSON, XML, local
  databases, catalogues, GIS attributes, later web sources (Power Query, EasyCatalog sources, Spreadsheet Server,
  XL-Connector).
- **Hosts.** GC Get Data · WC mail merge · DC data merge · DK · NC · FG variables · EC template rows · CC data links.
- **Contract.** A `Source` parameter struct (including a recorded step list as a repeating group). `schema(source)`
  returns typed columns; `pull(source, request)` streams rows into a sink and returns a snapshot with a revision and
  row keys. Runs in the job lane. The host binds the snapshot to a native table and keeps it as the offline value.
- **Author.** `Plugin::new().connector("folder-csv", FolderCsv)` with `type Source = FolderQuery; fn schema(..);
  fn pull(..)`.
- **Extensions.** `batch@1` (scheduled refresh in headless runs).
- **State.** Session.
- **Saved.** L: query plus snapshot. Fallback: committed rows marked offline; Warn on use, Block a fresh-data request.
- **Permissions.** `files`; `network` after the broker; credentials always host-held.
- **UI.** Host step editor with preview grid built from `ui.page`.
- **Performance.** O.
- **Obligations.** Host: atomic range update, row keys kept for compare and update. Plugin: deterministic pull for
  the same source revision.
- **Conformance.** Cancel mid-pull leaves the old snapshot · schema change reported before writing.

#### `io.importer@1`

- **Purpose.** Reads a foreign file into native objects or media: project formats, vector formats, mesh formats,
  notebooks, caption files, tracking data (BRAW Studio as a project import, Mesh Importer, MIF, SynthEyes import,
  Obsidian importer).
- **Hosts.** All 22 apps: open, place, import.
- **Contract.** `sniff(head, name)` returns a confidence without a call to the host. `import(cx, src, options)` reads a
  byte source by range and builds a staged draft through family operations, or declares a media source served by an
  `io.codec` entry of the same package. Returns a report of what it could not keep. Job lane.
- **Author.** `Plugin::new().importer("obj", ObjImporter)` with `type Options; type Ops; fn sniff; fn import`.
- **Extensions.** `batch@1`.
- **State.** None between imports.
- **Saved.** B. Fallback: imported content stays native.
- **Permissions.** None: the host passes the file the user picked as the kind input. Document edits are the staged
  draft the user confirms.
- **UI.** `ui.page` in the import page slot for options.
- **Performance.** O; memory bounded by the slot.
- **Obligations.** Host: one undo step for the import; preview of the report. Plugin: no reads outside the source.
- **Conformance.** Truncated file fails with a report, no partial commit · fuzzed input never traps the app.

#### `io.exporter@1`

- **Purpose.** Writes the work in another format or to a delivery target: image sequences, animated formats, web
  animation, mesh and texture sets, caption files, render-queue output modules, publish folders (GifGun, ProEXR
  export, Bodymovin, SurF, Collection Publisher to a folder), and planners whose output the host writes: imposition,
  CAM posts, planar nesting (DC, CC, SO, ST).
- **Hosts.** All 22 apps: export, save a copy, render queue, publish.
- **Contract.** Input is one of, as the slot defines (D21): a document projection (`cx.doc()`), rendered frames from
  the host render, rendered samples, a **resolved page display list** (pages or sheets after layout, with plot
  display lists of elements), a **reviewed-operation list** (CAM operations the user approved, with setup and stock)
  or a **scene snapshot** (meshes, materials, cameras and lights at one revision). Output is one of: **bytes** to a
  staged sink, a file group the host moves into place on success; or a **typed family plan** that the host's own
  writer executes (an imposition plan for the PDF writer, a toolpath plan for the CAM post, a planar placement with
  explicit unplaced quantities for the cut writer). The host validates a plan before its writer runs; the entry never
  holds the destination. Returns a report of losses. Job lane.
- **Author.** `Plugin::new().exporter("lottie", Lottie)` with
  `fn export(&mut self, cx: &mut ExportCx<'_, Self::Ops>, opts: Self::Options, out: &mut Staged<'_>) -> Result<ExportReport>`;
  a planning exporter writes `out: &mut FamilyPlan<'_, page::Imposition>` instead, and the builder method checks the
  pairing with the slot's output type.
- **Extensions.** `batch@1` (many outputs, receipts).
- **State.** None.
- **Saved.** N; settings as `asset.preset`. Fallback: Block the selected exporter; keep its settings.
- **Permissions.** None: the destination is the user's pick in the host export dialog. `document.read` when it reads
  beyond the slot's projection.
- **UI.** `ui.page` in the export page slot.
- **Performance.** O.
- **Obligations.** Host: atomic publish of the group; validate and execute a family plan with its own writer; cancel
  leaves nothing. Plugin: writes only to `Staged` or the plan.
- **Conformance.** Cancel at 50 % publishes nothing · report lists every dropped feature · an invalid family plan is
  refused before the writer runs · unplaced quantities in a placement plan are reported, never dropped.

#### `io.codec@1`

- **Purpose.** Encodes or decodes media streams inside the host pipeline: camera formats, EXR variants, texture
  compression, audio formats, image formats (MediaReactor, Exr-IO, BRAW, NVIDIA Texture Tools class encoders).
- **Hosts.** EC, FC, PC, LC, FG, MC, TC, SC, LP, AC, DC.
- **Contract.** All data moves through **bounded streaming buffers**: packets in and frames or samples out travel
  through fixed-size rings the host owns, and a full or empty ring makes the codec return, never allocate (D21).
  Decoder: `open(src)` returns stream info (size, rate, duration, colour tags, planes, and the **channel layout** as a
  named layout, not only a count). `seek(to)` moves to the nearest decodable point at or before `to` and reports it;
  the host decodes forward to the exact time. `decode` returns frames in **presentation order** with both
  presentation and decode timestamps, so the codec, not the host, undoes **timestamp reordering**. `flush` drains held
  frames at the end of a stream or before a seek. Encoder: `begin`, `push` in presentation order, `flush`, `finish`
  into a byte sink with rate control; it may emit packets in decode order with both timestamps. Compute context with
  Stream state per open stream.
- **Author.**

```rust
pub trait Decoder: Send + 'static {
    fn open(&mut self, src: &mut ByteSource<'_>) -> Result<StreamInfo>;
    fn seek(&mut self, to: Time) -> Result<SeekPoint>;
    fn decode(&mut self, input: &mut Packets<'_>, out: &mut Frames<'_>) -> Result<Progress>;
    fn flush(&mut self, out: &mut Frames<'_>) -> Result<Progress>;
}

pub enum Progress { NeedInput, OutputFull, Drained }

Plugin::new().decoder("braw", Braw).encoder("ktx2", Ktx2)
```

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

- **Purpose.** Thumbnails and quick previews for files and project items the app cannot read natively.
- **Hosts.** EC, FC, PC, VC, FG, AC, LC, MC, TC, SC, LP, DC, DK, PD, CC, SO, ST, NC, CA.
- **Contract.** `preview(src, size)` fills an image no larger than `size`, from a byte source. Compute context.
- **Author.** `Plugin::new().preview("blend-thumbs", BlendThumbs)`.
- **Extensions.** None.
- **State.** None; Cached by the host.
- **Saved.** N. Fallback: native thumbnail or placeholder.
- **Permissions.** None.
- **UI.** None.
- **Performance.** ≤ 50 ms per thumbnail.
- **Obligations.** Host: cache by content digest. Plugin: bounded memory.
- **Conformance.** Size respected · fuzzed input never traps.

#### `ui.decorations@1`

- **Purpose.** Badges and marks on items in host lists, answered as data the host draws: sync and review state on
  layers and clips, validation badges on cells and sheets, standards badges on CAD layers, stale-feature warnings in a
  feature tree, node diagnostics, issue badges in bookmarks, message and page row status (D33). It is a Provider, not
  a view, because thousands of rows must be answered as data, never mounted.
- **Hosts.** AC, CC, SO, MA, GC, NC, CA, EC, FC, PD, TC, MC and WC name it in their chapters;
  [ui.md §6.2](ui.md#62-which-app-has-which-slot) marks the item-badge slot in PC, VC, FG, LC, SC and DC too.
- **Contract.** The host asks with a batch of visible item ids of one item type (layer, clip, track, cell, row, node,
  page, message) and the document revision; the provider answers per item up to four decorations, each an icon (host
  icon set or a package icon), a tone token, a tooltip and an optional count. The host draws at most two per item
  with an overflow mark, caches answers per item and revision, and asks again only for items that changed or newly
  scroll into view. Clicking a decoration may run a command of the same package with the item as its target
  (manifest data). Items outside the entry's `document.read` scope are never in a batch. Session context.
- **Author.**

```rust
pub trait Decorations: Send + 'static {
    type Ext: ExtSet;
    fn decorate(&mut self, cx: &mut DecorCx<'_>, items: &ItemBatch<'_>, out: &mut Badges<'_>) -> Result<()>;
}

Plugin::new().decorations("sync-state", SyncBadges).targets(&[Target::Layer, Target::Clip])
```

- **Extensions.** None.
- **State.** Session; Cached answers per item and revision, kept by the host.
- **Saved.** N. Fallback: native badges stay; plugin decorations are absent. Persistence.md §4 has no row yet (see the
  requests at the end).
- **Permissions.** `document.read`, scoped to the listed item types.
- **UI.** Host-drawn badges in the item-badge slot, tooltip on hover, overflow count.
- **Performance.** I: a batch of 256 items ≤ 8 ms; zero calls while scrolling over cached rows.
- **Obligations.** Host: batch visible ids, cache by revision, cap and order badges, draw them. Plugin: answer only
  for the ids given; at most four decorations per item.
- **Conformance.** Scrolling a 100,000-row list asks only for visible batches · a change to one item re-asks only for
  that item · more than two decorations show an overflow mark · an item outside the read scope is never sent.

### 2.7 Command

#### `command@1`

- **Purpose.** One named action that reads and edits the document in one transaction: keyframe assistants, rig
  builders, path operations, organisers, batch renamers, layout tools, CAD commands, mail actions (Ease and Wizz,
  Duik builders, Express Tools, Kutools, VectorFirstAid, Lee Mac tools).
- **Hosts.** All 22 apps: menus, toolbar, palette, context menus, shortcuts, quick actions, macros, the agent bridge.
- **Contract.** `run(cx, args)` on the session. `args` come from a generated form, a macro step, a script or the
  agent bridge. The context gives the document snapshot, selection, family reads and one `edit` transaction. Placement,
  enablement (`when` predicate over selection kind and count, evaluated by the host with no call) and default
  shortcut are manifest data. Returns an outcome; one undo step at most.
  **Questions (D18).** While it runs, a command may ask the user typed questions, one at a time, before or between
  its reads and outside `edit`. Two question types are core, so every `command` host serves them: **choice** (one of
  a listed set of options) and **node** (pick a node of a declared type, through the host's own picking). Two are
  geometric and need `prompts@1`, offered by hosts with a canvas and a command line: **point** (a position in
  document space, snapped by the host) and **distance** (a length typed or picked from a base point). The host shows
  the question in its own UI (prompt line, pick cursor, choice list) and returns `Given(value)` or `Cancelled`. Every
  answer is **recorded** with the step: a macro or a test replays the command with the recorded answers and asks
  nothing. A point answer records its value, the coordinate frame it was given in and, when it came from a snap, the
  snap kind and the nodes it referenced, so a snapped intersection is re-resolved against those nodes on replay
  (fails `StaleAnswer` when they are gone). A headless run with an unanswered question fails `AnswerMissing`.
- **Author.**

```rust
type Stagger = (motion::SelectedKeys, motion::ShiftKeys);

fn stagger(cx: &mut CommandContext<'_, Stagger>, args: StaggerArgs) -> Result<()> {
    let keys = cx.doc().motion()?.selected_keys()?;
    cx.doc().edit("Stagger keys", |tx| {
        for (i, group) in keys.by_layer().enumerate() {
            tx.motion()?.shift_keys(group, args.step * i as f64)?;
        }
        Ok(())
    })
}

Plugin::new().command("stagger", stagger).place(Place::menu("animation.keyframe"))
```

```rust
pub trait Question: 'static {
    type Value: Recorded;
    type Needs: ExtSet;
}

pub struct Choice<'a> { pub prompt: Text, pub options: &'a [ChoiceItem] }
pub struct PickNode { pub prompt: Text, pub filter: NodeFilter }
pub struct PickPoint { pub prompt: Text, pub base: Option<Point> }
pub struct Distance { pub prompt: Text, pub from: Option<Point> }

impl Question for Choice<'_> { type Value = ChoiceKey; type Needs = (); }
impl Question for PickNode { type Value = NodeRef; type Needs = (); }
impl Question for PickPoint { type Value = PointAnswer; type Needs = (Req<Prompts>,); }
impl Question for Distance { type Value = Length; type Needs = (Req<Prompts>,); }

pub enum Answer<T> { Given(T), Cancelled }

impl<O: OpSet, E: ExtSet> CommandContext<'_, O, E> {
    pub fn ask<Q: Question>(&mut self, question: Q) -> Result<Answer<Q::Value>>
    where
        E: Includes<Q::Needs>;
}
```

  `CommandContext<'_, O, E>` takes the command's extension set as its second parameter, `()` by default. `ask` for a
  point or a distance compiles only when that set requires `prompts@1`.
- **Extensions.** `preview@1` (staged live preview while a dialog or a question is open; Cancel restores) ·
  `prompts@1` (point and distance questions) · `batch@1` · `scripts@1` (runs a user script) · `workspace@1`.
- **State.** Session.
- **Saved.** B. Fallback: accepted edits remain; a macro step naming the command is reported unavailable.
- **Permissions.** Derived from the operation set: usually `document.read` and `document.edit` with selection scope.
  Questions need no grant: the answer is the user's act.
- **UI.** Host menu item, palette row, generated form from `Args`; host prompt line and pick cursor for questions;
  optional sibling `ui.page` in the dialog slot (D36).
- **Performance.** I.
- **Obligations.** Host: validate and commit once, record the step and its answers for macros. Plugin: no edits
  outside `edit`; no question inside `edit`.
- **Conformance.** Empty selection makes no history · failure mid-transaction leaves no change · macro replay equals
  interactive run and asks nothing · a cancelled question leaves no change · a recorded snapped point re-resolves
  against its nodes, and fails `StaleAnswer` when one is deleted · a headless run with no recorded answer fails
  `AnswerMissing`.

### 2.8 Views

All seven view kinds use the `View` trait and runtime of [ui.md §1](ui.md#1-model-in-one-page): the plugin describes a
tree, the host draws it, an idle view costs no calls. They differ in slot, projection and size. Common fields:
**State** Session (view struct) plus host presentation state · **Permissions** none to draw; reads and edits go
through declared operations · **Performance** I, at most one turn per display frame, 50 ms turn budget ·
**Obligations** host never waits on a turn; plugin keeps keys stable.

#### `ui.panel@1`

- **Purpose.** A dockable panel or task pane: tool panels, libraries, retouch panels, scopes, token managers, review
  lists, editors (TK9, Motion Tools Pro, Tokens Studio, EasyCatalog panel, Excalibur).
- **Hosts.** All 22 apps (dock panel or task pane).
- **Contract.** Mounted when visible; `ui()` runs on events, watched projections, timers and job completions. Reaches
  the document through its operation set and commands of its package.
- **Author.** `Plugin::new().panel("retouch", Retouch::default())` with `impl View for Retouch`.
- **Extensions.** `taps@1` (viewer output and audio buses at a reduced rate). 3D display uses the `Viewer3d` widget.
- **Saved.** N; layout kept by the workspace. Fallback: placeholder or built-in body.
- **UI.** Full widget set, canvas, host specialist widgets.
- **Conformance.** Idle panel makes zero calls for 60 s · placeholder shown when missing · layout restored.

#### `ui.inspector@1`

- **Purpose.** A section in the host's properties area for a target kind: extra properties, object metadata, smart
  properties, element editors.
- **Hosts.** All 22 apps.
- **Contract.** Shown when the selection matches the manifest's `targets` rule (host-evaluated). The view gets the
  target projection. Rows may bind directly to properties with `Bind::prop` and never call the plugin.
- **Author.** `Plugin::new().inspector("specs", Specs).targets(&[Target::Layer])`.
- **Extensions.** None.
- **Saved.** N. Fallback: native fields and the generic parameter editor.
- **UI.** Widget set; height capped by the slot.
- **Conformance.** Selection change remounts with the new target · bound row edits make no plugin call.

#### `ui.param@1`

- **Purpose.** A custom editor cell for one parameter or a compound of parameters: flare designers in a row, EQ
  curves, gradient maps, falloff curves.
- **Hosts.** All 22 apps wherever generated parameters appear.
- **Contract.** `ParamEditor` of [ui.md §2.8](ui.md#28-custom-parameter-editors-uiparam1): receives a `Draft<T>`,
  begins, sets and commits; the host owns label, keyframe button, reset and mixed state.
- **Author.** `Plugin::new().param_editor("falloff-editor", FalloffEditor)` referenced by
  `#[param(editor = "falloff-editor")]`.
- **Extensions.** None.
- **Saved.** N. Fallback: generic editor.
- **UI.** Widget set and canvas inside the cell.
- **Conformance.** A drag is one undo step · trap falls back to the generic editor.

#### `ui.page@1`

- **Purpose.** A page in a host frame: export and import option pages, preferences, welcome cards, modal dialogs and
  wizards, and full-window **workspaces** that hold a self-contained editor with a real preview (Nik window, Mocha
  workspace, Particular designer, Looks).
- **Hosts.** All 22 apps: export page, import page, preferences, welcome, `dialog`, and the `workspace` slot (D35);
  SC and LP also in the `instrument-window` slot.
- **Contract.** A `View` with the page's projection, in any frame the host owns; a `ui.panel` is the docked view. A
  dialog is a `ui.page` in the `dialog` slot, and there is no dialog kind (D36). In a dialog the host owns the button
  row, Escape and Cancel. In
  a workspace the host owns the window chrome and transport; the page may hold `Preview`, `FrameViewer`, `Viewer3d`,
  `Spectrogram` and `PianoRoll` widgets (§3.2) and canvas tools scoped to those widgets.
- **Author.** `Plugin::new().page("designer", Designer::default()).slot(PageSlot::Workspace)`.
- **Extensions.** `taps@1`.
- **Saved.** N. Fallback: native page or an unavailable row.
- **UI.** Full widget set.
- **Conformance.** Cancel restores the preview state · workspace closes cleanly mid-gesture.

#### `ui.status@1`

- **Purpose.** A compact status item: word counts, proofing counts, loudness, selection statistics, sync state.
- **Hosts.** All 22 apps.
- **Contract.** A `View` at most 320 logical pixels wide; host feeds (`Feed::meter`) draw without calls.
- **Author.** `Plugin::new().status("readability", Readability)`.
- **Extensions.** `taps@1`.
- **Saved.** N. Fallback: host status stays.
- **UI.** Text, icon, meter, popover.
- **Conformance.** Width cap enforced · hidden item gets no turns.

#### `ui.overlay@1`

- **Purpose.** Passive marks over the canvas: guides, measurements, precedent arrows, finding marks, flare position
  guides. Badges on items in host lists are `ui.decorations` (§2.6).
- **Hosts.** All 22 apps.
- **Contract.** A retained list of marks in a document space, with token colours.
  Updated when watched data changes. Never part of render or export.
- **Author.** `Plugin::new().overlay("dims", Dimensions)` with
  `impl Overlay for Dimensions { fn draw(&mut self, cx: &ViewCx, out: &mut Marks<'_>) -> Result<()> }`.
- **Extensions.** `view3d@1`.
- **Saved.** N. Fallback: discarded.
- **UI.** Display list items; hit regions for tooltips only.
- **Conformance.** Overlay absent from export · pan and zoom make no calls.

#### `ui.lane@1`

- **Purpose.** A row in a timeline, track list or layer list: analysis curves, beat markers, transcript rows, clip
  editors docked under a clip, lip-sync poses.
- **Hosts.** EC, FC, PC (animation), FG Motion, AC, SC, LP, DC (layers and Track Changes rows).
- **Contract.** A `View` in `Timeline` space with the row's time span and zoom; host draws header, height, collapse,
  solo and mute. With `clip@1` the lane mounts in the host's clip-editor slot under one clip.
- **Author.** `Plugin::new().lane("beats", BeatLane)`.
- **Extensions.** `taps@1` · `clip@1` (mounts under one clip in the clip-editor slot).
- **Saved.** N. Fallback: native lane or inert row.
- **UI.** Widget set plus `TimelineStrip`, `Waveform`, `PianoRoll`.
- **Conformance.** Scroll and zoom make no calls · lane follows clip moves.

### 2.9 Tool

#### `tool.pointer@1`

- **Purpose.** A tool the user picks and drags in a viewport: pens, reshape tools, warp tools, pick tools, gizmos,
  spline tools for trackers, CAD grips, selection tools (InkScribe, VectorScribe, Reform, Warp Projection, Motion
  Tracker pick, KineFlex).
- **Hosts.** Every app with a canvas: all except MA.
- **Contract.** The `Tool` trait of [ui.md §5.4](ui.md#54-tools-toolviewport1-toolbrush1-toolselection1-toolgizmo1):
  `gesture(Begin | Update | End | Cancel, tx)` with ordered samples (all samples for pen tools), host-snapped
  positions and a staged transaction; the host shows staged edits as a private preview and commits once on End.
  `options` builds the options bar; `overlay` draws handles.
- **Author.** `Plugin::new().tool("width", WidthTool::default())`.
- **Extensions.** `view3d@1` (rays and picks in 3D views). A command's point question uses the host's own pick, not
  a plugin tool (§2.7).
- **State.** Session (tool state); gesture state discarded on Cancel.
- **Saved.** B. Fallback: gesture cancelled; earlier commits stay.
- **Permissions.** `document.read` near the gesture and `document.edit` of the captured target.
- **UI.** Tool palette, options bar, cursor, handles.
- **Performance.** I at input rate: an Update turn ≤ 8 ms.
- **Obligations.** Host: one undo step per gesture; cancel restores. Plugin: stage the full delta from base on every
  Update.
- **Conformance.** Cancel leaves nothing · 240 samples per second processed without dropping End · snap results come
  from the host.

### 2.10 Job

#### `job@1`

- **Purpose.** Long work with progress and cancel: trackers, solvers, bakers, analysis, merges, transcription,
  nesting, batch runs, report builders (Mocha analysis, Neat profile, sbsbaker, Deepnest, HDR merge, Mixed In Key).
- **Hosts.** All 22 apps.
- **Contract.** `run(cx, args)` in the job lane on its own instance, so the plugin's session stays responsive. The
  context gives frozen snapshot reads, media reads, `progress(fraction, stage)`, `cancelled()`, placement-data writes
  for its package's entries, a staged output group, and one final transaction that the host revalidates against the
  current document before commit. Staged files publish only after that transaction commits, with an outcome per
  file; there is no atomic claim across both (D26). A late result for a closed document is dropped.
- **Author.**

```rust
pub trait Job: Send + 'static {
    type Args: Params;
    type Ops: OpSet;
    type Ext: ExtSet;
    fn run(&mut self, cx: &mut JobCx<'_, Self::Ops>, args: Self::Args) -> Result<JobOutcome>;
}

Plugin::new().job("track", PlanarTrack)
```

- **Extensions.** `batch@1` (item list, per-item receipts, resume, headless) · `clip@1` · `workspace@1` · `inference@1`
  (host service calls, not a plan node).
- **State.** Session for the run; checkpoints with `batch@1`.
- **Saved.** B results, placement data, or files. Fallback: pending work stops; committed results stay.
- **Permissions.** From its operations: typically `document.read`, `media.read` and `document.edit`; `files` for
  outputs outside the slot.
- **UI.** Host job list with progress and Cancel; `ui.job_progress(job)` in views.
- **Performance.** O.
- **Obligations.** Host: never block the UI; drop stale results. Plugin: check `cancelled()` at least every 100 ms.
- **Conformance.** Cancel within 100 ms · document closed mid-run drops the result · final transaction against a
  changed document is revalidated or refused.

### 2.11 Hooks

#### `hook.event@1`

- **Purpose.** Runs on an app event: after open, save, export, selection change, committed change in a scope, item
  added, recalculation settled, asset or font missing, show started, player steps, device input after the devices
  permission ships (Snapshot on Export, TinyPNG on export, InCatalog triggers, Folder Watch, frame scripts).
- **Hosts.** All 22 apps.
- **Contract.** `on(cx, event)` after the event commits, with a typed payload and a deadline. It may read, propose,
  start a job or edit in its own transaction. Events come from a closed list in the registry; coalesced for change
  events, never for ordered ones. With `reactor@1`, it runs inside the triggering transaction (§3.2). **Replies
  (D19):** an event may define a typed, bounded reply: an ordered list of actions from that event's own vocabulary
  (an AniCraft player step offers go to frame, play, stop, set variable), at most the event's declared count. The
  host validates and applies the list in order; if the step that raised the event is cancelled first (stop, seek),
  the host drops the reply. An event with no vocabulary has an empty action type, so its reply cannot hold anything.
- **Author.**

```rust
pub trait HookEvent: 'static {
    type Payload;
    type Action: Recorded;
    const MAX_ACTIONS: usize;
}

pub trait EventHook<Ev: HookEvent>: Send + 'static {
    fn on(&mut self, cx: &mut HookCx<'_>, event: &Ev::Payload, reply: &mut Reply<'_, Ev::Action>) -> Result<()>;
}

Plugin::new().on("relink", &[Event::Opened, Event::AssetMissing], Relink)
Plugin::new().on_event::<player::StepEntered>("frame-script", FrameScript)
```

- **Extensions.** `reactor@1` · `scripts@1` · `batch@1`.
- **State.** Session.
- **Saved.** N. Fallback: report unavailable subscription.
- **Permissions.** Operation set; `background` to run with no view open.
- **UI.** Notifications.
- **Performance.** E.
- **Obligations.** Host: deliver once per event per generation. Plugin: idempotent handling.
- **Conformance.** Reload delivers once · bulk edit coalesces change events · a reply longer than the event's bound
  is refused whole · a reply to a cancelled step is dropped · actions apply in reply order.

#### `hook.timer@1`

- **Purpose.** Periodic work: backups, folder refresh, library sync, reminders (TPG LR Backup, Folder Watch polling,
  MailCraft Snooze).
- **Hosts.** All except GC and WC (their chapters offer no timer).
- **Contract.** `tick(cx)` every declared interval, minimum 1 s, never overlapping its previous tick.
- **Author.** `Plugin::new().every("backup", Duration::from_secs(600), Backup)`.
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
- **Hosts.** All 22 apps.
- **Contract.** `check(cx, moment)` returns `Allow`, `Warn(findings)` or `Block(reason, findings)` within the deadline.
  A missed deadline applies the moment's policy (advisory: Allow with a notice; required: Block). Before an
  irreversible host action (send, publish), the host consumes the answer as advisory data: the check's context has no
  transaction, no question and no confirmation route, and only the host asks the user and acts (D19).
- **Author.** `Plugin::new().check("brand", &[Moment::BeforeExport], BrandGate)`.
- **Extensions.** `batch@1` (headless gates).
- **State.** Session.
- **Saved.** N. Fallback: Warn for advisory checks, Block when policy requires a result.
- **Permissions.** `document.read`.
- **UI.** Host shows warnings and blocks with the findings list.
- **Performance.** E: 2 s.
- **Obligations.** Host: the user can always override Warn; Block is overridable only by policy. Plugin: no edits.
- **Conformance.** Deadline miss follows policy · Block names a reason · a check before send has no edit or question
  route.

### 2.12 Elements

An element is content the plugin owns inside the document. It has three parts: **data** (typed, versioned, saved by
the host), a **render** part that runs in the compute context and turns data plus resolved references into a
rendition, and an optional **session** part for interaction and editing. The host saves a fallback rendition with
every change, so the document opens, lays out, prints and plots without the plugin. Opening runs nothing: saved
renditions show until the next evaluation, and only for entries the user already turned on (D24).

```rust
pub trait Element: Send + Sync + 'static {
    type Data: ElementData;
    type Ext: ExtSet;
    fn render(&self, cx: &RenderCx<'_, Self>, data: &Self::Data, refs: &Resolved<'_>, out: &mut Rendition<'_>) -> Result<()>;
    fn event(&mut self, _cx: &mut ElementCx<'_, Self>, _data: &Self::Data, _ev: &ElementEvent) -> Result<Option<Self::Data>> {
        Ok(None)
    }
}

pub struct Rendition<'a> {
    pub screen: DisplayList<'a>,
    pub plot: DisplayList<'a>,
    pub bounds: Rect,
    pub hits: HitRegions<'a>,
    pub grips: Grips<'a>,
    pub snaps: SnapPoints<'a>,
    pub anchored: Anchored<'a>,
    pub measured: Measured,
}

pub struct Measured {
    pub size: Size,
    pub ascent: f32,
    pub descent: f32,
    pub baseline: f32,
    pub text: AccessibleText,
}
```

The rendition contract is the same for every element kind (D20):

| Part | Meaning |
|---|---|
| `screen` | The display list (paths, text runs, images, clips) the host draws in views |
| `plot` | The display list for print and plot: device-precision vectors, line weights and plot styles, no screen-only marks. Empty means "same as `screen`" |
| `hits` | Hit regions for selection and tooltips, tested by the host with no call |
| `grips` | Named handles (id, position, kind). Dragging one sends `ElementEvent::Grip`; the entry returns new data |
| `snaps` | Named snap points (name, position, kind: end, mid, centre, insertion, custom) that the host's snapping uses with no call |
| `anchored` | Geometry tied to host anchors (a text frame's position after layout, another node's edge). The host re-evaluates it after layout and after remote edits without calling the entry |
| `measured` | The measured fallback: size, ascent, descent, baseline and accessible text, versioned with the data, so the host lays out and reflows the element without running it |

`event` returns new data; the host commits it as one edit. References (nodes, ranges, anchors) are declared in data;
the host re-renders when they change.

#### `element.object@1`

- **Purpose.** A live object: diagrams with connectors, associative dimensions, barcodes, trap layers, CAD custom
  entities, live text-on-curve, generated layers, point-cloud references, CAM operations (Autoflow, SmartBalloons,
  ARCTEXT, AutoCAD Architecture objects, CloudWorx).
- **Hosts.** EC, PC (smart object source), VC, FG, AC, MC, WC, DC, GC, DK, PD, CC, SO, ST, NC.
- **Contract.** As above. Render output is a rendition in object space, with grips, named snap points, a plot list,
  anchored geometry and a measured fallback.
- **Author.** `Plugin::new().object("connector", Connector).editor(ConnectorPage)`.
- **Extensions.** `entity@1` (CAD and geometric) · `baseline@1` (inline in text) · `show@1` · `view3d@1`.
- **State.** Data saved; Cached renditions.
- **Saved.** OO. Fallback: saved rendition (screen and plot lists, bounds, measured fallback); select, move, delete
  and copy by the host.
- **Permissions.** None for its own object. Inserting one is a `command` with `document.edit`.
- **UI.** Inspector rows from `Data` (it derives `Params`); grips; double-click opens the editor page.
- **Performance.** I; render ≤ 2 ms per object; regeneration of 10,000 objects ≤ 1 s.
- **Obligations.** Host: re-render on reference change; re-evaluate anchored geometry after layout and remote edits;
  save the rendition with every commit. Plugin: render pure.
- **Conformance.** Document with 1,000 objects opens without the plugin and loses nothing · reference moved
  re-renders once · anchored geometry follows a reflow with no entry call · plotting without the plugin uses the
  saved plot list · copy into another document carries data and rendition.

#### `element.field@1`

- **Purpose.** Inline content that recomputes: citations, cross-references, calculated variables, merge fields,
  equations inline, page numbers in custom formats (Zotero fields, MathType inline, DataPoint, Lee Mac fields).
- **Hosts.** EC source text, FG, WC, DC, DK, PD, CC, NC.
- **Contract.** Render returns a styled text run (or an inline object with `baseline@1`) with spoken text and the
  measured fallback. Refresh happens on reference change, on demand, or at a moment (save, print).
- **Author.** `Plugin::new().field("cite", CiteField)`.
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
  the saved advance and baseline.

#### `element.widget@1`

- **Purpose.** An interactive object everyone who opens the document can use: polls, timers, checklists, voting,
  form controls, prototype behaviour, show-time quizzes (lil poll, FigJenda, Interactive Input Fields, ClassPoint
  local parts).
- **Hosts.** FG, WC (content controls), GC (sheet controls), DK, NC, AC (frame scripts).
- **Contract.** Data is the widget's state. `event` must be pure `update(state, event) -> state`, so peers and
  documents without the plugin can replay accepted events. Render returns a view tree rendered as a display list.
- **Author.** `Plugin::new().widget("poll", Poll)`.
- **Extensions.** `shared@1` · `show@1`.
- **State.** Data.
- **Saved.** OO. Fallback: saved tree as a display list, interactions absent.
- **Permissions.** None.
- **UI.** In-canvas.
- **Performance.** I.
- **Obligations.** Host: one small edit per event; merge per `shared@1`. Plugin: pure update.
- **Conformance.** Two peers applying the same events agree · no plugin: picture shown.

#### `element.chart@1`

- **Purpose.** A chart type bound to data: waterfall, Mekko, Gantt, Sankey, bullet, small multiples, CAD schedules
  as charts (think-cell, Mekko Graphics, Zebra BI, Peltier charts).
- **Hosts.** EC data layer, FG, WC, DC, GC, DK, VC, CC.
- **Contract.** Data holds a dataset binding (a table range, a connector snapshot, or embedded rows), chart
  parameters and three things the kind owns (D20). **Stable series roles:** each series has a stable id and a role
  (category, value, stack, x, y, size, label), kept through reorder, insert and rename in the source. **Editable
  marks:** labels and marks are editable in place through `event`; an edit is saved as an override keyed by series id
  and point key, so it survives a refresh. **Last-good data:** the data keeps the last dataset that rendered without
  error; a missing, pending or failing source renders from it, marked stale. Render returns marks, labels and grips.
  The host refreshes on source change, including across apps through a `transfer` link.
- **Author.** `Plugin::new().chart("waterfall", Waterfall)`.
- **Extensions.** `show@1`.
- **State.** Data; Cached render.
- **Saved.** OO. Fallback: saved drawing with the last-good data.
- **Permissions.** None: the binding is resolved by the host.
- **UI.** Inspector from parameters; in-place handles.
- **Performance.** I: render ≤ 16 ms for 10,000 points.
- **Obligations.** Host: resolve bindings, keep series ids and roles, keep the last-good data. Plugin: deterministic
  layout.
- **Conformance.** Source edit re-renders · series reorder keeps per-series styling and roles · a label edit survives
  a refresh · a deleted source renders the last-good data marked stale.

### 2.13 Assets

Assets have no code. They install with no prompt, bind to slots like any entry, and are applied through the host's
normal edit path. Common fields: **State** none · **Permissions** none · **Performance** none · **Obligations** host
validates schema and size, refuses active content · **Conformance** malformed file rejected at install; apply twice
is idempotent; missing asset follows its fallback row in [persistence.md §4](persistence.md#4-fallbacks-by-kind).

| Kind | Content | Targets and hosts | Saved |
|---|---|---|---|
| `asset.preset` | Typed values with schema version and a target: one entry, or a host feature (develop settings, export settings, CSL style for a `cite.source`, preflight profile for a `doc.checker`, plot styles, mail rules, graphic styles) | All 22 | D, copied on apply |
| `asset.lut` | `.cube`, `.3dl` or `.csp` with domain, size and input and output colour tags | EC, FC, PC, LC, FG, DC, MC, TC, DK | D, embedded on use |
| `asset.palette` | Named colours with space, spot and ink identity | All visual hosts | D |
| `asset.gradient` | Stops with positions, midpoints and interpolation space | EC, PC, VC, FG, DC, MC, AC, DK | D |
| `asset.brush` | Tips, dynamics, textures; `.abr` subset through the host reader | PC, TC, VC, AC, NC, PD | D |
| `asset.pattern` | Tileable raster or vector, with scale and repeat | EC, PC, VC, FG, DC, MC, CC, ST | D |
| `asset.template` | A document or fragment with typed slots (text, colour, media, choice); motion templates; material graphs; symbol libraries and reusable graph instances (symbols are templates, D16) | All 22 | D, copied |
| `asset.theme` | UI colour tokens within host contrast limits; document themes | All 22 | D |
| `asset.workspace` | Panel layouts by stable panel keys | All 22 | D |
| `asset.keymap` | Shortcut sets by command id | All 22 | D |
| `asset.shader` | WGSL plus a parameter table, naming one interface (D23). `image`: the host derives a `raster.effect`, `raster.generator` or `raster.transition`. `canvas`: a shader canvas in views. `surface`: material shading in a lit viewport, the host owning the vertex stage | EC, FC, PC, FG, DC, MC, TC, DK | As derived kind; `surface` is D |
| `asset.dictionary` | Word lists, term rules, hyphenation, with language tags | WC, MA, DK, NC, DC, FG, EC, PD | D |
| `asset.snippet` | Text, rich text, expression text, graph fragments, block libraries, user scripts with a language tag | All 22 | D, inserted |
| `asset.macro` | A typed list of command steps with saved arguments, replayed by the host | All 22 | D |
| `asset.model` | A model file for the host inference service with input and output tensor schema and licence | EC, FC, PC, LC, SC, WC, MA, GC, DC, FG | D |
| `asset.locale` | Strings for the package's entries | All 22 | D |

Large content (sample libraries, scans) is not an asset: it stays outside, found by identity via `streaming@1` or
`files`.

## 3. Kinds and extensions added by this chapter

### 3.1 Decisions on the uncovered needs

Each need the requirements study left without a contract gets the smallest fitting form. One needed a new kind:
`cad.feature`, for exact parametric features (D16).

| Need (requirements ref) | Decision | Form | Reason |
|---|---|---|---|
| Clip-level audio analysis and editing, Melodyne-class (K54, H28) | `audio.effect` + `clip@1`, with a `job` for analysis and a `ui.lane` or `ui.page` in the clip-editor slot | Extension | The render is an ordinary audio processor; only its input (the whole clip by random access) and its placement (on a clip, following splits) differ |
| CAD custom entities (K86, H39) | `element.object` + `entity@1`; grips and named snap points are core parts of every element (D20); `geometry.snap` for app-wide snaps | Extension | An entity is an owned object with more representations, not a new execution pattern |
| Exact parametric features (K88; SO) | `cad.feature`: named topology in, a plan of exact host modelling operations out | New kind (D16) | No existing kind takes named topology or plans exact solids; a mesh or a command cannot keep a feature live in the tree |
| Self-contained editor surfaces with a real preview (U08, U15; H02, H04, H08, H16, H27) | `ui.page` in a new `workspace` slot, plus host widgets `Preview`, `FrameViewer`, `Viewer3d`, `Spectrogram`, `PianoRoll` | Host widget and slot | The preview must be the host's own render; a plugin-drawn copy would drift from export |
| Expression and formula functions (K19, K77) | Existing `expr.function` and `table.function`; one `.function` registration covers both; `async@1` for pending results | Existing kinds plus extension | The two evaluators differ in value types, not in contract |
| Scripting (K101, H30, H38) | `scripts@1` on `command`, `note.effect` and `hook.event`: the entry is an interpreter, the user script is an `asset.snippet` or document text with a language tag | Extension | A language runtime is an ordinary sandboxed entry; the user's script can do only what the entry was granted |
| Compound effects that nest other effects (K14, K60, H02, H29) | `nest@1`: a plan may contain other entries as nodes; the host plans and runs them | Extension | The host stays the composer; no plugin calls another plugin |
| Batch and per-item receipts (K73, K94, K102, H14, H37) | `batch@1` on `job`, `command`, `io.importer`, `io.exporter`, `doc.checker`, `data.connector`, `hook.*`; receipts are a document API feature | Extension and document API | Batching is a way of running existing kinds |
| Scene and geometry reads (R08–R13; H01, H03–H05, H11) | `scene@1`, `geometry@1`, `layers@1`, `aux-channels@1` for Processors; the `scene` and `vector` families for session kinds | Extensions | Each is an input a plan requests; offering it is the app's choice |
| Named outputs (W02; H10, H08) | `outputs@1`: typed extra outputs (coverage, ids, depth, motion) taken by reference; a mask generator may output coverage only (D11) | Extension | A keyer's matte and a tracker's mask are more outputs of the same processor |
| Modulators and audio-driven parameters (K59, B16) | Control ports on audio kinds (D10), routed with `control-out@1`; `modulation@1` to receive host offsets | Port type and extensions | The host owns links, depth and display; a next-block rule keeps render order out of the result |
| Meters and analysers (K57, K09) | `telemetry@1` for a processor's own data; `taps@1` for viewer and bus taps | Extensions | Never delays audio or playback |
| RAW develop stages (K17) | `raster.effect` + `raw@1` and `color.transform` in LC and PC develop slots | Extension and slots | A develop stage is a slot, not a kind (D16) |
| Constraints and reactors (K87, H38) | `hook.event` + `reactor@1` | Extension | Same event model, but inside the triggering transaction |
| Command questions (K84, U21) | `command` core questions (choice, node) + `prompts@1` (point, distance), answers recorded (D18) | Core and extension | Every command host can ask a choice and a node pick; geometric picks need a canvas and a command line |
| Show-time and playback behaviour (K28, K119) | `show@1` on elements | Extension | Same element, live in show mode |

### 3.2 Additions and the extension list

**Kinds added: one.** `cad.feature@1` (Processor, §2.3, D16). This chapter also gives `ui.decorations@1`, which
Appendix A already names, its full section (§2.6, D33). With them the chapter specifies all 62 kinds of Appendix A:
17 Processor, 12 Provider, 1 Command, 7 View, 1 Tool, 1 Job, 3 Hook, 4 Element and 16 Asset kinds. **Reserved:**
`device.script` (hardware controller scripts), after the core, with the `devices` permission (D16). Names from
earlier drafts that are not in Appendix A are not kinds: a dialog is a `ui.page` in the `dialog` slot (D36), a
develop stage is a slot for `raster.effect` and `color.transform`, every viewport tool is a `tool.pointer`, a brush
engine is a `paint.brush`, a MIDI effect is a `note.effect`, a preflight rule is a `doc.checker` with `asset.preset`
profiles, a symbol is an `asset.template` and an expression function is an `expr.function`.

**Extensions, version 1.** This table is the single complete list (40 extensions); Appendix A points here, and an
extension missing from it cannot be offered.

| Extension | Applies to | Adds | Offered by (first hosts) | Reference users |
|---|---|---|---|---|
| `temporal@1` | `raster.effect`, `raster.generator`, `raster.transition` | Reads of the bound input at other times (≤ 64 samples per plan, declared window), shutter interval and samples, output-to-source time map | EC, FC, AC, LC | Twixtor, echo, deflicker, RSMB |
| `feedback@1` | `raster.effect`, `raster.generator`, `vector.effect`, `mesh.effect` | Causal stream state: a state buffer and persistent shader targets carried frame to frame; host renders in order, checkpoints every N frames, pre-rolls, resets on seek | EC, FC, AC | Particular, Feedback, Plexus growth |
| `layers@1` | Raster kinds | `LayerRef` parameters resolved at a time, with the choice of source, masks or effects applied | EC, FC, AC, PC | Displacement maps, Set Matte |
| `geometry@1` | Raster and vector kinds, `motion.modifier` | Mask paths and coverage, shape paths, glyph outlines with glyph ids, mesh assets, of the bound and referenced layers at a time | EC, FC, AC, VC, FG | Plexus, 3D text extrusion, mask-aware glows |
| `aux-channels@1` | Raster kinds | Typed non-colour planes: depth, motion vectors, normals, position, object id, Cryptomatte with coverage; colour management off | EC, FC, PC | Cryptomatte, Lenscare depth |
| `scene@1` | `raster.effect`, `raster.generator` | Camera, lights and 3D layer transforms at each sample time; a depth output the host composites with its own 3D | EC, FC | Element 3D, Particular, Real Lens Flares |
| `outputs@1` | Raster kinds | Typed outputs beyond `main` (D11): coverage, ids, depth, motion, at most 16. The slot picks the stack output; another placement takes one by reference as a track matte, layer input or node port | EC, FC, PC, MC | Keyers, trackers, AOV splitters, mask generators |
| `extent@1` | `raster.effect` | An output grid that differs from the requested grid. Offered only by export-only slots, which the document does not re-evaluate (D12); in saved slots, resolution changes are commands | LC, FC (export stages) | Upscalers at export, lens reprojection |
| `raw@1` | `raster.effect` | Input at a declared develop point (mosaic planes, camera linear, scene linear) with process version | LC, PC | Negative Lab Pro, DxO-class demosaic |
| `interact@1` | Processor kinds with a canvas | Session-side overlay and drag code for the placement, beyond declared handles | EC, FC, PC, VC | Flare position, corner pins, mesh warp |
| `gpu-compute@1` | Raster kinds, `mesh.effect`, `material.node` | Beyond the core compute passes: storage buffers that persist across passes and a GPU result ≤ 64 KiB fed to a later planning request | EC, FC, PC, MC, TC | Particle sims, histograms |
| `draw@1` | `raster.effect`, `raster.generator` | Draws of host-owned vertex, index and instance buffers with a depth attachment (D34); the plugin never holds the device | EC | Particles with instanced meshes, Element 3D-class renderers |
| `inference@1` | Raster kinds, text providers, `job` | Host inference node or service call with a package `asset.model`, tiled, budgeted | EC, FC, PC, LC, WC | Upscale, segmentation, local grammar models |
| `nest@1` | Raster kinds, `color.transform`, `material.node`, audio kinds | Other entries as plan or graph nodes, depth ≤ 4; children keep their own parameters, state and fallback; exposed parameters | EC, FC, PC, SC, LP, MC | S_Effect builder, Looks, Patcher, racks |
| `telemetry@1` | Raster and audio kinds | Small records from the processor to its own views, drop-oldest, at display rate | SC, LP, FC, EC | Meters, analyser EQ, tracker status |
| `sidechain@1` | Audio kinds | Extra input buses with layouts | SC, LP, FC | Compressors, vocoders |
| `multi-out@1` | Audio kinds | Extra output buses | SC, LP | Drum machines, Kontakt-class multi-out |
| `note-expression@1` | `audio.instrument`, `note.effect` | Per-note pitch, pressure, timbre, pan and gain addressed by note id; voice info | SC, LP | MPE synths |
| `spatial@1` | `audio.effect` | Layouts to 9.1.6, ambisonic orders, object beds, object position metadata as an automation stream | SC, FC | Atmos panners, upmixers |
| `clip@1` | `audio.effect`, `ui.lane`, `job` | Random access to the whole clip's source audio, clip-to-timeline time map and tempo map, per-clip placement data that follows splits, moves and copies, render in step with playback | SC, LP, FC | Melodyne, VocAlign, RX Connect |
| `control-out@1` | Audio kinds | Routing of the kind's control output ports (D10): named control streams per block or per sample, offered by the host as modulation sources and read from the next block | SC, LP | LFO tools, envelope followers |
| `modulation@1` | Audio kinds | Host modulation offsets per parameter and per voice, separate from the base value | SC, LP | Any modulatable synth |
| `streaming@1` | `audio.instrument` | Host disk streaming of large content found by identity: the processor reads prefetched regions from a lock-free ring; misses return silence and a flag | SC, LP | Kontakt, Omnisphere, Superior Drummer |
| `mesh-maps@1` | `material.node`, raster kinds in TC, `mesh.effect` | Baked mesh maps with provenance: curvature, occlusion, position, normal, thickness, id | TC, MC | Smart masks, edge wear |
| `canvas-read@1` | `paint.brush` | Read canvas tiles under the stroke and write tiles directly | PC, TC | Mixer brushes, smudge, particle brushes |
| `async@1` | `table.function` | Pending state, completion by generation, cancellation | GC | Monte Carlo functions, heavy lookups |
| `inline@1` | `text.completion` | Ghost text at the caret while typing | WC, MA, CA | Code completion, sentence continuation |
| `live@1` | `doc.checker` | Incremental checks on committed changes in a watched scope | DC, FG, WC, GC | Live preflight, design lint |
| `workspace@1` | Text and doc providers, `command`, `job` | Several documents or a folder as one scope, with multi-document edits | WC, CA, DC, GC | Compare, rust-analyzer-class tools, book-wide checks |
| `preview@1` | `command` | Staged live preview while its dialog is open; Cancel restores; OK commits once | All | Filter dialogs, Kutools previews |
| `prompts@1` | `command` | The geometric questions of D18: point (host-snapped, recorded with its frame and snap references) and distance (typed or picked from a base point), on the command line with transient preview. Choice and node questions are core | CC, SO, ST | Express Tools, Lee Mac |
| `batch@1` | `job`, `command`, `io.*`, `doc.checker`, `data.connector`, `hook.*` | Item list, per-item receipt, resume from checkpoint, no prompts, grants given ahead, headless runner | All | Templater, PitStop Server, Image Processor |
| `scripts@1` | `command`, `note.effect`, `hook.event` | Runs a user script in the entry's interpreter; consent shows the script source and the entry's grants | GC, CA, CC, SC, LP | Scripter, LISP consoles, Office Scripts |
| `reactor@1` | `hook.event` | Runs inside the triggering transaction in declared order with a loop guard; returns staged edits merged into the same undo step | CC, SO, VC | Associative text boxes, parametric rules |
| `taps@1` | `ui.panel`, `ui.page`, `ui.status`, `ui.lane` | `ui.tap` on viewer output and audio buses at a reduced rate; needs `media.read` | EC, FC, PC, LC, SC | Scopes, vectorscopes |
| `view3d@1` | `tool.pointer`, `ui.overlay`, `geometry.snap`, `element.object` | 3D view space: rays, picks on faces, edges and vertices, 3D handles | MC, TC, SO, CC | Gizmos, UV tools, point snaps |
| `entity@1` | `element.object` | Display representations per view direction and scale, explode to native geometry, style tables, 10,000-instance regeneration budget. Inside a block insertion the host maps the element's grips, named snap points and plot list through the insertion transform and prefixes names with the insertion path, with no entry call | CC, SO, ST | Walls, doors, ARCTEXT, planting symbols |
| `baseline@1` | `element.object`, `element.field` | Inline placement in a text line with ascent, descent and baseline | WC, DC, DK, NC | MathType inline |
| `shared@1` | `element.widget` | Per-field merge of concurrent events from collaborators | FG, DK, NC | Polls, voting |
| `show@1` | `element.widget`, `element.object`, `element.chart` | Live behaviour in show or playback mode with presenter events. The slot states its audience, public (projected) or private (presenter); notes and device capture stay private (D28) | DK, FG, AC | Quizzes, timers, prototype logic |

**Host widgets** for [ui.md](ui.md) section 3.5:

| Widget | What it shows | Plugin calls |
|---|---|---|
| `Preview` | The host's render of a placement, an entry output or the stack at a chosen time, region and scale, on the GPU, with before/after split | None while playing; a turn on parameter change |
| `FrameViewer` | Frames of a clip with a host transport, zoom and pan; tools scoped to it | Gestures only |
| `Viewer3d` | Meshes, paths and points in 3D with host orbit, lights and picking | Picks only |
| `Spectrogram` | Time-frequency view of audio with selection by brush, lasso and box | Selection commits |
| `PianoRoll` | Notes with per-note lanes, selection and drag, in clip time | Commits only |

**Slots.** Three slots this chapter asked for are now in spine §7 (D35): `workspace` (full-window `ui.page`),
`clip-editor` (lanes and pages under one clip, SC, LP, FC) and `instrument-window` (`audio.instrument` editors, SC,
LP). Dialogs use the `dialog` slot (D36).

**Document API features** for [document-api.md](document-api.md): per-item receipts in transactions and staged
outputs; forked recalculation for `job` in GC (`table.fork`); `common.placement_data` read and write for an entry's
own placements; recorded question answers in macro steps (D18).

## 4. Composition: building real products

A product is one package of entries that share code, presets, locales and placement data and never call each other;
the host composes them. Compute paths: G graph, S shader, K Wasm kernel, N native.

| # | Product (reference class) | Entries by kind | Extensions | Path | Permissions |
|---|---|---|---|---|---|
| 1 | Glow (Sapphire Glow) | `raster.effect` glow; `asset.preset` ×40 | — | G (threshold, blur pyramid, screen) + S for streaks | None |
| 2 | Particle system (Particular) | `raster.effect` and `raster.generator` particles; `ui.page` designer in `workspace` with `Preview`; `asset.preset` ×200 | `feedback@1`, `scene@1`, `layers@1`, `geometry@1`, `outputs@1` (depth), `gpu-compute@1`, `draw@1` (instanced meshes where offered) | S (compute; draws with `draw@1`) | None |
| 3 | 3D renderer (Element 3D) | `raster.generator` scene; `ui.page` scene setup with `Viewer3d`; `io.importer` for OBJ and glTF into placement data | `scene@1`, `geometry@1` (glyph extrusion), `outputs@1` (depth, ids), `draw@1`, `gpu-compute@1` | S | `files` (picked models) |
| 4 | Optical-flow retimer (Twixtor) | `raster.effect` retime; `raster.effect` motion blur | `temporal@1`, `aux-channels@1` optional, `outputs@1` (vectors) | G (host optical flow) + K | None |
| 5 | Planar tracker (Mocha) | `job` track; `ui.page` workspace with `FrameViewer`; `tool.pointer` spline (scoped to the viewer); `command` apply as keys, corner pin or mask; `raster.effect` insert | `batch@1` optional, `preview@1` | K (SIMD) in the job, G for the insert | `document.read`, `media.read`, `document.edit` |
| 6 | Keyer (Keylight) | `raster.effect` key | `outputs@1` (matte as coverage), `interact@1` | G + S | None |
| 7 | Denoiser (Neat Video) | `raster.effect` denoise; `job` profile writes placement data; `ui.page` profile editor with `Preview` | `temporal@1`, `gpu-compute@1` | S + K, N optional | `media.read` for the profile job |
| 8 | Film look and LUT pack (FilmConvert) | `color.transform` look; `asset.lut` ×60; `asset.preset` ×60 | `nest@1` optional | G (LUT3D) | None; the LUT part installs with no prompt |
| 9 | Rigging toolkit (Duik) | `command` ×30 (bones, IK, controllers); `expr.function` ×12 (IK, springs); `motion.modifier` (follow-through); `ui.panel`; `tool.pointer` pose | `preview@1` | Values | `document.read`, `document.edit` |
| 10 | Title template pack (Motion Bro titles) | `asset.template` ×80; `motion.modifier` ×6; `raster.generator` ×4 backgrounds | `geometry@1` | G + values | None |
| 11 | Transition pack (Film Impact) | `raster.transition` ×30; `asset.shader` ×20 | `temporal@1` for motion-blur transitions | S | None |
| 12 | Retouching panel (Beauty Retouch) | `ui.panel`; `command` ×12 (frequency separation, dodge and burn layers); `asset.macro` ×6 | `preview@1` | App commands | `document.read`, `document.edit` |
| 13 | Luminosity-mask panel (TK9) | `ui.panel` with `Preview`; `command` ×20 (channel maths into masks via the image family); `asset.macro` | `preview@1` | G for mask previews | `document.read`, `document.edit` |
| 14 | Brush pack with an engine (Grutbrushes plus a bristle engine) | `asset.brush` ×120; `paint.brush` bristle (dab stage) and stabiliser (stroke stage) | `canvas-read@1` | K | None |
| 15 | RAW preset pack (VSCO-class) | `asset.preset` ×100 targeting develop settings; `raster.effect` film negative | `raw@1` | G | None |
| 16 | HDR merge (Photomatix) | `job` merge; `ui.page` options in the `dialog` slot; `raster.effect` tone map | `batch@1` | K + G | `media.read`, `document.edit` (new derivative) |
| 17 | Vector live-effect suite (Phantasm) | `vector.effect` ×12 (halftone, offset, roughen); `asset.preset` | `geometry@1` optional | K + host path kernels | None |
| 18 | Dieline tool (Esko Studio) | `vector.generator` box templates; `command` set path roles; `ui.panel` fold preview with `Viewer3d`; `doc.checker` dieline rules | `live@1` | K | `document.read`, `document.edit`, `document.propose` |
| 19 | Design-token manager (Tokens Studio) | `ui.panel`; `command` apply set and swap mode; `io.importer` and `io.exporter` token JSON; `doc.checker` unused and broken aliases | `workspace@1` | Values | `document.read`, `document.edit`, `document.propose` |
| 20 | Accessibility checker (axe, PAC) | `doc.checker`; `color.transform` vision simulation; `ui.panel` report; `hook.check` before export | `live@1`, `workspace@1` | Values + G | `document.read`, `document.propose` |
| 21 | Writing assistant (Grammarly) | `text.checker`; `text.completion` tone rewrite; `ui.panel` side cards; `asset.dictionary`; `asset.model` | `inference@1`, `inline@1` | Host inference | `document.read`, `document.propose` |
| 22 | Reference manager (Zotero) | `cite.source`; `element.field` clusters and bibliography; `command` refresh and unlink; `ui.page` search; `asset.preset` CSL styles ×10 | — | Values | `files` (library), `document.edit` |
| 23 | Equation editor (MathType) | `element.object` equation; `element.field` inline equation; `ui.page` editor; `command` insert | `baseline@1` | Values (layout in render, glyphs as outlines) | `document.edit` for insert |
| 24 | Data connector with functions (Power Query plus XLL functions) | `data.connector` folder and file sources; `table.function` ×25; `ui.page` step editor with preview grid | `async@1`, `batch@1` | Values | `files` |
| 25 | Chart pack (think-cell) | `element.chart` ×12; `ui.inspector`; `command` insert from selection | `show@1` | Values | `document.edit` for insert |
| 26 | Preflight suite (PitStop) | `doc.checker` with staged fixes the app applies; `hook.check` before export; `asset.preset` profiles ×20; `command` batch fixes; `job` report | `live@1`, `batch@1` | Values | `document.read`, `document.propose`, `document.edit` (batch fix command) |
| 27 | Parametric EQ (Pro-Q) | `audio.effect` EQ; `ui.inspector` editor with `Spectrum` and curve canvas | `sidechain@1`, `telemetry@1`, `modulation@1` | K (SIMD in the callback) | None |
| 28 | Wavetable synth (Serum) | `audio.instrument`; `ui.page` in `instrument-window`; `command` import wavetable into placement data; `asset.preset` banks | `note-expression@1`, `multi-out@1`, `modulation@1`, `telemetry@1` | K | `files` (picked wavetables) |
| 29 | Sampler with a large library (Kontakt) | `audio.instrument`; `asset.source` library browser; `ui.page` editor; `note.effect` with `scripts@1` for instrument scripts | `streaming@1`, `multi-out@1`, `note-expression@1` | K | `files` (library folder) |
| 30 | Pitch-correction clip editor (Melodyne) | `audio.effect` render; `job` note analysis into placement data; `ui.lane` in `clip-editor` with `PianoRoll`; `command` correct to scale | `clip@1`, `telemetry@1` | K + host FFT | None: the clip is the kind input |
| 31 | CAD toolset (Express Tools) | `command` ×40; `element.object` entities; `geometry.snap`; `hook.event` reactors; `asset.snippet` block library | `prompts@1`, `entity@1`, `reactor@1` | Values | `document.read`, `document.edit` |
| 32 | Material node pack (Dete Node Pack) | `material.node` ×40; `asset.snippet` graph fragments; `asset.preset` | `mesh-maps@1`, `nest@1` | G + S | None |
| 33 | Texture baker (sbsbaker) | `job` bake; `ui.page` bake settings; `io.exporter` map set | `batch@1`, `gpu-compute@1` | G (host ray cast) + S | `document.read`, `files` for output outside the slot |
| 34 | Gear generator (FMGears, Helical Gear) | `cad.feature` gear; `command` insert, asking node picks for the axis and seat face; `ui.inspector` gear table; `asset.preset` standard modules | — | K (tooth profile) + G (`cad` modelling nodes) | None for the feature; `document.edit` for the insert command |
| 35 | Imposition (Quite Imposing-class) | `io.exporter` returning an imposition plan over the resolved page display list; `ui.page` in the export page slot with `Preview`; `asset.preset` sheet layouts | — | Values | None: the host's PDF writer executes the plan |

## 5. Traceability: the 141 workflow kinds

Every workflow kind of [requirements.md Part 1](research/requirements.md#part-1--catalogue-of-plugin-kinds), mapped to
the kinds and extensions that implement it. Status: **Covered**; **Loss**: covered with the named loss;
**After core**: the contract is here, the permission it needs ships after the core; **Not covered** with the reason.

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
| K09 | Scopes, monitors, proof views | `ui.panel` + `taps@1` + host `Scope`; soft proof as `color.transform` in proof slots | Covered |
| K10 | Particles and simulation | `raster.effect` or `raster.generator` + `feedback@1`, `scene@1`, `layers@1`, `geometry@1`, `gpu-compute@1`, `draw@1`; Newton-class as `job` + `command` | Loss: instanced mesh draws need `draw@1`, offered first by EC; elsewhere sprites and points through compute |
| K11 | 3D and camera-aware effect | `raster.generator` or `raster.effect` + `scene@1`, `geometry@1`, `outputs@1`, `draw@1` | Loss: vertex draws and depth need `draw@1`, offered first by EC; elsewhere renderers rasterise in compute |
| K12 | Deep, AOV, Cryptomatte | `raster.effect` + `aux-channels@1` | Covered |
| K13 | Restoration, denoise, upscale, inpaint | `raster.effect` + `temporal@1`, `inference@1`; `job` for profiles; upscale as a `command` making a derivative or `extent@1` in export-only slots | Loss: vendor ML runtimes need `native`; models are imported by hand |
| K14 | Compound effect builder | `raster.effect` + `nest@1`; `ui.page` workspace with `NodeGraph` and `Preview` | Covered |
| K15 | Adjustment layer, smart filter | `raster.effect` bound to the host stack slots | Covered |
| K16 | Selection and mask generator | Live: `raster.effect` with a coverage-only output; baked: `command` (image family masks and channels) + `ui.panel`; `asset.macro` | Covered |
| K17 | RAW develop stage and recipe | Stage: `raster.effect` + `raw@1`. Recipe: `command` on develop settings + `batch@1` | Covered |
| K18 | Multi-image merge and sheet | `job` + `batch@1` making one derivative | Covered |
| K19 | Expression function and library | `expr.function`; library as `asset.snippet` | Covered |
| K20 | Keyframe assistant | `command` (motion family) + `ui.panel` | Covered |
| K21 | Rig and controller | `command` + `expr.function` + `motion.modifier` + `tool.pointer` | Covered in hosts with an expression evaluator (EC, FC, FG, AC) |
| K22 | Shape and text animator | `motion.modifier` + `geometry@1` | Covered |
| K23 | Title and motion template | `asset.template` + optional `raster.generator`, `motion.modifier` | Covered |
| K24 | Caption, subtitle, transcript | `io.importer`, `io.exporter`, `job` + `inference@1`, `ui.panel`, `command` | Loss: speech recognition is the host service's model |
| K25 | Timeline edit tool | `command` (timeline family) + `tool.pointer` + `job` | Covered |
| K26 | Marker, cue, audio-driven timing | `job` analysis + `command` mapping to markers, keys or steps | Covered |
| K27 | Frame, exposure, symbol tool | `command` + `ui.panel` | Covered |
| K28 | Playback script and interaction | `element.widget` + `show@1` | Loss: each player runs only the pure replay subset |
| K29 | Vector live effect | `vector.effect` | Covered |
| K30 | Path operation | `command` (vector family) | Covered |
| K31 | Vector drawing and editing tool | `tool.pointer` | Covered |
| K32 | Pattern, symmetry, scatter, hatch | `vector.generator` or `vector.effect` live; `command` baked | Covered |
| K33 | Object generator | `vector.generator`, `command`, `element.object` | Covered |
| K34 | Guides, grids, dimensions, labels | `command` for guides; `element.object` (+ `entity@1` in CAD) for associative dimensions; `ui.overlay` | Covered |
| K35 | Styles, variables, tokens, components | `ui.panel` + `command` + `io.importer`, `io.exporter` + `doc.checker` | Loss: edits are app commands until two apps share a styles family; sync needs `network` |
| K36 | Packaging, dieline, fold | `vector.generator` + `command` + `ui.panel` with `Viewer3d` + `doc.checker` | Covered |
| K37 | Trapping, separations, inks | `job` + `element.object` trap layer + `ui.panel` + `doc.checker` | Loss: no certified trap from a process preview |
| K38 | Map and GIS | `io.importer` + `command` + `element.object` + `data.connector` | Loss: remote map services need `network` |
| K39 | Font and glyph tool | `command` + `geometry@1` + `element.object` | Loss: font activation is host-only; fonts in packages refused |
| K40 | Diagram and connector | `element.object` + `tool.pointer` + `command` + `io.importer` | Covered |
| K41 | Material graph node | `material.node` | Covered |
| K42 | Texture, mask, smart material | `material.node` or `raster.effect` + `mesh-maps@1`; packs as `asset.template` | Covered |
| K43 | Baker | `job` + `batch@1` + host ray cast | Covered |
| K44 | Brush, brush engine, paint tool | `asset.brush`, `paint.brush` stroke and dab stages + `canvas-read@1` | Covered |
| K45 | Mesh, UV, geometry operation | `mesh.effect` live; `command` one-shot | Covered |
| K46 | Viewport shader and 3D preview | `asset.shader` with the `surface` interface; `asset.preset`, `asset.pattern`, `command` for turntables and environments | Covered |
| K47 | Graph authoring aid | `command` (graph family) | Covered |
| K48 | Texture-set and layer-stack operation | `command` | Covered |
| K49 | Material publish and export preset | `io.exporter` + `asset.preset` | Covered |
| K50 | Audio effect | `audio.effect` | Covered |
| K51 | Instrument | `audio.instrument` + `note-expression@1`, `multi-out@1`, `streaming@1` | Covered |
| K52 | MIDI and note effect | `note.effect` (+ `scripts@1`) | Covered |
| K53 | Piano-roll and pattern tool | `command` (audio family notes) + `preview@1` | Covered |
| K54 | Clip-attached processor | `audio.effect` + `clip@1` + `job` + `ui.lane` | Covered |
| K55 | Offline audio process, restoration | Host offline render of any `audio.effect`; whole-clip work as `job` writing a new clip version; `ui.page` with `Spectrogram` | Covered |
| K56 | Audio analysis | `job` returning typed artifacts + `command` mapping | Covered |
| K57 | Meter and analyser | `audio.effect` + `telemetry@1` + view with `Meter`, `Spectrum` | Covered |
| K58 | Spatial and surround | `audio.effect` + `spatial@1` | Loss: the final object renderer stays a host stage |
| K59 | Modulator and automation source | `note.effect` + `control-out@1`; targets through `modulation@1` | Loss: visual hosts do not offer modulation links in v1 |
| K60 | Chain host, rack, modular | `audio.effect` or `audio.instrument` + `nest@1` | Loss: children are installed entries the host runs, never foreign plugins |
| K61 | Routing, sync, external I/O | `audio.effect` + `sidechain@1`, `multi-out@1` | Loss: hardware ports and network sync are host-only |
| K62 | Slicer and sample tool | `job` + `command` + `ui.panel` with `Waveform`; zone maps into instrument placement data | Covered |
| K63 | Text checker | `text.checker` | Covered |
| K64 | Rewrite, translate, generate | `text.completion` + `inference@1` | Loss: cloud models need `network` |
| K65 | Citation and reference manager | `cite.source` + `element.field` + `command` | Loss: a live link to a desktop reference app needs `local-service` |
| K66 | Field, live object, equation, form | `element.field`, `element.object` + `baseline@1` | Loss: math fonts ship as outlines |
| K67 | Template, snippet, content library | `asset.template`, `asset.snippet`, `asset.source` | Covered |
| K68 | Structure builder | `command` + `element.field` generated ranges | Covered |
| K69 | Compare, diff, history | `job` + `workspace@1` + `ui.panel` + `command` | Covered |
| K70 | Comment, review, approval | `command` + `ui.panel` on host annotations; review files through `io.*` | Loss: service sync needs `network` |
| K71 | Redaction and sanitise | `job` + `doc.checker` marks; the removal is a host operation | Covered |
| K72 | Accessibility checker and aid | `doc.checker` + `live@1`; `color.transform` vision simulation; host speech | Covered |
| K73 | Data merge, variable publishing | `data.connector` + `element.field` + `job` + `batch@1` | Loss: database sources need `native` or `network` |
| K74 | Find and replace engine | `command` + `asset.preset` saved queries + `ui.panel` | Covered |
| K75 | OCR and handwriting | `job` + `inference@1` + `asset.model` | Covered |
| K76 | Signing, encryption, rights | Not a kind (§7); a `command` may start the host's flow and read its state | Not covered as plugin code, by decision |
| K77 | Formula function | `table.function` + `async@1` | Loss: streaming market data needs `network` |
| K78 | Data connector and query | `data.connector` | Loss: web and database sources wait for `network` and `native` |
| K79 | Chart type | `element.chart` | Covered |
| K80 | Solver, simulation, statistics | `job` + `table.fork` + `table.function` | Covered |
| K81 | Audit and dependency trace | `doc.checker` + `ui.overlay` | Covered |
| K82 | Range and table utility | `command` + `batch@1` | Covered |
| K83 | Metadata, attribute, keyword | `command` + `ui.inspector` + `batch@1` | Covered |
| K84 | CAD command | `command` questions + `prompts@1`, answers recorded | Covered |
| K85 | Object snap, pick filter, grip | `geometry.snap`; grips and named snap points of elements | Covered |
| K86 | Custom entity | `element.object` + `entity@1` | Covered |
| K87 | Constraint, rule, reactor | `hook.event` + `reactor@1` | Covered |
| K88 | Feature generator, standard parts | `cad.feature` (named topology in, exact host operations out) + `command` insert with node picks | Covered |
| K89 | Nesting and sheet layout | `job` returning best-so-far on cancel; `io.exporter` planar placement plan with unplaced quantities | Covered |
| K90 | CAM, toolpath, cut plan | `element.object` operations + `job` + `io.exporter` over a reviewed-operation list, returning a toolpath plan the host post executes | Loss: machine connection is host-only |
| K91 | BOM, schedule, extraction | `command` + `element.object` table + `io.exporter` | Covered |
| K92 | Point cloud and scan | `element.object` + `entity@1` + `files` range reads | Loss: level-of-detail streaming runs in the plugin; no host point-cloud engine |
| K93 | Discipline toolset | A package of `command`, `element.object`, `hook.event`, `doc.checker` and assets | Covered by composition |
| K94 | Design automation, configurator | `job` + `batch@1` + `ui.page` | Covered |
| K95 | Preflight rule and profile | `doc.checker` + `hook.check` + `asset.preset` | Covered |
| K96 | Imposition | `io.exporter` imposition plan over the resolved page display list, or `job` making a new document; `ui.page` with `Preview` | Covered |
| K97 | PDF page and document tool | `command` + `batch@1` | Covered |
| K98 | Plot, print, RIP | `asset.preset` page setups and plot styles; element plot display lists; `command` starts the host print | Loss: devices are host-only |
| K99 | Colour management, profiles | `command` + `color.transform` + `asset.palette` | Loss: measuring devices are host-only |
| K100 | Command and action | `command` | Covered |
| K101 | Macro, recorder, script runner | `asset.macro`; `command` + `scripts@1` | Covered |
| K102 | Batch and headless run | `batch@1` on any kind that takes it | Covered |
| K103 | Event hook, reactor, scheduled task | `hook.event`, `hook.timer`, `hook.check` | Covered |
| K104 | Organiser | `command` + `job` + `batch@1` | Covered |
| K105 | Search, select similar, duplicates | `command` + `ui.panel`; indexes as Cached state | Covered |
| K106 | Report, statistics, inventory | `job` + `io.exporter` + `ui.panel` | Covered |
| K107 | Catalogue and collection action | `command` + `batch@1` | Covered |
| K108 | Message-context action | `command` + `ui.panel` | Loss: CRM and ticket services need `network` |
| K109 | Mail rule, auto-reply, calendar | `asset.preset` rules the host evaluates; `hook.event` | Loss: meeting services need `network` |
| K110 | Dock panel | `ui.panel` | Covered |
| K111 | Inspector and property section | `ui.inspector` | Covered |
| K112 | Viewport tool | `tool.pointer` | Covered |
| K113 | Overlay, decoration, HUD | `ui.overlay`; item badges as `ui.decorations` | Covered |
| K114 | Dialog, wizard, form | `ui.page` in the dialog slot; generated forms | Covered |
| K115 | Toolbar, menu, shortcut set | Manifest placements; `asset.keymap` | Covered |
| K116 | Theme, workspace, preference set | `asset.theme`, `asset.workspace`, `asset.preset` | Covered |
| K117 | Colour picker, palette, swatch | `ui.panel` with canvas + `asset.palette` | Covered |
| K118 | Collaborative widget | `element.widget` + `shared@1` | Covered |
| K119 | Show-time and presenter | `element.widget` + `show@1` | Loss: audience input from phones needs `local-service` or `network` |
| K120 | Alternate viewer, navigator | `ui.panel` | Loss: cannot replace the main canvas, by decision |
| K121 | Importer | `io.importer` | Covered |
| K122 | Exporter | `io.exporter` | Covered |
| K123 | Codec and format | `io.codec` | Loss: camera and licensed codecs need `native` |
| K124 | Render-queue output, publish | `io.exporter` in the queue slot + `hook.event` after export | Loss: upload needs `network` |
| K125 | Live link, round trip | Host `transfer` between Craft apps; `io.exporter` and `io.importer` with stable ids | Loss: launching outside programs is refused |
| K126 | Preset pack | `asset.preset` | Covered |
| K127 | Asset library and browser | `asset.source` + `ui.panel` | Loss: online catalogues need `network` |
| K128 | Data-only content pack | `asset.*` | Loss: fonts refused; multi-GB libraries live outside the package |
| K129 | Lint and findings provider | `doc.checker`, `text.checker` | Covered |
| K130 | Measure and readout | `ui.status`, `ui.overlay`, `command` | Covered |
| K131 | Control surface, controller script | `hook.event` on device events + `command` + `scripts@1`; `device.script` reserved | After core: needs `devices` |
| K132 | Hardware device I/O | Not a kind (§7) | Not covered: devices belong to the host |
| K133 | Companion and remote app | Not a kind (§7) | Not covered: host-owned remote protocol |
| K134 | External service connector | `data.connector`, `asset.source`, `command` with `network` | After core: needs the network broker |
| K135 | AI and ML model runner | `asset.model` + `inference@1` | Loss: vendor runtimes need `native`; real-time inference is unspecified |
| K136 | Agent, MCP, scripting bridge | Host-owned (§7); every `command` appears there with its descriptor | Covered by the host |
| K137 | Pipeline and vault integration | `hook.event`, `hook.check`, `command`, `io.exporter` | Loss: server check-in needs `network` |
| K138 | Foreign plugin host | — | Not covered: no old-plugin compatibility (owner) |
| K139 | Network sync, co-authoring | Not a kind (§7) | Not covered: host service |
| K140 | Language tooling, code generation | `text.checker`, `text.completion` + `workspace@1`; `command` multi-file edits | Covered |
| K141 | Plugin developer tooling | `craft-plugin-test`, `craft-ext` | Not a kind: SDK requirement |

Totals: 97 covered (including K93 by composition and K136 by the host), 36 covered with a named loss, 2 after core
(K131, K134), 5 not covered (K76, K132, K133, K138, K139) and 1 not a kind (K141). Fourteen of the 36 losses need
`network` or `local-service`; five need `native` (two of them, K73 and K78, need either). K46 is covered by the
`surface` shader interface (D23) and K88 by `cad.feature` (D16); K10 and K11 keep a loss only in hosts that do not
offer `draw@1` (D34).

## 6. Cross-app portability

● means the app hosts the kind; ○ means a host a decision names whose app chapter closes the kind in version 1.
Rows with all 22 are grouped. `n` is the number of hosts. `cad.feature` runs in one app (SO) until CC opens a solid
slot. `material.node`, `audio.instrument` and `note.effect` stay in two apps; every other kind is portable to three
or more.

| Kind | EC | FC | PC | VC | FG | AC | LC | MC | TC | SC | LP | WC | DC | GC | DK | PD | CC | SO | ST | MA | NC | CA | n |
|---|:-:|:-:|:-:|:-:|:-:|:-:|:-:|:-:|:-:|:-:|:-:|:-:|:-:|:-:|:-:|:-:|:-:|:-:|:-:|:-:|:-:|:-:|--:|
| `raster.effect` | ● | ● | ● | ● | ● | ● | ● | ● | ● |   |   |   | ● |   | ● |   |   |   |   |   |   |   | 11 |
| `raster.generator` | ● | ● | ● |   | ● | ● |   | ● | ● |   |   |   |   |   | ● |   |   |   |   |   |   |   | 8 |
| `raster.transition` | ● | ● |   |   | ● | ● |   |   |   |   |   |   |   |   | ● |   |   |   |   |   |   |   | 5 |
| `raster.blend` | ● | ● | ● |   | ● |   |   | ● |   |   |   |   | ● |   |   |   |   |   |   |   |   |   | 6 |
| `color.transform` | ● | ● | ● | ● | ● |   | ● | ● | ● |   |   |   | ● |   | ● | ● |   |   |   |   |   |   | 11 |
| `vector.effect` | ● |   |   | ● | ● | ● |   | ● |   |   |   |   | ● |   |   |   |   |   | ● |   |   |   | 7 |
| `vector.generator` | ● |   |   | ● | ● | ● |   | ● |   |   |   |   | ● |   |   |   |   |   | ● |   |   |   | 7 |
| `mesh.effect` |   |   |   |   |   |   |   | ● | ● |   |   |   |   |   |   |   |   | ● |   |   |   |   | 3 |
| `cad.feature` |   |   |   |   |   |   |   |   |   |   |   |   |   |   |   |   | ○ | ● |   |   |   |   | 1 + 1 ○ |
| `material.node` |   |   |   |   |   |   |   | ● | ● |   |   |   |   |   |   |   |   |   |   |   |   |   | 2 |
| `paint.brush` |   |   | ● | ● |   | ● |   |   | ● |   |   |   |   |   |   | ● |   |   |   |   | ● |   | 6 |
| `motion.modifier` | ● | ● |   |   | ● | ● |   |   |   |   |   |   |   |   | ● |   |   |   |   |   |   |   | 5 |
| `expr.function` | ● | ● |   |   | ● | ● |   | ● |   |   | ● |   |   |   |   |   |   |   |   |   |   |   | 6 |
| `table.function` |   |   |   |   |   |   |   |   |   |   |   |   | ● | ● |   |   |   |   |   |   | ● |   | 3 |
| `audio.effect` | ● | ● |   |   |   | ● |   |   |   | ● | ● |   |   |   |   |   |   |   |   |   |   |   | 5 |
| `audio.instrument` |   |   |   |   |   |   |   |   |   | ● | ● |   |   |   |   |   |   |   |   |   |   |   | 2 |
| `note.effect` |   |   |   |   |   |   |   |   |   | ● | ● |   |   |   |   |   |   |   |   |   |   |   | 2 |
| `text.checker` | ● | ● |   |   | ● |   |   |   |   |   |   | ● | ● | ● | ● | ● |   |   |   | ● | ● | ● | 11 |
| `text.completion` | ● |   |   |   | ● |   |   |   |   |   |   | ● | ● | ● | ● | ● |   |   |   | ● | ● | ● | 10 |
| `doc.checker` | ● | ● |   | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | 21 |
| `geometry.snap` | ● |   |   | ● | ● |   |   |   |   |   |   |   | ● |   |   |   | ● | ● | ● |   |   |   | 7 |
| `cite.source` |   |   |   |   |   |   |   |   |   |   |   | ● | ● |   | ● |   |   |   |   |   | ● |   | 4 |
| `asset.source` | ● | ● |   | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | 21 |
| `data.connector` | ● |   |   |   | ● |   |   |   |   |   |   | ● | ● | ● | ● |   | ● |   |   |   | ● |   | 8 |
| `io.importer`, `io.exporter` | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | 22 |
| `io.codec` | ● | ● | ● |   | ● | ● | ● | ● | ● | ● | ● |   | ● |   |   |   |   |   |   |   |   |   | 11 |
| `io.preview` | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● |   | ● |   | ● | ● | ● | ● | ● |   | ● | ● | 19 |
| `ui.decorations` | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● |   | ● | ● | ● |   | ● | ● | ● |   | ● | ● | ● | 19 |
| `command` | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | 22 |
| `ui.panel`, `ui.inspector`, `ui.param`, `ui.page`, `ui.status`, `ui.overlay` | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | 22 |
| `ui.lane` | ● | ● | ● |   | ● | ● |   |   |   | ● | ● |   | ● |   |   |   |   |   |   |   |   |   | 8 |
| `tool.pointer` | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● |   | ● | ● | 21 |
| `job`, `hook.event`, `hook.check` | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | 22 |
| `hook.timer` | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● |   | ● |   | ● | ● | ● | ● | ● | ● | ● | ● | 20 |
| `element.object` | ● |   | ● | ● | ● | ● |   | ● |   |   |   | ● | ● | ● | ● | ● | ● | ● | ● |   | ● |   | 15 |
| `element.field` | ● |   |   |   | ● |   |   |   |   |   |   | ● | ● |   | ● | ● | ● |   |   |   | ● |   | 8 |
| `element.widget` |   |   |   |   | ● | ● |   |   |   |   |   | ● |   | ● | ● |   |   |   |   |   | ● |   | 6 |
| `element.chart` | ● |   |   | ● | ● |   |   |   |   |   |   | ● | ● | ● | ● |   | ● |   |   |   |   |   | 8 |
| `asset.* (subset per app)` | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | 22 |

**The most valuable portable kinds** (same bytes in three or more apps), ranked by reach times plugin value:

| Rank | Kind | Apps | Why it matters | Proof to run first |
|---|---|---|---|---|
| 1 | `raster.effect` | 11 | The largest plugin catalogue (Sapphire, Universe, Nik, Topaz) reaches every image app | One grain effect in EC, FC, PC, LC and DK (B01) |
| 2 | `text.checker` | 11 | One house-style checker covers documents, mail, slides, labels and captions | One checker in WC, MA, DK, FG, FC (B02) |
| 3 | `color.transform` | 11 | Looks and LUT packs grade the same in every app and export as LUTs | One look in LC, FC, EC (B03) |
| 4 | `doc.checker` | 21 | Preflight, accessibility and brand rules once for the suite | One accessibility checker in WC, DC, FG |
| 5 | `command` on a shared family | 22 | Rename, align, ease, ripple work wherever the family exists | Prefix names in EC, PC, VC ([document-api.md §1](document-api.md#1-one-document-three-ways-to-work)) |
| 6 | `element.chart` | 8 | One chart type in workbooks, slides, documents and layouts, live across apps | GC range driving a DK chart (B04) |
| 7 | `data.connector` | 8 | One source feeds tables, merges and catalogues | One CSV folder source in GC, WC, DC |
| 8 | `vector.effect` and `vector.generator` | 7 | Live vector effects across vector, layout, design and motion | One halftone in VC, FG, DC |
| 9 | `io.importer` and `io.exporter` | 22 | A format written once serves every app with the family | One SVG importer in VC, FG, DC |
| 10 | `text.completion` | 10 | One rewrite provider for every text surface | One local-model rewriter in WC, MA, DK |
| 11 | `asset.*` | 22 | Zero-prompt content: presets, LUTs, palettes, templates | One palette pack in every app at L0 |

## 7. What is deliberately not a kind

The host owns these. A plugin may ask for them through a host flow or see their results; it never implements them.

| Not a kind | Why | Plugin-facing edge |
|---|---|---|
| Consent, grants, the Plugins window | Trust cannot be delegated to the code being trusted | None; consent sheets are never replaceable |
| Saving, autosave, undo history | The app's atomic writer and history are the only source of truth | Transactions and placement data |
| Sending mail, posting, uploading | Outward actions need the user's explicit act in host UI | A `command` may prepare a draft; a `hook.check` before send answers as advisory data with no transaction or confirmation route (D19); the host sends |
| Signing, encryption, sensitivity labels, licence keys | Keys never enter a guest | A `command` may start the host flow and read its result state |
| Printing, plotting, cutting, device output, hardware I/O | Drivers and devices are platform code | `asset.preset` setups; element plot display lists; `io.exporter` family plans the host's writer executes; `devices` events and the reserved `device.script` after core |
| Network sockets, launching programs | No ambient network; brokered requests only | `network` and `local-service` through the broker, after core |
| Font activation | System-wide side effect | `asset.source` may list fonts; activation is a host request |
| Foreign plugin hosting (VST, AU, OFX, 8bf) | Owner non-goal; needs unrestricted native code | None |
| Agent and automation bridge, companion remote protocol | One host-owned bridge for the suite | Commands appear with their typed descriptors |
| Collaboration sync and presence | A host service shared by all documents | Read-only presence; `shared@1` merges element events |
| Colour management engine, speech, inference runtime, text shaping | Host services with native speed | Graph nodes and service calls |
| Scheduling, threads, GPU devices | One scheduling authority | Plans and declared budgets |
| Replacing the main canvas, viewer or timeline | The editor's core surface must stay the host's | `ui.page` workspaces and `ui.panel` viewers |

**Assets, not code.** Presets, LUTs, palettes, gradients, brushes (tips and dynamics), patterns, templates, themes,
workspaces, keymaps, shaders with a declared interface, dictionaries, snippets, macros, models and locales are data.
So are CSL styles, preflight profiles, plot styles, mail rules and token files: each is an `asset.preset` whose target
is the entry or host feature that reads it. A package of only assets installs with no prompt and runs no code.

## 8. Versioning and conformance

### 8.1 Version rules

| Change | Kind version | Extension version |
|---|---|---|
| New optional field in a request, with a default | Minor | Minor |
| New optional phase, reply field or error code that old entries never receive | Minor | Minor |
| New capability that changes meaning, or anything an old entry must handle | New extension, or major | Major |
| Removed or renamed field, changed unit, changed buffer layout, changed default | Major | Major |
| New host-kernel node in the graph library | Library minor; entries using it declare the minimum | — |

- An entry declares the kind at `major.minor`; a slot offers `major.minor`. Binding needs equal majors and slot minor ≥
  entry minor. The same rule holds for each extension.
- A host offers the current major of each kind it hosts and the previous major for at least 12 months after a new
  major ships. A placement saved against an older major keeps its record; the host runs it through the older driver.
- Moving a feature from an extension into the core is a major of the kind. Until then the extension stays.
- Extension names are never reused for a different meaning. A retired extension keeps its registry row marked retired.
- Parameter and state migration is the entry's pure `migrate` function; kind majors do not migrate entry state.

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
    audio/       allocation, latency, block sizes, note identity, deadline and suspend, next-block control
    session/     revocation, stale snapshot, one transaction, cancel, recorded answers
    view/        idle cost, key stability, placeholder
```

Rules for every case: a fresh worker per case, shuffled order, a known-bad entry that must fail it (a broken
restore, an out-of-region write, an allocation in `process`), and results recorded against the exact package digest,
kit revision and app revision. Each kind section in §2 lists its first cases; the suite holds all of them. A slot is
offered only after its host cases pass in that app's CI.

## Spine change requests

Aligned with decisions D1, D2, D8 to D13, D16 to D24, D26, D28, D30 to D36. The seven requests of the first draft
(extension list, shapes table, session parts, state classes, `ui.decorations`, slots, shader profile) are settled by
D31, D16, D36, D32, D9, D33, D35 and D34 and are removed. What is still open:

1. **A second host for `cad.feature`.** D16 adds the kind and names CADCraft beside SolidCraft, but
   [apps/cadcraft.md](apps/cadcraft.md) closes it in version 1. §1.8 asks two hosts of a new kind. Either CC opens a
   solid slot, or the lead records `cad.feature` as an exception to the second-host rule.
2. **Reading of D11.** This chapter reads "a `raster.effect` may output coverage only" as: coverage may be the only
   output of a mask generator, and extra outputs of all four types stay open to every raster kind through
   `outputs@1`, as [compute.md §2](compute.md#time-and-stages) says. If the stricter reading (a `raster.effect`'s only
   extra output type is coverage) is meant, products 2 and 4 and K05 lose their depth and motion outputs.
3. **Fallback rows.** [persistence.md §4](persistence.md#4-fallbacks-by-kind) needs rows for `cad.feature` (last good
   exact result, marked stale; Block a rebuild that needs it) and `ui.decorations` (native badges; Proceed).
4. **Recorded point answers.** §2.7 specifies how a point answer records its coordinate frame and snap references,
   which answers the CADCraft request on deferred intersection picks. [tooling.md](tooling.md) should replay the same
   record in `craft-ext test`, and the lead should confirm the record shape.
5. **The `surface` shader interface.** [compute.md](compute.md) should fix the spaces and orientation of normal and
   tangent inputs for `surface` (TextureCraft request).
6. **Exporter read-back and paper-space slot.** DesignCraft asks that an `io.exporter` may read back its own bounded
   staged PDF for checks, and CADCraft asks for a paper-space decoration slot. Neither is in D21 or D35.

## Open

1. **Fonts in packages.** Equations and title packs need math and display fonts; outlines-only is the current answer.
   Owner call.
2. **Large content outside packages.** `streaming@1` assumes libraries found by content identity in a picked folder.
   Whether the suite keeps a shared content store with its own consent is open (requirements gap 19).
3. **Suite-scope storage.** A word list or token set shared by one checker across apps (B02) needs a storage scope
   above the app; permissions.md has none.
4. **`nest@1` across packages.** This chapter allows a child from another installed, enabled package picked by the
   user. Whether a child's later update may change a parent's output without the user re-confirming is open.
5. **Modulation in visual apps.** `control-out@1` sources could drive EC and AC properties (B16); no visual host
   offers modulation links yet.
6. **Composite audio profiles.** SoundCraft asks this chapter to name two profiles built from existing kinds: an
   `audio.region` profile of `element.object` (element, `job` and `ui.lane` in the clip editor) and an audio-render
   profile of `job` (offline process of a selection). Product 30 shows the first as a composition; naming them as
   profiles is open.
