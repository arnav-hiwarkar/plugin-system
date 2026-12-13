# The author SDK

12 December 2026 · Design, not yet built · Chapter of `docs/system/`, under [the spine](00-spine.md)

**Revision 2, 12 December 2026.** Brought in line with [decisions.md](decisions.md) D52 and D56 to D99 (D67 and D69
as refusals), on top of D51 to D55, and with the later decisions that name this chapter: D102 (a command and its
page), D103 (exporter read-back), D104 (`FilePreview`), D106 (Job units), D109 (live audio) and D110 (sample
streaming). It also fixes the rows of [needs/CONTRADICTIONS.md](needs/CONTRADICTIONS.md) that name this chapter:
X-001, X-003 to X-006, X-010 to X-012, X-014 to X-018, X-021, X-025, X-030, X-038, X-042 to X-045, X-068 and X-070
to X-082. Numeric limits are cited by their [limits.md](limits.md) name with the value beside it. Section numbers
are kept. Section 7.7 has new content (family calls; the old naming table is gone). Sections 7.9, 7.10 and 8.7 are
new. Section 13 lists remaining qualification checks. D118 aligns the reference and twelve worked examples
with the projection, source-time, placement editor and stream contracts.

Nothing in this chapter is built. It specifies `craft-plugin`, API 4: the one crate an author uses to write a plugin
for any of the 22 Craft apps. It evolves the API 3 crate of the same name. The few speed figures quoted are those of
the engine study, [research/engine-perf.md](research/engine-perf.md), on one machine. They are not promises.

Authority: [decisions.md](decisions.md), then [limits.md](limits.md) for every number, then the spine, then
[kinds.md](kinds.md) for what each kind must do. This chapter is the single author-facing API (D51): every other
chapter uses its names and signatures.

Contents: 1 the SDK in one page · 2 design rules · 3 packages and entries · 4 parameters · 5 the nine shapes ·
6 compute · 7 document access · 8 shared small types · 9 testing · 10 module map · 11 twelve examples ·
12 other languages and what is left out · 13 qualification still needed.

## 1. The SDK in one page

### 1.1 Ten concepts

| Concept | Meaning for an author |
|---|---|
| Package | One `.craftplugin` file. Rust authors use one Cargo project. Holds code, shaders, assets, presets and locales |
| Entry | One thing the package adds: an effect, a command, a panel. It has an id that never changes |
| Kind | The contract an entry follows, such as `raster.effect@1`. The kind decides which apps can host it |
| Shape | One of nine families of kinds. A shape decides the Rust trait style and the execution context |
| Slot and offer | A slot is a place in an app that hosts a kind. An offer is the list of slots, kinds and extensions an app serves |
| Parameters | A `#[derive(Params)]` struct. The host draws, animates, saves and migrates the values |
| Plan | A Processor emits per-request execution data for host operations and any custom passes. Saved editable graphs retain their own authoring state |
| Context | The one argument through which an entry reaches the host. Its type decides what the entry may call |
| Access | The typed list of document and system operations an entry uses. Permissions are derived from it |
| Extension | A named, versioned addition to a kind, such as `temporal@1`. An entry requires it or uses it when offered |

### 1.2 Crate layout

An author depends on `craft-plugin` and nothing else. Tests add `craft-plugin-test` as a dev-dependency
([tooling.md](tooling.md)). The crate is pinned by kit revision, not published to a registry (decisions O3).

```toml
[dependencies]
craft-plugin = { git = "<kit repository>", rev = "<kit revision>" }
```

The Rust name of the crate is `craft_plugin`. The prelude exports the crate root under the short name `craft`, so
every path in this chapter is written `craft::…`. `craft_plugin::…` is the same path.

| Part | Contents | Section |
|---|---|---|
| `craft::prelude` | `Plugin`, `Entry`, every kind trait, every context, `Params`, `Result`, `Error`, `t!`, `log!`, the small types, the alias `craft`, and the modules `math`, `dsp` when enabled, `common`, `media`, `files`, `input`, `kind` plus each enabled family | all |
| Processor modules | `raster`, `color`, `geometry`, `material`, `paint`, `modifier`, `function`, `audio` | 5.1 to 5.9 |
| Compute helpers | `simd`, `math`, `dsp` | 6 |
| Session modules | `command`, `provider`, `ui`, `tool`, `job`, `hook`, `element` | 5.10 to 5.16 |
| Document | `doc` with one sub-module per family, `app` with one sub-module per app | 7 |
| System | `files`, `clipboard`, `store`, `media`, `services`, `licence`, `ext` | 6.6, 7, 8 |

Cargo features keep unused surface out of a build. All trait definitions are always present, because they cost
nothing.

| Feature | Adds |
|---|---|
| `doc-motion`, `doc-timeline`, `doc-image`, `doc-vector`, `doc-text`, `doc-table`, `doc-audio`, `doc-graph`, `doc-scene`, `doc-page`, `doc-cad`, `doc-catalog` | The typed view and edit API of one document family (`craft::doc::<family>`) |
| `app-<app>`, for example `app-effectcraft` | Generated bindings for one app's own commands (`craft::app::<app>`) |
| `dsp` | `craft::dsp`, the audio building blocks |
| `native` | Building native variants of kernels (section 6.5) |

The common node model (`craft::doc::common`) needs no feature.

### 1.3 A complete first plugin

A glow effect for a qualified `raster.effect@1` graph slot. The host runs the pixel loop.

```rust
use craft_plugin::prelude::*;

#[derive(Params)]
struct GlowParams {
    #[param(range = 0.0..=200.0, default = 24.0, unit = Unit::Px)]
    radius: f32,
}

struct Glow;

impl Entry for Glow {
    type Params = GlowParams;
    type Access = ();
    type Ext = ();
}

impl Raster for Glow {
    type Inputs = Source;

    fn plan(&self, cx: &PlanCx<'_, Self>, inputs: &Source, g: &Graph<'_>) -> Result<()> {
        let src = g.read(inputs.source);
        let soft = g.blur(g.highlights(src, 0.8), cx.px(cx.params().radius));
        g.output(g.add_light(src, soft, 1.0))
    }
}

fn plugin() -> Plugin {
    Plugin::new().effect("glow", Glow)
}

craft_plugin::export!(plugin);
```

Set `[package]` in `Craft.toml` with `id = "com.example.glow"`, `name = "Glow"`, a description and a license.
Include the default locale (§8.3). `craft-ext build` generates the descriptor and `craft-ext pack` creates
the package. The user sees Glow with one slider labelled in pixels.

## 2. Design rules of the SDK

| # | Rule | Reason | What it forbids |
|---|---|---|---|
| R1 | One way to do each thing | An author learns one path and a reviewer checks one path | Two builder forms, two context styles, attribute macros beside the builder, a "raw" escape hatch |
| R2 | Undeclared access does not compile | A permission the user never saw must be impossible, not merely refused | Stringly typed host calls, a dynamic `call(name, json)`, a context that offers everything |
| R3 | No `unsafe` in author code | The sandbox contains faults, but a plugin that corrupts its own memory still breaks the user's work | Raw pointers in any public signature; `craft::simd` wraps every intrinsic |
| R4 | No `async`, and no lifetimes an author must name | Host calls look like plain function calls. A context lifetime is always the elided `'_` | Futures, callbacks that outlive the call, stored borrows of a context |
| R5 | Stable Rust only | An author installs one toolchain. Test complete examples against the stable toolchain pinned by the kit revision | Associated type defaults, specialisation, nightly features |
| R6 | Simple things are short, hard things are possible | A blur is ten lines. A tracker is three entries in one package | Mandatory boilerplate beyond `Entry` and one kind trait |
| R7 | The description is data, produced once at build | A host never runs code to learn what a package is (D1) | Any `describe` call at run time, any entry list that depends on the machine |
| R8 | A Processor is a pure function of what the plan named | Caching, tiling, preview and export must agree | Host calls, clocks, globals and files inside `plan` and `run` |

Rust in this repository carries no comments. The examples follow that rule: names, types and the prose around a
block carry the intent.

The SDK has five derive macros (`Params`, `ParamEnum`, `Data`, `Projection`, `Ports`) and four function macros
(`export!`, `t!`, `shader!`, `log!`). It has no attribute macros.

## 3. Package and entry model

### 3.1 The `Plugin` builder

Registration is the API 3 builder, kept (D2, D51). `plugin()` is ordinary Rust and returns a value.

```rust
fn plugin() -> Plugin {
    Plugin::new()
        .effect("glow", Glow)
        .panel("glow-looks", GlowLooks::default)
        .menu("window.panels")
}

craft_plugin::export!(plugin);
```

On Wasm `export!` generates the four ABI exports and the descriptor export. At build time `craft-ext build` calls the
descriptor export once, inside the engine, with no host call served. It runs `plugin()`, walks the entries and
returns their static facts to the build tool. `pack` merges the checked result into `plugin.json`, including ids, kinds, parameter schemas, access sets, extension sets, port
layouts, kernel names, declared inputs and outputs, placements. At run time the host reads `plugin.json` and never
asks the code to describe itself (D1). A function that takes no `self` and no context, such as `Audio::layout`, is a
declaration function: only the descriptor export calls it.

Three rules cover every method:

1. The first argument is the entry id. The id is the saved identity of the entry, so it is written where the entry
   is registered and nowhere else.
2. A stateless entry is passed by value (`Glow`). Each isolated instance constructs its
   own value. Stateless registrations include ordinary raster processors, commands, codecs,
   file previews and elements. The builder wraps plain functions (§5.8).
3. A stateful entry is passed as a constructor (`GlowLooks::default`, any `Fn() -> T`). Each mount, run or
   placement gets a fresh value. Views, tools, jobs, hooks, the other providers and audio processors are stateful.

| Method | Kind | Second argument | API 3 |
|---|---|---|---|
| `effect(id, e)` | `raster.effect` | `impl Raster<Inputs = Source>` | kept, gains the id |
| `generator(id, e)` | `raster.generator` | `impl Raster<Inputs = ()>` | new |
| `transition(id, e)` | `raster.transition` | `impl Raster<Inputs = FromTo>` | new |
| `blend(id, e)` | `raster.blend` | `impl Raster<Inputs = SrcDst>` | new |
| `color_transform(id, e)` | `color.transform` | `impl ColorTransform` | new |
| `vector_effect(id, e)`, `vector_generator(id, e)` | `vector.effect`, `vector.generator` | `impl Vector` | new |
| `mesh_effect(id, e)` | `mesh.effect` | `impl MeshEffect` | new |
| `cad_feature(id, e)` | `cad.feature` | `impl Feature` | new |
| `material_node(id, e)` | `material.node` | `impl MaterialNode` | new |
| `brush(id, e)` | `paint.brush` | `impl Brush` | new |
| `modifier(id, e)` | `motion.modifier` | `impl Modifier` | new |
| `expr_function(id, f)`, `table_function(id, f)` | `expr.function`, `table.function` respectively | `impl Function<Args>` | new |
| `audio_effect(id, make)` | `audio.effect` | `Fn() -> impl Audio` | new |
| `instrument(id, make)` | `audio.instrument` | `Fn() -> impl Audio` | new |
| `note_effect(id, make)` | `note.effect` | `Fn() -> impl Audio` | new |
| `command(id, c)` | `command` | `impl Command` | kept; `command_on` becomes `.when(..)` |
| `text_checker(id, make)` | `text.checker` | `Fn() -> impl TextChecker` | new |
| `text_completion(id, make)` | `text.completion` | `Fn() -> impl TextCompletion` | new |
| `doc_checker(id, make)` | `doc.checker` | `Fn() -> impl DocChecker` | new |
| `snap(id, make)` | `geometry.snap` | `Fn() -> impl Snap` | new |
| `cite_source(id, make)`, `asset_source(id, make)` | `cite.source`, `asset.source` | `Fn() -> impl Library<K>` | new |
| `connector(id, make)` | `data.connector` | `Fn() -> impl Connector` | new |
| `importer(id, make)`, `exporter(id, make)` | `io.importer`, `io.exporter` | `Fn() -> impl Importer`, `Fn() -> impl Exporter` | replaces `hook_files` |
| `codec(id, c)` | `io.codec` | `impl Codec` | new |
| `preview(id, p)` | `io.preview` | `impl FilePreview` | new |
| `decorations(id, make)` | `ui.decorations` | `Fn() -> impl Decorations` | new |
| `panel(id, make)` | `ui.panel` | `Fn() -> impl View` | kept; title moves to `.name(..)` |
| `inspector(id, make)` | `ui.inspector` | `Fn() -> impl View` | replaces `panel_each` |
| `page(id, make)` | `ui.page` | `Fn() -> impl View` | new; a dialog is `.slot(PageSlot::Dialog)` |
| `status(id, make)` | `ui.status` | `Fn() -> impl View` | new |
| `param_editor(id, make)` | `ui.param` | `Fn() -> impl ParamEditor` | new |
| `overlay(id, make)` | `ui.overlay` | `Fn() -> impl Overlay` | new |
| `lane(id, make)` | `ui.lane` | `Fn() -> impl Lane` | new |
| `tool(id, make)` | `tool.pointer` | `Fn() -> impl Tool` | kept |
| `job(id, make)` | `job` | `Fn() -> impl Job` | replaces `task` |
| `on(id, event, make)` | `hook.event` | `Fn() -> impl EventHook<Ev>` | kept, typed by event |
| `every(id, period, make)` | `hook.timer` | `Fn() -> impl TimerHook` | kept; period is a `core::time::Duration` |
| `check(id, moments, make)` | `hook.check` | `Fn() -> impl CheckHook` | replaces `hook(kind, run)` |
| `object(id, e)`, `field(id, e)` | `element.object`, `element.field` | `impl Element` | new |
| `widget(id, w)` | `element.widget` | `impl Widget` | new |
| `chart(id, e)` | `element.chart` | `impl Chart` | new |

The nineteen `asset.*` kinds have no method. They are files listed in `Craft.toml` (section 5.17).

Options of an entry are modifiers. A modifier applies to the entry registered just before it.

| Modifier | Applies to | Meaning |
|---|---|---|
| `name(text)`, `help(text)`, `icon(icon)`, `category(path)` | every entry | Display data. Without `name` the host uses the locale key `entry.<id>.name` |
| `menu(path)`, `context(path)`, `toolbar(path)`, `shortcut(keys)` | command, panel, page, tool | Where the entry is placed. Paths come from the app's offer |
| `when(predicate)` | command, tool, inspector | Enablement over selection kind and count, such as `Selected::at_least(3)`, evaluated by the host with no call |
| `directions(list)`, `raw_points(list)` | codec, RAW effect respectively | Decode and/or encode directions, or accepted sensor points. Require declared layouts for each |
| `formats(list)` | importer, exporter, codec, preview | File formats, with `.magic(bytes)` for detection |
| `takes::<S>()`, `gives(output)` | exporter | The input the exporter reads and the output it writes (section 5.11) |
| `replaces(panel)` | panel | The built-in panel this view can replace when the user chooses it |
| `slot(slot)`, `size(size)` | views | The slot a view asks for and its preferred size |
| `targets(kinds)` | inspector, overlay, decorations | The node types the view attaches to |
| `cursor(c)`, `samples(s)`, `snap(s)`, `strokes(targets)` | tool | Pointer cursor, sample delivery, snapping, the `StrokeTarget`s it paints on |
| `editor(page_id)` | elements, instruments, clip-bound audio effects, raster effects, generators and transitions | The separately bound `ui.page` entry that edits a placement (D78). Keep generated controls if unavailable |
| `renders(targets)` | elements | The `Target`s beside the screen the element renders for: print, plot (section 5.16) |
| `preset_state(channel)` | entries with portable private state | Choose `PresetState::Opaque` or `PresetState::Data` when both channels exist. Reject a missing or nonportable channel |
| `data::<T>()`, `blob(name)`, `source_keyed()` | processors | The placement data type, a named blob the plan may bind, and data keyed by source time (section 5.14) |
| `starts_jobs(&ids)` | Command and View | Allowed same-package Job IDs for delegated starts (§5.14). A parameter button instead names its direct Job in the parameter schema |
| `render_sources(&ids)` | Hook on `events::Render` | Named same-package submitters for this reader (§7.10). Grants no queue access |
| `children(&targets)` | raster entries with `nest@1` | Declare possible `Nested` targets. Bind only those selected in the placement. Check the installed offer before use |
| `input(name, point)`, `optional_input(name, point)` | raster, vector effects, material nodes and mesh effects | Only the source forms in §§5.1.7, 5.4 and 5.5. Resolve the point and scale before evaluation |
| `output(name, plane)`, `main(plane)` | raster kinds | Named extra outputs and a non-colour main output (D11). Adds `outputs@1` to the required extensions |
| `feedback(origin, step, depth, interval)` | image streams under `feedback@1` | Publish the grid, lag depth and checkpoint interval (§5.1.5) |
| `time_map(map)` | raster kinds with `temporal@1` | The declared map from output time to source time (section 5.1.5) |
| `empty_sides()` | transition | A side may be absent; it then arrives empty (section 5.2) |
| `interact()` | processors | Registers the entry's `Handles` part, the `interact@1` extension (section 5.1.8) |
| `step(step)` | brush | The fixed step of the dab stage: a distance in model units or a time (section 5.6) |
| `derives(kind)` | session entries | Declares data derived from pixels about people (section 8.5, D97) |
| `lut_safe()` | colour transform | Permit a checked RGB table bake within the advertised domain (§5.3) |
| `args(names)` | function | Argument names for help and autocomplete |
| `apps(ids)` | every entry | Narrows the entry to named apps. Rarely needed |

At build, check IDs, modifiers, defaults, paths and declared kernel and port signatures.
Use the builder location for diagnostics. The export does not execute arbitrary plans.
The graph path includes its registry-defined core nodes, including `blur`, `highlights`,
`arithmetic` and `add_light`. No host-call operation is needed for a core node.
Declare additional capabilities through the kind's typed extensions and operations.
Validate every returned graph against those declarations and the actual slot before
scheduling it. A bad name in a branch can first fail when that branch runs.

### 3.2 Entry ids

An entry id matches `[a-z][a-z0-9-]{0,63}` (`id.name`, 1–64 bytes) and is unique in the package. The full id is `<package id>/<entry id>`,
for example `com.example.glow/glow`. Documents, presets, macros and shortcuts store the full id. An id is never
reused for a different entry. A renamed entry keeps its id; only `name` changes.

### 3.3 `Entry`: what every code entry declares

```rust
pub trait Entry: Sized + Send + 'static {
    type Params: Params;
    type Access: AccessSet;
    type Ext: ExtSet;
}
```

| Associated type | Holds | Use `()` when |
|---|---|---|
| `Params` | The user-visible values: effect parameters, command arguments, tool options, checker options, job arguments, element properties | The entry has none |
| `Access` | The operations the entry calls on the document and the system (section 7.6) | The entry touches nothing. A Processor is `()`, or `common::OwnData` alone when it has an `interact@1` part |
| `Ext` | The extensions the entry requires or uses when offered (section 3.6) | The entry uses the kind's core only |

Every context is generic over the entry: `PlanCx<'_, Self>`, `CommandCx<'_, Self>`. That is how a context knows the
parameter type and refuses, at compile time, an operation or extension the entry did not declare.

### 3.4 `Craft.toml` in brief

`Craft.toml` holds what is not Rust. For a Rust project the version comes from `Cargo.toml`. Full reference in
[tooling.md](tooling.md).

```toml
[package]
id = "com.example.glow"
name = "Glow"
description = "Soft highlights"
license = "MIT"
icon = "assets/icon.svg"

[licence]
key = "keys/publisher.pub"
features = ["print-looks"]

[entry.glow-looks.permissions.files]
reason = "Open a look file you choose"
optional = "Open looks"

[entry.track.needs]
memory_max = "1 GiB"
layouts = ["rgba32f", "cmyka32f"]

[native]
helper_memory = "1 GiB"
helper_threads = 4

[store]
index_expected = "300 MiB"

[[asset]]
id = "warm"
kind = "asset.lut"
file = "assets/warm.cube"
name = "Warm"
```

A permission table can add a reason, narrow a scope or name the optional feature that needs the permission. It
cannot add a permission: the set comes from `Entry::Access` and `Entry::Ext`. A `needs` table declares a need above
a default, up to the ceiling of [limits.md](limits.md). On refusal the trusted host shows the
user how much was requested and how much is available.

| Key | Raises or states | Ceiling |
|---|---|---|
| `entry.<id>.needs.memory_max` | `memory.declared`, the shape's `call.memory` | 4 GiB for Processors, Jobs and audio; 512 MiB for Commands and Providers; 256 MiB for Views and Tools |
| `entry.<id>.needs.span_bytes` | `span.bytes` (64 MiB), whole-frame spans only | 1 GiB |
| `entry.<id>.needs.device_step_alloc`, `device_array` | `device.step.alloc` (256 MiB), `device.array` (64 MiB) | 2 GiB, 1 GiB |
| `entry.<id>.needs.vector_segments` | `vector.segments` (1,000,000) | 16,000,000 |
| `entry.<id>.needs.layouts` | The colour layouts the entry accepts, in order of preference (section 5.1.7) | `rgba32f` when omitted |
| `native.helper_memory`, `native.helper_threads` | `helper.memory` (512 MiB), `helper.threads` (1 worker) (section 6.5) | Admitted against `memory.pool`; 8 workers |
| `store.index_expected` | The expected size of the kept store, against `store.index` (256 MiB) (section 8.5) | The user raises it when asked |
| `licence.key`, `licence.features` | The publisher's public key and the feature names a licence may grant (section 8.7) | none |

### 3.5 One package, several apps

Apply the [complete binding test](engine.md#24-binding-capability-negotiation) per entry
and slot. For example, the same effect bytes may bind in EffectCraft and FilmCraft while
its designer lacks a dialog slot in one target. Show each refusal separately.
See examples (j) and (k) in [sdk-examples.md](sdk-examples.md).

Three tools cover the cases where apps differ:

| Need | Tool |
|---|---|
| Use a capability only some apps have | `type Ext = (Opt<AuxChannels>,)` and `cx.optional::<AuxChannels>()` |
| Call one app's own command | Feature `app-<app>`, then `cx.app::<effectcraft::App>()`, which is `None` in other apps (section 7.5) |
| Keep an entry out of an app | `.apps(&["effectcraft", "filmcraft"])` |

### 3.6 Extensions and the offer

An extension is a marker type in `craft::ext`. An entry lists it in `Ext`, wrapped in `Req` or `Opt`.

```rust
impl Entry for Echo {
    type Params = EchoParams;
    type Access = ();
    type Ext = (Req<Temporal>, Opt<AuxChannels>);
}
```

| Call on any context | Compiles when | Returns |
|---|---|---|
| `cx.require::<X>()` | `Ext` holds `Req<X>` | `&X`, the handle that carries the extension's methods |
| `cx.optional::<X>()` | `Ext` holds `Opt<X>` or `Req<X>` | `Option<&X>`; `None` when the slot does not offer it |
| `cx.offer()` | always | `&Offer`: `app()`, `slot()`, `kind_version()`, `has::<X>()`, `input(point)`, `layouts()`, `limits()` |

An entry with `Req<X>` binds only in slots that offer `X`. An `Opt<X>` absence alone does not block binding.
Test it at run time. A usable route also requires the right phase and methods.
Generate eligibility from [kinds §3.2](kinds.md#32-additions-and-the-extension-list).
The SDK cannot add another host or an operation through a marker alone.

| Marker | Extension | Adds | Section |
|---|---|---|---|
| `Temporal` | `temporal@1` | An input at other times, anchor frames, a layer atlas, a declared time map | 5.1.5 |
| `Feedback` | `feedback@1` | Earlier outputs and history arrays, with host checkpoints | 5.1.5 |
| `Layers` | `layers@1` | Another layer chosen by a `NodeRef<kind::Layer>` parameter. Needs `media.read` | 5.1.5 |
| `CanvasRead` | `canvas-read@1` | Bounded pickup from the preceding private brush step | 5.6 |
| `AuxChannels` | `aux-channels@1` | Depth, motion, normal and id planes of the input | 5.1.5 |
| `Sound` | `sound@1` | A window of the input's audio samples as a buffer input of a pixel Processor | 5.1.5 |
| `Nest` | `nest@1` | Another entry of the package, or a host effect, as a plan node; published inner parameters | 5.1.5 |
| `Inference` | `inference@1` | Running a declared model through the host, profile `craft-nn-1` | 5.1.5, 6.6 |
| `GpuCompute` | `gpu-compute@1` | Compute passes, storage arrays and the host sort, bin and scan operations | 5.1.3 |
| `Draw` | `draw@1` | Shader draws of host-owned vertex, index and instance buffers with depth | 5.1.3 |
| `Raw` | `raw@1` | A negotiated sensor or camera point with its exact interpretation | 5.1.7 |
| `Interact` | `interact@1` | The session-side handles of a Processor | 5.1.8 |
| `Sidechain` | `sidechain@1` | Key input or analysis input according to layout | 5.9 |
| `MultiOut` | `multi-out@1` | Extra effect or instrument buses | 5.9 |
| `NoteExpression` | `note-expression@1` | Per-note events | 5.9 |
| `Streaming` | `streaming@1` | Instrument stream slots | 5.9 |
| `Clip` | `clip@1` | Placement, lane and Job binding | 5.14 |
| `ControlOut` | `control-out@1` | Next-block control ports | 5.9 |
| `Modulation` | `modulation@1` | Effect and instrument offsets | 5.9 |
| `Spatial` | `spatial@1` | Only matched effect layouts. Object trajectories still need a typed event | 5.9 |
| `Telemetry` | `telemetry@1` | Display feeds for a processor’s own views | 5.9 |
| `LivePreview` | `preview@1` | A staged live preview while a command is open | 5.10 |
| `Prompts` | `prompts@1` | Point, distance and angle questions | 5.10 |
| `Batch` | `batch@1` | An item list with receipts, for importers, exporters, commands and jobs | 5.14 |
| `Chain` | `chain@1` | An exporter that filters another exporter's staged output | 5.11 |
| `Taps` | `taps@1` | Bounded viewer or bus inputs under `media.read` | 5.12 |
| `View3d` | `view3d@1` | Host scene picks and projected controls. A custom graph also needs `Draw` | 5.12 |
| `MeshMaps` | `mesh-maps@1` | Declared baked inputs for material, mesh and offered raster slots | 5.5 |
| `Pick3d` | `pick3d@1` | The host's surface query under the pointer, for 3D brushes | 5.13 |
| `Workspace` | `workspace@1` | One sealed selection of permitted sources for a text or document provider, Command or Job | 7.5 |
| `Show` | `show@1` | Visit and reveal events in a show; a pointer tool admitted in a show | 5.16 |
| `Entity` | `entity@1` | Entity ids with a generation; saved references that resolve or dangle | 5.16 |
| `Anim` | `anim@1` | Host automation, no call | 4.4 |
| `Outputs` | `outputs@1` | Declared planes and graph outputs | 5.1.7 |
| `Extent` | `extent@1` | Change the final export grid | 5.1.2 |
| `.pending()` | `async@1` | Builder declares the requirement for a table function | 5.8 |
| `Inline` | `inline@1` | Caret input for a completion | 5.11 |
| `Live` | `live@1` | Incremental checker scheduling | 5.11 |
| `Baseline` | `baseline@1` | Measured inline fallback | 5.16 |
| `Shared` | `shared@1` | Per-editor widget records | 5.16 |
| Withheld | `geometry@1` | No typed extra path, mesh or glyph projection for processors | 5.4, 5.7 |
| Withheld | `scene@1` | No typed per-sample camera and light binding | 5.1.5 |
| Withheld | `reactor@1` | No transaction-bound hook phase | 5.15 |
| Deferred | `scripts@1` | Interpreter policy outside the core (O4) | 12 |
| Reserved | `rays@1` | No contract or binding | 6.3 |

[Scene and geometry requirements](needs/checks/effectcraft-workflows.md#bindings-that-still-need-evidence)
leave ordinary bound vector inputs and scoped session reads available. Those routes cannot
substitute for a missing plan input. Use `craft::app::<app>::ext` for an adapter extension
such as `app.lightcraft.library@1` (§7.7). Generate the marker from its local schema.

Use `g` for the `Graph` argument. Bind an ordinary range with `g.blob(name, range)`.
An extension operation takes the graph through its declared handle, as in
`temporal.anchor(g, input, time)`, `sound.sound(g, source, window)` and
`inference.infer(g, &model, inputs)`. Require the marker before constructing the node.

#### Requesting a capability

Start with the target build's [offer](tooling.md#offers). In the proposed tools, compare
`craft-ext offers show soundcraft` with `craft-ext check --offer offers/soundcraft.desktop.json`.
Keep the per-entry result. A successful package check can hide an unrelated slot refusal.
A known optional operation absent here returns `Unavailable`. Denial on a supported route
is a permission result. An unknown schema fails verification even when marked optional.

Give the host adapter and kit maintainers a small reproducible request. Include the following.

1. Name the user's task, host, target, slot, entry kind, SDK and offer revisions. Attach
   a synthetic input, expected visible result and one failure that must leave it unchanged.
2. Show the closest typed sequence and first missing value or guarantee. Include the
   diagnostic when one exists. A successful call with the wrong result needs a regression
   example. Do not invent an operation ID or widen a grant to get past a refusal.
3. Describe the minimum inputs, timing, units, scope, review, result, undo and saved
   behavior. Give the largest representative workload and what can be dropped or paged.
   State whether absence disables the entry or an independent feature.
4. Identify a second use if known. Explain which observable behavior must be identical.
   Ask for a disposition with the [smallest change](kinds.md#18-adding-a-kind-or-an-extension),
   its owner, fixture, compatibility impact and any remaining refusal.

For example, **SC027** needs separate editable regions. An offline Job can process admitted
audio. `tx.audio()?.region(track, src, span)` requires an existing track and asset. It cannot
adopt several new buffers with their routing. Ask the audio adapter and kit maintainers to
test [one atomic adoption](needs/checks/audio-contract.md#missing-operations) against LP039.
Change the source after the second channel is ready. No new track or mute may survive.
This leaves model qualification separate and requests no new processor kind. The operation
is still missing. [Proposal and release checks](tooling.md#11-versioning-and-compatibility-for-authors)
apply before a stable author binding exists.

## 4. Parameters

Parameters are the values a user sets. An author describes them once, as a struct. The host owns everything else:
the control, the keyframes, expressions and links, undo, copy and paste, presets, saving and migration. The same
struct serves effect parameters, command arguments, tool options, job arguments and element properties.

### 4.1 `#[derive(Params)]`

```rust
#[derive(Params)]
#[params(version = 2)]
struct GlowParams {
    #[param(range = 0.0..=500.0, soft = 0.0..=100.0, default = 24.0, unit = Unit::Px, step = 0.5)]
    radius: f32,
    #[param(default = Colour::WHITE, group = "colour")]
    tint: Colour,
    #[param(default = Mode::Add, group = "colour")]
    mode: Mode,
    #[param(range = 0.0..=1.0, default = 0.8, show_if = eq(mode, Mode::Screen), group = "colour")]
    threshold: f32,
    #[param(handle = point(Space::BoundLayer), default = Point2::CENTRE)]
    centre: Point2,
    #[param(static, default = Seed::FIXED)]
    seed: Seed,
}

#[derive(ParamEnum, Clone, Copy, PartialEq)]
enum Mode {
    #[choice(id = "add")]
    Add,
    #[choice(id = "screen")]
    Screen,
}
```

The derive generates the schema for the manifest, the decoder that fills the struct for each call, and one typed id
per field (`GlowParams::RADIUS: ParamId<f32>`) for code that binds a control or a handle to a parameter.

| Field attribute | Meaning |
|---|---|
| `id = "…"` | The saved id. Defaults to the field name. A renamed field keeps its old id here |
| `name = t!(..)`, `help = t!(..)` | Display text. Defaults to the locale keys `param.<id>.name` and `param.<id>.help` |
| `default = …` | The value of a new placement and of "reset" |
| `range = a..=b`, `soft = a..=b` | Hard domain and slider limits. Interactive controls constrain input. Never clamp a saved lane or migration silently |
| `step = …`, `precision = …`, `scale = Scale::Log` | Stepper increment, decimals shown, slider response |
| `unit = Unit::…` | The unit of the number (section 4.3) |
| `group = "a/b"`, `order = n` | Nested groups by path; order inside a group. Field order is the default |
| `show_if = …`, `enable_if = …`, `why = t!(..)` | Dynamic visibility and enablement; `why` explains a disabled control |
| `min_from = other`, `max_from = other` | A limit that follows another parameter |
| `static` | Not animatable. The value is the same at every time |
| `expression = false`, `link = false` | Turns off expressions or linking for this parameter |
| `hidden` | Saved and readable, never shown |
| `handle = point(space)` \| `radius(centre)` \| `angle(centre)` \| `rect(space)` \| `gradient(space)` | A canvas handle the host draws and drags |
| `editor = "entry-id"` | A `ui.param` entry of this package draws the control (section 5.12) |
| `action = "entry-id"` | On a `Button`: the command or job of this package that the button starts |
| `depends = [a, b]` | On a `Choice`: the parameters whose change refills the list (section 4.2) |
| `smooth = 20.ms()`, `taper = Taper::Log`, `modulate`, `modulate(per_note)`, `structural` | Audio only (section 5.9) |

Predicates for `show_if` and `enable_if` are data, evaluated by the host with no call:
`eq(p, v)`, `ne(p, v)`, `lt(p, v)`, `gt(p, v)`, `between(p, a, b)`, `is_set(p)`, `all(..)`, `any(..)`, `not(..)`.

### 4.2 Every parameter type

| Rust type | Wire type | Host control | Animates |
|---|---|---|---|
| `f32`, `f64` | `f32`, `f64` | Slider with a number field | yes |
| `i32`, `i64`, `u32` | `i32`, `i64`, `u32` | Stepper | yes, stepped |
| `bool` | `u8` | Checkbox | stepped |
| `Percent` | `f32` fraction | Slider shown as a percentage | yes |
| `Angle` | `f64` radians, turns kept | Dial with turns | yes |
| `Length` | `f64` plus unit tag | Number with a unit menu | yes |
| `TimeValue` | `Time` span plus display unit (seconds, frames, beats) | Time field | yes |
| `TempoSync` | note value or `f64` hertz | Tempo-synced rate menu with a free mode | stepped |
| `Point2`, `Point3` | 2 or 3 × `f64` plus space tag | Coordinate fields and a canvas handle | yes |
| `Size2` | 2 × `f64` | Linked width and height | yes |
| `Rect` | 4 × `f64` plus space tag | Four fields and a canvas rectangle | yes |
| `Transform2`, `Transform3` | Position, anchor, scale, rotation, skew | The app's transform group | yes |
| `Matrix3`, `Matrix4` | 9 or 16 × `f64` | Grid of fields | yes |
| `Colour` | 4 × `f32` plus space tag, optional ink name | Swatch and picker | yes |
| `ColourWheels` | 3 × `Colour` plus master | Lift, gamma, gain wheels | yes |
| `Gradient` | Stop list | Gradient editor | yes, by stop id |
| `Curve` | Knot list | Curve editor | yes, by knot id |
| `Envelope` | Stage list (time, level, shape) | Envelope editor | no |
| `Steps` | Step list | Step sequencer row | no |
| `impl ParamEnum` | Choice id | Menu or segmented control | stepped |
| `Flags<E: ParamEnum>` | Set of choice ids | Check list | stepped |
| `Choice` | Item id from a list the entry supplies at run time | Menu, filled by `Dynamic` (below) | stepped |
| `String` | UTF-8 | Text field, or text area with `multiline` | stepped |
| `Font` | Font handle | The app's font menu | stepped |
| `Date` | Days plus optional time | Date field | stepped |
| `NodeRef<K>` | Node handle | Picker of nodes of type `K` | no |
| `ParamRef<T>` | Parameter handle | Parameter picker | no |
| `AssetRef<K>` | Asset handle | Picker of an asset of type `K` | no |
| `IdMatte` | Id plane handle plus the picked ids | The user clicks objects in the viewer; the host shows the picked list | no |
| `FileRef` | Broker handle | File button; the picker is the grant | no |
| `Location` | Name of a saved location | Menu of the locations the user saved for this package (section 7.8) | no |
| `PathValue` | Path buffer handle | Draw-on-canvas path | yes, by anchor id |
| `Button` | none | Button; starts the `action` entry | no |
| `Seed` | `u64` | Number with a "new seed" button | no |
| `Group<T: Params>` | nested | Collapsible group | per field |
| `List<T: Params>` | Items with stable ids | Repeating group with add, remove, reorder | per field |
| `Custom<T: Data>` | Encoded value | Requires `editor = "…"` | no |

Limits: a `Gradient`, `Curve`, `Steps` or `List` holds at most `param.list` (256) items; a `String` at most
`param.string` (64 KiB); a `Custom` value at most `param.custom` (256 KiB). A value over its limit is refused with
`TooLarge`.

`K` is a marker from `craft::params::kind`. For `NodeRef<K>`: `kind::Layer`, `Clip`, `Track`, `GraphNode`, `Page`,
`Path`, `Mask`, `Camera`, `Light`, `Mesh`, `Bus`, `Cells`. For `AssetRef<K>`: `kind::Lut`, `Swatch`, `Palette`,
`Pattern`, `BrushTip`, `Preset`, `Model` (declared model asset), `MeshAsset` (3D geometry), `Bank`, `FontFile`. A
reference survives renames and reordering. A missing target reads as `None` and the host shows the control as
unresolved. A Processor never follows a reference itself: the plan turns it into an input (section 5.1.5). A session
entry resolves a node with `cx.doc().node(r.id()?)`. A model picker lists only declared local assets.
Pass its selected local ID to `Inference::model`. Never resolve it as a document node.

`FileRef` is the only way to name a file. It holds no path. A Processor passes it to the plan, which names the
decoded content as an input. A session entry reads it by range (section 7.8). A `Location` holds a name and no
authority: the document stores the name, and the host resolves it only for the package and app profile the user
saved it for (D64).

Data larger than `param.custom` does not belong in a parameter. It is placement data: one typed value of at most
`placement.value` (16 MiB), plus named blobs of up to `blob.bytes` (4 GiB) each, written by a session entry and read
by the Processor (section 5.14).

A `Choice` gets its items from the entry. The entry implements `Dynamic` and the host calls it in a session, not in
a Processor, whenever a parameter named in `depends` changes:

```rust
pub trait Dynamic: Entry {
    fn choices(&self, cx: &SessionCx<'_, Self>, param: ParamId<Choice>) -> Result<Vec<ChoiceItem>>;
}
```

### 4.3 Units, ranges and spaces

A unit is part of the value. The host shows it, converts typed input (`12 mm`) and keeps it when values are linked.

| `Unit` | Stored as | Notes |
|---|---|---|
| `Px`, `Pt`, `Mm` | Document length | `cx.px(v)` converts to pixels of the current render grid |
| `Seconds`, `Frames`, `Beats` | Time | Converted through the placement's clock |
| `Hz`, `Semitones` | Frequency, pitch | |
| `Db` | Decibels | `craft::dsp::db_to_gain` converts |
| `Percent`, `Degrees`, `Kelvin`, `Stops` | Plain number | |
| `None` | Plain number | Default |

A point or rectangle carries a `Space` (section 8.6). `handle = point(Space::BoundLayer)` stores layer coordinates;
`cx.to_pixels(point)` maps it into the render grid, including scale and pixel aspect.

### 4.4 Animation

Every type marked "yes" animates unless the field is `static`, in a slot that offers `anim@1` (D43). In a slot
without it the same parameters are constant. The host owns keys, interpolation, expressions and links. An entry
receives resolved values:

| Call | Where | Returns |
|---|---|---|
| `cx.params()` | Every context | `&E::Params` at the time of the call |
| `cx.params_at(time)` | `PlanCx`, when `Ext` holds `Req<Temporal>` | `E::Params` at another time inside the declared window |
| `block.params()` | Audio | One `ParamTrack` per field: sample-accurate segments (section 5.9) |
| `cx.is_animated(GlowParams::RADIUS)` | `PlanCx` | `bool`, so a plan can skip work for a constant |

Session code that reads or edits the keys themselves uses the `motion` family (section 7.7).

### 4.5 State versions and migration

Use `#[params(version = 2)]` to set the entry's saved schema version. The default
is 1. Preserve a field's ID when renaming Rust fields. Bump the version for authored
schema changes under [D170](persistence.md#one-upgrade-plan). Use
`#[data(id = "track", version = 2)]` on the `Data` type registered by `.data::<T>()`
for independently versioned placement data. A first version defaults to 1 with the
entry-local ID `data`. The kind major and package version have separate jobs.

Declare each accepted source in [the build inputs](tooling.md#saved-schema-inputs).
For the old diameter release in the [Diffusion walkthrough](research/author-workflow.md)
declare a host mapping from `size` to `radius` with scale 0.5 and offset 0. The host converts
the complete authored lane and validates links.
A parameter-only change needs no guest call. An omitted Merge lane stays absent.
A new default applies on creation, addition or explicit reset. Never clamp on open.

A kind must provide a saved channel before an author can migrate it. For example,
`Audio::State = ()` declares none. A non-unit saved `Audio::State` supplies the opaque
schema and default through its checked codec. Bound the encoded state by `placement.state`.
It shares the entry version. A registered `.data::<T>()` supplies the other schema
and its own version. Reject a conversion on a transient buffer or live signal state.

For example, an instrument renames a saved program number from `patch` to
`program`. Mark the instrument parameters `#[params(version = 2, migrate)]`, set
`Audio::State = Program` and declare `state = "convert"` for its v1 source.
Implement the conversion on the target parameters. A typed value conversion instead
uses `migrate` on the `data` attribute and implements `Migrate` on that data type.

```rust
#[derive(Data, Default)]
struct Program {
    program: u32,
}

impl Migrate for InstrumentParams {
    fn migrate(mut old: SavedState, from: u32) -> Result<SavedState> {
        if from != 1 {
            return Err(Error::unsupported(t!("program.unknown-version")));
        }
        old.rename("patch", "program")?;
        Ok(old)
    }
}
```

`SavedState` is a checked map for that one channel. `get` and `take` return optional typed
values. `set`, `remove` and `rename` are checked writes. Renaming a missing field or
overwriting an existing target fails. The generated codec validates the source and
target schemas and passes the source channel version as `from`. It must reject an
undeclared route before dispatch. For a given target and channel, one source version
must have one meaning across all accepted digests. Otherwise decline the ambiguous
source. A host-only header such as compound lane allocation stays outside the map.

The host runs each [pure conversion](engine.md#pure-migration) on a fresh instance after
review. It stages the results and mappings together. A failure leaves the original
binding and bytes intact. Undo, redo, restore and open never invoke `Migrate`.
Provide positive and refusal fixtures under `tests/states/`.

### 4.6 Presets

A preset is a file, not code. The author writes `presets/<entry-id>/<preset-id>.toml`; `craft-ext pack` checks it
against the schema and writes the canonical `.craftpreset` form into the package (D54). Presets saved by users use
the same form. A preset is one payload with three parts (D99, X-074):

| Part | Holds | Required |
|---|---|---|
| `values` | Parameter values by id | yes |
| `state` | The selected portable channel tagged `opaque` or `data`, replaced whole (§4.5 and [preset rules](persistence.md#9-presets)) | no |
| `stages` | An ordered list of further entries with their own values, for a stack of effects or develop stages | no |

```toml
name = "Dream"

[values]
radius = 80.0
mode = "screen"
threshold = 0.6

[[stages]]
id = "finish"
entry = "com.example.glow/grain"
values = { amount = 0.2 }
```

```rust
pub enum PresetMode { Merge, Replace }

impl<E: Entry> Tx<'_, E> {
    pub fn apply_preset<I>(&mut self, placement: &Placement, preset: &AssetRef<kind::Preset>, mode: PresetMode)
        -> Result<()>
    where
        E::Access: Has<common::OwnData, I>;
}
```

An entry without `common::OwnData` cannot call `apply_preset`: the call does not compile. An entry that declares
it but runs in a read-only invocation gets `Denied` and stages nothing (X42; tests
`empty_access_cannot_apply_preset`, compile-fail, and `read_only_command_cannot_apply_preset`).

Stage `id` identifies an occurrence within the stack. Two uses of the same entry need
different IDs. Resolve each stage against its verified schema at pack time.

`PresetMode::Merge` sets the named values and merges supplied stages by stable stage id, leaving state alone.
`PresetMode::Replace` resets every other parameter to its default and replaces the selected state and stages.
Convert a different digest separately in trusted UI before application. Either mode is one undo
step. The user applies presets through the host with no plugin call; `tx.apply_preset` is for session entries, on
placements of their own package under `common::OwnData`. Errors: `WrongType` for a preset of another entry,
`TooLarge` for exceeding `placement.state` (1 MiB) or `placement.value` (16 MiB) respectively.

### 4.7 Plain data: `#[derive(Data)]`

`Data` describes a non-parameter value on the wire or in storage. Use it for `Custom<T>`, placement data,
audio state, typed session records and stored settings.
[Stabilise](sdk-examples.md#h-stabilise-with-a-checkpointed-job-and-source-keyed-data)
keeps the measured source tick beside the displacement.

```rust
#[derive(Data, Clone)]
struct TrackSample {
    tick: i64,
    drift: [f32; 2],
}
```

Fields may be numbers, `bool`, `String`, the small types of section 8, arrays, `Vec`, `Option`, and other `Data`
types. The encoding is the kit's wire codec; an author never writes a serialiser and does not depend on one.

## 5. The nine shapes

### 5.0 Every kind in one table

Examples named with a letter are the worked designs in [sdk-examples.md](sdk-examples.md).

| Shape | Kind | Trait | Contexts | Example |
|---|---|---|---|---|
| Processor | `raster.effect` | `Raster` | `PlanCx`, `RunCx` | Glow (a), Grain (c), Retime (d) |
| Processor | `raster.generator`, `raster.transition`, `raster.blend` | `Raster` | `PlanCx`, `RunCx` | Zoom 5.2 |
| Processor | `color.transform` | `ColorTransform` | `PlanCx`, `RunCx` | Film look 5.3 |
| Processor | `vector.effect`, `vector.generator` | `Vector` | `RunCx` | Roughen 5.4 |
| Processor | `mesh.effect` | `MeshEffect` | `RunCx` | 5.4 |
| Processor | `cad.feature` | `Feature` | `PlanCx` | 5.4 |
| Processor | `material.node` | `MaterialNode` | `PlanCx`, `RunCx` | Splatter 5.5 |
| Processor | `paint.brush` | `Brush` | `RunCx` | Steady 5.6 |
| Processor | `motion.modifier` | `Modifier` | `RunCx` | Wiggle 5.7 |
| Processor | `expr.function`, `table.function` | `Function<Args>` | none | Ease 5.8 |
| Processor | `audio.effect`, `audio.instrument`, `note.effect` | `Audio` | `PrepareCx`, `Block` | Compressor (e), Bells (l) |
| Command | `command` | `Command` | `CommandCx` | Distribute (g) |
| Provider | `text.checker`, `text.completion` | `TextChecker`, `TextCompletion` | `ProviderCx` | Doubled words (f) |
| Provider | `doc.checker` | `DocChecker` | `ProviderCx` | Overlaps 5.11 |
| Provider | `geometry.snap`, `ui.decorations` | `Snap`, `Decorations` | `ProviderCx` | 5.11 |
| Provider | `cite.source`, `asset.source` | `Library<K>` | `ProviderCx` | 5.11 |
| Provider | `data.connector` | `Connector` | `ProviderCx` | 5.11 |
| Provider | `io.importer`, `io.exporter` | `Importer`, `Exporter` | `ProviderCx` | Palette file 5.11 |
| Provider | `io.codec`, `io.preview` | `Codec`, `FilePreview` | `ProviderCx` to open, `RunCx` for buffers | 5.11 |
| View | `ui.panel`, `ui.inspector`, `ui.page`, `ui.status` | `View` | `ViewCx` | Measurements (i), Designer (k) |
| View | `ui.param` | `ParamEditor` | `Ui` and a value `Draft` | 5.12 |
| View | `ui.overlay`, `ui.lane` | `Overlay`, `Lane` | `ViewCx` and `Marks` | 5.12 |
| Tool | `tool.pointer` | `Tool` | `ToolCx` | Ruler (i) |
| Job | `job` | `Job` | `JobCx` | Track (h) |
| Hook | `hook.event`, `hook.timer`, `hook.check` | `EventHook<Ev>`, `TimerHook`, `CheckHook` | `HookCx` | Loop section 5.15 |
| Element | `element.object`, `element.field`, `element.widget` | `Element` or `Widget` | `ElementCx` | Callout 5.16 |
| Element | `element.chart` | `Chart` | `ElementCx` | 5.16 |
| Asset | the nineteen `asset.*` kinds | none: a file | none | Ripple (b), Bells bank (l) |

`device.script` is reserved and has no trait. Twelve context types cover everything: `PlanCx`, `RunCx`,
`PrepareCx`, `Block`, `ElementCx`, and the six session contexts `CommandCx`, `ProviderCx`, `ViewCx`, `ToolCx`,
`JobCx`, `HookCx`, which share one surface, `SessionCx` (section 5.10). Examples inside section 5 are fragments: they
leave out the parameter struct and the `impl Entry` block where those add nothing.

Use the [shape table](limits.md#3-one-call-by-shape) for all five call limits. A plan, kernel
or element render uses the applicable Processor row. Per-keystroke Providers use the smaller
interactive row. Use the [engine rules](engine.md#102-the-budget-of-a-call) for admission,
the Larger offline option and host-call accounting. Section 8.1 distinguishes exhausted
time, output, calls and memory. Live audio follows its own stop rule (§5.9).

### 5.1 `raster.effect`

An effect turns one image into another: a blur, a key, a grain, a stylise filter, a retime. It corresponds to the
classic effect plugin class of compositing and editing hosts.

#### 5.1.1 The trait

```rust
pub trait Raster: Entry + Sync {
    type Inputs: RasterInputs;

    fn plan(&self, cx: &PlanCx<'_, Self>, inputs: &Self::Inputs, g: &Graph<'_>) -> Result<()>;
    fn kernels(_k: &mut Kernels<Self>) {}
}

pub struct Source { pub source: Input }
pub enum TransitionDirection { Forward, Reverse }
pub struct FromTo { pub from: Input, pub to: Input, pub progress: f32, pub direction: TransitionDirection }
pub struct SrcDst { pub src: Input, pub dst: Input }

pub type TileKernel<E> = fn(cx: &RunCx<'_, E>, src: &[Tile<'_>], out: &mut TileMut<'_>) -> Result<()>;
```

`plan` receives the parameters, time and host-known input metadata and emits a graph for that request, with optional custom kernels. It never touches pixels. This graph is lowered execution data. Host-native editors and code-free graph assets retain their own editable definitions.

| `PlanCx<'_, E>` | Returns |
|---|---|
| `params()` | `&E::Params` at `time()` |
| `time()`, `frame_duration()`, `frame()` | `Time`, on the tick clock (D53); the frame index as `i64` |
| `request()` | `PixelRect`: the region the host wants, in the output grid |
| `grid()` | `Grid`: scale, pixel aspect, origin |
| `scale()`, `px(v)`, `to_pixels(point)` | Render scale; a document length or point in render-grid pixels |
| `quality()` | `Quality::Draft` or `Quality::Final` |
| `seed()` | `u64`: the placement's seed, stable across machines |
| `layout()` | `Layout`: the colour layout the host delivers, one of the entry's `layouts` (section 5.1.7) |
| `input(name)` | `Option<Input>`: a declared input (section 5.1.7); `None` when the host has nothing there |
| `data::<T>()`, `data_state()` | `Option<&T>` and `DataState`: placement data and whether it is fresh (section 5.14) |
| `file(&file_ref)` | `Option<FileInput>`: the content of a `FileRef` parameter as a plan input |
| `entitlement()` | `Entitlement` (section 8.7) |
| `require::<X>()`, `optional::<X>()`, `offer()` | Section 3.6 |

| `Input` (copyable) | Returns |
|---|---|
| `bounds()` | `PixelRect` of defined pixels; may be empty |
| `grid()`, `format()`, `layout()` | The input's pixel grid, plane format and colour layout |
| `time_range()`, `rate()` | `Option<Span>`, `Option<Rate>`; `None` for a still |
| `source_time()` | `Option<Time>` on the Processor tick clock. The mapped source timestamp already in the request, absent for an untimed input. Use it for source-keyed data (D61). |
| `fields()` | `Option<FieldOrder>`: an interlaced source arrives as woven rows, both fields in one frame (D98) |

#### 5.1.2 The graph path

`Graph` is the builder. Every node method takes `&self` and returns an `Image`, a copyable handle, so calls nest.
Nothing runs while the graph is built. The host chooses CPU or GPU, derives halos and tiles, and qualifies fusion or offers a qualified custom kernel under the same contract.

| `Graph<'_>` | Does |
|---|---|
| `read(input)` | The input at the current time |
| `constant(colour)`, `empty()` | A flat image; nothing |
| about eighty host kernels: `blur`, `blend`, `warp`, … | Section 6.2 |
| `shader(shader!("name"))` | A fragment shader pass of the package (5.1.3) |
| `kernel("name")` | A CPU kernel of the package (5.1.4) |
| `native("name")` | A native variant (6.5) |
| `blob(name, range)` | `Option<Buffer>`: a byte range of a placement blob as a buffer input (5.14) |
| `id_matte(&matte)` | `Option<Image>`: coverage of the ids picked in an `IdMatte` parameter (5.1.7) |
| `probe_bounds`, `probe_statistics`, `probe_histogram`, `probe_thumbnail`, `defer()` | Probes (5.1.6) |
| `output(image)` | Names the result and checks the graph. Returns `Result<()>` |
| `named_output(name, image)` | A declared extra output (5.1.7) |
| `passthrough()` | Returns `Result<()>`. The output is the input unchanged. The host removes the pixel pass (5.2) |

The host computes standard operation footprints from evaluated arguments. For a custom shader or kernel the author declares a checked semantic sampling bound. The host derives physical halos in both cases. The output keeps the requested pixel grid;
bounds may grow by reach (D12). Global operations such as blur pyramids, glow
and flow are tiled by the host, so a large frame needs no larger instance (D62).

Only an export-only `raster.effect` with `Extent` can finish with a different grid.
For a resized export, take `let extent = cx.require::<Extent>();`, construct
`let grid = extent.grid(width, height)?;` with positive `u32` pixel dimensions, then
return `extent.output(g, g.resample(src, grid, Filter::Bilinear), grid)`.
The grid covers the complete frame from origin zero at the offered pixel aspect.
Use an explicit transform for crop or border placement. This is the same graph
output with a checked grid override. Reject a second finish or an incompatible
image. [Resolve the grid](compute.md#grids-extent-and-demand) before tiling.

A `Buffer` is a host-owned span of plain values. A kernel takes one with `.buffer(b)` and reads it with
`cx.buffer::<T>(i)`; a shader takes one with `.buffer(name, b)` and reads it as a one-dimensional strip.

#### 5.1.3 The shader path

A shader pass is a WGSL function in `shaders/<name>.wgsl`. `shader!("name")` checks at compile time that the file
exists; `craft-ext build` validates it against a profile (D39). The core profile is full-screen fragment passes
only: no compute, no storage buffers, no vertex stage, no depth. Check the target's fragment support independently, including for a
browser or software device. No qualified adapter means no shader route.

```rust
let lit = g
    .shader(shader!("streaks"))
    .input(src, Sampling::Linear)
    .input(mask, Sampling::Point)
    .set("angle", cx.params().angle.radians() as f32)
    .reach(Reach::uniform(cx.px(cx.params().length)))
    .run();
```

| `ShaderNode` | Does |
|---|---|
| `input(image, sampling)` | Binds the next input slot. `Sampling::Point`, `Linear`, `LinearMips` |
| `buffer(name, buffer)` | Binds a `Buffer` as a strip |
| `set(name, value)` | A plan-computed uniform. Parameters are uniforms already (section 6.3) |
| `reach(reach)` | The pass’s semantic sampling bound. The host derives the tile halo and validates the actual reads. `Reach::None` by default; `Reach::Whole` reads the full input |
| `targets(n)` | Several colour targets; `run_all()` then returns `[Image; N]` |
| `run()` | The result |

Compute and draws are extensions:

```rust
impl GpuCompute {
    pub fn compute(&self, g: &Graph<'_>, shader: Shader) -> ComputeNode;
    pub fn sort(&self, g: &Graph<'_>, records: Array, by: SortBy) -> Array;
    pub fn bin(&self, g: &Graph<'_>, records: Array, cells: BinGrid) -> Binned;
    pub fn scan(&self, g: &Graph<'_>, counts: Array) -> Array;
}

impl Draw {
    pub fn draw(&self, g: &Graph<'_>, shader: Shader) -> DrawNode;
}

pub struct Binned { pub records: Array, pub starts: Array }
```

| Call | Wire op | Does | Limit |
|---|---|---|---|
| `compute(g, shader)` | compute pass | A compute pass over items or texels, with storage arrays: `.items(n)`, `.records(name, array)`, `.write_records::<T>(name)` | `device.array` (64 MiB an array, declared up to 1 GiB); `device.step.alloc` (256 MiB a step, declared up to 2 GiB) |
| `sort(g, records, by)` | `Op::Sort` | The records ordered by one `u32` or `f32` field | as above |
| `bin(g, records, cells)` | `Op::Bin` | The records grouped by grid cell, with the first index of each cell: neighbour search | as above |
| `scan(g, counts)` | `Op::Scan` | The exclusive prefix sum of a count array: compaction and emission | as above |
| `draw(g, shader)` | draw step | A draw of host-owned vertex, index and instance buffers with depth, `.mesh(asset)`, `.instances(array)` | `device.instances` (1,048,576); `device.triangles` (4,194,304) |

A small GPU result may feed a later planning request (`device.readback`, 64 KiB). Admission can
return `TooLarge` with a [host limit report](limits.md#1-rules) or `Unsupported` where
`optional::<GpuCompute>()` is `None`. A mesh is an
`AssetRef<kind::MeshAsset>` (`asset.mesh`, 3D geometry, single or a timed sequence). Ray queries are reserved as
`rays@1`.

A shader pass requires a qualified device. A software device must qualify independently.
Withhold the route if neither device can run it. The result agrees within tolerance T, not bit for bit (section 6.7).

#### 5.1.4 The kernel path

A kernel is a Rust function over tiles compiled to Wasm. Use it when the host graph or shader cannot meet the required operation, qualified work budget or finite-output bit equality.

`kernels` registers each kernel by name (`k.tile("grain", grain_tile)`), and the plan places it with
`g.kernel("grain")`. Example (c) shows both.

| `KernelNode` | Does |
|---|---|
| `input(image, reach)` | Adds an input and its access bound. The host derives the valid read region for `src[i]` from that bound and the requested output. |
| `buffer(buffer)` | Adds a `Buffer`; the kernel reads it with `cx.buffer::<T>(i)` |
| `args(&value)` | A plan-computed value the kernel reads with `cx.args::<T>()`. `T: Plain`: a number, or an array or tuple of numbers |
| `mode(mode)` | `KernelMode::Any` (default: tiles in any order), `Bands`, `Frame`, `Items` |
| `run()` | The result |

| `RunCx<'_, E>` | Returns |
|---|---|
| `params()`, `args::<T>()`, `buffer::<T>(i)` | Parameters at the call's time; a borrow `&T` of the plan's `args` value; a bound buffer as `&[T]` |
| `time()`, `scale()`, `px(v)`, `quality()`, `seed()`, `layout()` | As in `PlanCx` |
| `rng(stream)` | A counter-based `Rng` seeded from the placement seed and the stream number |
| `scratch::<T>(count)` | A zeroed scratch slice from the instance arena, freed after the call |
| `data::<T>()`, `data_state()` | Placement data and its state (section 5.14) |
| `cancelled()` | `true` when the host no longer wants the result |

| `Tile<'_>`, `TileMut<'_>` | Returns |
|---|---|
| `rect()` | `PixelRect`: the half-open integer rectangle covered. `out.rect()` is the tile to fill |
| `row(y)`, `row_mut(y)` | One row as `&[[f32; 4]]`: premultiplied linear RGBA, for `Layout::Rgba32f` |
| `get(x, y)` | One pixel; transparent black outside the input's bounds |
| `plane::<T>()` | Any other plane or layout: `&[T]` with `T` one of `f32`, `u32`, `[f32; 2]`, `[f32; 4]` (Vector3 with zero padding), `[f32; 5]`, `u16` |
| `inks()` | `&[InkName]`: the ink of each channel in an ink layout |

A kernel must give the same pixels whatever the tiling. It may use absolute pixel coordinates and the seed. It may
not use statics, tile indices or the order of calls.

#### 5.1.5 Extensions: other times, other layers, sound, nesting, models, files

```rust
impl Temporal {
    pub fn at(&self, g: &Graph<'_>, input: Input, time: Time) -> Image;
    pub fn frame(&self, g: &Graph<'_>, input: Input, offset: i32) -> Image;
    pub fn around(&self, input: Input, time: Time) -> Result<Around>;
    pub fn anchor(&self, g: &Graph<'_>, input: Input, time: Time) -> Image;
    pub fn atlas(&self, g: &Graph<'_>, input: Input, times: &[Time]) -> Atlas;
    pub fn clamp(&self, time: Time) -> Time;
    pub fn shutter(&self) -> Option<Shutter>;
}

pub struct Around { pub before: Time, pub after: Time, pub weight: f32 }
pub struct Atlas { pub image: Image, pub cells: Vec<PixelRect> }
pub enum TimeMap { Speed(ParamId<f64>), Remap(ParamId<Curve>), Stored }

impl Feedback {
    pub fn history(&self, g: &Graph<'_>, back: u8, initial: Initial) -> Image;
    pub fn keep(&self, g: &Graph<'_>, image: Image);
    pub fn history_array<T: Plain>(&self, g: &Graph<'_>, name: &'static str, len: u32, step: Step, initial: Initial)
        -> History<T>;
    pub fn advance<T: Plain>(&self, g: &Graph<'_>, history: History<T>, next: Array);
}

impl Layers {
    pub fn layer(&self, g: &Graph<'_>, layer: &NodeRef<kind::Layer>, stage: LayerStage) -> Option<Image>;
}

impl AuxChannels {
    pub fn plane(&self, g: &Graph<'_>, plane: Plane) -> Option<Image>;
}

impl Sound {
    pub fn sound(&self, g: &Graph<'_>, source: Input, window: Span) -> Option<Buffer>;
}

impl Nest {
    pub fn entry(&self, g: &Graph<'_>, node: ChildId, ports: &[(&str, Image)]) -> Result<Image>;
}

#[derive(Data, Clone)]
pub enum Nested { Own(String), Host { id: String, revision: Digest } }
#[derive(Data, Clone, Default)]
pub struct Compound { pub nodes: Vec<Child>, pub published: Published }
#[derive(Data, Clone)]
pub struct Child { pub node: ChildId, pub target: Nested, pub enabled: bool, pub fixed: Vec<Setting> }
#[derive(Data, Clone)]
pub struct Setting { pub param: String, pub value: SavedValue }
#[derive(Data, Clone, Default)]
pub struct Published { pub items: Vec<PublishedParam> }
#[derive(Data, Clone)]
pub struct PublishedParam {
    pub id: PublishedId, pub name: String, pub initial: SavedValue, pub targets: Vec<ChildField>,
}
#[derive(Data, Clone)]
pub struct ChildField { pub node: ChildId, pub param: String }

impl Inference {
    pub fn model(&self, id: &str) -> Result<Model>;
    pub fn infer(&self, g: &Graph<'_>, model: &Model, inputs: &[Image]) -> InferNode;
}

impl InferNode {
    pub fn tile(self, max_size: u32) -> Self;
    pub fn output(self, name: &str) -> Result<Image>;
    pub fn run(self) -> Result<Image>;
}
```

| Call | Does | Limit | Error or empty result |
|---|---|---|---|
| `temporal.at`, `frame` | A sample of the input at another time | `temporal.samples` (32 a request) inside `temporal.window` (±10 s) | `TooLarge` past the count; a time outside the window is clamped, as `clamp` reports |
| `temporal.around` | Checked presentation brackets for the supplied source time. At an exact hit both times coincide and weight is zero. For a declared retime pass `input.source_time()` unscaled. | Resolved samples count under local or anchor limits | `OutOfRange` for missing support, `InvalidArgument` for an ambiguous timestamp. Pending inputs defer the plan |
| `temporal.anchor` | A frame anywhere in the clip, beside the samples: a reference frame, a clean plate | `temporal.anchors` (4 a step) | `TooLarge` |
| `temporal.atlas` | The input at many times in one image, one cell per time (`Op::LayerAtlas`) | `temporal.atlas` (32 times) | `TooLarge` |
| `.time_map(map)` on the builder | Declares which source times an output time needs, so the host can fetch and cache them: a speed parameter, a remap curve, or a map stored in placement data | none | a plan that reads outside its declared map fails with `InvalidArgument` |
| `feedback.history`, `keep` | The output of an earlier local frame, `back` frames ago, and the image to keep for the next | `feedback.history` (8) | `initial` is used before the first frame |
| `feedback.history_array`, `advance` | A named array of records carried frame to frame at a fixed `Step`, for simulation state. `history.previous()` is the last state; `advance` names the next | `device.array` (64 MiB) | `TooLarge` |
| `layers.layer` | Another layer at `LayerStage::Source`, `Masked` or `Composited`. Derives `media.read`, because the pixels are not the entry's own input | none | `None` when the reference is unresolved |
| `aux.plane` | A non-colour plane of the input | none | `None` when the input has no such plane |
| `sound.sound` | The audio of a bound input over a time window, as `f32` samples with rate and channel count in the buffer header (`sound@1`) | `span.bytes` (64 MiB) | `None` when the input has no sound |
| `nest.entry(g, node, ports)` | One `Op::Entry` with named images and one main image result. Resolve the node's fixed fields and sampled published controls from the placement (D129) | Expanded plan under [compute §3](compute.md#nested-effects) | `MissingOperation` for unavailable targets. Invalid port or conflicting value fails the plan |
| `inference.infer` | A model run as a node (`Op::Infer`). `.tile(max_size)` caps the full padded tile. The host derives overlap from checked model dependencies. `.output(name)` maps the declared image result back to the grid and `.run()` selects the first image result | `nn.nodes` (16,384), `nn.tensor` (1 GiB), `nn.time` (the calling shape's `call.elapsed`) | `Unavailable` if a required pack disappears. The host ends a timed-out evaluation even with a pending preview |

For the preceding image use `feedback.history(g, 1, initial)`. Declare the stream with
`.feedback(origin, step, depth, interval)` on the entry. Use `Origin::PlacementStart` and
`Step::Frame` for one step per local frame. The interval is a positive count of steps between
checkpoint candidates. Depth covers the largest positive lag. Require the same initial value on
all reads and one `keep` per step. An array declares its own name, layout, step and seed.
The host replays to a seek. `replay.interactive` (32) and `replay.offline` (4,096) bound recent
retention. Older checkpoints use a host-only part of `store.index`. See [history](compute.md#7-cpu-kernels-and-simulation)
for invalidation and resource rules.

**Compound effects (D129).** Register `.data::<T>()` with one top-level `Compound` field in
`T` and declare all possible targets with `.children(&targets)`. Retain wiring, layout and
parent operations alongside that field in the same typed value. Use `Nested::Own` with a local
effect id or `Nested::Host` with the exact id and revision from the target offer. These are data.
Only the host resolves them. `SavedValue::from_param(value)?` encodes a portable parameter literal
against its declared type. No handles, file selectors or resource grants. An absent initial recipe
must have an explicit plan, such as a pass-through until the first edit.

For a bound editor, allocate with `placement.new_child_id()?` and `placement.new_published_id()?`
under `common::OwnData`. These return distinct typed, placement-local data keys `ChildId` and
`PublishedId`. Carry them in every edge and layout reference so the host can remap a preset.
They give no authority. Read `placement.data::<T>()?` and stage the complete replacement with
`placement.set_data(&value)?` under `common::OwnData`. This is the page form of
`tx.set_placement_data`. Count the inline bytes against the draft. The View reply also fits `call.output` (2 MiB). The host checks every node,
field, target and published mapping before showing controls or evaluating the draft. An incomplete
connection stays in the editor. Use `placement.pending_error(Some(text))` to inhibit OK, and
`pending_error(None)` after correcting the recipe. This page flag can only add a reason to refuse.
Require a validated plan for the exact pending revision before commit. Check every later plan too. Use
`ui.node_graph(&mut graph)` on `ui::Graph` for editing. Only the Processor builds a compute
`Graph`. Read the recipe with `cx.data::<T>()`. Walk dependencies in order, call `nest.entry`
once per active child and reuse its returned image on every outgoing edge. Bypass disabled
single-source children explicitly. Never emit their entry nodes.

A published parameter has one stable id and one or more compatible destinations. A new lane gets
`initial`. On later edits keep its own value, keys and expression. Fixed fields stay private.
The host projects active lanes into the inspector and the motion schema without changing the
parent's static Rust parameter layout. [Persistence](persistence.md#3-parameters-and-state-evolution)
owns retirement and preset identity. See the [worked graph](needs/checks/motion-contract.md#building-one-effect).

Use `cx.require::<Inference>().model("denoise")?` against this entry's declared model assets (§5.17).
The same local ID lookup resolves embedded and packed graphs. The token holds no readable bytes.
Bind `&[Image]` in schema order, with explicit conversion, channel, alpha and grid mappings for every
image. Reject missing ports or non-image inputs. The tile size covers the host-derived halo on each side. If the model has no provably bounded local footprint, use a qualified whole-input route or refuse tiling. Reject grid changes at fixed-size sinks. Use §6.6 for mixed inputs and retained outputs.

A `FileRef` parameter becomes pixels through the plan: `cx.file(&p.texture)` returns a `FileInput`, and
`g.decode_image(file)` is a host service node. The file is read by the host, once, through the broker.

#### 5.1.6 Probes

A plan sometimes needs a fact about content: the bounds of the alpha, the histogram. It asks, and the host calls
`plan` again with the answer (D8). A probe returns `None` in the round where it is asked.

```rust
fn plan(&self, cx: &PlanCx<'_, Self>, inputs: &Source, g: &Graph<'_>) -> Result<()> {
    let src = g.read(inputs.source);
    let Some(stats) = g.probe_statistics(src) else { return g.defer() };
    let gain = cx.params().target / stats.mean_luma.max(1.0e-4);
    g.output(g.exposure(src, gain.log2()))
}
```

| Probe | Answer |
|---|---|
| `probe_bounds(image)` | `PixelRect` of non-transparent pixels |
| `probe_statistics(image)` | `Statistics`: min, max, mean, mean luma per channel |
| `probe_histogram(image, bins)` | `Histogram` |
| `probe_thumbnail(image, max_side)` | `Thumbnail`, small, readable in `plan` |

The probed image is an input or a small graph of host kernels over inputs. A plan gets `probe.rounds` (2) rounds;
the count and size of the answers in a round are bounded by compute.md section 3. Answers are cached like any
result. A plan that would need a third round over-requests instead; asking again fails the placement.

#### 5.1.7 Declared inputs, layouts and extra outputs

A plan may name typed outputs beside the main one: coverage, ids, depth, motion (D11). Each is declared on the
builder so the manifest lists it and another placement can take it as an input.

```rust
Plugin::new().effect("key", Key).output("matte", Plane::Coverage)
```

```rust
let matte = g.screen_key(src, colour, tolerance);
g.named_output("matte", matte);
g.output(g.despill(g.mask(src, matte), colour))
```

`.main(Plane::Coverage)` declares an effect whose only result is coverage: a mask generator.

An entry may also declare inputs beside the ones its kind gives (D80), and the colour layouts it accepts (D93):

```rust
pub enum Coverage { Selection, Mask }

pub mod input {
    pub enum Source { PreEffect, MeshMap(super::MapRole) }

    impl Source {
        pub fn at_scale(self, samples_per_unit: f64) -> ScaledSource;
    }
}

pub enum Layout { Rgba32f, Cmyka32f, Lab32f, Gray32f, Coverage32f, Spot(u8), Mosaic16 }

pub enum RawPoint { SensorCodes, CameraLinear, BalancedCameraLinear }
pub struct SensorInfo {
    pub extent: Size2, pub active: Rect, pub crop: Rect, pub orientation: Orientation,
    pub pattern: CfaPattern, pub phase: Point2i, pub black: SiteLevels, pub white: SiteLevels,
    pub balance: [f32; 3], pub matrices: RawMatrices, pub illuminants: Illuminants,
    pub process: ProcessId, pub corrections: Digest,
}

impl Raw {
    pub fn point(&self) -> RawPoint;
    pub fn info(&self) -> &SensorInfo;
    pub fn input(&self, g: &Graph<'_>) -> Image;
}
```

```rust
Plugin::new()
    .effect("heal", Heal)
    .optional_input("selection", Coverage::Selection)
    .input("clean", input::Source::PreEffect)
```

| Declared | In `plan` | Meaning |
|---|---|---|
| `Coverage::Selection` | `cx.input("selection")` | The active selection as a coverage image. Its epoch is part of the cache key. `None` when nothing is selected |
| `Coverage::Mask` | `cx.input(name)` | The mask attached to the placement, including a saved alpha binding under scoped `media.read` |
| `input::Source::PreEffect` | `cx.input(name)` | The layer's source before any effect on it |
| An `IdMatte` parameter | `g.id_matte(&p.matte)` | Coverage of the objects the user picked, from the layer's id planes |
| `Req<Raw>` or `Opt<Raw>` | `raw.point()`, `raw.info()`, `raw.input(g)` | Register `.raw_points(&[RawPoint::SensorCodes])` or explicit camera points. Keep the point's grid and layout at `g.output`. See [RAW stages](compute.md#raw-stages) |
| `needs.layouts` in `Craft.toml` (section 3.4) | `cx.layout()` | The host delivers the first listed layout it can: `rgba32f` (the default when nothing is declared), `cmyka32f`, `lab32f`, `gray32f` or `Spot(n)` spot planes with ink names |

Each host advertises the input points and layouts it serves in its offer (`cx.offer().input(point)`,
`cx.offer().layouts()`). An entry with `.input(..)` binds only where the point is served; `.optional_input(..)`
binds everywhere. When no declared layout fits the document, the host converts, or refuses the placement with the
reason and an offer to convert; it never passes pixels in a layout the entry did not list. The enum for the
pre-effect point lives in the module `input`, because `Source` in the prelude is the effect's input struct. A
selected item never gives original file bytes: a raw decoder is an `io.codec`.

#### 5.1.8 On-canvas controls: `interact@1`

A parameter with `handle = …` gets a canvas handle the host draws and drags with no plugin call. A Processor that
needs more (guides, handles that depend on several parameters, a handle with its own drag rule) has one
session-side part, the `interact@1` extension (D42). It is the only code of a Processor that runs in the session.

```rust
pub trait Handles: Entry {
    fn handles(&self, cx: &ToolCx<'_, Self>, params: &Self::Params, marks: &mut Marks<'_>);
    fn drag(
        &self,
        _cx: &mut ToolCx<'_, Self>,
        _handle: HandleId,
        _g: &Gesture<'_>,
        _tx: &mut GestureTx<'_, Self>,
    ) -> Result<()> {
        Ok(())
    }
}
```

```rust
impl Handles for Glow {
    fn handles(&self, _cx: &ToolCx<'_, Self>, _params: &GlowParams, marks: &mut Marks<'_>) {
        marks.space(Space::BoundLayer);
        let centre = Pt::param(GlowParams::CENTRE);
        marks.circle(centre, Len::param(GlowParams::RADIUS));
        marks.handle(centre).bind(Bind::param(GlowParams::CENTRE));
    }
}
```

Registered with `.effect("glow", Glow).interact()`, which compiles when the entry implements `Handles` and its
`Ext` holds `Req<Interact>` or `Opt<Interact>`. The host calls `handles` when the placement is selected and after
each commit. Geometry that refers to parameters symbolically (`Pt::param`, `Len::param`) is redrawn by the host
during a drag with no call. A handle bound to a parameter is dragged by the host. A free handle
(`marks.handle(pt).free(id)`) sends its drag to `drag`, which may set parameters of its own placement with
`tx.set_param(id, value)` under `common::OwnData`. If optional `interact@1` is absent, only the host's parameter handles remain. A required
`interact@1` that is absent prevents binding. `Marks` is described in [ui.md](ui.md). Budget: the View and Tool row of [limits §3](limits.md#3-one-call-by-shape).

#### 5.1.9 Errors and rules

| Error from `plan` or a kernel | Effect |
|---|---|
| `Error::invalid(text)` | Mark invalid input. Show a matching rendition or the marked source in preview |
| `Error::unsupported(text)` | Same preview policy, marked unavailable |
| A panic | Trapped by the engine. The placement shows its fallback and the failure is counted |

For [final output](persistence.md#4-fallbacks-by-kind) require a matching rendition or block.
Use `TooLarge` for a graph over its ceiling, `OutOfMemory` for failed reservation and
`BadOutput` for detected invalid output. An error body never supplies usable pixels.

Rules. `plan` and kernels make no host calls, read no clock and keep no state. They run on render threads in pooled
instances, so two calls may run at once in different instances. The result depends only on parameters, time, seed,
inputs, declared inputs, placement data, layout, entitlement and quality. Draft and Final may differ only in
sampling quality, never in layout.

### 5.2 `raster.generator`, `raster.transition`, `raster.blend`

The same trait, with a different `Inputs` type. A generator has none. A transition has `from`, `to`, `progress`
and `direction`. A blend mode has `src` and `dst`. The symmetric zoom below uses the same treatment in either direction.

```rust
impl Raster for Zoom {
    type Inputs = FromTo;

    fn plan(&self, cx: &PlanCx<'_, Self>, inputs: &FromTo, g: &Graph<'_>) -> Result<()> {
        let p = cx.params();
        let centre = cx.to_pixels(p.centre);
        let t = inputs.progress;
        let out_going = g.zoom_blur(g.read(inputs.from), centre, p.strength * t);
        let in_coming = g.zoom_blur(g.read(inputs.to), centre, p.strength * (1.0 - t));
        g.output(g.mix(out_going, in_coming, t))
    }
}
```

Registered as `.generator("clouds", Clouds)` and `.transition("zoom", Zoom)`. A generator fills `cx.request()`;
its bounds are the slot's frame. A blend mode must be a pure function of the two pixels at one position, so its
graph may hold only point nodes and one point shader or point kernel.

Transition rules (D98). `progress` is (t − start) ÷ duration: 0 on the first frame and never 1 inside the span, so
it lies in `0.0..1.0`. Determine span membership before rounding. Cap an interior value at the
largest binary32 below one (D131). The end point is the frame after the span, where the host shows `to` alone. A side that is
missing at a declared empty slot edge is valid only for an entry registered with `.empty_sides()`.
That side arrives with empty bounds. The host never freezes a frame to fill a side. Ports stay in timeline
order. `TransitionDirection::Reverse` tells the author to reverse the treatment once. For an asymmetric
kernel run it on swapped inputs and complemented progress as in [compute §2](compute.md#time-and-stages).
A required missing side or a failed read is an error even for an entry accepting empty edges.

A controls entry is a `raster.effect` whose `plan` returns `g.passthrough()` (D71). It holds parameters that rigs,
expressions and other placements read. Eliminate the pixel pass. Count planning, parameter sampling
and dependent evaluations under [D165](decisions.md).

### 5.3 `color.transform`

A colour transform maps one colour to another with no neighbours: a look, a film emulation, a creative LUT with
controls. Because it has no reach, the host can apply it to pixels, to swatches and to gradients alike (D22), fuse
it with neighbouring transforms and run it at any resolution.

```rust
pub trait ColorTransform: Entry + Sync {
    fn plan(&self, cx: &PlanCx<'_, Self>, g: &PointGraph<'_>) -> Result<()>;
    fn kernels(_k: &mut Kernels<Self>) {}
}

pub type PointKernel<E> = fn(cx: &RunCx<'_, E>, values: &mut [[f32; 4]]) -> Result<()>;
```

`PointGraph` holds only point operations: `input`, `exposure`, `matrix`, `curves`, `lift_gamma_gain`, `saturation`,
`hsl_range`, `colour_space`, `transfer`, `tone_map`, `lut1d`, `lut3d`, `mix`, `kernel("name")`, `output`.

```rust
#[derive(Params)]
struct FilmParams {
    #[param(range = -4.0..=4.0, default = 0.0, unit = Unit::Stops)]
    exposure: f32,
    wheels: ColourWheels,
    stock: AssetRef<kind::Lut>,
    #[param(default = Percent::FULL)]
    strength: Percent,
}

struct FilmLook;

impl Entry for FilmLook {
    type Params = FilmParams;
    type Access = ();
    type Ext = ();
}

impl ColorTransform for FilmLook {
    fn plan(&self, cx: &PlanCx<'_, Self>, g: &PointGraph<'_>) -> Result<()> {
        let p = cx.params();
        let graded = g.lift_gamma_gain(g.exposure(g.input(), p.exposure), &p.wheels);
        let log = g.colour_space(graded, ColourSpace::Working, ColourSpace::FilmLog);
        let print = g.colour_space(g.lut3d(log, &p.stock), ColourSpace::FilmLog, ColourSpace::Working);
        g.output(g.mix(graded, print, p.strength.fraction()))
    }
}
```

Errors and rules are those of 5.1.9. A point kernel receives values in the working space and must not depend on
their position or order. The four components are working RGBA. Require explicit,
permitted conversion for other layouts or refuse this kernel. Never reinterpret print channels.
`.lut_safe()` permits the host to test a fixed RGB transform over the offered domain with
alpha preserved. Pin parameters, spaces and sampling. Refuse a bake with undeclared clipping,
alpha dependence or a failed error test. The declaration alone cannot certify equivalence.

### 5.4 `vector.effect`, `vector.generator`, `mesh.effect`, `cad.feature`

Vector and mesh entries implement `run` over whole borrowed buffers. Only `Feature` builds a `ModelPlan`.

```rust
pub trait Vector: Entry + Sync {
    fn run(&self, cx: &RunCx<'_, Self>, input: &Paths<'_>, out: &mut PathsMut<'_>) -> Result<()>;
}

pub trait MeshEffect: Entry + Sync {
    const TOPOLOGY_CHANGES: bool;
    fn run(&self, cx: &RunCx<'_, Self>, input: &Mesh<'_>, out: &mut MeshMut<'_>) -> Result<()>;
}

pub trait Feature: Entry + Sync {
    fn plan(&self, cx: &PlanCx<'_, Self>, picks: &Picks<'_>, model: &ModelPlan<'_>) -> Result<()>;
}
```

`Paths` is the path buffer of D22: contours of `f64` cubic anchors with in and out handles, a closed flag per
contour, a fill rule, document space. A generator receives an empty input. An effect may also return painted
pieces through `out.painted(paint)`; a paint carries ink names where the document has them (D93).

| `Paths<'_>`, `Contour<'_>` | Returns |
|---|---|
| `contours()` | The contours, in document order |
| `fill_rule()`, `bounds()` | `FillRule`, `Rect` |
| `contour.anchors()` | `&[Anchor]`: `at`, `handle_in`, `handle_out`, `kind` |
| `contour.closed()`, `contour.length()` | `bool`, `f64` |
| `contour.resample(spacing)` | Points at even arc length |
| `contour.flatten(tolerance)` | A polyline |

| `PathsMut<'_>`, `ContourMut<'_>` | Does |
|---|---|
| `contour(closed)` | Starts a contour |
| `corner(at)`, `smooth(at, handle_in, handle_out)`, `push(anchor)` | Adds an anchor |
| `copy(&contour)` | Copies a contour unchanged |
| `painted(paint)` | Starts a painted piece and returns its output-local `PieceId`. Finish its contours before starting another piece or placing copies. |
| `instance(piece, transform)?` | Append a placement with a finite, invertible 2D affine transform. The first placement seals the source. Subsequent writes to it fail. |

**Sampled appearance (D111, D124).** For example, register
`.vector_effect("dots", Dots).input("tone", input::Source::PreEffect.at_scale(0.5))`.
Use the same §5.1.7 declaration with a finite positive scale in samples per document unit.
For a vector effect the scale is required. A generator cannot declare this point. In `run`,
`cx.input("tone")?` looks up an already lent `Option<Tile<'_>>` with layout, origin, extent and the
sample-centre map to document coordinates. No graph or host call runs here. Only an optional,
unbound input gives `None`. A declared required point missing from the offer prevents binding.
A changed or unavailable source invalidates the evaluation. See [the source boundary](document-api.md#74-vector).

Emit a four-segment dot with `let dot = out.painted(ink);`, write its closed contour, then call
`out.instance(dot, transform)?` in paint order. An instanced piece draws **only** at its listed transforms.
Include identity explicitly for a copy at the source. Ordinary pieces draw once in path order before
the transform list. For interleaving use explicit identity transforms.
Copies share paint. For different sampled colours use distinct painted pieces and pay for each source.
The SDK writes the [paint table](engine.md) from `painted` in output path order. Its indices have no
document identity. Overflow of that table fails the result even when the transforms fit.
Every copy occupies a record under [the instance limit](limits.md) and consumes render work.

```rust
impl Vector for Roughen {
    fn run(&self, cx: &RunCx<'_, Self>, input: &Paths<'_>, out: &mut PathsMut<'_>) -> Result<()> {
        let p = cx.params();
        let mut rng = cx.rng(0);
        for contour in input.contours() {
            let mut rough = out.contour(contour.closed());
            for point in contour.resample(p.detail.max(0.5)) {
                let jitter = Vec2::new(rng.signed(), rng.signed()) * p.size;
                rough.corner(point + jitter);
            }
        }
        Ok(())
    }
}
```

A `Mesh` lends indexed positions, normals, UV sets and attribute planes. `MeshMut` takes the same.
Declare `MeshEffect::TOPOLOGY_CHANGES` even for identity. When false preserve connectivity, order,
IDs and attribute domains. When true use `out.remap(domain, pairs)?` for explicit old-to-new
vertex, corner and face correspondences. The host checks both ranges and cardinality. A remap
alone cannot renew a pick or reproject a stroke ([scene rules](document-api.md#79-scene)). A `cad.feature`
does not build geometry. It plans exact host modelling operations (`model.extrude`, `model.fillet`,
`model.boolean`) over `picks`, the named topology the user chose (D16). The host's kernel executes the plan, so
the result stays exact and editable. This is the one `cad.feature` trait (D74).

Exact geometry crosses the boundary in one buffer, `curves64` (D74): lines, arcs, conics and rational splines in
`f64`. Cubic `Paths` are for drawing; `Curves` are for CAM, translators and cutters.

```rust
pub enum Curve64 {
    Line { from: Point3, to: Point3 },
    Arc { centre: Point3, normal: Vec3, reference: Vec3, radius: f64, start: f64, sweep: f64 },
    Conic { from: Point3, control: Point3, to: Point3, weight: f64 },
    Spline { degree: u8, knots: Vec<f64>, points: Vec<Point3>, weights: Vec<f64> },
}

impl Curves<'_> {
    pub fn loops(&self) -> impl Iterator<Item = Loop<'_>>;
    pub fn tolerance(&self) -> f64;
}

impl Loop<'_> {
    pub fn segments(&self) -> impl Iterator<Item = Curve64>;
    pub fn closed(&self) -> bool;
}
```

Use `doc.cad()?.geometry(entity, Detail::Curves)?` for `Curves` and `Detail::Faces` for trimmed
faces. Use `doc.cad()?.tessellate(face, tolerance)?` for a derived mesh. Keep the same curve layout
inside `cad::Toolpath`. The SDK lifts a planar segment into its declared frame, using the positive
first axis for zero angle. For a face trim the frame is UV with zero third coordinate. A spatial
arc needs both a unit normal and perpendicular unit reference. Start and signed sweep use radians.
Carry the source interval and orientation on the use of the curve ([CAD](document-api.md#711-cad)).

Declare input key and topology kind on the descriptor. `picks.get(key)?` returns the resolved fact.
Use `model.profile(key, plane, curves)?` for a closed sketch and
`model.pattern(key, source, transforms)?` for a bounded set of placements. An offered operation such as
`model.extrude("blank", profile, extent)?` takes a resolved profile or a prior result, a typed
extent and a unique output key. The plan borrows provisional results only within this call.
Declare operation requirements on the feature descriptor. Validate the ordered plan against
`plan.graph` and `plan.steps` before kernel work. The command equivalent `tx.cad()?.extrude`
stages a native edit. Both lower to the same host operation.

Errors: `Error::invalid` for parameters or picks that cannot produce a result; the host raises `TooLarge` beyond
`vector.segments` (1,000,000 segments of output; an author declares up to 16,000,000) or the slot's vertex limit.
Apply §5.1.9. Preserve analytic curves and use checked f64 calculations at model tolerance. Keep output order deterministic.

### 5.5 `material.node`

A node uses the raster graph planner with named sockets. Implement only `MaterialNode`.

```rust
pub trait MaterialNode: Entry + Sync {
    type Ports: Ports;

    fn plan(&self, cx: &PlanCx<'_, Self>, ports: &Self::Ports, g: &Graph<'_>) -> Result<()>;
    fn kernels(_k: &mut Kernels<Self>) {}
}

pub enum Socket { Colour, Grey, Vector2, Vector3, Value, Label, Spline, Mesh }

#[derive(Ports)]
struct SplatterPorts {
    #[port(input, socket = Socket::Grey)]
    pattern: Input,
    #[port(input, socket = Socket::Grey, optional)]
    mask: Option<Input>,
    #[port(output, socket = Socket::Colour, reads(pattern, mask))]
    colour: Output,
    #[port(output, socket = Socket::Grey, reads(pattern, mask))]
    height: Output,
}

impl MaterialNode for Splatter {
    type Ports = SplatterPorts;

    fn plan(&self, cx: &PlanCx<'_, Self>, ports: &SplatterPorts, g: &Graph<'_>) -> Result<()> {
        let p = cx.params();
        let stamps = g.sprites(g.read(ports.pattern), Sprites {
            count: p.count,
            scale: p.smallest..=p.largest,
            rotation: Angle::ZERO..=Angle::TURN,
            tiling: true,
            seed: cx.seed(),
        });
        let stamped = match ports.mask {
            Some(mask) => g.multiply(stamps, g.read(mask)),
            None => stamps,
        };
        g.output_to(ports.colour, g.lut1d(stamped, Lut1d::from_gradient(&p.colours)))?;
        g.output_to(ports.height, stamped)
    }
}
```

The socket list is that of D22 and kinds.md section 2.3 (D96):

| `Socket` | Carries |
|---|---|
| `Colour`, `Grey` | A raster in the graph's layout and precision |
| `Vector2`, `Vector3` | Signed `rg32f` or `xyz32f` data. Vector3 uses three components plus zero padding, never alpha |
| `Value` | One number |
| `Label` | `r32uint` identities, sampled nearest, never passed through a normalised grey socket |
| `Spline` | The path buffer of D22 |
| `Mesh` | The `mesh` layout |

Each output declares a conservative dependency set. An omitted `reads` includes all inputs.
Include all parameters exposed through `cx.params()`, optional connection state and planning facts
such as seed, port sizes and time. The host checks the transitive edges of each planned output
against its declaration before execution. An undeclared edge fails validation. If opaque code can
observe additional values, include all of them or refuse the narrower plan. Both Splatter outputs
read the mask. Changing it invalidates both. A third output sourced only from the unmasked pattern
can use `reads(pattern)` when mask state cannot influence its plan.

**Baked inputs.** Declare `Req<MeshMaps>` and use §5.1.7, for example
`.input("position", input::Source::MeshMap(MapRole::Position))`. On a material node bind that
name to the matching input port and read it with `g.read(ports.position)`. A raster plan reads
`cx.input("position")`. A mesh run borrows the corresponding tile through `cx.input("position")?`.
Resolve the host-bound set and tile before evaluation. Position and normal use Vector3 with frame
and basis, identity uses Label, and curvature, thickness and occlusion use Grey with declared range
and units. Each map includes a separate validity plane. Expose it as the paired coverage input
`position.coverage` for this example, reserved by the declaration. Track both together. A valid
zero differs from a miss. Refuse an incompatible role, stale bake or missing required plane.
Optional absence uses an optional port and `.optional_input`. See [compute §8](compute.md#geometry-materials-strokes-and-values).

When the slot requires periodic output, test wrap on the requested axes. The `surface` shader (§6.3)
shades the viewport separately. Raster error and determinism rules apply (§5.1.9).

### 5.6 `paint.brush`

A brush has two stages (D17), and both run as compute: pooled, pure, with no host call. The stroke stage turns
pointer samples into pointer samples: a stabiliser, a symmetry, a snap to a guide. The dab stage turns samples into
dabs: position, size, angle, flow, colour, tip. An entry implements either or both; a stage it leaves out is the
host's.

```rust
pub enum BrushStages { Stroke, Dabs, Both }

pub trait Brush: Entry + Sync {
    type Stroke: Data + Default;
    const STAGES: BrushStages;

    fn stroke(
        &self,
        _cx: &RunCx<'_, Self>,
        _state: &mut Self::Stroke,
        batch: &[Sample],
        out: &mut SampleSink<'_>,
    ) -> Result<Step> {
        out.extend(batch)
    }
    fn dabs(
        &self,
        _cx: &RunCx<'_, Self>,
        _state: &mut Self::Stroke,
        _steps: &FixedSteps<'_>,
        _out: &mut DabSink<'_>,
    ) -> Result<Step> {
        Ok(Step::Continue)
    }
}

pub struct Sample {
    pub at: Time,
    pub position: Point2,
    pub pressure: Option<f32>,
    pub tilt: Option<Tilt>,
    pub rotation: Option<f32>,
    pub speed: f32,
}

pub struct Tilt { pub x: f32, pub y: f32 }
pub enum Step { Continue, End, Cancel }
```

`Stroke` is the ordered stroke state. The host creates it with `Default` at press, passes it to every call of that
stroke in sample order, and drops it at release. It is the only state a brush has, and the output must not depend
on how the host batches samples. `Sample::at` is the time since press. `pressure`, `tilt` (two signed angles in
radians) and `rotation` are `None` on a device without them, so a mouse never looks like a pen at zero pressure.
The dab stage advances at the fixed step the entry declared with `.step(..)`, a distance in model units or a time.
Select `BrushStages` at registration through the associated constant. Only omitted stages use the
host implementation. A present stage emitting nothing produces a gap. Never infer stage presence
from the first batch or call count. `FixedSteps` carries residual phase across batches.

With `Req<Pick3d>`, use `cx.require::<Pick3d>().hit(index)?` in compute for the corresponding
batch sample or fixed step. The borrowed table returns `Option<SurfaceHit>` (§5.13). A miss
breaks the stroke. An out-of-range index is invalid. The host reprojects moved and resampled
positions before the dab stage. The tool's session query `surface(at)` is unavailable in compute.

```rust
#[derive(Data, Default)]
#[data(id = "steady", version = 1)]
struct Lag {
    tip: Option<Point2>,
}

impl Brush for Steady {
    type Stroke = Lag;
    const STAGES: BrushStages = BrushStages::Stroke;

    fn stroke(&self, cx: &RunCx<'_, Self>, state: &mut Lag, batch: &[Sample], out: &mut SampleSink<'_>)
        -> Result<Step> {
        let rope = f64::from(cx.params().rope);
        for sample in batch {
            let tip = state.tip.get_or_insert(sample.position);
            let pull = sample.position - *tip;
            let slack = pull.length() - rope;
            if slack > 0.0 {
                *tip = *tip + pull.normalised() * slack;
                out.push(Sample { position: *tip, ..*sample })?;
            }
        }
        Ok(Step::Continue)
    }
}
```

Overflow: state bytes, dabs per batch and active particles are bounded by the slot. A sink returns `TooLarge` at
its bound; the stage then returns `Step::End` (commit the accepted part of the stroke) or `Step::Cancel` (commit
nothing). Accepted samples are never dropped silently. One stroke is one undo step and replays bit-exact from its
recorded samples and seed. A brush reads the canvas only with `canvas-read@1`, and then sees the state before the
current step. A batch must return inside one display frame.

For a time step, advance from recorded elapsed time even while stationary. Emit steps at
positive multiples through release inclusive. Carry the remainder across input batches.
The tool's `PointerEvent::Tick` is a wakeup, never a dab count. Distance steps cannot accrue
at rest. Store the accepted post-stroke stream, final elapsed time, stage pins, target mapping
and seed. Replay from there through the dab stage only. A changed target needs new admission.
A missing engine cannot silently replay as the default brush.

Declare the maximum pickup footprint on a dab entry with `Req<CanvasRead>`.
`cx.require::<CanvasRead>().pickup(step, rect)?` borrows a read-only tile clipped to the
declared footprint on the captured target before that step. The host supplies one feedback
step per invocation, stamps the ordered dabs privately and fences before the next read.
No arbitrary coordinates, other layers or guest tile writes. Iterate `steps.iter()` in order.
For each `(step, sample)` call `out.push(Dab { position, size, angle, flow, colour, tip })?`
for each stamp. Use model units, radians, flow in [0,1], tagged colour and an admitted tip id. Check reach, layout,
target revision, span and per-frame budget before use. Cancel on target loss, stale pickup
or device failure. A tool using `tx.stroke` captures the actual target and epoch at press.
Changing the active mask mid-gesture cannot redirect the stroke.

### 5.7 `motion.modifier`

A modifier offsets units of an animated thing: the characters of a text layer, the copies of a repeater, the
shapes of a group. It corresponds to text animators and procedural motion presets.

```rust
pub trait Modifier: Entry + Sync {
    fn modify(&self, cx: &RunCx<'_, Self>, units: &Units<'_>, out: &mut Deltas<'_>) -> Result<()>;
}
```

`Units` lists the units in order: `index`, `count`, `bounds`, `centre`, base transform,
opacity and colour in the host's declared unit space, and for text `line` and `word`. `Deltas`
takes one `Delta` per unit: offset, rotation, scale, opacity, colour mix. Unset units stay unchanged.

```rust
impl Modifier for Wiggle {
    fn modify(&self, cx: &RunCx<'_, Self>, units: &Units<'_>, out: &mut Deltas<'_>) -> Result<()> {
        let p = cx.params();
        let phase = cx.time().seconds() * f64::from(p.rate);
        for unit in units.iter() {
            let start = f64::from(cx.rng(unit.index).unit());
            let (sin, cos) = math::sin_cos(((phase + start) * core::f64::consts::TAU) as f32);
            let offset = Vec2::new(f64::from(cos), f64::from(sin)) * f64::from(p.amount);
            out.set(unit.index, Delta::offset(offset))?;
        }
        Ok(())
    }
}
```

Rules: pure in parameters, time, seed and units. The same unit index gives the same random stream on every frame
and machine.

### 5.8 `expr.function` and `table.function`

Use one ID per kind. The builder generates the stateless `Entry` wrapper and checks the
signature for that kind. A scalar implementation can serve two independent registrations.

```rust
fn ease_out_back(t: f64, overshoot: f64) -> f64 {
    let u = t - 1.0;
    1.0 + u * u * ((overshoot + 1.0) * u + overshoot)
}

fn plugin() -> Plugin {
    Plugin::new()
        .expr_function("ease-out-back", ease_out_back)
        .args(&["t", "overshoot"])
        .table_function("ease-back", ease_out_back)
        .args(&["t", "overshoot"])
}
```

`Function<Args>` is implemented for every `Fn` of up to eight arguments whose types are `f64`, `i64`, `bool`,
`String`, `Colour`, `Point2`, `Point3`, `Time` or `Vec<f64>`, returning one of those or a `Result`
of one. `Point2` and `Point3` are the two and three component vectors of kinds.md. An author never implements the
trait by hand. The host calls the function by its id in the spelling of its language: `ease_out_back(t, 1.7)` in an
expression, `EASE_BACK(A1, 1.7)` in a formula.

AniCraft offers a sampled ease slot only. Accept a scalar `f64` progress argument first and a scalar
`f64` result. Bind any remaining numeric scalar arguments to validated constants at Apply. Run the
[host grid](apps/anicraft.md#sampled-easing) once for that choice. No property expression grammar
or live dependency comes with this slot. A signature needing a table range cannot bind there.

For worksheet-only signatures, accept `table::Range` directly or use `table::Argument` for an omitted position, scalar or
rectangular `table::Range`. Its variants are `Omitted`, `Scalar(CellValue)` and
`Range(Range)`. A range exposes `shape()` and row-major `values()`. Preserve blank,
empty text, Boolean, finite number, date with date system and cell error as distinct
`table::CellValue` cases. Return a scalar, a cell error or `table::Array::new(rows,
columns, values)?` with a checked nonzero shape and exactly that many cells. Errors
inside an array keep their position. A range describes values only.

A leading `table::Recalc` argument, supplied by the host outside the eight user arguments,
declares volatility and exposes only `instant()` and `seed()`. Mark an expensive worksheet
function with `.pending()` on the function registration. This requires `async@1`. Return
the same ordinary result. The host schedules the call, owns Pending and completes the
generation once. There is no guest continuation or callback. Reject mismatched signatures
at binding, including worksheet-only arguments in an expression slot.

Only independent ready calls may reorder. Cache deterministic outputs by the full
[calculation key](apps/gridcraft.md#recalculation-and-cache). No host calls, mutable state
or implicit randomness. Errors: `Error::invalid(text)` becomes the
host's error value for that cell or expression. An expression that calls a function of a package that is missing
or off keeps its last baked value and shows a diagnostic (D70); nothing is recomputed without the function.

### 5.9 `audio.effect`, `audio.instrument`, `note.effect`

Audio differs from every other Processor in one way (D9). Pixel processors run in pooled instances and keep
nothing. An audio processor is one instance pinned to its placement. Its signal state (filter memory, delay
lines, voices) lives in its own memory between blocks. The audio thread cannot wait, allocate or call out, so the
contract is stricter than anywhere else in the SDK. The real-time rules are defined once, in engine.md (D85, D109); this
section quotes them.

#### 5.9.1 The trait

```rust
pub trait Audio: Entry {
    type State: Data + Default;

    fn layout() -> AudioLayout;
    fn prepare(&mut self, cx: &mut PrepareCx<'_, Self>) -> Result<Prepared>;
    fn process(&mut self, block: &mut Block<'_, Self>) -> Status;
    fn reset(&mut self);
    fn restate(&mut self, _state: &Self::State) {}
    fn voices(&self) -> VoiceInfo {
        VoiceInfo::NONE
    }
}

pub struct Prepared { pub latency: u32, pub tail: Tail }
pub enum Tail { None, Frames(u32), Infinite }
pub enum Status { Continue, ContinueIfNotQuiet, Tail(u32), Sleep }
```

| Function | Called | May |
|---|---|---|
| `layout()` | At build, by the descriptor export | Return the ports, feeds, stream slots and voice rules. Static data |
| `prepare` | Off the audio thread, before the first block and after any change of rate, maximum block size or port layout | Allocate through `cx.reserve`, compute tables, read placement data and blobs, fail with an error |
| `process` | Once per span on the live thread or offline worker | Read inputs and events, write outputs and events, drive stream slots. Nothing else |
| `reset` | Before processing resumes after a discontinuity | Clear signal state without allocating |
| `restate` | At a block boundary, when the saved state changed | Read the new state without allocating |

The kit guards reset, restate, process and voice reporting together. It never calls into a bypassed
instance. `Continue` requests the next call. `ContinueIfNotQuiet` permits skipping on known silent inputs
once state is quiet. `Tail(n)` requests at least n more frames within the declared tail. `Sleep` permits
suspension until the next input or event. Pending controls, active voices, streams, a tail or a reset
keep the unit awake. None of these hints shorten a declared bounce or change delay compensation.

The three kinds share the trait and differ in layout. The builder method checks it at build:

| Method | Layout must have | May add |
|---|---|---|
| `audio_effect` | A main audio input and a main audio output | `note_input()` for note triggers, `key_input()` with `sidechain@1` |
| `instrument` | A note input and a main audio output; no main audio input | `key_input()` with `sidechain@1` |
| `note_effect` | A note input and a note output; no main audio | `side_input()` with `sidechain@1`: an audio input for analysis only |

```rust
impl AudioLayout {
    pub fn effect() -> Self;
    pub fn instrument(output: Channels) -> Self;
    pub fn notes() -> Self;
    pub fn key_input(self) -> Self;
    pub fn note_input(self) -> Self;
    pub fn side_input(self) -> Self;
    pub fn aux_output(self, name: &'static str, channels: Channels) -> Self;
    pub fn control_output(self, id: &'static str) -> Self;
    pub fn feed(self, id: &'static str, spec: FeedSpec) -> Self;
    pub fn voices(self, spec: VoiceSpec) -> Self;
    pub fn oversampling(self, factor: u8) -> Self;
    pub fn streams(self, id: &'static str, spec: StreamSpec) -> Self;
}

pub enum Channels { Mono, Stereo, Speakers(SpeakerSet), Ambisonic { order: u8 }, Discrete(u8) }
pub enum FeedSpec { Meter(MeterKind), Spectrum { bins: u16 }, Scope { frames: u16 }, Values { count: u8 } }
pub struct StreamSpec { pub slots: u16, pub preload: u32, pub fade: u32 }
```

`AudioLayout::effect()` has one main input and one main output whose channels match whatever the track gives.
Ports are named by `Port::MAIN`, `Port::KEY`, `Port::SIDE`, `Port::NOTES` and `Port::aux(n)`. A control output and
a note port are port types, not separate kinds (D10). A value written to a control output applies from the start of
the next block, so render order cannot change the result. The channel enum is `Channels`, because `Layout` is the
colour layout of section 5.1.7. A clip editor is an `audio.effect` with `clip@1` (D86): the same processor, with
the [bound clip map](#bound-audio-clip) and prepared data. No callback seeks or decodes source audio.

#### 5.9.2 Contexts and events

| `PrepareCx<'_, E>` | Returns |
|---|---|
| `sample_rate()`, `max_frames()` | `f64`, `usize` |
| `mode()` | `RenderMode::Realtime` or `Offline` |
| `ports()` | `&ResolvedPorts`: the channels each port actually has |
| `state()` | `&E::State`: the saved state |
| `data::<T>()`, `data_state()`, `blob(name)` | Placement data, its state, and a blob read by range (section 5.14) |
| `stream_slots(id)` | `&[StreamSlot]`: one per region bound to the declared streams, in bound order |
| `flushes_denormals()` | `bool`: whether the engine flushes denormals for this instance. Where it does not (the web), `craft::dsp` flushes in software |
| `reserve::<T>(count)` | `Reserved<[T]>`: zeroed memory that lives until the next `prepare`, inside `needs.memory_max` |
| `seed()`, `params()`, `entitlement()` | The placement seed; parameters at prepare time; section 8.7 |

| `Block<'_, E>` | Returns |
|---|---|
| `frames()` | `usize`: at most `max_frames`, possibly zero |
| `input(port)`, `output(port)`, `io(port)` | `Bus`, `BusMut`, or both for one port pair |
| `connected(port)` | `bool` |
| `params()` | One `ParamTrack` per field of `E::Params` |
| `events()` | `&[Timed]`: input events in time order |
| `emit(offset, event)` | Emits a routed note event or an instrument completion. Returns `Result<(), Full>`. The writer latches overflow even when the caller ignores it |
| `new_note_id()` | `Result<NoteId, Full>` from the note effect's reserved output identities for generated notes |
| `control(id, value)` | Writes a control output |
| `transport()` | `&Transport`: playing, tempo, signature, position in samples and beats |
| `feed(id)` | A lock-free writer for a declared meter, spectrum, scope or value feed |
| `request(slot, page)`, `start`, `seek`, `stop`, `read` | Stream slots (below) |
| `reprepare()` | Asks for a `prepare` before the next block |

| `Bus<'_>`, `BusMut<'_>` | Returns |
|---|---|
| `channels()`, `channel(i)`, `channel_mut(i)` | Count; one channel as `&[f32]` or `&mut [f32]` |
| `peak(frame)` | The largest absolute sample across channels at one frame |
| `is_silent()` | `true` when the host knows the bus is zero for the whole block |

| `ParamTrack<T>` | Returns |
|---|---|
| `value()` | The value at the start of the block |
| `segments()` | Linear segments inside the block, sample-accurate |
| `fill(&mut [f32])` | The smoothed value for every frame |
| `modulation()` | Per-note offsets, for a parameter declared `modulate(per_note)` |

There is one event layout (D85, D109). The wire record is engine.md's; this enum is generated from it, so every
chapter and every host sees the same events.

```rust
pub struct Timed { pub offset: u32, pub event: Event }

pub enum Event {
    NoteOn { note: NoteId, key: u8, channel: u8, velocity: f32 },
    NoteOff { note: NoteId, velocity: f32 },
    NoteEnd { note: NoteId },
    Choke { note: NoteId },
    Pressure { note: Option<NoteId>, channel: u8, value: f32 },
    NoteExpression { note: NoteId, kind: Expression, value: f32, frames: u32 },
    Param { id: ParamIndex, value: f32 },
    ParamRamp { id: ParamIndex, target: f32, frames: u32 },
    Modulation { id: ParamIndex, note: Option<NoteId>, amount: f32, frames: u32 },
    Transport(TransportChange),
    Tuning { note: Option<NoteId>, cents: f32, frames: u32 },
    Midi { bytes: [u8; 3] },
}

pub enum Expression { Volume, Pan, Brightness, Vibrato, Timbre, Pitch }
pub enum TransportChange { Tempo(f64), Signature { numerator: u8, denominator: u8 }, Playing(bool), Jump }
```

| Event | Meaning |
|---|---|
| `NoteOn`, `NoteOff` | A note by its identifier. Every later event for that note carries the same `NoteId`, so two notes on one key stay apart |
| `NoteEnd` | Emitted by an instrument when a voice has finished sounding, so the host can stop per-note work for it |
| `Choke` | Ends a note at once, with no release |
| `Pressure` | Pressure for one note on its channel, or for the named channel when `note` is `None` |
| `NoteExpression` | Per-note volume, pan, brightness, vibrato, timbre or pitch. Pitch in cents adds to global and note tuning. `frames` is the length of a linear ramp to `value`; zero is a step. Needs `note-expression@1` |
| `Param` | A parameter set at this frame |
| `ParamRamp` | A parameter moving linearly to `target` over `frames`. Automation and `smooth` arrive in this form |
| `Modulation` | An offset on top of the base value, per parameter or per note, ramped over `frames`; the base value is not changed |
| `Transport` | A tempo, signature, play state or position change |
| `Tuning` | Pitch offset in cents, per note or global, reached over `frames`: glides and microtuning |
| `Midi` | A raw short message the host did not map to another event, for an entry whose layout declared a note port |

**Delivery.** The [wire registry](engine.md#81-layouts) defines codes and equal-offset order.
Use half-open spans. Offset zero is the first sample, an event at the end belongs to the next span and
a zero-frame call carries no events or stream commands and advances no time. A transport jump starts a
new span with position in `transport()`. Keep the graph block boundary across internal splits. The last
value written to a control port becomes visible at the next graph block start, even if the block split.

Keys are 0–127, channels 0–15, velocity and pressure 0–1. The channel on pressure must match a named note.
Signature fields are positive with a power-of-two denominator. Reject out-of-domain parameter values.
Raw `Midi` carries only unmapped channel messages on a note port. Permit status high nibble B or E with
two 7-bit data bytes or C or D with one and a trailing zero. Map notes and pressure to typed events
where representable. Deliver a given change once. No running status, system messages or device access.

Give overlapping strikes different nonzero IDs. Bind initial tuning and modulation at the strike's
offset even though their codes precede `NoteOn`. Release and choke apply to existing notes. A retrigger
needs a fresh ID. Keep ownership through release and end the instrument's last voice for that ID with
one `NoteEnd` to the host. A note effect may route note on/off, choke, pressure, expression, tuning and
unmapped messages. Preserve an input ID on a one-to-one route. Allocate fresh IDs for extra notes and
retain the release mapping. The host scopes IDs to a route and generation, remaps them at merges and
retires them before reuse. Drop obsolete source releases after a steal. Never forward `NoteEnd`, host
automation or transport as note output. Bound each direction by `audio.events` (4,096 per placement
per graph block). The kit handles overflow outside the queue as in engine §8.1.

**Ramps.** A step applies at its offset. From value a at sample s to b in L positive frames, evaluate
`a + (b − a) × (t − s) / L` through s + L with f64 intermediates in that order and round once to f32.
At the endpoint use b exactly. Zero length sets b immediately. An interruption starts at the value
there. Keep the original endpoints, length and elapsed frames through every split. Place control knots at
s, every `audio.quantum` (16 samples) from s, and the endpoint. `segments()` clips the domain and
`fill` interpolates every sample using the original ramp. Never smooth the same change twice.
Audio parameter attributes include
`smooth = 20.ms()` (the host ramps the value), `taper = Taper::Log`, `modulate` and `modulate(per_note)`,
`structural` (a change calls `prepare` instead of arriving in `process`).

Stream slots (`streaming@1`; D86, D110) play content too large for instance memory: sample libraries. A slot is
one region of sampled audio. The host loader decodes it into pages of `stream.page` (4,096 frames) in a pool
outside instance memory.

```rust
impl<E: Audio> Block<'_, E> {
    pub fn start(&mut self, slot: StreamSlot, offset: u64, rate: f64) -> Result<Stream, StreamError>;
    pub fn seek(&mut self, stream: Stream, offset: u64) -> Result<(), StreamError>;
    pub fn stop(&mut self, stream: Stream) -> Result<(), StreamError>;
    pub fn read(&mut self, stream: Stream, frames: u32) -> StreamFrames<'_>;
    pub fn request(&mut self, slot: StreamSlot, page: u32) -> Result<PageState<'_>, StreamError>;
    pub fn stream_requests_left(&self) -> u32;
    pub fn report_stream_capacity(&mut self);
}

pub enum StreamError { Invalid, Retired, Capacity }
pub struct StreamFrames<'a> { pub samples: &'a [f32], pub advanced: u32, pub pending: bool }
pub enum PageState<'a> { Ready(&'a [f32]), Pending }

impl StreamSlot {
    pub fn frames(&self) -> u64;
    pub fn rate(&self) -> f64;
    pub fn channels(&self) -> u8;
}
```

| Step | Call | Notes | Limit |
|---|---|---|---|
| Declare | `AudioLayout::streams(id, StreamSpec { slots, preload, fade })` with `Req<Streaming>` | Exact region count, preload in source frames and fade in output frames, all positive | `stream.slots`, `stream.preload` |
| Bind | `tx.bind_streams(&placement, id, &files) -> Result<()>` | Ordered `FileRef` values under `common::OwnData` and the supplying file grants. Validate every slot and expected digest. Only verified decoded input reaches the instrument | [File checks](permissions.md#audio-source-verification) |
| Arm | `cx.stream_slots(id)` in `prepare` | One slot per admitted region. Load and pin the heads before arm. Resolve every set or refuse the whole generation | `stream.pool`, `audio.resident` |
| Play | `block.start(slot, offset, rate)`, `block.read(stream, frames)` | Offset in source frames. Rate in source frames per output frame. Read takes output frames and returns the new interleaved source interval. Hold interpolation history locally | `stream.fill` |
| Move or end | `block.seek(stream, offset)`, `block.stop(stream)` | Apply a seek next graph block. Stop immediately. Stopping a cursor that just reached EOF or finished its fade in this call succeeds without another command | `stream.requests` |
| Random | `block.request(slot, page)` | Use a zero-based page. First accepted request returns `Ok(PageState::Pending)` for this graph block. `Ready` borrows only the staged copy | `stream.requests`, `stream.fill` |

`StreamSlot`, `Stream` and `NoteId` are copyable tokens within their binding. Copies of a stream share
one cursor. Reset retires cursors. `Invalid` covers bad ranges or rates, `Retired` an obsolete token and
`Capacity` a reservation or queue refusal. Check `stream_requests_left()` across spans. Reserve stops
before starts. If a preflight check forces a dropped attack, call `block.report_stream_capacity()`.
It latches the same capacity report as a refused command, even with no credits left. Live playback
can continue with surviving voices. Offline the driver fails the block. A refused command makes no
change. Keep a refused stop for retry. Release borrowed samples
before the next mutable block operation. A stale read produces no data or progress and reports the stale
token to the driver. A forged token in a returned command is invalid output.

Use `advanced` for progress in output frames. At half speed the second frame can advance without any
new source sample. Before a deferred onset it is zero. On live `pending`, fade once over the protected
tail. A disk miss alone never traps. Offline waits between graph blocks. Request an offset outside onset
one block ahead or fail when attempting to read early. Refusal, lost supply, changed content or cancellation
must never silently shorten a bounce. Follow [engine §6.6](engine.md#66-stream-pages-streaming1) for the
exact interval, fade, EOF and admission rules and [persistence §9](persistence.md#bank-index-version-1)
for program selection. See [Bells](sdk-examples.md#l-bells-a-streaming-instrument-with-a-preset-bank).

#### 5.9.3 Rules for `process`

| Forbidden | Why | Instead |
|---|---|---|
| Allocating, growing a `Vec`, formatting a string | The allocator can block | `cx.reserve` in `prepare` |
| `log!`, host calls, files | There is no host to call | A feed, read by the editor view; a stream slot for content |
| Locks, waiting | Priority inversion | Feeds, `restate` and stream calls are lock-free and host-owned |
| Panicking, indexing out of bounds | A trap bypasses the placement | Clamp indices; return `Status` |
| NaN in the output | It spreads downstream | `craft::dsp` clamps. `cx.flushes_denormals()` says whether the engine flushes denormals; where it does not, `craft::dsp` does |

On a separately qualified live path, `audio.deadline` measures against the advisory device period and survives a block split (D109). Desktop scheduling can miss it even for valid guest work. No hard deadline or glitch-free promise applies on a non-real-time desktop. Qualify offline audio first.

| Event | What the host does |
|---|---|
| A call finishes late | Keep valid output for an authorized open destination. The meter marks an overload. Lateness never bypasses a plugin |
| There is no output: a trap, a stop, or a helper block that missed its slot | The host substitutes for that block: the dry signal for an effect or a note effect, silence for an instrument |
| `audio.stop`: a live call reaching the longer of 2 device periods and 20 ms of its own thread time | The call is ended. That is a trap |
| `audio.traps`: 1 trap | The placement is bypassed and the user is told. 3 traps in a session turn the plugin off |
| `audio.meter` | Shows peak and p99 of each placement's elapsed sum per device cycle divided by its period. Advisory only |
| A stale generation or event overflow | Discard the batch and clear affected notes. No live trap for retirement or capacity alone |
| An offline render | [Engine §11.7](engine.md#117-offline-audio-and-cancellation) applies the offline Processor row of [limits §3](limits.md#3-one-call-by-shape). Fail on missing output or cancellation |

A live instance's memory and its preload pages are touched before arm and kept resident (`audio.resident`). An
audio instance is never checkpointed. The host stores `Audio::State` as one `opaque_state` value
under `placement.state` (1 MiB), independent of typed placement data. Prepare and restate consume
validated host snapshots. Live voices and delay lines are transient. Engines agree within
−120 dBFS on content that includes a decaying feedback tail, and only the same engine is bit-identical
(`audio.agreement`). `craft-ext test` runs every audio entry under an allocator that fails the test on any
allocation inside `process`.

For `AudioLayout::effect()`, a declared `key_input()` requires `Sidechain` even when the user leaves
the port disconnected. Declare a meter with `Req<Telemetry>` and `FeedSpec::Meter(MeterKind::GainReduction)`.
Call `block.feed(id).meter(db)` with positive attenuation in dB. The writer never waits. Meter loss
must not change the signal. `dsp::multiply(dst, src, gains)` takes equal-length f32 slices.
A zeroed `Reserved<[T]>` is filled by `prepare`. Its empty default permits a constructor before arm.

An instrument holds its voices in reserved memory. `craft::dsp::Voices<V>` allocates, steals and releases them
without allocating; `voices()` reports how many sound, so the host can show it and sleep an idle instrument. A
note effect reads note events and emits note events; its `Block` has no main buses. Report the count as
`VoiceInfo { active: u16 }`. See Compressor (e) and Bells (l).

`craft::dsp` is the only library an audio processor needs. Host services are not available to it.

| `craft::dsp` | Contents |
|---|---|
| Conversions | `db_to_gain`, `gain_to_db`, `note_to_hz`, `smoothing_coefficient(seconds, rate)` |
| Fast maths | `tanh`, `exp`, `sin`, `log`, `pow`: one fixed definition on every machine, block and scalar forms |
| Filters | `Biquad`, `OnePole`, `StateVariable`, `DcBlocker` |
| Time | `DelayLine`, `Smoother`, `EnvelopeFollower`, `Adsr` |
| Rate | `Oversampler`, `Resampler` |
| Spectrum | `Fft` with a split mode that spreads one transform over several blocks; `Window`; `Convolver`, non-uniformly partitioned, with its transforms spread over blocks, for long impulse responses. Sized in `prepare` |
| Blocks | `copy`, `mix`, `multiply`, `scale`, `peak`, `rms`; SIMD inside |
| Voices | `Voices<V>`, `VoiceSpec`, `VoiceInfo` |

Web live audio requires a metered worklet and proof of clocks, stop and residency under engine §11.6. Otherwise offer only qualified offline rendering. A native audio variant runs as
a node with one block of latency, which the host reports; its helper is described in section 6.5.

### 5.10 Session entries and `command`

Commands, providers, views, tools, jobs and hooks run in the session context. A package's serial actor dispatches to an isolated
instance for each entry and exact authority (D117). Jobs run separately so views stay live. A change of
document, effective permissions or private audience invalidates the old binding. The gate checks every call against the entry that made it (D47). A host call looks like a function
call and blocks the plugin's own thread only. The app never waits; it shows a pending state and applies the reply.

The six session contexts dereference to `SessionCx<'_, E>`:

| `SessionCx<'_, E>` | Returns | Section |
|---|---|---|
| `params()` | `&E::Params` | 4 |
| `doc()` | `Doc<'_, E>`: the open document, limited to `E::Access` | 7 |
| `app::<A>()` | `Option<&A>`: one app's generated bindings | 7.5 |
| `files()`, `location(name)`, `clipboard()`, `media()` | Brokered files, a saved location, the clipboard, frames and samples of media | 7.8 |
| `render(graph)`, `raster_writer(size, layout)`, `pixels(target, spec)`, `stats(target, spec)` | Large pixels made, written or rendered on request | 7.9 |
| `services()`, `recognise(raster)`, `fonts()` | Host services | 6.6 |
| `settings::<T>()`, `store(scope)` | Settings and the durable store | 8.5 |
| `entitlement()` | `Entitlement`: the licence state | 8.7 |
| `shared::<T>()`, `shared_mut::<T>()` | One value per type, private to the current instance. Only its own views can wake | 5.12 |
| `app_state(topic)`, `set_app_state(topic, value)` | The app's foreground colour, background colour and active brush | 5.13 |
| `watch(topic)` | `Watched`: `changed()` is true once after each committed change | 7.4 |
| `receipts(filter)` | `Result<Page<Receipt>>`: this entry's visible publications | 5.11 |
| `report(report)` | Shows a message in the host's own place for messages | 8.1 |
| `cancelled()` | `true` when the user or the host gave up on this call | 8.2 |
| `require::<X>()`, `optional::<X>()`, `offer()` | Extensions and the offer | 3.6 |

| Context | Adds |
|---|---|
| `CommandCx` | `start_job::<J>(id, &args)`, `ask(question)`, `target()`, `invocation()`, `open_page(page, bind)`, `edit_in(file_type, mode)`, `host_flow(flow)` |
| `ProviderCx` | `fix(label, build)`, `deadline()`, `source::<S>()` |
| `ViewCx` | `start_job::<J>(id, &args)`, `instance::<P>()`, `bound()`, `open_page(page, bind)`, `seek(time)`, `size_class()`, `first_turn()`, `close(result)`, plus panel staging, scheduling, projection, tap and image methods in §5.12 |
| `ToolCx` | `viewport()`, `instance::<P>()` |
| `JobCx` | `progress(fraction, text)`, `target()`, `checkpoint(&cursor)`, `cursor::<T>()` |
| `HookCx` | `deadline()`, `in_background()` |

A command is one action the user starts from a menu, a shortcut, the palette, a button or a macro.

```rust
pub trait Command: Entry + Sync {
    fn run(&self, cx: &mut CommandCx<'_, Self>, args: &Self::Params) -> Result<()>;
}
```

`Params` are the command's arguments. With none, the command runs at once. With some, the host shows a generated
form first. A macro can store permitted inert values. The user may bind a toolbar button or a shortcut to a command together
with saved argument values (D98); `cx.invocation()` tells the command how it was started. A command commits at
most one transaction, so it is one undo step.

While it runs, a command may ask the user typed questions, one at a time (D18). The host shows each in its own UI
and does the picking itself: the prompt line and pick cursor in a canvas app, a small dialog elsewhere. A command
never drives a plugin tool.

```rust
impl<E: Command> CommandCx<'_, E> {
    pub fn ask<Q: Question>(&mut self, question: Q) -> Result<Answer<Q::Value>>;
}

pub enum Answer<T> { Given(T), Keyword(ChoiceKey), Cancelled }
```

| Question | Value | Needs |
|---|---|---|
| `AskChoice::new(prompt, &items)` | `ChoiceKey`: one of the listed options. A keyword list is a choice | core |
| `AskNode::new(prompt, filter)` | `NodeId`: a node of a declared type, picked with the host's own picking | core |
| `AskText::new(prompt)` | `String` | core |
| `AskNumber::new(prompt)`, `.range(r)`, `.unit(u)` | `f64` | core |
| `AskPoint::new(prompt)`, `.from(base)` | `PointAnswer`: a clicked or typed position, snapped by the host | `prompts@1` |
| `AskDistance::new(prompt)`, `.from(base)` | `Length`: typed, or picked from a base point | `prompts@1` |
| `AskAngle::new(prompt)`, `.from(base)` | `Angle`: typed, or picked around a base point | `prompts@1` |

Build each option with `ChoiceItem::new(key, text)`. Compare the returned `ChoiceKey` with its stable
string key. Never branch on the translated label or its position in the menu.

The four core questions work in every `command` host (D45, D52). The three geometric ones compile when `Ext` holds
`Req<Prompts>` or `Opt<Prompts>`. A point has no meaning in an app with no canvas, so an entry that needs one
declares `Req<Prompts>` and does not bind there; with `Opt<Prompts>` the call returns `Unsupported`. Any
`prompts@1` question may carry keyword options with `.keywords(&items)`, at most `prompt.keywords` (8); the user
may then answer with a keyword instead of a value, which arrives as `Answer::Keyword` (D81).

Record only eligible answers under the [macro rules](permissions.md#commands-and-batches).
Replay uses recorded values without prompting. A missing required answer yields `AnswerMissing`.
A point, distance or angle answer records its coordinate frame and, when snapped, the nodes it snapped to,
so replay resolves the same place. Questions come before or between reads, never inside `edit`. They need no
permission: the answer is the user's act. A parked question expires after `job.parked` (5 minutes).

A command with a designer window opens a page bound to its pending edit (D78, `preview@1`):

```rust
impl LivePreview {
    pub fn begin<'c, E: Entry>(&self, cx: &CommandCx<'c, E>, label: impl Into<Text>) -> Result<EditDraft<'c, E>>;
}

impl<E: Entry> EditDraft<'_, E> {
    pub fn id(&self) -> DraftId;
    pub fn restate(&mut self, build: impl FnOnce(&mut Tx<'_, E>) -> Result<()>) -> Result<()>;
}

pub enum Bind { Draft(DraftId), Placement(PlacementId) }

impl<E: Entry> CommandCx<'_, E> {
    pub fn open_page(&mut self, page: &str, bind: Bind) -> Result<()>;
    pub fn edit_in(&mut self, file_type: FileType, mode: EditMode) -> Result<()>;
    pub fn host_flow(&mut self, flow: Flow) -> Result<FlowState>;
}

pub enum EditMode { Rendered, Copy, Original }
pub enum Flow { Sign }
pub enum FlowState { Completed, Cancelled, Pending }
```

| Call | Does | Needs | Errors |
|---|---|---|---|
| `cx.require::<LivePreview>().begin(cx, label)` | Starts the command's one pending edit. The canvas shows it; nothing is committed | `Req<LivePreview>` | `Unsupported` |
| `cx.open_page(page, Bind::Draft(id))` | Opens a `ui.page` of this package on that edit, as the command's last act: a command cannot wait on its page, because the session runs one call at a time (D102). The host holds the pending edit. The page gets it from `cx.bound()` and restates the whole change after each control change, as a tool does. OK commits once; Cancel restores | `preview@1` | `NeedsUser` in a headless run; `Busy` when the command makes another host call after it |
| `cx.open_page(page, Bind::Placement(id))` | Opens a page on a placement of this package: page and canvas show the same staged parameter values until OK | none | `StaleHandle` |
| `cx.edit_in(file_type, mode)` | Request the [host round trip](permissions.md#edit-in) for the command target (D92). Success means accepted for launch. Import once after confirmed, verified return. PhotoCraft and LightCraft allow only `Rendered`, a copy with adjustments applied. Other hosts may offer `Copy` for a plain copy or `Original` for the source | none: a host action the user started. The plugin never names a program or an argument | `Unsupported` when no editor is set for the type; `NeedsUser` |
| `cx.host_flow(Flow::Sign)` | Starts the host's signing flow and reports its state. Keys stay in the host (D90) | none | `Unsupported`, `NeedsUser` |

| Error | Meaning |
|---|---|
| `Error::user(text)` | The command cannot run as asked. The host shows the text; nothing was changed |
| `Cancelled` | Returned by host calls after the user cancels. Pass it up with `?` |
| `AnswerMissing`, `StaleAnswer` | A headless run met an unrecorded question; a recorded snap target is gone |
| `Conflict`, `StaleRevision` | The document changed under the command. The transaction did not commit |

Rules: the Command row of [limits §3](limits.md#3-one-call-by-shape) (`call.host_calls` 128, `draft.bytes` 8 MiB). Work that does not fit belongs
in a job. The complete example is (g).

### 5.11 Providers

A provider answers a question the host asks again and again: check this paragraph, list these assets, write this
file. The host owns when and how often. Every provider but a codec and a file preview is constructed per document
and may keep state between calls.

```rust
pub trait TextChecker: Entry {
    fn check(&mut self, cx: &mut ProviderCx<'_, Self>, para: &Paragraph<'_>) -> Result<Vec<TextFinding>>;
    fn resolve(&mut self, _cx: &mut ProviderCx<'_, Self>, _finding: &TextFinding) -> Result<Vec<Fix>> {
        Ok(Vec::new())
    }
    fn learn(&mut self, _cx: &mut ProviderCx<'_, Self>, _word: &str) -> Result<()> {
        Ok(())
    }
}

pub trait DocChecker: Entry {
    fn check(&mut self, cx: &mut ProviderCx<'_, Self>, scope: &CheckScope) -> Result<Vec<DocFinding>>;
}

pub trait Importer: Entry {
    fn import(
        &mut self,
        cx: &mut ProviderCx<'_, Self>,
        file: &mut Reader<'_>,
        opts: &Self::Params,
        tx: &mut Tx<'_, Self>,
    ) -> Result<ImportReport>;
}

pub trait Exporter: Entry {
    const PUBLISH: Publish = Publish::AllOrNone;

    fn export(
        &mut self,
        cx: &mut ProviderCx<'_, Self>,
        opts: &Self::Params,
        out: &mut Staged<'_>,
    ) -> Result<ExportReport>;
}

pub trait Connector: Entry {
    fn schema(&mut self, cx: &mut ProviderCx<'_, Self>, source: &Self::Params) -> Result<Schema>;
    fn pull(
        &mut self,
        cx: &mut ProviderCx<'_, Self>,
        source: &Self::Params,
        request: &PullRequest,
        rows: &mut RowSink<'_>,
    ) -> Result<Pulled>;
}

pub trait Codec: Entry + Sync {
    type Setup: Data;
    type Stream: Default;

    fn open(&self, cx: &mut ProviderCx<'_, Self>, request: CodecOpen<'_>) -> Result<(StreamInfo, Self::Setup)>;
    fn seek(&self, cx: &RunCx<'_, Self>, setup: &Self::Setup, state: &mut Self::Stream, to: Time)
        -> Result<SeekPoint>;
    fn decode(
        &self,
        cx: &RunCx<'_, Self>,
        setup: &Self::Setup,
        state: &mut Self::Stream,
        input: &mut Packets<'_>,
        out: &mut Frames<'_>,
    ) -> Result<Progress>;
    fn encode(
        &self,
        cx: &RunCx<'_, Self>,
        setup: &Self::Setup,
        state: &mut Self::Stream,
        input: &mut Frames<'_>,
        out: &mut Packets<'_>,
    ) -> Result<Progress>;
    fn flush(&self, cx: &RunCx<'_, Self>, setup: &Self::Setup, state: &mut Self::Stream, out: Drain<'_>)
        -> Result<Progress>;
}

pub trait FilePreview: Entry + Sync {
    type Setup: Data + Default;

    fn open(&self, _cx: &mut ProviderCx<'_, Self>, _src: &mut Reader<'_>) -> Result<Self::Setup> {
        Ok(Self::Setup::default())
    }
    fn preview(
        &self,
        cx: &RunCx<'_, Self>,
        setup: &Self::Setup,
        src: &mut Packets<'_>,
        size: Size2,
        out: &mut TileMut<'_>,
    ) -> Result<()>;
}

pub enum CodecOpen<'a> {
    Decode(Reader<'a>),
    Encode { input: StreamInfo, options: EncodeOptions },
}
pub enum Drain<'a> { Decoded(Frames<'a>), Encoded(Packets<'a>) }
pub enum Progress { NeedInput, OutputFull, Drained }
```

**Findings and fixes.** A finding names a rule, a severity, a message, an anchor and its fixes. A fix is a staged
transaction (D30): the entry builds it, the user reviews it, the app applies it. The entry never commits it, and
building it makes no host call.

```rust
impl<E: Entry> ProviderCx<'_, E> {
    pub fn fix(&mut self, label: impl Into<Text>, build: impl FnOnce(&mut Tx<'_, Proposing<E>>) -> Result<()>) -> Result<Fix>;
}
```

Inside `fix`, the sealed SDK entry marker `Proposing<E>` exposes only operations declared as
`Propose<Op>` by `E`. Require `document.propose`. A plain edit declaration cannot authorize a proposal.
The same generated transaction methods stage the steps. The host independently checks the
proposal envelope and each step against the actual sending entry. Only the host can apply a reviewed fix. One fix alternative
holds at most `fix.edits` (32) steps, and a list edit (section 7.3) is one step; a page of findings holds at most
`fix.findings` (128). Apply All is the host's reviewed union of alternatives; no entry call builds it (D57).

```rust
struct Boxed {
    id: NodeId,
    bounds: Rect,
}

struct Overlaps;

impl Entry for Overlaps {
    type Params = ();
    type Access = (common::SelectedBounds, Propose<common::Translate>);
    type Ext = ();
}

impl DocChecker for Overlaps {
    fn check(&mut self, cx: &mut ProviderCx<'_, Self>, _scope: &CheckScope) -> Result<Vec<DocFinding>> {
        let mut rows = Vec::new();
        {
            let doc = cx.doc();
            let mut page = doc.selection()?.nodes().limit(64).page()?;
            loop {
                for node in page.iter() {
                    page.pin(node.id())?;
                    rows.push(Boxed { id: node.id(), bounds: node.get(common::BOUNDS)? });
                }
                match page.more()? {
                    Some(next) => page = next,
                    None => break,
                }
            }
        }
        let mut findings = Vec::new();
        for (index, a) in rows.iter().enumerate() {
            for b in rows.iter().skip(index + 1).filter(|b| a.bounds.overlaps(&b.bounds)) {
                if findings.len() == 128 {
                    return Err(Error::new(ErrorCode::TooLarge, t!("overlap.limit")));
                }
                let (id, shift) = (b.id, Vec2::new(a.bounds.x1 - b.bounds.x0, 0.0));
                let fix = cx.fix(t!("overlap.fix"), |tx| tx.translate(id, shift))?;
                let anchor = Anchor::node(b.id, &[common::BOUNDS.key()]);
                findings.push(DocFinding::warning("overlap", t!("overlap.message"), anchor).related(a.id).fix(fix));
            }
        }
        Ok(findings)
    }
}
```

**Selected text.** For a checker of the selection, `text::SelectedText` names `text.selection@1` and
`Propose<text::ReplaceRange>` declares the reviewed replacement in [permissions §3](permissions.md).
`para.text()` borrows the admitted UTF-8 slice. `para.anchor(range)?` checks a half-open byte range and
returns a `TextAnchor` for this projection and revision. `para.starts_paragraph() -> bool`
and `para.ends_paragraph() -> bool` project only [admitted boundary roles](document-api.md#75-text).
For `text.selection@1` include a positive role when the selection itself includes that
paragraph boundary and the projection permits it. No extra read or adjacent text is needed.
False means unproven. Never use a window edge alone as a word boundary. Reject a split character, protected gap or
computed label. `TextFinding::new(evidence, rule, message).fix(fix)` binds a diagnostic to its evidence.
Within `cx.fix`, use `tx.text()?.replace(anchor, text::Fragment::plain(value))` for a plain replacement.
A subrange must lie inside the admitted evidence. See example (f) and [document API §6](document-api.md).

**Completion.** Match `CompletionRequest::Rewrite { selection, context, intent }`
in core. The selection supplies admitted paragraph windows, anchors and style evidence.
Context is read-only. An explicit translation intent carries the target language tag.
`Inline { caret, before, after }` requires `inline@1`. Bind the caret explicitly even
when both context windows are empty. Return
only fixes within the captured selection or at that caret. Preview fragments are inert.
A final proposal needs the original selection epoch, evidence and fresh acceptance.

**Importers.** File formats are manifest data: `.formats(&[Format::new("csv", "text/csv")])` with `.magic(bytes)`.
The host chooses an importer by magic bytes without running it, or the user chooses the file type explicitly.
There is no `sniff` method (D99, X-015). An importer of media reports each stream's identity, kind, time base and
first timestamp in its `ImportReport` (`report.stream(StreamInfo { .. })`), so the host can keep picture and sound
aligned (D72). The file is read by range through `Reader` (section 7.8).

For photo import the host binds an import page to typed parameters after recognition.
Validate choices and freeze `opts` before `import`. A missing required choice returns
`NeedsUser`. On a new-image import, `tx.image()?.init(spec)?` under `image::Init`
creates the private blank root as the first step. Use it once. Insert named layers and
group contiguous made siblings from the inside out. Only a complete report and successful
validation can reveal the document. A Place draft instead has an existing root and rejects
`init`.

**Boundary import (D113).** Declare `cad::ImportBody` in `Access`. In the host's import draft call
`let body = tx.cad()?.import_body(target, &boundary)?;` for a provisional `Made<BodyId>`.
`cad::Boundary` groups units, frame, one borrowed `curves64` buffer and the local vertex, edge,
face-use and shell tables in [§7.11](document-api.md#711-cad). Build it from decoded values.
No host handles are accepted as local indices. The target is the part authorized by the import slot.
The host retains validation issues by source face key for the report even if the operation fails.
A caller cannot catch an invalid shell and commit its other faces.

**Exporters.** An exporter declares what it reads and what it writes on the builder, and the host checks the
pairing against the slot:

```rust
Plugin::new().exporter("grbl", GrblPost::default).takes::<cad::Toolpath>().gives(Output::Bytes)
```

| `.takes::<S>()`, read with `cx.source::<S>()` | The exporter reads |
|---|---|
| nothing declared | A document projection through `cx.doc()` |
| `Frames`, `Samples` | Rendered frames or rendered samples from the host render |
| `Streams` | Picture and sound together, delivered in presentation order: `streams.next()` gives `StreamItem::Picture(frame)` or `StreamItem::Sound(samples)` (D72) |
| `Pages` | The resolved page display list: pages or sheets after layout |
| `Operations` | The reviewed-operation list of a CAM setup |
| `SceneSnapshot` | Meshes, materials, cameras and lights at one revision |
| `cad::Toolpath` | A toolpath plan another entry produced. The exporter is the post-processor: it writes the machine's text (D75) |
| `StagedFiles` | Under `Req<Chain>`, `next()?` yields an authorized input item from the preceding exporter with stable run, item, version, source stamp, ordinal, verified media layout and range reader. Request `item.fields(&keys)?` for declared catalogue fields from the matching revision under scoped reads. Produce a new stage. No mutation or read-back of the upstream stage through `out`. |

| `.gives(output)`, written through `Staged` | The exporter writes |
|---|---|
| `Output::Bytes` | `out.write(bytes)` for one file, or `out.file(name)` for each file of a set. The host streams them; there is no per-file cap (`output.file`). `out.read_back(name, range)` reads the exporter's own staged bytes by range, `file.read` (4 MiB) a read, for a checksum or an index (D103) |
| `Output::Plan` | `out.plan(plan)`: a `FamilyPlan` the host's own writer executes |
| `Output::Mux` | `out.mux(plan)`: a `MuxPlan` naming the container and tracks; the exporter then pushes encoded packets with both timestamps and the host's container writer joins them (D72) |

```rust
pub enum FamilyPlan {
    Imposition(page::Imposition),
    Toolpath(cad::Toolpath),
    Placement(vector::Placement),
}

pub enum Publish { AllOrNone, PerItem }

pub struct Publication(PublicationId);
pub struct Receipt {
    pub publication: Publication,
    pub file: FileId,
    pub item: ItemRef,
    pub version: u64,
    pub destination: Text,
    pub outcome: Outcome<Delivery>,
}
pub struct Delivery { pub digest: Digest, pub time: Date }
pub enum Outcome<T> {
    Published(T), Removed, Restored, Skipped, Refused, Unattempted,
    Failed(ErrorCode), DurabilityUncertain, Unknown,
}
```

| Plan | Holds | Executed by |
|---|---|---|
| `page::Imposition` | Ordered sheets with explicit front, optional back and a slot at every position, including padding | The host's page writer |
| `cad::Toolpath` | Operations with tool, feeds and `Curves` moves, setup and stock | A post-processor exporter, or the host's CAM writer |
| `vector::Placement` | Parts placed on stock, with the quantities left unplaced stated | The host's cut writer |

For `Output::Plan`, submit `out.plan(FamilyPlan::Imposition(plan))`. Construct
`page::Imposition { selection, sheets, binding, faces, copies, profile }` from a frozen
selection and offered output settings. Declare `.takes::<Pages>()`. On the resolved
source from `cx.source::<Pages>()`, `selection()?` gives the opaque selection and
`occurrences(cursor)?` pages ordered `(OccurrenceId, PageRef, boxes)` values bound to this export. A `Sheet { stock, front, back }` has finite dimensions
in points and one or two `Side { slots, marks }` values. Each `Slot::Page { occurrence,
source_box, clip, transform, bleed, order }` maps an admitted occurrence to face points.
`Slot::Blank` keeps its position. `faces` selects both, fronts or backs across the resolved
sheets. The [page contract](document-api.md#export-plans) owns coverage and binding.
Only the host sees its PDF bytes. `out.read_back` applies to the exporter's own byte stage.

The host validates a plan, previews it (`PreviewSource::Plan`, section 5.12) and commits it; the entry never holds
the destination. An export is one `Publication` (D76). Everything is staged on the destination volume and then
moved into place. Use only [qualified destinations](permissions.md#output).
Default `Publish::AllOrNone` requires guarded recovery for the entire set. Never remove an
external replacement. Reconcile uncertain outcomes by publication ID and staged identity
before retry. For a long batch `const PUBLISH: Publish = Publish::PerItem` makes each item a separate
commit set. Keep its files together and record a separate outcome for each file. Before switching destinations, review
the count and estimated bytes (`output.review`) and check free space (`disk.reserve`).

#### File outcomes

`Publication` is an opaque comparison key issued by the host. A successful writer, folder
or mirror `publish() -> Result<Publication>` seals the stage for this invocation or Job unit.
It grants no file access and confirms no delivery. Discard the stage on failure before
commit. After a successful return or checkpoint, commit any associated draft first,
then recheck the destination and publish. A later trap cannot undo a committed unit.

Use `cx.receipts(filter)?` in a later admitted call to page this publisher's
[visible file outcomes](permissions.md#who-can-observe-a-result). Match by publication and
opaque file identity, even for two sidecars of one item. The destination is a display
label. The host supplies an item identity and version even for a standalone file.
Only `Published` carries the verified delivery digest and time. `Removed` confirms a
mirror deletion. `Restored` requires verified compensation. `DurabilityUncertain`
means the switch is proved but a required barrier is outstanding. `Unknown` means
the switch itself is unresolved. Neither permits retry, adoption or a success report.
A fresh page can reflect reconciliation. An absent row proves nothing about delivery.
Show in folder remains a trusted host action.

The static catalogue has five classes: `CatalogueKind::Command`, `Effect`, `Transition`, `Preset` and `Swatch`
(D99, X-075).

**Connectors.** `schema` returns the typed columns for a source description. `pull` pushes one page of rows into
the sink and returns the snapshot's revision and the cursor of the next page (D99, X-018).

```rust
pub struct PullRequest { pub since: Option<Revision>, pub page: Option<Cursor>, pub columns: Vec<ColumnId> }
pub struct Pulled { pub revision: Revision, pub next: Option<Cursor> }

impl RowSink<'_> {
    pub fn push(&mut self, key: RowKey, values: &[Value]) -> Result<()>;
}
```

A page holds at most `query.page.rows` (4,096 rows or 1 MiB); `push` returns `TooLarge` when it is full and the
connector returns what it has with `next` set. The host calls `pull` again per page. Cancel arrives as
`cx.cancelled()` and as `Cancelled` from the sink. A connector pulls only: it never writes back to its source.

**Codecs and file previews.** Register declared directions with `.directions(&[Decode, Encode])`
or a subset. A codec opens once per generation in a `ProviderCx`, from a bounded header reader
for decode or an input description and validated options for encode. Return `StreamInfo` and
immutable setup. File previews have their own reader and return only setup. For RAW decode
`StreamInfo.sensor: Option<SensorInfo>` is mandatory on `Mosaic16`. For stills describe grid,
orientation, colour profile digest, alpha, ordered plane roles, sample layout and allowed
metadata and auxiliary items. Keep bulk items in typed buffers. `EncodeOptions` names a
codec offer, layout, profile policy, alpha, quality, compression and tile geometry. Advertise
legal combinations and ranges per direction. Refuse unsupported fields before reading frames. The buffer work (`seek`,
`decode`, `encode`, `flush`, `preview`) is compute: pure, pooled, no host call, over bounded rings the host owns. A
full or empty ring makes the codec return `Progress`, never allocate. `decode` returns frames in presentation order
with both timestamps; `StreamInfo` names the channel layout. Use the [directional drain](kinds.md#iocodec1)
for held output. An unoffered direction cannot be called.

For a still use `cx.services().encode_image(&source, options)?` to obtain a private encoded
item with `len()`, bounded `read(range)` and `write_to(&mut writer)`. A host codec offer
must bind the requested options, for example JPEG quality 1–100 with explicit opaque matte,
or PNG with straight alpha. Preserve the approved ICC payload or report loss. The codec
cannot confer destination access. `cx.services().decode_image(input, options)?` returns a
sealed raster on an admitted file, bound chain input or private encoded item. Recheck its stamp and declared
orientation. Neither operation exposes another entry's stage or automatically registers a file.

**The other providers.** Each method takes `&mut self` and `cx: &mut ProviderCx<'_, Self>`.

| Trait | Methods after `cx` | Returns |
|---|---|---|
| `TextCompletion` | `complete(request: &CompletionRequest<'_>)` | A short list of `Proposal`s, each a staged text fix |
| `Snap` | `candidates(query: &SnapQuery)` | `Vec<SnapPoint>`: position, label, the nodes it refers to |
| `Decorations` | `decorate(items: &[NodeId])` | `Vec<Decoration>`: badge, tint or note per item (D33) |
| `Library<K>` | `search(query: &Search)`, `fetch(item: &ItemId)` | A page of items; one item's content. `K` is `Cite` or `Asset` |

Return final completions only. Snap supplies points only. The host owns hit priority and
revalidates referenced nodes. `Library<Cite>` supplies a record with provenance per ID in a
snapshot. The host owns locators, formatting and refresh. `Library<Asset>` supplies a typed
drop. Thumbnails come from host decoding or a placeholder.

Bind mutable provider state to one entry and effective authority (D117). Start a fresh instance
for each separately authorized import. User-started imports, exports, connector pulls, long
audits and explicit long rewrites use Job unit budgets (D99). Scheduling grants neither
`JobCx` nor a resumable cursor. Probes, thumbnails, short checks, snaps, decorations and library searches
run in the Provider lane with the Provider row. A text provider called on each keystroke has the per-keystroke row
(20 ms of work, 50 ms elapsed) and sees one paragraph per call; a newer edit discards a stale reply.

Errors: `Error::invalid` for bad input (the host shows it against the file or item); `Unavailable` when a source
cannot answer now; `File(FileError::Changed)` when a file moved under a read; `Cancelled`. Checkers make no edits.
Importers, exporters and codecs must poll `cx.cancelled()`. The complete text checker is example (f).

### 5.12 Views

A view is plugin UI in a host slot. This section gives the traits; [ui.md](ui.md) is the reference for widgets,
layout, canvas drawing, accessibility and slots.

```rust
pub trait View: Entry {
    fn ui(&mut self, ui: &mut Ui<'_>, cx: &mut ViewCx<'_, Self>);
}

pub trait ParamEditor: Entry {
    type Value: ParamValue;
    fn ui(&mut self, ui: &mut Ui<'_>, value: &mut Draft<'_, Self::Value>);
}

pub trait Overlay: Entry {
    fn draw(&mut self, cx: &mut ViewCx<'_, Self>, view: &Viewport, marks: &mut Marks<'_>);
}

pub trait Lane: Entry {
    fn draw(&mut self, cx: &mut ViewCx<'_, Self>, span: &LaneSpan, marks: &mut Marks<'_>);
}
```

`Ui` holds widgets and nothing else, so a helper function takes `&mut Ui<'_>` and works in any view. `ViewCx`
holds everything that reaches outside the view. `ui` is called for a turn: when the view is mounted, when the
user acts in it, or when a subscription delivers input. Repaint alone never triggers a call. A discrete
activation is delivered once, even across the two SDK passes and host layout reruns ([UI §1](ui.md)).
On input the SDK consumes events and results, then builds the published tree without delivering them
again. Save any notice on the view. With no input it builds just once.

The [widget reference](ui.md) defines layout and drawing. Build the grid in (k) with `ui.row` and
`ui.column`, assigning a stable `.key(k)` at each repeated level. `ui.button(text).clicked()` includes
keyboard activation. For (i), `ui.canvas(Size::fill_width(height), |c| …)` supplies the drawing context.
Use `c.text(at, text, TextStyle::Caption)` inside the canvas. A viewport overlay uses
`marks.line(a, b).stroke(Stroke::hairline(Ink::Accent))` and `marks.hud(at, |ui| …)` for a readout.

| Kind | Trait | Where it appears |
|---|---|---|
| `ui.panel` | `View` | A docked panel |
| `ui.inspector` | `View` | A section of the inspector for the `.targets(..)` node types or for a placement of this package |
| `ui.page` | `View` | A host-owned frame: `.slot(PageSlot::Dialog)`, `Workspace`, `ClipEditor`, `InstrumentWindow`, `Settings`, `Import`, `Export`, `Welcome` (D35, D36) |
| `ui.status` | `View` | One item in the status bar |
| `ui.param` | `ParamEditor` | The control of a parameter that names it with `editor = "…"` |
| `ui.overlay` | `Overlay` | Marks over the app's canvas for the `.targets(..)` node types |
| `ui.lane` | `Lane` | A lane in the app's timeline |

`Draft` is the edited value of a parameter editor: `get`, `begin`, `set`, `commit`, `cancel`, `set_once`. A drag
is one undo step: `begin` at press, `set` while moving, `commit` at release.

`cx.instance::<P>()` gives an inspector or a page the placement it was opened for: `get()` returns its parameters
as `P`, `set(id, value)` changes one through the host, and `data::<T>()` reads its placement data. `cx.bound()`
tells a page what it was opened on: `Bound::Draft(&mut EditDraft<'_, E>)`, `Bound::Placement(instance)` or `Bound::None`
(section 5.10). The command context fixes the original entry type. On handoff the host
lends a draft typed for the receiving page `E`. Intersect both entries' grants and captured
scope at handoff, each restatement and commit (D119). Neither entry can choose a different
transaction principal. Use `cx.shared::<T>()` and `cx.shared_mut::<T>()` for a value inside this instance only.
Here `T: Default + 'static`. A separate entry, Job or document gets no view of that value. Jobs reach
authorized panels through scoped progress and store deliveries (section 5.14).

**A tool and panel can exchange a typed session record.** Declare one versioned
`SessionRecord<T>` with `T: Data + Default` and a host binding. For example, define
`const LINES: SessionRecord<Measurements> = SessionRecord::canvas("lines", 1)`. Register it once with
`.record(LINES, &["ruler", "measurements"], &["ruler", "measurements"])` on the package builder.
The lists are writers then readers. Require every writer to be a declared reader. `SessionRecord<T>` is a copyable declaration key. It contains no value or authority. The canvas is a live host binding shared by the tool and the panel for
that view. Never infer a binding from focus or accept an arbitrary canvas ID from the guest.

| Surface | Operation |
|---|---|
| `cx.record(LINES)` | The admitted, read-only snapshot for this invocation. Gives `value()` and a host `revision()`. An authorized new binding starts at the type's default. No synchronous host read during drawing. |
| `cx.update_record(LINES, revision, value)` | Stage an owned replacement in this reply. On success the host compares binding, grants and revision before commit. One staged change per key per call. Returns `()` and reports the outcome on the next turn. No guest code runs during publication. |
| `cx.watch(Topic::Record(LINES.id()))` | Coalesced invalidation for admitted readers of this record. Include the updated snapshot on the next turn. Every interaction drawn from it is tagged with the revision by the host. Reject stale events before dispatch. An overlay declaring the record as an input is invalidated automatically. |
| `cx.record_result(LINES)` | Return `Option<Result<()>>` once on the next turn to its writer. A stale revision gives `Conflict` and a fresh authorized snapshot. Preserve the new value and ask the user to retry. Never replay a positional delete by index. |

The manifest lists the schema, IDs and roles. Reject mismatched versions, undeclared writers, incompatible
bindings and oversize values (`session.record`). Recheck input provenance at send and delivery
([permissions §6](permissions.md)). Drop all copies on binding loss. Keep persistent data in the store or
a placement. This API has no role in collaborative `shared@1` widgets.

For a placement editor, check `Bound::Placement(_)` before calling `cx.instance::<P>()`. It returns
`None` for a missing or incompatible binding. The typed instance supplies `id() -> PlacementId`,
`get() -> P`, `set(id, value) -> Result<()>` and `set_data<T: Data>(&T) -> Result<()>` for its declared value. On this page `set` stages a typed parameter under
`common::OwnData`. Use the same installation and digest on both entries. Never resolve a
page in a newer default package for an older placement. Host controls use `ui.bound(Bind::param_of(&placement, id))` on the same pending
values. Only the host can commit. See [example (k)](sdk-examples.md) and [UI §8](ui.md).

**Bindings and view services (D119).** `Bind::Draft(id)` and `Bind::Placement(id)` are page arguments.
The associated constructors `Bind::param(id)`, `Bind::param_of(&placement, id)`, `Bind::prop(node, prop)`
and `Bind::free(id)` return typed control targets, never page arguments. Check property targets and
placement ownership at bind and commit. A free tool handle routes to the tool. A free processor handle
uses `.free(id)` and `Handles::drag`. A host-opened unbound page sees `Bound::None`.

| View call | Contract |
|---|---|
| `cx.first_turn() -> bool`, `cx.size_class() -> SizeClass` | First build only, then the current `Compact`, `Regular` or `Wide` class. Calling the latter subscribes to class changes |
| `cx.after(ms)`, `cx.every(ms)` | Declare one-shot or repeating wakeups keyed by mount and call site. Rebuilding the same declaration does not duplicate or postpone it. Observe `ui.timer` (100 ms minimum period). No wake gives user activation |
| `cx.projection::<P>() -> Option<&P>` | Borrow the host's declared slot projection for this turn. With `slots::INFO_BODY` and `common::SelectedNames`, `InfoProjection::selected_name() -> Option<&str>` exposes the single selected name, empty for no or multiple selection. Withhold the projection on failed access |
| `cx.tap(spec: Tap<K>) -> Option<TapFrame<'_, K>>` | Subscribe to a declared `Tap::viewer()` or `Tap::audio_bus()` under `Taps` and `media::Frames` or `media::Samples` respectively. Borrow only this turn's delivered buffer. `None` means no frame. Recheck the source for every delivery |
| `cx.images().put(key, data) -> Result<ImageHandle>` | Upload `ImageData` to this mount. Check format, stride and size before copying. Return `TooLarge` for excess bytes. Replace the old version only on successful publication |
| `cx.open_page(page, bind) -> Result<()>` | A view can request an independently admitted placement page on a fresh user action. Only a command hands off a command draft. `cx.close(result)` requests dismissal of an unbound page. It cannot accept a host decision or commit a bound edit |

The source fixes `K`. Only a viewer tap exposes `.size(256).format(TapFormat::Rgba8)` and a
`pixels() -> &[u8]` frame with packed RGBA rows. Only a bus tap exposes `samples() -> &[f32]` in
the offered bus layout. Both accept `.max_hz(30)` within `ui.tap.rate`. Reject a mismatched payload
before dispatch. The host supplies the exact source and drops old deliveries. Never tap private drafts.
Use `ImageData::rgba8`, `r32f` or `rgba16f` with width, height and a packed slice for uploads.
`ImageHandle::asset(path)` refers only to a packaged asset. See [UI §4.6](ui.md#46-images-textures-and-frame-taps).

A panel's pending edit belongs to the mount. Use these methods only in a docked panel, with the ordinary
transaction access bounds. The host refuses an ineligible slot. Command drafts use `LivePreview` (§5.10).
A bound page uses `cx.bound()`. No second pending transaction is available inside it.

```rust
impl<E: View> ViewCx<'_, E> {
    pub fn stage(&mut self, label: impl Into<Text>, build: impl FnOnce(&mut Tx<'_, E>) -> Result<()>) -> Result<()>;
    pub fn has_pending(&self) -> bool;
    pub fn commit_pending(&mut self) -> Result<()>;
    pub fn cancel_pending(&mut self) -> Result<()>;
}
```

`stage` replaces the private candidate from its captured base. A failed restage invalidates it.
Commit consumes one fresh Apply action bound by the host to the displayed candidate, its transaction base and its independent action generation. Recheck target and access at commit. Undo, redo, cancellation or a relevant selection or mount change can retire it even if the same revision returns. A stale action gives `Conflict`. Cancel is idempotent for the addressed candidate.
Observe `Topic::Pending` for accepted stages, replacements and automatic invalidation. [UI §8.2](ui.md#82-staged-preview-in-a-panel)
shows the three distinct actions. These methods give no new document access.

A view shows a host render with the `Preview` widget (D78). Display grants the view
no pixels. Match `cx.preview_entry("soft-light")` in the view. On `Ok(entry)` use
`PreviewSource::Entry(entry)` for an unplaced Processor on a [bound preview target](ui.md#39-preview). Resolve the local
entry ID in the admitted view snapshot. The opaque `EntryRef` expires with that binding.
Return `Unsupported` for an unavailable target or kind and `Denied` for lost authority.
A panel cannot choose arbitrary source nodes or activate a disabled sibling.

```rust
pub struct Preview {
    pub source: PreviewSource,
    pub overrides: Overrides,
    pub region: Option<Rect>,
    pub scale: f32,
}

pub enum PreviewSource {
    Placement(PlacementId),
    Child { placement: PlacementId, node: ChildId },
    Entry(EntryRef),
    Stack(NodeId),
    Item(NodeId),
    Plan(FamilyPlan),
}

impl Overrides {
    pub fn none() -> Self;
    pub fn set<T: ParamValue>(&mut self, id: ParamId<T>, value: T);
}

impl Ui<'_> {
    pub fn preview(&mut self, preview: &Preview) -> Response;
}

impl View3d {
    pub fn show(&self, ui: &mut Ui<'_>, camera: &Camera3d, build: impl FnOnce(&Graph<'_>, &Draw) -> Result<()>)
        -> Response;
}

impl<E: Entry> ViewCx<'_, E> {
    pub fn preview_entry(&self, id: &str) -> Result<EntryRef>;
    pub fn seek(&mut self, time: Time) -> Result<()>;
}
```

| Call | Does | Needs | Errors |
|---|---|---|---|
| `ui.preview(&preview)` | Shows the host's render of a placement, an active child on its bound page, an entry's output, a stack, a library item or a typed export plan. `overrides` are parameter values that apply to the preview only, set with `Overrides::set(id, value)`; `region` and `scale` choose the part shown | no media grant to display | The host shows a placeholder for unavailable or stale sources. `Response` carries no private failure detail |
| `cx.stage(label, build)` in a panel | Private until commit, cancel, binding loss or document change | The staged operations' own access | `Denied`, `Conflict`, `TooLarge` |
| `view3d.show(ui, &camera, build)` | Shows the view's own `draw@1` render: the closure builds a graph of draw steps and the host renders it into the view (`view3d@1`) | `Req<View3d>` and `Req<Draw>` together (D78). No such pair in MaterialCraft or TextureCraft | `Unsupported`; `TooLarge` past the draw limits of 5.1.3 |
| `cx.seek(time)` | Moves the main viewer's playhead from a panel (D98) | none: the user's view state, not the document | `OutOfRange` |

An overlay is passive: it has no hits, no capture and no keys. A mark region may carry a tooltip the host draws.
Editable points belong to a tool or to `interact@1`, never to `ui.overlay`. Rules: the View row of [limits §3](limits.md#3-one-call-by-shape); a
turn is two passes at most; a view that fails shows the host's error card with a reload button. The complete
example is (i).

### 5.13 `tool.pointer`

A tool takes over the pointer in the app's canvas: a gradient tool, a warp pin tool, a measure tool, a brush.

```rust
pub trait Tool: Entry {
    fn gesture(&mut self, cx: &mut ToolCx<'_, Self>, g: &Gesture<'_>, tx: &mut GestureTx<'_, Self>) -> Result<()>;
    fn hover(&mut self, _cx: &mut ToolCx<'_, Self>, _g: &Gesture<'_>) {}
    fn overlay(&mut self, _cx: &ToolCx<'_, Self>, _view: &Viewport, _marks: &mut Marks<'_>) {}
    fn key(&mut self, _cx: &mut ToolCx<'_, Self>, _key: &KeyPress) -> KeyFlow {
        KeyFlow::Pass
    }
}

pub enum PointerEvent { Hover, Press, Move, Tick, Release }

pub struct Hit { pub node: NodeId, pub contour: u32, pub index: u32, pub part: Part }
pub enum Part { Body, Anchor, HandleIn, HandleOut, Segment(f64) }

pub enum StrokeTarget { Layer, Mask, Channel, Selection }
pub enum AppState { Foreground, Background, Brush }

impl ToolPicks {
    pub fn surface(&self, at: Point2) -> Option<SurfaceHit>;
}

impl BrushPicks {
    pub fn hit(&self, index: usize) -> Result<Option<SurfaceHit>>;
}

pub struct SurfaceHit {
    pub node: NodeId,
    pub part: PartId,
    pub topology: MeshRevision,
    pub position: Point3,
    pub normal: Vec3,
    pub uv: Point2,
    pub tile: u32,
}
```

`Params` are the tool options, shown in the app's options bar. A `Gesture` has a `phase()` (`Begin`, `Update`,
`Commit`, `Cancel`), the `event()` that caused the call, the pointer samples in the tool's space, `start()`, `latest()`,
`hit()`, `target()` and the modifier keys. For an ordinary gesture the tool restates its whole change from base on each update.
For ordered stroke chunks follow the append rule below. In either case the host replaces the previous preview, so a dropped update cannot leave a half-applied edit. At `Commit`
the last restated change becomes one undo step. `GestureTx` has the transaction methods of section 7.3, limited to
`E::Access`. `Viewport` gives the zoom, the visible rectangle and `map(from, to)` between spaces.

| Part of the contract (D81) | Call | Notes |
|---|---|---|
| Hover | `hover(cx, g)`, where `g.event()` is `PointerEvent::Hover` | The pointer moved with no button down. Coalesced to one call a frame; no transaction. For highlights, cursors and previews under the pointer |
| Part ids on hits | `g.hit()` gives `Option<Hit>` | Which part of a path the pointer is on: `Anchor`, `HandleIn`, `HandleOut`, or `Segment(t)` with the parameter along it; `Body` for anything else |
| Named stroke targets | `.strokes(&[StrokeTarget::Layer, StrokeTarget::Mask])` on the builder; `g.target()` in a gesture | The tool paints on the layer, a mask, a channel or the selection, whichever the user has active among those it declared. `tx.stroke(&samples)` sends samples to the host's paint engine on that target |
| Ticks | `g.event()` is `PointerEvent::Tick` in `gesture` | Sent at up to `tool.ticks` (60 Hz) while a button is down and the pointer rests, so an airbrush keeps building up |
| Surface query | `cx.require::<Pick3d>().surface(at)` | Tool pick under a screen point, `None` off the surface. The `Pick3d` marker resolves to `ToolPicks` or `BrushPicks` by context. Only the tool can choose a point |
| App state | `cx.app_state(AppState::Foreground)`, `cx.set_app_state(topic, value)`, `cx.watch(Topic::AppState(topic))` | Reads and sets the app's foreground colour, background colour and active brush. Tool state, not document state: no permission. Operations `common::AppState` and `common::SetAppState` |

Use `.cursor(Cursor::Crosshair)` and `.snap(SnapPolicy::points().guides())` on a tool. The policy can
also include `.grid()` and `.pixel()`. The host supplies snapped `g.start()` and `g.latest()` in the
declared space, including the release position. `cx.viewport()` gives the current map. A tool's
`cx.instance::<P>()` returns the captured compatible placement, if any. `placement.node()` names its
admitted layer for `Space::Layer(id)`. Use `Space::BoundLayer` in parameter declarations and marks
relative to the current placement. Reject it without an admitted layer. `tx.set_param(id, value)` targets only the captured
placement under `common::OwnData`. A Cancel requires no writes. For `tx.stroke(&samples)` submit each
ordered chunk once. The host stages the complete stroke from its retained prefix ([UI §5.5](ui.md)).

Brush stages follow section 5.6. A tool may be admitted in a show with `Req<Show>` or `Opt<Show>` (section 5.16).
Errors: an error from `gesture` cancels the gesture and restores the base. Rules: the Tool row of [limits §3](limits.md#3-one-call-by-shape).
Canvas controls use the [UI §4](ui.md) vocabulary. A `HitShape::rect(rect)` defines a local hit region
with a stable u32 ID. A `CanvasEvent::Click` names that ID. A path `Hit` serves a different purpose.
Use `Cursor::Crosshair` for the measuring tool. Its panel uses `Cursor::Pointer` and `.click()`
with `Role::Button` on a removable bar. See (i) and [UI §4](ui.md) for the event and drawing calls.
With `.samples(Samples::Latest)` the tool gets one coalesced update per frame; with `Samples::All` it gets every
sample, for brushes and pens.

### 5.14 `job` and placement data

A job is long work with progress and cancel: analysis, tracking, a solve, a bake, a library scan, a batch.

```rust
pub trait Job: Entry {
    fn run(&mut self, cx: &mut JobCx<'_, Self>, args: &Self::Params) -> Result<JobEnd>;
}

pub enum JobEnd { Done, DoneWith(Report), Partial(PartialResult) }

impl<E: Job> JobCx<'_, E> {
    pub fn progress(&mut self, fraction: f32, text: impl Into<Text>);
    pub fn checkpoint<T: Data>(&mut self, cursor: &T) -> Result<()>;
    pub fn cursor<T: Data>(&self) -> Result<Option<T>>;
    pub fn target(&self) -> Option<Placement>;
}
```

A command or view calls `cx.start_job::<J>(id, &args) -> Result<JobHandle>` with the declared
Job's parameters. For example, declare `.starts_jobs(&["analyse"])` on the caller. Validate
`J::Params` against the named entry before authorizing its arguments. The Job needs its
own approval and stays within the caller's effective scope.
A `FileRef` argument needs a [broker handoff](permissions.md#starting-a-job) naming the Job.
A direct host action such as a verified `Button` with `action = "job-id"` can start an independently
approved run. A request needing that action returns `NeedsUser`. The handle confers no extra access.

A Job is
a sequence of units (D58). A checkpoint closes a unit. Returning `Done` or `DoneWith(report)` closes the final unit, including
its transaction if any. For a [trial adoption](document-api.md#private-formula-trials),
`Done` ends guest work and hands the final transaction to the host for review before
publication. A read-only checkpoint may save a cursor without publishing placement data.
Acquire the target again after every checkpoint, including in an uninterrupted run (D106).
All inputs the segment could read must allow [local recovery](permissions.md#job-units-pause-and-resume)
before a guest cursor can persist. A one-time read alone cannot support a resumable checkpoint.

| Part | Rule | Limit | Error |
|---|---|---|---|
| Unit | Start a fresh budget. Open at most one transaction with `cx.doc().edit(..)` | [`job.unit`](limits.md#3-one-call-by-shape) and `draft.bytes` | See §8.1 for the exhausted resource |
| `cx.checkpoint(&cursor)` | Ends the unit, inside the author's loop: the units of an uninterrupted run share one call into the entry (D106). Commits the unit's transaction into the run's undo group, so one run is one undo step. Saves the cursor, releases leased handles and starts a fresh unit budget | `job.cursor` (1 MiB) | `Denied` for ineligible retention, `TooLarge`, `Cancelled`, `Paused`, `Conflict` when the source stamp changed |
| `cx.cursor::<T>()` | Read once, at the start of `run`. `Ok(None)` only on a first run. Resume yields `Ok(Some(cursor))` from the last checkpoint. A decode failure invalidates the segment before any new effects. A resume is a user action: always a new instance, fresh handles, starting at the cursor. Reopening a document never resumes a Job (D24) | none | `WrongType` when the saved cursor does not decode as `T` |
| `cx.progress(fraction, text)` | Updates the host’s progress row. Exempt from `call.host_calls` only | Call it at least once a unit | none |
| Total | A Job that keeps checkpointing has no total call or time cap. `job.elapsed` (10 minutes) bounds each unit, first and last included, even while waiting | `job.concurrent` (2) Jobs run per installation. More wait in the queue | `Timeout` |
| Pause and cancel | The user may pause or cancel at any unit. Pause saves at the next checkpoint. Cancel first discards the open unit. Commit first keeps it even if the checkpoint returns `Cancelled`. Propagate with `?`. Only paused or interrupted Jobs with eligible checkpoints offer Resume | `job.parked` (5 minutes) for a parked question | none |
| End | `Done`; `DoneWith(report)` shows a `Report` in the host's place for messages; `Partial(result)` identifies prior committed results only. On cancel offer Keep or undo the group. No further publication or resume | none | none |

Retirement can end delivery without another guest turn. The host records whether
a checkpoint committed even when no acknowledgement arrived. A debugger reconstructs
[the recorded invocation](tooling.md#7-debugging) before showing a later unit.
A running Job has its own instance, so the package's panels stay live. A panel can observe an
admitted run through `Topic::Job(handle)` (§7.4) or a separately authorized store partition
(§8.5). The Job's `cx.shared` stays private.

```rust
impl Job for Analyse {
    fn run(&mut self, cx: &mut JobCx<'_, Self>, _args: &()) -> Result<JobEnd> {
        let mut next = cx.cursor::<u64>()?.unwrap_or(0);
        loop {
            let clip = cx.target().ok_or_else(|| Error::user(t!("analyse.no-target")))?;
            let frames = clip.frame_count();
            if next > frames {
                return Err(Error::new(ErrorCode::Conflict, t!("analyse.changed")));
            }
            if next == frames {
                cx.progress(1.0, t!("analyse.progress"));
                return Ok(JobEnd::Done);
            }
            let page = match cx.media().frames(&clip.input(), next..frames)? {
                ReadState::Ready(page) => page,
                ReadState::Pending => return Err(Error::new(ErrorCode::NotReady, t!("analyse.retry"))),
                ReadState::Empty | ReadState::Missing => return Err(Error::user(t!("analyse.missing"))),
            };
            let rows = page.iter().map(|frame| self.measure(frame)).collect::<Result<Vec<Row>>>()?;
            cx.doc().edit(t!("analyse.label"), |tx| self.append(tx, &clip, next, &rows))?;
            next += rows.len() as u64;
            cx.progress(next as f32 / frames as f32, t!("analyse.progress"));
            if next == frames {
                return Ok(JobEnd::Done);
            }
            cx.checkpoint(&next)?;
        }
    }
}
```

**Batches.** With `Req<Batch>` an importer, exporter, command or Job works over an item list (`batch@1`; D99,
X-005). `batch.items()` gives the list. `batch.receipt(item, outcome)` reports the entry's
processing result for that item. Only the broker can issue [file outcomes](#file-outcomes). On resume the host skips confirmed
completions and reconciles uncertain deliveries first. Headless batches require current,
separately approved coverage. An eligible recorded answer can supply a value. An unanswered
question ends that item with `AnswerMissing`. Missing required user interaction yields `NeedsUser`.

**Placement data** is how the result of a job reaches a pure Processor (D32, D59). A placement may carry one
typed, versioned value and any number of named blobs. Session entries of the same package write them in a
transaction. The Processor receives them as inputs, so they are part of the cache key and of the saved document.

```rust
impl<E: Entry> Tx<'_, E> {
    pub fn set_placement_data<T: Data, I>(&mut self, placement: &Placement, value: &T) -> Result<()>
    where
        E::Access: Has<common::OwnData, I>;
    pub fn placement_blob<I>(&mut self, placement: &Placement, name: &str) -> Result<BlobWriter<'_>>
    where
        E::Access: Has<common::OwnData, I>;
}

impl BlobWriter<'_> {
    pub fn write_page(&mut self, bytes: &[u8]) -> Result<()>;
    pub fn finish(self) -> Result<BlobId>;
}

impl Blob {
    pub fn len(&self) -> u64;
    pub fn read(&self, range: Range<u64>) -> Result<Bytes>;
}

pub enum DataState { Fresh, Stale(StaleReason), Missing }
pub enum StaleReason { Relinked, UpstreamChanged, Retimed }
```

| Side | Call | Limit | Error |
|---|---|---|---|
| Registration | `.effect("stabilise", Stabilise).data::<TrackData>().blob("solve")`; add `.source_keyed()` when the data is indexed by source time | none | A build error when `T` is not `Data` |
| Target | `cx.target() -> Option<Placement>` in a job or command; `cx.instance::<P>()` in a view: the `Placement` the entry was started for | none | `None` when started with no placement |
| Write the value | `tx.set_placement_data(&placement, &value)?` | `placement.value` (16 MiB) | `TooLarge`; `Denied` for a placement of another package |
| Write a blob | `tx.placement_blob(&placement, "solve")?`, then `write_page` per page and `finish`. Content-addressed: equal pages are stored once. A new blob of the same name replaces the old one at commit | `blob.page` (1 MiB) a page; `blob.bytes` (4 GiB) a blob; `data.document` (1 GiB) of blobs a package a document, which the user may raise | `TooLarge`; `Quota` |
| Read in a session | `placement.data::<T>()?`, `cx.blob(name)?.read(range)?` in `JobCx`, `CommandCx`, `ViewCx` and `ToolCx` | `blob.page` (1 MiB) a read | `OutOfRange`; `NotFound` |
| Read in a Processor | `cx.data::<T>()` in `PlanCx`, `PrepareCx` and `RunCx`; `g.blob(name, range)` binds a blob range as a buffer input of a step; `cx.blob(name)` in `PrepareCx` only for a preloaded complete input declared via `.blob(name)` on an audio entry | `span.bytes` (64 MiB) for a bound range | `None` when no value is set; a plan error for a range past the end |
| State | `cx.data_state()` in `PlanCx`, `PrepareCx` and every session context | none | none |

A [placement writer](persistence.md#named-placement-blobs) must finish in the same draft.
The SDK may group sequential pages per span. Check the unit's remaining host calls, memory,
inline draft and storage quotas independently. `finish` seals a candidate only. A failed
write or discarded draft leaves the previous binding intact.

Stored analysis survives ordinary editing (D61). The value and the blobs are keyed by source time and carry a
source stamp the host writes: the rendition fingerprint, the source range and the time map.

| Edit | Effect on the data |
|---|---|
| Split | The placement is copied and both halves share the blobs |
| Trim, slip, move | Still `Fresh` |
| Retime | `Fresh` when the entry declared `.source_keyed()`; otherwise `Stale(Retimed)` |
| Relink, or a change upstream of the placement | `Stale(Relinked)` or `Stale(UpstreamChanged)` |

`plan` reads the state and decides: use the data, pass the input through, or draw a notice. The host badges a
stale placement. A changed source stamp gives `Conflict` and leaves the last checkpoint intact.
An unchanged stamp still requires a current target, authority and admitted resources.

**Own data and own frames** (D60). Two operations cover what an entry does to the placement the user put it on.
Neither is a consent family: an entry that declares only these shows one plain line at install ("Analyses the
layers you apply it to") and needs neither `document.edit` nor `media.read`.

| Operation in `type Access` | Allows | The gate checks |
|---|---|---|
| `common::OwnData` | Writing placement data, blobs, published parameters and parameter values on placements of this package | The target generation, package digest and installation still match the binding |
| `common::OwnFrames` | Reading the frames of the inputs bound to its own placement, in order: picture frames with `cx.media().frames(&input, range)`, audio sample frames with `cx.media().samples(&input, range)` | The same checks as `OwnData` plus the input binding at delivery. A page is at most `span.bytes` (64 MiB) |

A `Placement` also gives `node()`, `span()`, `frame_count()`, `frame_duration()`, `params::<P>()` and `input()`,
the media the placement processes. Anything else in the document needs the operations of section 7.6. The
complete example is (h).

#### Bound audio clip

For `clip@1` (D122), `JobCx::clip_map(&placement) -> Result<ClipMap>` requires `common::OwnFrames`
and the active target. `PrepareCx::clip_map() -> Option<&ClipMap>` borrows the same immutable projection
for a placed clip effect. Other effect placements receive `None`. A required map the host cannot reproduce
prevents prepare. A Job without the binding gets `Denied`. No map grants a media handle.

- `ClipMap` carries the bound input's sample rate, ordered disjoint half-open source frame ranges,
  destination span, [TimeMap](document-api.md#72-timeline) and local beat mapping for that span, if
  available. Map destination to source in rational time before rounding for sample access. Preserve
  discontinuities, repeats, freezes and reverse segments. Refuse an unsupported curve or required missing
  beat clock. Check the entire projection against `span.bytes` and account for it before arm.
- Scan `cx.media().samples(&placement.input(), span)` in increasing **source** order within those ranges.
  Read a repeated interval once. Reject a page spanning an excluded gap. A new analysis starts a new scan.
  For random lookup build a source-keyed index in private placement data or blobs under `common::OwnData`.
  In prepare, bind only the resident subset required for playback. Use a prepared rendition or refuse live
  playback when it cannot fit. Recheck the map and source stamp at commit even for source-keyed results.
- Split a reverse clip across an excluded gap. An old scan cannot commit to either new owner. Each owner
  can reference the covered analysis, never read the other's unbound input. A second track needs explicit
  scope. See the [audio workflow review](needs/checks/audio-contract.md) for remaining edit gaps.

### 5.15 Hooks

A hook reacts to something that happened, to time passing, or to a moment that needs a verdict.

```rust
pub trait HookEvent: 'static {
    type Payload;
    type Action: Data;
    const MAX_ACTIONS: usize;
}

pub trait EventHook<Ev: HookEvent>: Entry {
    fn on(&mut self, cx: &mut HookCx<'_, Self>, event: &Ev::Payload, reply: &mut Reply<'_, Ev::Action>) -> Result<()>;
}

pub trait TimerHook: Entry {
    fn tick(&mut self, cx: &mut HookCx<'_, Self>) -> Result<()>;
}

pub trait CheckHook: Entry {
    fn check(&mut self, cx: &mut HookCx<'_, Self>, moment: &Moment) -> Result<Verdict>;
}

pub enum Verdict { Allow, Warn(Vec<DocFinding>), Block(Text, Vec<DocFinding>) }
```

Events are marker types from a closed list in `craft::hook::events` (`Opened`, `Saved`, `Exported`,
`SelectionChanged`, `AssetMissing`, `Render`, …) and, for one app's events, in `craft::app::<app>`. One entry
listens to one event (D99, X-010): `.on("relink", events::AssetMissing, Relink::default)`. A package that wants
three events registers three entries.

Opening a document runs nothing (D24). `Opened` is delivered at the first admitted demand of a session: the first
time the user's own action makes the host call an entry of the package for that document (D99, X-011). It is not
delivered on open, on reload or in the background.

An event may define a typed, bounded reply (D19): an ordered list of actions from that event's own vocabulary,
which the host validates and applies in order. An event with no vocabulary has an empty action type, so nothing
can be pushed.

```rust
impl EventHook<player::StepEntered> for LoopSection {
    fn on(
        &mut self,
        cx: &mut HookCx<'_, Self>,
        step: &player::Step,
        reply: &mut Reply<'_, player::Action>,
    ) -> Result<()> {
        let p = cx.params();
        if step.frame == p.last && step.rounds < p.repeats {
            reply.push(player::Action::SetRounds(step.rounds + 1))?;
            reply.push(player::Action::GoTo(p.first))?;
            reply.push(player::Action::Play)?;
        }
        Ok(())
    }
}
```

`craft::app::anicraft::player` defines `StepEntered` for an explicit Test Movie binding.
`Step` carries a single-use opaque continuation, the addressed occurrence, scene and zero-based
local `frame: u32`, and `rounds: u32` initially zero. The example uses u32 first, last and repeats.
`Action` is closed to `GoTo(u32)`, `Play`, `Stop` and `SetRounds(u32)`, a typed assignment to that
binding's loop variable. GoTo queues a new entry for settlement after the list. The host validates
the whole list, including the frame and remaining budgets, before applying it to private player state.
A failed step cannot consume a repeat. No authoring, Job, storage or media calls. Apply the stricter
`player.reply` aggregate and stop that player operation on a miss. A fresh invocation
has only the event projection and pinned parameters. See [player ordering](apps/anicraft.md#test-movie).

| Hook | Budget | On a miss |
|---|---|---|
| `EventHook<player::StepEntered>` | [Shared limits](limits.md) `player.reply` and `player.step` across the entire operation | Discard the private operation and pause that player |
| Other `EventHook`, `TimerHook` | The Hook notify row of [limits §3](limits.md#3-one-call-by-shape): 50 ms of work, 250 ms elapsed, 16 host calls | Drop the event for this entry. Count only attributed overruns toward `call.overruns` (3) |
| `CheckHook` | `hook.check.each` (250 ms) for one check; all checks of one event share `hook.check.total` (2 s) (D99, X-012) | The moment's policy decides: allow with a warning, or block |

A hook with no view open needs the `background` permission, derived from registering `every` or an event marked
background. A `hook.check` returns `Allow`, `Warn` or `Block` inside its deadline and makes no edits. A check the
host consumes before an irreversible action (a send, a publish) gets no transaction and no question. Handling must
be idempotent. A reload drops pending events for retired bindings. It cannot replay an earlier action in a new generation. Errors: an error is logged and counted.

### 5.16 Elements

An element is a document object the plugin defines: a connector, a dimension, a callout, a live field, a chart.
The document stores its properties; the plugin renders them. It runs like a Processor: pooled, pure, no host
calls.

```rust
pub trait Element: Entry + Sync {
    fn render(&self, cx: &ElementCx<'_, Self>, data: &Self::Params, out: &mut Rendition<'_>) -> Result<()>;
    fn edit(
        &self,
        _cx: &ElementCx<'_, Self>,
        _data: &Self::Params,
        _event: &ElementEvent,
    ) -> Result<Option<Self::Params>> {
        Ok(None)
    }
}

pub enum Target { Screen, Print, Plot }
```

`Rendition` is one display list with a target (D20; D99, X-038). `cx.target()` is `Target::Screen` by default.
The host asks again with `Print` or `Plot` when it needs device-precision vectors, line weights and plot styles
with no screen-only marks, and only from an entry registered with `.renders(&[Target::Print, Target::Plot])`; an
element that does not register them has its screen list used for all three. Text is laid out by the host after
`render` returns, so geometry that depends on a text box is anchored to it: `label.frame()` is a rectangle the
host fills in after layout.

```rust
impl Element for Callout {
    fn render(&self, _cx: &ElementCx<'_, Self>, data: &CalloutData, out: &mut Rendition<'_>) -> Result<()> {
        let label = out.text(&data.text, TextStyle::body(), data.at);
        let frame = label.frame().inflate(6.0);
        out.path(Shape::rounded(frame, 4.0)).fill(Ink::Surface).stroke(Stroke::new(1.0, Ink::Text));
        out.line(frame.nearest(data.target), data.target).stroke(Stroke::new(1.0, Ink::Text));
        out.snap_point("tip", data.target);
        out.grip("tip", data.target).bind(Bind::param(CalloutData::TARGET));
        out.fallback(Measured::of(label).text(&data.text));
        Ok(())
    }
}
```

| `Rendition<'_>` | Does |
|---|---|
| `path`, `line`, `text`, `image` | Display-list items with fill, stroke and ink. Paint is a colour role (`Ink::Text`), a colour, or a named ink: `Ink::named("Varnish")`, `Ink::spot(name, tint)` (D93) |
| `grip(name, at)` | A handle the host draws and drags; bound to a property or reported to `edit` |
| `snap_point(name, at)` | A named point other objects can snap and attach to |
| `hit(region)`, `.tooltip(text)` | A region the host tests for selection and tooltips, with no call |
| `fallback(measured)` | `Measured`: size, ascent, descent, baseline and accessible text, saved so a host without the plugin lays the element out (D99, X-035) |

`ElementCx` gives `scale()`, `audience()`, `target()` and `resolved(&node_ref)`, the bounds and anchors of a
referenced node. `edit` turns a grip drag or a text edit into new properties; the host commits them as one undo
step. `element.chart` uses `Chart`, whose `render` also receives the `Series` with their stable roles; the host
keeps the last good data when a source is unavailable. Bind through a host placement.
`Chart` has no guest `edit` or insert operation. Only a validated native mark mapping can
carry host overrides through refresh. Errors: `Error::invalid` shows the measured fallback with a
badge.

```rust
pub trait Widget: Entry + Sync {
    type Record: Data + Default;

    fn render(&self, cx: &ElementCx<'_, Self>, data: &Self::Params, out: &mut Rendition<'_>) -> Result<()>;
    fn act(
        &self,
        cx: &ElementCx<'_, Self>,
        data: &Self::Params,
        event: &ElementEvent,
        mine: &mut Self::Record,
    ) -> Result<()>;
    fn show(
        &self,
        _cx: &ElementCx<'_, Self>,
        _data: &Self::Params,
        _event: &ShowEvent,
        _mine: &mut Self::Record,
    ) -> Result<()> {
        Ok(())
    }
}

#[derive(Default)]
pub enum PublicChoice {
    #[default]
    Empty,
    Pick(ChoiceId),
}

pub enum ShowEvent {
    Visit { visit: VisitId },
    Reveal { visit: VisitId, build: RevealId },
}

pub struct EntityId { pub node: NodeId, pub generation: u32 }
pub enum EntityState { Live(NodeId), Dangling }

impl Entity {
    pub fn id(&self, node: NodeId) -> EntityId;
    pub fn resolve(&self, id: EntityId) -> EntityState;
}
```

| Part | Contract | Needs |
|---|---|---|
| Widget records (D134) | Only `act` and admitted `show` can update `mine`. A changed value commits once for the acting editor. `cx.records::<Self::Record>()` yields live `(AuthorId, &Record)` pairs in canonical key order. Reading the map in an action adds its digest to the commit preconditions. The host omits deleted records. IDs are local pseudonyms | `.widget(id, w)` and `Req<Shared>` for replication |
| Public tally | Set `type Record = PublicChoice` and register `.widget(id, w).choices(question, options)` with a plain question and a fixed list of `(ChoiceId, PlainText)`. The host supplies `ElementEvent::Choose(ChoiceId)` or `ElementEvent::ClearChoice` on an explicit action. `act` may return only that choice or clear respectively. `show` cannot cast a vote. The host independently validates every record and owns the total, including on inert peers. No arbitrary data type can claim this profile | `Req<Shared>`, offered `public-choice@1` record profile |
| Show events | `Widget::show` receives each admitted event once. In a widget, chart or object render, `cx.show_event() -> Option<&ShowEvent>` borrows the current state for this element. Outside a show or without a binding it is absent. A pointer tool gets admission to its audience's input stream only | `Req<Show>` or `Opt<Show>` (`show@1`) |
| Entity ids | An id with a generation. A saved `EntityId` resolves to the live node, or to `Dangling` after the node was deleted or replaced, so a dimension never attaches to the wrong geometry | `Req<Entity>` (`entity@1`) |

The opaque `VisitId` and `RevealId` support equality within one audience and run. Neither
orders slides nor resolves a node. On revisit allocate a new visit, even for the same slide.
At reveal the visit is unchanged. Drop a reply after the captured event retires. Repainting
and reconnecting read current state without repeating `show` or its record write. See
[DeckCraft](apps/deckcraft.md#show-identity-and-reuse) for private and public delivery.

### 5.17 Assets: entries without code

An asset entry is a file and a few lines of `Craft.toml`. No Rust, no Wasm, no permission. There are nineteen
kinds. Each file is at most `package.member` (256 MiB).

| Kind | File | Kind | File |
|---|---|---|---|
| `asset.preset` | `.toml`, packed as `.craftpreset` (section 4.6) | `asset.theme` | `.toml` colour roles |
| `asset.lut` | `.cube`, `.3dl` or `.csp` | `asset.workspace` | `.toml` panel layout |
| `asset.palette` | `.toml` colour list with ink names | `asset.keymap` | `.toml` shortcut table |
| `asset.gradient` | `.toml` stop list | `asset.shader` | `.wgsl` (section 6.3) |
| `asset.brush` | `.toml` plus tip image | `asset.dictionary` | `.txt` word list |
| `asset.pattern` | `.png` or `.svg` | `asset.snippet` | `.toml` text with fields |
| `asset.template` | The app's own document file | `asset.macro` | `.toml` recorded steps |
| `asset.model` | Inference graph and weights in the `craft-nn-1` profile | `asset.locale` | `.toml` messages |
| `asset.mesh` | 3D geometry in the `mesh` layout, with optional timed sequences | `asset.bank` | [Versioned TOML index](persistence.md#bank-index-version-1) of instrument or effect presets |
| `asset.font` | A font file registered by the host for the session. Code resolves it through `cx.fonts()` | | |

```toml
[[asset]]
id = "teal-orange"
kind = "asset.lut"
file = "assets/teal-orange.cube"
name = "Teal and orange"

[[asset]]
id = "upscale"
kind = "asset.model"
pack = "models/upscale.craftmodel"
name = "Upscale"
```

| File a package or a user handles | What it is |
|---|---|
| `.craftpreset` | The canonical packed form of one preset: parameters, optional state, optional stages (section 4.6) |
| `.craftmodel` | A model pack: weights too large for a package member, at most `model.pack` (4 GiB), installed beside the package and validated against `nn.profile` (`craft-nn-1`) (D66) |
| `.craftlicence` | A licence file the user adds in the Plugins window. The host verifies it offline; the entry reads the result with `cx.entitlement()` (section 8.7) |

An `asset.model` carries a graph and weights for use only through `inference@1` (sections 5.1.5 and 6.6); 3D geometry is
`asset.mesh` (D83). An `asset.shader` is a complete effect, generator or transition written as one WGSL function
with its parameters declared in `Craft.toml`. It is the shortest way to ship a GPU effect. Example (b) is one.

List each consumption in `[[entry.<id>.models]]` with `asset`, `required`, ordered `inputs` and `outputs`,
and applicable `image` mappings, `edges` and `helpers` ([example](sdk-examples.md#local-model-variant)). Every required asset
needs `Req<Inference>`. For optional use check both `cx.optional::<Inference>()` and `model(id)` before
offering that feature. Preserve the selected model on a saved use. Absence cannot change a saved render.

## 6. Compute for authors

[compute.md](compute.md) is the reference for the runtime. This section is what an author needs.

### 6.1 Which path

| The effect is | Path | Runs | Agreement |
|---|---|---|---|
| A combination of standard operations | Graph | Host kernels, fused, on CPU or GPU. No plugin code per pixel | Bit-exact for finite CPU outputs, tolerance on GPU |
| Custom per-pixel maths that suits a GPU | Shader | The same WGSL on a qualified hardware or software device | Tolerance |
| Custom maths that must be exact, or loops that depend on data | Kernel | The package's Wasm with SIMD on render threads | Exact |
| A trained model in the `craft-nn-1` profile | Inference | Qualified GPU or deterministic CPU (`inference@1`) | Float tolerance with exact discrete results |
| An existing native library | Native | A qualified helper. Graph nodes require a fallback image. A native-only entry may lack a portable variant | Declared per variant |

Start with host kernels where they express the operation and meet the required agreement.
Check what the slot admits and where the next consumer needs the result. A plan can mix paths.
Keep related passes together to avoid extra transfers. Budget each CPU/GPU crossing, including
the final sink, and count device work across all tiles. A plan stays within `plan.graph`
(64 inputs, 512 nodes, 2,048 edges and 8 streams) and `shader.passes` (16 custom shader nodes).

The [earlier measurements](research/performance-review.md#which-measurements-survive)
cannot rank these paths. Use [matched runs](compute.md#comparison-protocol) with production
guards. Check independent outputs for the [coverage graph](roadmap.md#what-the-video-comparison-must-show)
and custom entry. Include staging, validation, helper transfers and time to the same usable result.

### 6.2 The graph and the host kernel library

Every kernel is a method on `Graph` that takes images and plain values and returns an image. Library version 1:

| Group | Methods |
|---|---|
| Arithmetic | `add`, `add_scaled`, `multiply`, `mix`, `arithmetic`, `channels` |
| Compositing | `blend`, `composite`, `mask`, `matte_levels`, `light_alpha` |
| Blur and filter | `blur`, `directional_blur`, `radial_blur`, `zoom_blur`, `bilateral`, `median`, `guided`, `convolve`, `dilate`, `erode`, `edges`, `distance` |
| Geometry | `transform`, `resample`, `warp`, `lens`, `mips` |
| Colour | `exposure`, `saturation`, `lift_gamma_gain`, `matrix`, `curves`, `brightness_curve`, `hsl_range`, `to_linear`, `to_srgb`, `transfer`, `colour_space`, `tone_map`, `lut1d`, `lut3d`, `quantize`, `dither` |
| Light | `highlights`, `add_light` |
| Keying | `screen_key`, `despill` |
| Generators | `noise`, `fractal`, `gradient`, `ramp`, `path_mask`, `text_mask` |
| Time | `flow`, `motion_vectors`, `frame_blend`, `motion_blur` |
| Analysis | `fft`, `frequency_convolve`, `histogram`, `statistics`, `components`, `flood_fill` |
| Particles and 3D | `splat`, `particles`, `sprites`, `raster3d` |
| Services | `decode_image` |

`g.blur(image, radius)` selects the [box kernel](compute.md#4-host-kernel-library) with equal
render-grid radii. `g.mix(a, b, t)` interpolates all stored components from `a` to `b`.
`add`, `add_scaled`, `multiply` and `mix` are shorthands for `arithmetic`. `exposure`, `saturation` and
`lift_gamma_gain` are shorthands for `matrix` and `curves`. Blend modes: `Over`, `Add`, `Subtract`, `Multiply`,
`Screen`, `Overlay`, `Darken`, `Lighten`, `Difference`, `ScreenHdr`. A kernel with several settings takes a struct
of plain fields (`Fractal`, `Sprites`, `Lens`), so adding a setting later does not change a signature.

Use `g.components(mask, connectivity, wrap)` for a binary mask. Choose four or eight neighbours
and wrap per axis. The result's `labels` binds directly to a Label output. Request `bounds` only
for a consumer that needs them. Use `g.flood_fill(labels, seeds, values)` for a later selection
or mapping. A float colour conversion loses label identity.

For a retime, `g.frame_blend(a, b, weight, paired, max_motion)` takes a fraction, an optional pair
`Some((g.flow(a, b), g.flow(b, a)))` with confidence, and a displacement bound in pixels. Use the
lesser confidence to mix the warped result with the ordinary dissolve ([compute §16](compute.md)).
`g.transform(src, Transform2::translate(shift))` moves content by a render-grid `Vec2`. Lower it to
an inverse sample transform. Positive motion measured in the source needs a negative corrective shift.

Lengths passed to a kernel are in render-grid pixels. Convert parameters with `cx.px` and `cx.to_pixels`. This one
habit makes an effect look the same at half resolution, at 4K and in a proxy.

### 6.3 Writing WGSL

A shader is written against one of three interfaces (D23, D96):

| Interface | Used by | Entry function |
|---|---|---|
| `image` | `g.shader(..)` passes and `asset.shader` | `fn craft_pixel(p: CraftPixel) -> vec4<f32>`, or `-> CraftTargets` for several targets. With `gpu-compute@1`: `fn craft_compute(id: vec3<u32>)` |
| `canvas` | A view's canvas (`ui.canvas`), with a required non-shader fallback drawing | `fn craft_pixel(p: CraftPixel) -> vec4<f32>` |
| `surface` | `material.node` and `paint.brush` viewport shading | `fn craft_surface(s: CraftSurface) -> CraftTargets` |

The author writes only the entry function and helpers. The build prepends the prelude and the bindings. The core
profile is the fragment function alone (D39): no compute stage, no vertex stage and no depth. `gpu-compute@1` adds
compute passes and `draw@1` adds draws of host-owned buffers (section 5.1.3).

The `surface` interface belongs to the material and paint kinds, not to `draw@1`. The host owns coverage,
geometry, lighting, depth and picks.

| `CraftSurface` field in | `CraftTargets` channel out |
|---|---|
| `position`: world position | `base_colour`, `emission`: straight linear RGB |
| `normal`, `tangent`, `bitangent`: the world-space tangent basis | `normal`: unit, tangent space, +Z out of the surface |
| `uv`: texture coordinates of the mesh chart | `height`: signed, in declared units |
| `view`: unit vector toward the camera | `roughness`, `metallic`, `occlusion`, `opacity`: `0..1` |

The channels are the entry's declared output sockets (section 5.5), in order. Where the viewport cannot run the
shader, or it fails, the host shades with its flat material; painted maps and exports do not change.

| Prelude | Meaning |
|---|---|
| `frame` | `size`, `origin`, `scale`, `seconds`, `index`, `seed` |
| `params` | One field per parameter of the entry |
| `plan` | One field per `.set(name, value)` of the pass |
| `p.xy`, `p.uv` | Integer pixel position; position in `0..1` of the frame |
| `frame_uv(xy)` | The `uv` of a pixel position |
| `craft_load(i, xy)`, `craft_sample(i, uv)`, `craft_sample_lod(i, uv, lod)` | Read input `i` |
| `src_load(xy)`, `src_sample(uv)` | Input 0 |
| `input_size(i)` | Size of input `i` in pixels |
| `store(xy, colour)` | Write, in a compute function |
| `hash(xy, seed)`, `luma(c)`, `premultiply(c)`, `unpremultiply(c)` | Helpers with the same definition as `craft::math` |

| Parameter type | Uniform |
|---|---|
| `f32`, `Percent`, `Angle` | `f32` (fraction, radians) |
| `i32`, `u32`, `bool`, a `ParamEnum`, `Seed` | `i32` or `u32` (choice index, low 32 bits) |
| A number with `Unit::Px`, `Length` | `f32` in render-grid pixels |
| `Point2`, `Size2` | `vec2<f32>` in render-grid pixels |
| `Colour` | `vec4<f32>`, premultiplied, working space |
| `Gradient`, `Curve` | A 256-texel strip read with `params_<id>(t)` |

The validator enforces the limits of [limits.md](limits.md) section 16; `craft-ext check` reports the first one a
shader passes.

| Limit | Value |
|---|---|
| `shader.bindings` | 8 sampled textures including tables, 8 samplers, 4 write targets, 16 KiB of uniforms, 4 author storage buffers |
| `shader.loops` | 4,096 loop body entries per invocation |
| `shader.work` | 65,536 weighted operations per invocation |
| `shader.module` | 256 KiB per member, 64 functions, call depth 32 |
| `shader.asset` | 64 parameter fields and 512 px of symmetric reach for an `asset.shader` |

There is no recursion, and no derivative crosses a tile edge. An `asset.shader` uses a shorter convention so that
a file is one function (D54): `fn effect(p: vec2<i32>) -> vec4<f32>`, `fn generate(p: vec2<i32>) -> vec4<f32>` or
`fn transition(p: vec2<i32>, progress: f32) -> vec4<f32>`, with `from_load`, `to_load`, `from_sample` and
`to_sample` and `transition_reversed() -> bool` in a transition. The build wraps it in `craft_pixel`. Its `Craft.toml` table names the interface:
`interface = "image"`, `"canvas"` or `"surface"`.

### 6.4 Writing kernels

`craft::simd` wraps the `simd128` instructions of the `craft-wasm-1` profile. Nothing in it is `unsafe` to call.

| Type | Operations |
|---|---|
| `F32x4` | `splat`, `new`, `from_array`, `to_array`, `load`, `store`, `+ - * /`, `min`, `max`, `clamp`, `abs`, `sqrt`, `floor`, `ceil`, `round`, `lt`, `le`, `gt`, `ge`, `eq`, `select`, `sum`, `lane(i)`, `to_i32` |
| `I32x4`, `U32x4` | `splat`, `new`, wrapping `+ - *`, shifts, `& \| ^`, `min`, `max`, `eq`, `lt`, `select`, `to_f32`, `to_unit` |
| `Mask4` | `any`, `all`, `& \| !` |
| Functions | `pixels(row)`, `pixels_mut(row)`: a row of `[f32; 4]` as `F32x4`; `hash2(x, y, seed)`: four hashes at once |

A pixel is four floats, so one `F32x4` is one pixel and channel maths needs no shuffling. There is no fused
multiply-add: it is not in the profile, because it would break bit-exactness.

`craft::math` holds scalar functions with one fixed definition on every machine: `min`, `max`, `clamp`, `select`,
`sqrt`, `exp2`, `log2`, `pow_positive`, `sin_cos`, `hash2`, `unit`. Their polynomials are versioned with the API
and never change inside API 4.

| Avoid in a pixel loop | Cost in [research/engine-perf.md](research/engine-perf.md) | Write instead |
|---|---|---|
| `a.max(b)`, `a.min(b)`, `clamp` on `f32` | Becomes compare and select with mispredicted branches: 9.10 ms against 0.917 ms native | `F32x4::max` (0.350 ms against 0.336 ms native) or `math::max` |
| `powf`, `exp`, `ln`, `sin` from the standard library | Software routines in Wasm: `powf` took 56.68 ms against 6.51 ms native on 512 × 512 | `math::pow_positive`, `exp2`, `log2`, `sin_cos` |
| `if` on pixel data | Mispredicts on noisy data | `select(mask, a, b)` |
| `row[x]` indexing | Bounds checks block vector code | `iter`, `zip`, `chunks_exact`, `simd::pixels` |
| Hoping the compiler vectorises | Changes between compiler versions | `craft::simd`, explicitly |
| `Vec::new()` per tile | Allocator on the hot path | `cx.scratch::<T>(n)` |
| `f64` pixel maths | Half the lanes | `f32` |

`craft-ext bench` runs each kernel as Wasm and as native code and flags a kernel that misses its `bench.*` target
in [compute.md](compute.md) section 14.

| Mode | The kernel is called | Limit |
|---|---|---|
| `KernelMode::Tiles` (default) | Once per tile, in any order, on any thread | The host chooses the tile size |
| `KernelMode::Bands` | Once per full-width band, in order, for error diffusion | `span.bytes` (64 MiB) a band |
| `KernelMode::Frame` | Once for the whole frame | `span.bytes` (64 MiB) a buffer; an entry may declare up to 1 GiB |
| `KernelMode::Items` | Once per page of a list input, for particles | `span.bytes` (64 MiB) a page |

An instance has `call.memory` for its shape ([limits §3](limits.md#3-one-call-by-shape)): 128 MiB for a Processor in preview. An entry that needs
more declares `needs.memory_max` in `Craft.toml` (section 3.4), up to `memory.declared` (4 GiB for Processors, Jobs and
audio), and the host admits it against `memory.pool` or refuses the placement with the reason. A buffer past
`span.bytes` returns `TooLarge`.

### 6.5 Native variants

Declare exact target triples in `Craft.toml` under `build.native`, for example
`["x86_64-unknown-linux-gnu", "aarch64-apple-darwin"]`. A [native variant](native.md#one-package)
uses the same entry contract and runs only in a qualified desktop helper after separate
`native` approval. A native-only entry stays visible but unavailable elsewhere.
Describe that entry in a [static row](tooling.md#the-abi-contract-for-non-rust-guests).
The native shim supplies four runtime exports. For a dual entry reuse the portable description.
Qualify each implementation independently for the same slot before claiming interchangeability.

For an image accelerator register `k.native_tile("denoise", denoise_tile, Agreement::Tolerance)`.
Declare `g.native("denoise").input(src, reach).run_or(fallback)`. Require the independent
preview image for that node. The checked plan rejects an absent or incompatible fallback.
Mark the substitution. It cannot turn a failed render into successful delivery or authorize
a runtime switch. See [failure rules](compute.md#13-failure).

| Limit | Value | Raised by |
|---|---|---|
| `helper.memory` | 512 MiB per helper, a 64-bit process | `native.helper_memory` in `Craft.toml`, admitted against `memory.pool` |
| `helper.threads` | 1 worker | `native.helper_threads`, up to half the cores, at most 8. All workers share the helper’s one admitted scope (D117) |
| `helper.count` | One per package per live document, plus a separate documentless slot per package | Fixed through disposal |
| `helper.failures` | 2 failed helper processes per variant per app session outside live audio quarantine that variant | Fixed |

A plugin gets no network, local service or device through a helper: those brokers are specified and refused
(D67). No foreign format hosting, scanning, wrapping or export as a foreign plugin (D163).

### 6.6 Host services

A service is work the host does better than a plugin: codecs, text, geometry, models. A Processor reaches a
service only as a plan node. A session entry calls it through `cx.services()`. Audio processors use `craft::dsp`.

| Service | Gives |
|---|---|
| `fft`, `resample`, `rate`, `convert` | Transforms and conversions of buffers |
| `decode_image`, `encode_image`, `decode_audio`, `encode_audio`, `decode_video`, `encode_video` | The host's codecs |
| `shape` | Text shaping and layout with the app's fonts |
| `raster`, `boolean`, `offset` | Path rasterising, path booleans, path offset |
| `flow` | Optical flow between two frames |
| `infer` | Running a model of the package from session code (`inference@1`), within `nn.nodes` (16,384), `nn.tensor` (1 GiB) and `nn.time` |
| `random` | A seeded stream with the same definition as `cx.rng` |

#### Local model service

Only `command`, `job`, `text.checker`, `text.completion` and `doc.checker` with the extension and an
offered call phase can submit a request. A provider limited to returning proposals without calls has
no route. The service uses the existing operation table. All successful and failed requests count against
`call.host_calls`. Keep payloads in bounded spans or host handles.

```rust
impl Services<'_> {
    pub fn infer(&mut self, model: &Model, inputs: &[TensorInput<'_>]) -> Result<TensorResults>;
    pub fn transform(&mut self, helper: &str, inputs: &[TensorInput<'_>]) -> Result<TensorResults>;
}

impl TensorResults {
    pub fn shape(&self, port: &str) -> Result<TensorShape>;
    pub fn read<T: TensorElement>(&self, port: &str, start: u64, dst: &mut [T]) -> Result<()>;
    pub fn retain(&mut self, port: &str) -> Result<RetainedTensor>;
}
```

- Build named `TensorInput` values with `slice(port, shape, values)`, `frame(port, &frame)`,
  `raster(port, &source)` or `retained(port, &state)`. Accept only exact types in [compute §9](compute.md#tensor-rules-for-craft-nn-1).
  Require every input once in order. Use the declared raster transform. Refuse shape, dtype, port and
  owner mismatches before dispatch. `shape` reports actual extents including the returned count.
- `read` copies a checked element range of the logical dense result, omitting padding. Charge each
  transfer against caller memory, span, time and host-call limits. `retain` moves one named output into
  host storage for declared edges only. It cannot be read again through the result. Drop releases it.
  Model and tensor handles cannot implement `Data`. Results expire at call or unit end. Only retained state may cross an
  uninterrupted checkpoint under the same live owner. Reconstruct it on resume.
- `transform` selects an advertised, versioned descriptor by local ID. Use resample, short-time forward
  and inverse transforms, mel bands, token encode/decode, box suppression or mask contours. Include
  encoding, vocab digest and special IDs, window, hop, padding, normalization, tie order or winding as
  applicable. Pass text as checked UTF-8 bytes, tokens as integer vectors and variable results as counted
  arrays. Validate transform ports and retained edges exactly as for a graph. No implicit helper, beam
  search, transcript, edit or network. A missing required helper withholds the feature at binding.
- `Unavailable` covers missing dependencies, `InvalidArgument` bad bindings, `TooLarge` hard limits,
  `OutOfMemory` admission and `OverBudget` exhausted host calls. The engine reports elapsed expiry as `Timeout`.
  Recheck authority before returning any result. On interruption drop provisional outputs. A panel can request a Job under §5.14.

Two services have their own calls on every session context (D91):

```rust
impl<E: Entry> SessionCx<'_, E> {
    pub fn recognise(&mut self, raster: &RasterSource) -> Result<Vec<Word>>;
    pub fn fonts(&mut self) -> Fonts<'_>;
}

pub struct Word {
    pub text: String,
    pub bounds: Quad,
    pub confidence: f32,
    pub line: u32,
    result: RecognitionId,
    ordinal: u32,
}
```

| Call | Does | Needs | Errors |
|---|---|---|---|
| `cx.recognise(&raster)` | Text recognition: words with boxes and confidence | Offered where the host has a recognition model; the raster comes from a read the entry is already allowed (section 7.9) | `Unsupported`; `TooLarge` past `nn.tensor` (1 GiB) |
| `cx.fonts()` | `Fonts`: `installed()` pages face descriptors, `resolve_id(id)` returns exact, missing or substituted with the actual `FontId`, `resolve(&query)` and `matching(&query)` give font handles, `metrics(&font)` and `outline(&font, glyph)` give metrics and glyph outlines, and `register(asset)` makes an `asset.font` of the package usable for the session. Math layout is the plugin's own work over outlines and metrics | none | `NotFound`; `InvalidArgument` for a font file the host refuses |

Contrast and other picture statistics are `cx.stats` (section 7.9).

### 6.7 Caching and determinism

The host may cache plans and results under the keys in compute §10, partitioned by exact authority generation. The host rechecks admission at fill and handoff, including for warm results. Authors declare observable inputs and follow R8. The host constructs the key.

| Rule | Reason |
|---|---|
| Read only what the context gives | Anything else is missing from the key |
| Random numbers only from `cx.rng(stream)` or `hash2` with `cx.seed()` | Same frame on every machine and every run |
| Use absolute pixel coordinates, never tile-relative ones | Output must not depend on tiling |
| Do not branch on `cx.quality()` for layout | Preview and export run the same plan |
| Do not read the plan's `time()` unless the look changes with time | A plan that ignores time is cached across frames |

Bit-exact, written E: for the same key, finite CPU outputs have the same bits across qualified machines, tile layouts and thread counts. NaN payloads are unspecified. CPU graph nodes and Wasm kernels use E. Tolerance, written T: GPU output agrees
with CPU output within `compute.agreement` (a maximum normalised error of 0.001 and an RMS of 0.0001). Audio uses
`audio.agreement` (−120 dBFS between engines) instead. The render path is a project setting; the host never falls
back silently from one to the other in the middle of an export.

## 7. Document access

[document-api.md](document-api.md) is the reference for the model, the wire and every family. This section fixes
how an author reaches it.

### 7.1 Three levels

| Level | What | Works in | Feature |
|---|---|---|---|
| Common node model | Nodes with ids, types, names, bounds, parents, selection, a catalogue | Every app | none |
| Families | Typed views for one kind of document: motion, timeline, image, vector, text, table, audio, graph, scene, page, cad, catalog | Apps that offer the family | `doc-<family>` |
| App commands | One app's own operations, generated from its registry | That app | `app-<app>` |

### 7.2 Reading

`cx.doc()` returns a `Doc<'_, E>`: a cheap view of one snapshot. Everything read through it is consistent. Every
read that can return many rows is paged (D57): a page costs one host call, and building the query and walking a
delivered page cost none.

```rust
#[derive(Projection)]
struct Named {
    #[prop(common::NAME)]
    name: String,
}

let doc = cx.doc();
let mut page = doc.query().of_type(common::LAYER).project::<Named>()?;
loop {
    for row in page.iter() {
        self.names.push(row.name.clone());
    }
    match page.more()? {
        Some(next) => page = next,
        None => break,
    }
}
```

Projections cannot contain `NodeId`. Use `page()` for editable results. Pin each retained ID before
advancing or dropping its page. The pin lasts at most to the end of the call. A Job checkpoint also
expires these leases. See [document API §3](document-api.md) and examples (g) and (j).

```rust
impl<'c> Query<'c> {
    pub fn project<T: Projection>(self) -> Result<Page<T>>;
    pub fn page(self) -> Result<Page<Node<'c>>>;
}

impl<T> Page<T> {
    pub fn iter(&self) -> impl Iterator<Item = &T>;
    pub fn len(&self) -> usize;
    pub fn more(&mut self) -> Result<Option<Page<T>>>;
    pub fn pin(&self, id: NodeId) -> Result<()>;
    pub fn collect_all(self) -> Result<Vec<T>>;
}
```

| Read | Gives | Limit | Errors |
|---|---|---|---|
| `query.project::<T>()` | `Page<T>` of plain values: `T` derives `Projection`, each field a typed property. No handles, so rows may be kept as long as the entry likes. A scalar such as `project::<String>()` needs one unambiguous selected field | `query.page.rows` (4,096 rows or 1 MiB) a page | `TooLarge` for one row past the page: project fewer fields |
| `query.page()` | `Page<Node<'_>>`: handles, for edits and `get` | `query.page.handles` (512) a page. Fetching the next page releases the handles of the last one, except those kept with `page.pin(id)` | `StaleHandle` on a released handle |
| `page.more()` | The next page, or `None`. A continuation is used once | `handles.live` (65,536) live handles a session | `StaleSnapshot` when the snapshot is gone |
| `page.collect_all()` | All remaining rows, with automatic pinning for leased results, or an error | `query.collect_all` (4,096 rows) | `TooLarge`: page instead |
| `doc.batch()` | [Independent reads](engine.md#93-batching) in one crossing. Each read consumes one `call.host_calls` unit even on refusal | `query.batch` (64 reads) and remaining call allowance | `TooLarge` for the group size, `OverBudget` for the count |

| Type | Main calls |
|---|---|
| `Doc<'_, E>` | `revision`, `root`, `active`, `own`, `node(id)`, `save_link(id)`, `resolve_link(&link)`, `selection`, `selection_in(domain)`, `query`, `catalogue(kinds)`, `assets(folder)`, `convert(time, clock, round)`, `transform(from, to, at)`, `batch`, `edit`, one accessor per enabled family |
| `Node<'_>` | `id`, `ty`, `revision`, `parent`, `children`, `child_slot(slot, ty)`, `references(edge)`, `get(prop)`, `at(prop, time)`, `source(prop)`, `anchor(fields)` |
| `Prop<T>` | A typed property constant such as `common::NAME: Prop<String>`, `common::BOUNDS: Prop<Rect>` |
| `Selection<'_>` | `nodes`, `single`, `len`, `primary` |
| `Query<'_>` | `under`, `of_type`, `name_contains`, `has`, `equal`, `intersects`, `order`, `limit(n)`, `project::<T>()`, `page()` |
| `ReadState<T>` | `Ready(T)`, `Empty`, `Missing`, `Pending`: for reads that may lack data (D14) |

For a durable target, `doc.save_link(id)?` emits an inert `SavedNode`. `doc.resolve_link(&link)?` gives
a freshly checked `Option<Node<'_>>` in the current call. Never save the original handle with a row.
[Document API §2](document-api.md#2-the-common-node-model) defines identity and expiry. The [Finder panel](ui.md#142-dock-panel-with-a-searchable-virtual-list-that-edits-the-selection)
uses `common::Names` for the whole-document name query, `common::SetSelection` for selection and
`common::SetVisible` for the writable `common::VISIBLE: Prop<bool>` on hosts offering that property.
`ListSource::doc(query).text(common::NAME)` supplies a virtual list of names. A list bound to durable
objects stores `ListSelection<SavedNode>` on the view. Its `explicit_keys() -> Result<&[SavedNode]>`
returns the picked links. This is separate from the call-scoped document `Selection<'_>`. Reject unexpanded
selections. Resolve the links in the action's authorized snapshot. `tx.select(domain, targets)` replaces
that domain's selection. Use `tx.adjust_selection` with `SelectionEdit::Add` or `Remove` for a delta
under the same operation and scope ([document API §9](document-api.md#9-selection-focus-and-invocation)).

`ui.filter(field: Prop<String>) -> ListFilter` draws a host search box and returns an opaque `ListFilter`
([UI §3.3](ui.md#33-inputs)). `ListSource::doc(query).filter(filter)` binds it to a host list source, and the
host matches it against the named text field. The host keeps the draft, preedit, commit and query. Typing costs
zero guest turns, and no view turn carries the query. A Filter has no event. On a filter change the host
refilters, clears the list selection and retires row actions, so the plugin sees only the selected row keys.
`.filter(..)` exists only on `ListSource::doc`. A guest source or custom search logic uses `ui.search` instead.
The Finder panel's preedit test is in [UI §14.2](ui.md#142-dock-panel-with-a-searchable-virtual-list-that-edits-the-selection).

Family reads return pages the same way: `doc.motion()?.selected_keys()?`, `doc.text()?.runs(range)?`,
`doc.page()?.print_facts()?`.

For a setting that must travel with a workbook or document, declare
`common::ReadData` and `common::SetData` separately. Construct a logical
`DataKey::new("report-options")?` within `wire.key`. Read `doc.data(None, key)?`
as `ReadState<Bytes>`. Stage `tx.set_data(None, key, Some(bytes))?` in the edit
that creates the report. A missing value argument deletes the key. For a node,
supply its admitted handle as owner instead. The host derives the entry and
digest namespace and applies [bag quotas and copy rules](persistence.md#10-plugin-owned-data-on-nodes-and-documents)
before commit. Preserve data on undo and reopen. A new digest cannot read a
previous version's values by guessing the key. Save no handles or grants.

### 7.3 Transactions

All edits go through one atomic transaction. The app validates it and records one undo step with
the given label. Here `Target` is `doc::Target` for existing and staged nodes. An element's
`element::Target` selects a rendition and cannot address a node.

```rust
let doc = cx.doc();
let mut page = doc.selection()?.nodes().page()?;
let mut renames = Vec::new();
loop {
    for node in page.iter() {
        page.pin(node.id())?;
        renames.push((node.id(), format!("Item {:03}", renames.len() + 1)));
    }
    match page.more()? {
        Some(next) => page = next,
        None => break,
    }
}
if !renames.is_empty() {
    doc.edit(t!("rename.undo"), |tx| tx.set_many(common::NAME, &renames))?;
}
```

```rust
impl<'c, E: Entry> Tx<'c, E> {
    pub fn create(&mut self, ty: TypeId, place: Place) -> Result<Made<NodeId>>;
    pub fn child(&mut self, parent: Target, slot: SlotId, ty: TypeId) -> Result<Made<NodeId>>;
    pub fn duplicate(&mut self, id: NodeId, place: Place, mode: CopyMode) -> Result<Made<NodeId>>;
    pub fn duplicate_tree(&mut self, roots: &[NodeId], mode: CopyMode) -> Result<IdMap>;
    pub fn move_to(&mut self, id: NodeId, place: Place) -> Result<()>;
    pub fn translate(&mut self, id: NodeId, delta: Vec2) -> Result<()>;
    pub fn delete(&mut self, node: impl Into<Target>) -> Result<()>;
    pub fn set<T: Field>(&mut self, node: impl Into<Target>, prop: Prop<T>, value: T) -> Result<()>;
    pub fn set_many<T: Field>(&mut self, prop: Prop<T>, values: &[(NodeId, T)]) -> Result<()>;
    pub fn link<T: NodeField>(&mut self, node: impl Into<Target>, prop: Prop<T>, to: Target) -> Result<()>;
    pub fn select(&mut self, domain: SelectionDomain, targets: &[SelectionTarget]) -> Result<()>;
    pub fn adjust_selection(&mut self, domain: SelectionDomain, edit: SelectionEdit, targets: &[SelectionTarget]) -> Result<()>;
    pub fn require(&mut self, revision: Revision) -> Result<()>;
}

pub struct Place { pub parent: Target, pub slot: SlotId, pub position: Position }
pub enum CopyMode { Deep(CopyOptions), Linked, Local }
pub struct CopyOptions {
    pub nested: bool, pub footage: bool, pub depth: Option<u32>,
    pub outside: OutsideLinks, pub expressions: ExpressionLinks,
}
pub enum OutsideLinks { Keep, Reject }
pub enum ExpressionLinks { Rewrite, Keep }
```

`Made<T>` is a handle usable later in the same transaction. `place` says where a copy goes and `CopyMode` says
what it carries. All modes copy owned children. `Local` keeps source links, `Linked` preserves the
linked-item relation and `Deep(options)` follows the specified reference edges once per distinct object
through the named depth, or all depths for `None`. Apply both outside and expression policies to every
instance path. Reject incomplete rewrites. `tx.child` addresses a unique fixed child in the draft.
`NodeField` accepts direct and optional node links only. Clear an optional link with `tx.set` and
`None`. A read-only parent requires the motion edit below (D127). `duplicate_tree` copies several roots at once and returns an `IdMap` from each
source id to its copy, so references inside the copied set point at the copies and the originals are never
redirected (D71).

A list edit changes many targets in one call and is one step of the draft (D57):

| List edit | Changes | Family |
|---|---|---|
| `tx.set_many(prop, &values)` | One property on many nodes | common |
| `tx.timeline()?.extract(sequence, &targets, &spans)` | One reviewed ripple over original sequence spans. `Propose` in a checker fix or edit in a private draft. Resolve all linked and synced effects before commit | [timeline](document-api.md#72-timeline) |
| `tx.timeline()?.retime(clip, map)` | Checked document `timeline::TimeMap` over the existing span. `doc.timeline()?.map(clip)` and `source_at(clip, at)` report the mapping and source state. A raster `TimeMap` only samples pictures | timeline |
| `tx.keys_set(target, &keys, mode)` | Insert, upsert or replace a span. Return `Vec<Made<KeyId>>` in input order for `SelectionTarget::DraftKey` | motion |
| `tx.keys_shift(&keys, delta)`, `tx.keys_scale(&keys, pivot, factor)`, `tx.keys_remove(&keys)` | Move, retime or remove listed keys, keeping ids, values and flags | motion |
| `tx.rows_write(&rows)` | Rows of typed values or formulas, as one block | table |
| `tx.move_rows(&rows, before)` | Whole rows, with their formatting | table |
| `tx.items_patch(&items)` | Properties, keywords and versions of catalogue items | catalog |
| `tx.refresh_links(plan)` | Reviewed field and style changes on existing file-linked ranges | text |

| Rule | Limit | Error |
|---|---|---|
| A draft holds a bounded number of steps; a list edit is one step whatever its length | `draft.steps` (1,000) | `TooLarge` |
| Inline values are charged by bytes. Raster and blob content is passed by reference and not counted | `draft.bytes`: 8 MiB in a Command, View or Tool; 64 MiB in a Job unit | `TooLarge` |
| The app validates every row of a list; no prefix commits | none | The app's error with the failing index |
| A list cannot pass a lock, a membership check or the gate of its underlying operation | none | `Denied`, `Locked` |
| `require(revision)` | none | `StaleRevision` when the document moved on |

Other transaction calls live where they are used: `set_placement_data` and `placement_blob` in section 5.14,
`apply_preset` in 4.6, `set_param` in 5.1.8, `bind_streams` in 5.9, family edits in 7.7, `enqueue` in 7.10.

If the closure returns an error, nothing is applied. If the app rejects a step (a locked layer, a constraint), the
whole transaction fails with that error. Staging is local: steps are recorded in the plugin and sent once. A command, a view turn, a gesture or a Job unit has one transaction. In a view action, the edit uses the original settled action’s displayed base and may commit only while that action’s independent generation remains current. A transaction and a file write are separate (D26): files are staged through the broker and published after the transaction commits, with an outcome per file.

### 7.4 Watching

A view or hook learns about change by topic, not by polling.

```rust
if cx.watch(Topic::Selection).changed() {
    self.rows = load_rows(cx)?;
}
```

| `Topic` | Fires after |
|---|---|
| `Selection`, `Document`, `Time`, `Tool` | The admitted selection, committed projection, playhead or active tool changed |
| `Recalculated` | GridCraft settled the captured workbook generation. Read `cx.changes().calculation()` for its optional stamp. Resync requires a fresh read |
| `Node(id)`, `Prop(id, key)` | One node or one property changed |
| `Instance` | The placement a view was opened for changed, including its data state (section 5.14) |
| `Pending` | The panel's private candidate changed or was discarded while the mount stayed admitted |
| `Shared` | An instance-local `shared_mut` value changed |
| `Record(id)` | `SessionRecord::id()` supplies the opaque `RecordId`. An authorized named session record changed (D117) |
| `App(topic)` | A declared app-specific notification under its offered read scope |
| `AppState(state)` | The app's foreground colour, background colour or active brush changed (section 5.13) |
| `Job(handle)` | An observed run reported progress, paused or ended. Recheck the [observation right](permissions.md#who-can-observe-a-result) on notification and on `cx.job(handle)`. Control requires separate approval |
| `Render` | An authorized run changed (§7.10) and `cx.render_events()` drains the `RenderNotice` records (section 7.10) |
| `Store(scope)` | The current authorized store partition changed (§8.5) |

This table is the complete public topic set. [Filter](document-api.md#4-watch-committed-changes)
by current audience and scope before coalescing. Hidden edits cannot wake a reader. A view gets one turn after a visible transaction, whatever its size. A watch holds at most
`watch.pending` (256) undelivered changes, then one resync notice. `cx.changes()` returns the `ChangeSet` since the
view's last turn, for a view that updates incrementally.

### 7.5 App commands

Each app publishes a registry of its own commands. The kit generates bindings from it: one module per app, one
function and one operation type per command.

```rust
use craft::app::effectcraft::{self, layer};

if cx.app::<effectcraft::App>().is_some() {
    cx.doc().edit(t!("rig.undo"), |tx| {
        let null = layer::new_null(tx, layer::NewNull { comp, name: "Control".into() })?;
        tx.motion()?.parent(target, Some(null.layer.into()), true)
    })?;
}
```

Here `target` is a layer target. Declare the motion parent edit too. Use `None` to detach and
`false` to preserve local values instead of compensating the world pose.
Generated host Jobs return `JobTicket<T>`. In a later session call `ticket.status(cx)?` yields
`Pending`, `Ready(T)`, `Cancelled` or `Failed(ErrorCode)` under the original entry and live grants.
A package Job started by `start_job` uses `JobHandle`. See [host operations](document-api.md#motion-host-operations).
`cx.buttons()?` pages the current entry's stored user bindings under [§9](document-api.md#9-selection-focus-and-invocation).

`layer::new_null` compiles when `Access` holds `layer::NewNullOp`. An entry that lists an app operation binds
only in that app unless the operation is wrapped: `Opt<layer::NewNullOp>` permits an otherwise valid binding and returns
`Unavailable` if the command operation is missing.

With `app-figcraft`, use `craft::app::figcraft` and the
[design operation schemas](apps/figcraft.md#checked-design-operations). Generate the final segment
in snake case and its marker in Pascal case plus `Op`. A Query takes the captured document, an Edit
takes the draft and an Action takes the foreground context. Each takes one generated argument record
named after the operation. For example, use `proto::read(doc, proto::Read { page, revision })?` to
obtain the graph and its stamp. Build `proto::Patch { expected: graph.revision, changes }`, where
`changes` contains `AddFlow`, `UpdateFlow`, `ReplaceInteractions` or `ClearPage`. Call
`proto::patch(tx, patch)?` inside `doc.edit`. After commit, a separate gesture may call
`proto::preview(cx, proto::Preview { view, flow, revision })?` with the committed revision.
Declare `(proto::ReadOp, proto::PatchOp, proto::PreviewOp)`. A read alone never starts playback.

For FigCraft still images, declare `image::PlaceOp` from the generated FigCraft module with
scoped document reads, edits and `files::Open`. Use `image::place(tx, image::Place { rows })?`
where each `image::Placement` has `target`, `stack_revision`, `file`, `stamp` and `mode` as
[specified by the host](apps/figcraft.md#checked-design-operations). Keep this app operation
distinct from the shared image family's layer and mask edits.

With `app-pdfcraft`, `craft::app::pdfcraft::ocr::align(tx, ocr::Align { page, words,
corrections })?` stages a searchable layer under `ocr::AlignOp`. Pass the complete ordered
`Vec<Word>` from `cx.recognise(&raster)?` on one admitted native page region. Each word
retains a private result identity and ordinal for this Job unit. The host checks every returned
field against its own copy before considering edits. Supply a sparse list of
`Correction { ordinal, expected, replacement }` in UTF-8. The host resolves quads and
returns the staged word count. [Recognition and release](apps/pdfcraft.md#recognition-and-release)
specifies refusal and review. No editable page reconstruction is implied.

With `app-mailcraft`, use `craft::app::mailcraft::drafts` from an explicit command.
`drafts::Preview { template, snapshot, keys, address, slots }` takes the local template
reference, a sealed `SourceSnapshot` from `cx.pick_source()?`, ordered row keys,
one column key and typed subject or paragraph slot mappings. With `PreviewOp`,
`drafts::preview(doc, args)?` prepares a private native proof and returns a scoped
proof reference. With `CreateOp`, `drafts::create(tx, drafts::Create { proof })?`
stages those same [local drafts](apps/mailcraft.md#local-drafts-and-sync) as one list
edit. The host requires current review before commit. No recipient override, raw
headers, send or queue argument. Count the expanded content against `draft.bytes`.
Reject an oversized set intact. Only a new reviewed selection can narrow the run.

With `app-notecraft`, use the generated `craft::app::notecraft` modules below.
Each function takes its context then a generated record, for example
`study::grade(tx, study::Grade { card, expected, day, rating, algorithm, due, state })?`
with `study::GradeOp`. Require scoped reads on the captured inputs. An Edit needs a
matching document edit. A foreground Action requires fresh user input. Use the
[notebook generation](apps/notecraft.md#page-identity-and-study-records) throughout.

| Operation and context | Arguments and result |
|---|---|
| `daily::month(doc, Month)` | Section, calendar, month, zone and cursor to permitted date keys and presence, including the host's captured local day. No implicit content counts. |
| `daily::open(cx, Open)` | Foreground Action on section, civil day, zone and expected index. Open an existing page. An explicit create choice with format and template also requires edit and native confirmation. Return the resulting page reference. |
| `study::cards(doc, Cards)` | Page a selected deck by cursor. Return admitted card sides with occurrence, source stamp, local schedule generation, current day and previous bounded state. |
| `study::grade(tx, Grade)` | Check the exact occurrence, learner, day and schedule generation. Stage one reviewed grade and next state under the existing placement data limits. |
| `outline::refresh(tx, Refresh)` | Page, generated block or new insertion anchor, ordered heading references and expected revision to one native linked index. |
| `ink::strokes(doc, Strokes)` | Selected group and cursor to completed stroke IDs and bounded page-point samples with pressure, optional relative ticks, time base and authorized recording anchors. Preserve the group stamp across pages. |
| `ink::replace(tx, Replace)` | Expected group, ordered selected IDs and corrected text or an offered shape with resolved endpoints to one provisional replacement. Reject unsupported shape classes. |
| `ink::seek(cx, Seek)` | Foreground Action on the selected timed stroke and recording stamp. Requires media authority. Return the resolved recording tick or `Unavailable`. |

Declare `Req<Workspace>` or `Opt<Workspace>`. In an admitted session call
`cx.workspace()?`, then `members(cursor)?` for a page of member keys, revisions, types
and permitted display fields. Use `project(key, fields, cursor)?` for a scoped value page.
For a selected UTF-8 member the projection supplies exact byte ranges, content digest
and source stamp. Missing workspace support returns `Unsupported`. This is unrelated to
a `PageSlot::Workspace` editor. See [workspace inputs](document-api.md#workspace-inputs).

With `app-craft-anything`, a Command or Job uses the generated
`craft::app::craft_anything::patch::stage(cx, patch::Stage { snapshot, files })?`
under `patch::StageOp`. Here `snapshot` is the admitted workspace stamp from
`workspace.stamp()`. Each file is `Replace { member, expected_digest, edits }`
or `Create { root, relative, bytes }`. Use ordered disjoint UTF-8 byte ranges and
replacement text against the original member. Coalesce insertions at the same offset.
A create needs an approved output root and expected absence. A replacement needs its
own exact target approval. Count all inline values against `draft.bytes`. Return a
provisional publication handle to the current invocation. The host submits the set for
review, discards it on draft failure and publishes only after any associated document
commit. Read outcomes through `cx.receipts`. A missing receipt cannot justify a retry.
No file operation is available on a checker context.

### 7.6 Typed access

`Entry::Access` is a tuple of operation types. An operation type is a zero-sized marker, one per operation in the
registry: `common::SelectedBounds`, `common::Translate`, `motion::SelectedKeys`, `files::Open`. Tuples hold up to
sixteen members and nest. Group exact operations with local type aliases. Reject duplicates after
expansion, including through nested aliases. No family wildcard can acquire new effects on a later build.

```rust
type Reads = (common::SelectedNames, common::SelectedBounds);
type Edits = (common::SetName, common::Translate);

impl Entry for Tidy {
    type Params = ();
    type Access = (Reads, Edits);
    type Ext = ();
}
```

Every gated method carries a bound of the form `E::Access: Has<Op, Index>`. `Has` is implemented for tuples that
contain `Op`. The compiler infers the index path through the tuple. For the negative case set
`type Access = Reads` and keep the translation call. Compilation must fail. The proposed diagnostic is

```text
error[E0277]: `Tidy` does not declare the operation `common::Translate`
  --> src/lib.rs:41:20
   |
41 |             tx.translate(node.id(), shift)?;
   |                ^^^^^^^^^ add `common::Translate` to `type Access` of `Tidy`
   = note: this adds the permission `document.edit`
```

`type Ext` works the same way for extensions (section 3.6). The descriptor export writes both sets to the
manifest. Permissions follow from the declarations. An unused declaration can still request access.
Review the result against the [operation rules](document-api.md#one-operation-per-effect). At run time the host's gate checks every call against the same sets, so a hand-built module
gains nothing.

| In `Access` or `Ext` | Permission |
|---|---|
| Nothing; settings; the store; `cx.entitlement()`; `ui.preview(..)`; `common::AppState`, `common::SetAppState` | none |
| `common::OwnData`, `common::OwnFrames` | none: not a consent family. One plain line at install (D60, section 5.14) |
| Document read | `document.read` for the operation's declared projection, such as the selection for `common::SelectedNames`. Never infer scope from a method name |
| A read of location, faces, contacts or rights | `document.read` with its own consent line (D15) |
| `Propose<Op>` | `document.propose` |
| `cad::ImportBody` | Host-confirmed import draft only (§5.11). No existing-body edit |
| A regular edit operation | `document.edit` |
| A write of location, people or faces | `document.edit` with the sensitive scope, shown at consent (D97) |
| `media::Frames`, `media::Samples`, `media::Pixels`, `media::Stats`, `Layers` | `media.read` |
| `files::Open`, `files::Save`, `files::Folder`, `files::Location` | `files`; the picker is the grant, and a saved location is a grant the user kept |
| `clipboard::Read`, `clipboard::Write` | `clipboard`: plain text |
| `transfer::Send`, `transfer::Receive` | `transfer` |
| `every(..)`, an event marked background | `background` |
| `.replaces(panel)` | `ui.replace` |
| A native variant | `native` |
| `net::Fetch`, `local::Connect`, `devices::Midi` | `network`, `local-service`, `devices`: specified and refused (D67). Plugins get no network. `craft-ext check` and the gate refuse an entry that lists one |

### 7.7 Family calls

Each family has a reader on `Doc` and edits on `Tx`. [Document API](document-api.md) defines the
fields. Declare `document.read` for reads and `document.edit` for edits through operation types.
A host-supplied import draft confines its declared construction operations to the reviewed import.

**Audio** (`doc.audio()?`, `tx.audio()?`). Read regions, notes and points. For samples use only
`cx.media().samples(&region.media, span)` under `media::Samples` (§7.8). Reserve `common::OwnFrames`
for a verified placement input. Declare `audio::ReadNotes` for `doc.audio()?.notes(target, span)`
and `audio::PatchNotes` for `tx.audio()?.notes(target, patch)`. Apply
`NotePatch` to a pattern or MIDI region, automate an interval, route to a bus or place an existing asset
on a track under [document API §7.7](document-api.md#77-audio). Use the [bound clip](#bound-audio-clip)
for a single placement's analysis. Creating several tracks from new sample buffers is still unavailable.

**Timeline** (`doc.timeline()?`, `tx.timeline()?`). Use the [typed methods](document-api.md#72-timeline)
for track and clip pages, map and source queries, insert, split, trim, retime, extraction and
transitions. An editor trim checks the complete ripple. Changing a processor sample map
cannot shorten a clip or edit sound.

**Motion** (`doc.motion()?`, `tx.motion()?`).

```rust
pub struct Key<T> {
    pub id: Option<KeyId>,
    pub time: Time,
    pub value: T,
    pub ease_in: Vec<Ease>,
    pub ease_out: Vec<Ease>,
    pub interpolation: Interpolation,
    pub roving: bool,
    pub label: Option<KeyLabel>,
    pub muted: bool,
}

pub struct ExpressionPlan { pub source: String, pub bindings: Vec<Binding>, pub enabled: bool }

impl<T: Field> Expression<T> {
    pub fn authored(&self) -> Result<Authored<T>>;
    pub fn evaluated(&self, time: Time) -> Result<Evaluation<T>>;
    pub fn sample(&self, times: &[Time]) -> Result<Vec<Evaluation<T>>>;
}
```

| Call | Does | Limit | Errors |
|---|---|---|---|
| `motion.keys(curve, span)`, `motion.selected_keys()` | `Page<Key<T>>` on a typed curve, `Page<KeyTarget>` across the selection. Use `page.pin_key(row)?` before advancing. Retention is batched with page retirement, never a host call per row | `query.page.handles` (512), `handles.live` | `StaleSnapshot`, `StaleHandle` |
| `motion.save_key(id)?`, `motion.resolve_key(&saved)?` | `SavedKey` and a freshly checked `Option<KeyTarget>`. Use `row.property::<T>()?` and `row.curve::<T>()?` for typed access | Same scope as the field | No rebinding by time |
| `tx.motion()?.ease_many(&patches)` | One checked list of `(KeyId, Side, Ease)` on independent manual cubic sides | One draft step | Duplicate side, wrong mode or ambiguous channel rejects all |
| `motion.contour(space, closed, &anchors)?` | An immutable `ContourValue` for a static or timed write. See [§7.1](document-api.md#keys-and-time) for key identity and correspondence | `span.bytes`, `vector.segments`, `draft.bytes` | Reject stale geometry or mismatched feather evidence |
| `motion.can_remap(layer)?`, `tx.motion()?.duration(made, frames, rate)?` | Test the actual layer, initialize a composition or placeholder in whole frames | Exact ticks | Reject invalid clock or role |
| `tx.keys_set`, `keys_shift`, `keys_scale`, `keys_remove` | List edits of keys (section 7.3) | `draft.steps`, `draft.bytes` | A missing or repeated id rejects the list |
| `motion.expression(property, instance)` gives `expr` | `expr.authored()` returns the base, the saved plan, its status and diagnostics without running it. `expr.evaluated(time)` and `expr.sample(&times)` evaluate at the pinned revision; `sample` is one host call (D70) | `temporal.samples` (32) times a call | `Missing` with a diagnostic when a bound `expr.function` is not installed and nothing is baked; never zero |
| `tx.motion()?.set_expression(target, plan)`, `clear_expression(target)`, `enable_expression(target, on)` | Sets a property's `ExpressionPlan`. `target` is a `PropertyRef`: an existing property, or `made.property(key)?`, a `DraftRef` to a property of a node created earlier in the same transaction | `param.string` (64 KiB) of source | `InvalidArgument` with source ranges |
| `tx.apply_fragment(fragment, remap)` | Applies a stored animation fragment through a typed map from its local names to targets | `draft.bytes` | `InvalidArgument` for an unmapped name |
| `tx.relink(asset, &file, expected)` | Replaces an asset's source with a picked file, checked against the old digest; needs `files` | none | `Conflict` on a stale digest; `InvalidArgument` for an incompatible replacement |

Build an `InstancePath` from `InstancePath::root(comp)` and `.through(layer)` per nesting step.
`Binding::Input` also requires an instance. Specify offsets in its named clock. Use
`Binding::Selector { index, count, incoming }` only on a text selector's amount. Read
`expr.authored()?.bake` to recover the current bake record id after reopening. See
[expression evaluation](document-api.md#expressions). Read public host effect fields through
their advertised document schema under scoped read access. Writes require the corresponding edit.
Only the owning package can access private placement data. A sealed descriptor cannot be adopted.

A plugin's function for expressions is an `expr.function` entry (section 5.8); a plan binds it by package, entry
and version. A controls entry, one that holds parameters for expressions and rigs to read and draws nothing, is a
`raster.effect` whose plan returns `g.passthrough()` (section 5.2).

**Text** (`doc.text()?`).

```rust
pub enum DataLink {
    File { location: Option<String>, item: SourceKey, range: SourceRange, digest: Digest },
    Sibling { document: SourceKey, range: SourceRange, revision: SourceVersion },
}

impl<E: Entry> Tx<'_, E> {
    pub fn link_range(&mut self, range: TextRange, link: DataLink) -> Result<()>;
}
```

A `TextRange` is a story, two directed positions, a projection and a revision. `text.selection()`,
`windows(range, context)`, `runs(range)`, `comments(range)`, `changes(range)` and `fields(range)` return pages;
`anchor(range, bias)` captures evidence and `resolve(anchor)` checks it subject to the host's mapping policy. Computed labels (list numbers, folios)
appear in the text projection and occupy no editable bytes. `tx.link_range` makes a range a host placeholder: it
stays editable and linked to its `DataLink` (D88). A file link refreshes on the user's Refresh, or unattended only
through a saved location (section 7.8). A sibling link is refreshed by the host with no plugin code.

For an [anchored rewrite](document-api.md#preserving-mixed-formatting) declare
`Propose<text::RewriteRange>` in a checker or completion provider. A direct edit
needs `text::RewriteRange` under document edit. Use `para.anchor(bytes)?` for each
piece in `tx.text()?.rewrite(target, &pieces)?`. The typed `text::RewritePiece`
variants are `Keep(TextAnchor)`, `Replace(TextAnchor, String)` and `Delete(TextAnchor)`.
Use `tx.text()?.style(anchor, patch)?` with `text::Style` or its proposal form for
an intentional style change. `text::StylePatch` takes optional face, size, fill and
tracking fields in the [fragment units](document-api.md#75-text). Omitted fields
stay untouched per run. For admitted context use `window.labels()` and
`window.destinations()` for computed labels and internal reference targets.
`finding.related(anchor)` on a `TextFinding` attaches other evidence, never edit scope.

With `text::ReadChanges`, use `doc.text()?.tracking(range)?` and `changes(range)?`.
Collect the admitted `row.id()` values within their lease. Use `page.pin_change(row)?`
before advancing if the decision needs more than one page. Pins expire with the call. A command declaring
`text::Review` can stage `tx.text()?.review(&ids, text::ReviewChoice::Reject)?`
or the corresponding `Accept` choice. The host requires a separate
[review decision](document-api.md#deciding-tracked-changes). No proposal or macro
can take that decision. With `text::Comment`, `tx.text()?.comment(anchor, body)?`
returns a draft comment ID. Resolving a thread requires `text::ResolveComment`
and `resolve_comment(id)?`. Neither operation can read private replies.

For [keyed refresh](document-api.md#keyed-range-refresh) use `doc.text()?.links(range)?` with
`text::ReadLinks` to page the permitted occurrences, current value, base and status. A completed
host-admitted file pull supplies a sealed `SourceSnapshot` via the command's source picker
`cx.pick_source()?`. Its `field(row_key, column_key)?` returns a checked `DataLink::File` for
`tx.link_range`. A snapshot conveys no access to the original bytes or other columns.
`doc.text()?.refresh(&links, &snapshot)?` takes the selected `LinkId` list and returns a
revision-bound `RefreshPlan` with paged differences. Stage `tx.refresh_links(plan)?` with
`text::RefreshLinks` as one list edit. The host resolves divergent choices and confirms the
final recomposed draft. A guest cannot supply the approvals. No receipt means no assumption
that an edit landed. Sibling updates remain host-only.

Use the generated `craft::app::designcraft::data` bindings for a
[merged edition](apps/designcraft.md#processors-providers-and-elements).
`data::preview(doc, data::Preview { template, snapshot, key, mapping, overflow })?`
requires `data::PreviewOp` and returns a detached proof. For an ordered list use
`data::merge(cx, data::Merge { template, snapshot, keys, mapping, overflow })?`
with `data::MergeOp`. Its `JobTicket` reports a new document only after final adoption.
Neither operation can start a connector or resolve an image path. The picker exposes completed
authorized pulls only. A missing input needs a separate acquisition and fresh review.

For [WordCraft letters](apps/wordcraft.md#one-letter-per-record) use the generated
`craft::app::wordcraft::mailings` module in a command. Start with the approved
`snapshot` from `cx.pick_source()?`. Its `columns()?` and `rows()?` page typed keys
and permitted values. The author may filter and sort those rows locally. A column
key also carries its schema identity.

| Call and access marker | Result |
|---|---|
| `mailings::insert_field(tx, mailings::InsertField { at, column, format })?` · `InsertFieldOp` | Insert a native template slot at a captured caret. Use a column from the snapshot and a host text, date or numeric format. Returns a draft field ID. |
| `mailings::preview(doc, mailings::Preview { template, snapshot, key })?` · `PreviewOp` | Use a committed template and one row key. Show a detached native proof with a status and permitted diagnostics. |
| `mailings::letters(cx, mailings::Letters { template, snapshot, keys })?` · `LettersOp` | Submit the ordered row keys and same committed template to a host Job. Its ticket reports one new document only after reviewed adoption. |

The template is the bound document root. Read it under `document.read`. Insertion
and new-document adoption require their respective `document.edit` scopes. These
calls cannot pick a new source internally, start printing or send mail.

**Table** (`doc.table()?`, `tx.table()?`). `rows_write` and `move_rows` are list edits. Sheets are created,
renamed and reordered with `create_sheet(book, name, place)`, `rename_sheet(sheet, name)` and
`reorder_sheet(sheet, place)`. `table.fork(&ranges)` is a Job-only snapshot of declared ranges for bulk compute;
the Job pages blocks from it, computes privately and writes the result back with one `rows_write` as one block
(D89). A stale source or a protected cell rejects the whole write with `Conflict` or `Locked`.

For `document-rows@1`, read `doc.table()?.rows(table_id)?` with `table::ReadRows` and use
`tx.move_rows(&rows, before)?` with `table::MoveRows` under the [document table rules](document-api.md#76-table).
The destination key remains stationary. Sheet creation, `rows_write` and `fork` need sheet offers.

**GridCraft worksheet operations.** Declare `table::ReadSelection`, `ReadActiveCell`,
`ReadRange`, `ReadCells`, `ReadDependencies` and `ReadSpill` as needed under
`document.read`. Each check includes the requested fields and region. A rectangle
or dependency edge cannot extend the grant. Use `table::Format`, `Fill` and
`Recalculate` under `document.edit` on the resolved effects.

Use `doc.table()?.selection()?` for the ordered
parts and `active_cell()?` for the separately admitted cell. Resolve an explicit
rectangle with `range(sheet, rows, columns)?` on the table reader using half-open,
zero-based bounds and an admitted sheet ID. `range.cell(row, column)?`
takes zero-based offsets within a captured rectangle. `cells(range, fields)?` pages
`CellBlock` projections including input, calculated status, display, number format,
merge and spill owners when declared. `dependencies(cell, direction)?` pages admitted
`Precedents` or `Dependents`. `spill(cell)?` returns the current rectangle if any.
Use `tx.table()?.format(range, patch)?`, `fill(range, input, direction)?` and
`recalculate(range)?` for the corresponding edits. A recalculation request carries no
right to change persistent calculation settings. Watch `Recalculated` for settlement.

For [native trials](document-api.md#private-formula-trials) declare `table::Fork`
and `table::Trials` under document read in a Job. Construct
`table::TrialModel { variables, objective, constraints }` from captured cells. Each
constraint pairs a cell with a cell or finite constant and a relation (`Le`, `Eq`, `Ge`).
Each `table::Candidate { key, values }` supplies a batch-local key and the complete
ordered vector of `table::Number`. The model defines the column order in every reply.

```rust
let sheet = doc.table()?;
let fork = sheet.fork(&ranges)?;
let trials = fork.trials(&model)?;
let batch = trials.evaluate(&candidates)?;
let chosen = batch.select(key)?;
doc.edit(t!("solve.keep"), |tx| tx.table()?.adopt_trial(chosen))?;
Ok(JobEnd::Done)
```

Inspect `batch.rows()` for the key, typed objective and ordered constraint operand
pairs before choosing. `select` returns a host-checked single candidate from this batch.
`table::AdoptTrial` requires a separate document edit grant and host review. It takes
no caller-provided results. Stage it alone in the final unit. Return `Done` to hand
the sealed result to the host. Only approval and revalidation complete that unit.
A checkpoint cannot publish this draft. A read-only optimizer can omit adoption
entirely. No trial handles survive a checkpoint.

**Page** (`doc.page()?`, `tx.page()?`) (D90). Use the [page methods](document-api.md#710-page)
for page, frame and visible text reads and for placement, threading and alignment.

| Read | Gives |
|---|---|
| `page.print_facts()` | Pages of objects with inks, separations, overprint, transparency, effective resolution, page boxes, fonts and colour spaces |
| `common::Structure` | The structure tree in reading order, with typed reparent, reorder, role and alt-text edits |
| `page.marks()` | Native redaction marks. Marks are applied by a host action that returns a report, never by the plugin |
| `page.measure_scale()` | The calibrated ratio of page length to real length, or `Empty` |
| `page.signing_state()` | The verification status and what the signature covers, or `Empty`. `cx.host_flow(Flow::Sign)` starts signing (section 5.10) |

**Image** (`doc.image()?`, `tx.image()?`). Use the [typed records](document-api.md#image-targets-and-planes)
and declare each generated operation in `Access` (method name in PascalCase under `image`).
Read `layers(image)`, `masks(layer)`, `selection(image)`, `channels(image)`, `plane(key)`,
`contents(layer)` and `uses(content)`. For scalar coverage use `Layout::Coverage32f`.
`StrokeTarget` is a tool registration category. A rectangular edit takes a `PixelTarget`.

| Edit | Result |
|---|---|
| `new_layer(spec)`, `new_adjustment(spec)`, `group(layers)` | A draft `Made<ImageLayerId>` usable immediately in a place or mask target |
| `new_channel(spec)`, `insert_smart_filter(layer, placement)` | Draft channel or filter id |
| `write_region(target, region, &source)`, `write_mask(target, &coverage)`, `set_mask(target, settings)`, `remove_mask(target)` | One scoped plane or mask edit |
| `replace_selection(&coverage, mode)`, `clear_selection(image, epoch)` | One selection change |
| `set_layer_props(layer, props)`, `set_frame(frame, layer_visibility)`, `resize(document, size, resample)`, `replace_contents(target, &source)` | One validated draft step |

To limit a single effect to a saved alpha, use `let channel = image.new_channel(spec)?;`
then `placement.bind_mask(name, channel)?;` and `image.insert_smart_filter(layer, placement)?;`
in that edit. The command reads and stages coverage. The receiving entry needs its own grant.
For a mask on a new adjustment, seal coverage on the intended grid and use one edit.

```rust
doc.edit(t!("mask.undo"), |tx| {
    let mut image = tx.image()?;
    let curve = image.new_adjustment(spec)?;
    image.write_mask(MaskTarget::empty_layer(curve), &coverage)
})?;
```

PhotoCraft's generated `select::subject(tx, image, source_layer, epoch, mode)` under
`select::SubjectOp` stages the [host selection](apps/photocraft.md#app-commands). It returns no pixels.

For [private image work](document-api.md#private-image-work) use `cx.pick_document()?`
(command only, optional read source) and `cx.private_image(start)?` (command or Job). Declare
`image::PickDocument`, `image::PrivateImage` and only the operations used. `ImageStart` is
`Blank(spec)`, `Copy(snapshot, Layered | Merged)`, `Picked(file, options)` or `Child(content_target)`.
`Picked` takes a live `FileRef` under `files::Open` and a host-supported read-only native
image decoder. Validate the stamp and format again before adoption. No embedded code runs. Obtain a
snapshot via `doc.image()?.snapshot()?` with `image::Snapshot`. The private object's
`doc()` exposes ordinary scoped reads and edits. `resolve(link)` remaps an admitted saved
link or returns missing. On detached images call `plan_conversion(&steps)?` then
`apply_conversion(plan)?` with `image::Convert`. Steps are `Crop`, `Flatten`, `Assign`,
`RemoveProfile`, `Convert` and `Precision` with the fields in §11. `cx.services().profiles(mode, cursor)?`
pages compatible profile ids, digests and display names under `image::Profiles`, with no paths.
Consume a detached image with `adopt_new()?` under `image::AdoptNew` or `seal()?` for a private
rendered `RasterSource` under `media::Pixels`. Consume a child with `commit_child()?` under
`image::CommitChild`. Both support `discard()`. A missing review returns `NeedsUser`.
Dropping the object discards it. No routine opens or closes a user tab by id.

**Vector, graph and scene.** Use `doc.vector()?.contours(path)?`, then `segments(contour, window)`.
Use `tx.vector()?.path(parent, init)?` or `replace(path, geometry)` for the complete edit.
Where offered, `doc.vector()?.selected_parts()?` pages explicit picks under `vector::SelectedParts`.
Use `tx.select(SelectionDomain::VectorParts, &targets)?` with `SelectionTarget::VectorPart` and
`common::SetSelection`. Read `doc.vector()?.stroke(path, row)?` with `vector::ReadStroke` and
write `tx.vector()?.stroke(path, stroke)?` with `vector::SetStroke`. Check the captured row,
geometry and topology even when replacing geometry in the same draft.
The [vector](document-api.md#74-vector), [graph](document-api.md#78-graph) and
[scene](document-api.md#79-scene) read and edit tables supply the remaining family methods.
For a session inspection read `doc.scene()?.camera(id, Some(at))?` and page
`doc.scene()?.lights(scene, Some(at))?` at the same instant. Use `tx.scene()?.lens(camera, focal)?`
only on an editable scene. A camera projection confers no processor input. Use
`tx.graph()?.connect(out, input)?` for a checked edge between compatible ports.
For a material export read `doc.graph()?.ports(node)?` in published order. A connected raster
output supplies a revision-bound `RenderTarget` for `cx.pixels` (§7.9) under `media.read`.

**CAD.** Use the [CAD family table](document-api.md#711-cad) and §5.4 geometry. Every CAD
reference carries a generation, including those read outside an `entity@1` placement.
`cad::Manufacturing` authorizes the scoped `doc.cad()?.manufacturing(scope)?` page.
`cad::SetManufacturing` declares `tx.cad()?.set_manufacturing(scope, &changes)?`.
Each change inserts, replaces or removes a keyed `cad::Datum` or `cad::ToleranceFrame`
against the expected revision. Require the read and edit grants separately. For example, update
a clearance and its referenced datum in one batch. If the datum's target splits without a unique
mapping, return `Conflict` and keep both old records. Import authority is separate (§5.11).

**Catalog**. Use `doc.catalog()?` and `tx.catalog()?` with the [nine generated methods and
records](document-api.md#712-catalog). Declare the matching PascalCase operation under `catalog`.
Use `tx.items_patch(&items)` for a list edit. Project `catalog::ITEM_LINK` and
`catalog::VERSION_LINK` as opaque saved links under scoped reads. Resolve them through
`doc.resolve_link` on the current library and verify the revision before editing. LightCraft generates `library` under its own
app module for `app.lightcraft.library@1`. Its [table](apps/lightcraft.md#applightcraftlibrary1)
gives method arguments. Use `library::develop_patch(tx, version, &changes)` and
`library::create_album(tx, spec)` for example. Each needs its generated operation ending in
`Op`. Command and Job contexts take the place of `tx` for `merge`, `backup_library` and
`add_derivative`, which return a `JobTicket` with separate publication and adoption outcomes.
`library::add_derivative(cx, &sources, staged, relation)` consumes a `DerivativeStage`
containing a sealed encoded still and a reviewed broker destination. It never takes a path or a fabricated receipt.

### 7.8 Files, clipboard, media

An entry never receives a filesystem path for I/O. With a matching live folder grant a media
field `relative_source` may show a relative display label. It cannot reopen an item. The broker hands out handles for the files and folders the user picked (D63, D64).

```rust
impl FileRef {
    pub fn name(&self) -> &str;
    pub fn len(&self) -> Result<u64>;
    pub fn stamp(&self) -> Result<FileStamp>;
    pub fn read(&self, range: Range<u64>) -> Result<Bytes>;
    pub fn snapshot(&self) -> Result<FileRef>;
}

impl FolderRef {
    pub fn list(&self, page: Option<Cursor>) -> Result<Page<FolderItem>>;
}

impl Destination {
    pub fn name(&self) -> &str;
}

pub enum FolderItem { File(FileRef), Folder(FolderRef) }
pub enum FileError { Changed, Missing, Offline, Denied }

impl Location {
    pub fn name(&self) -> &str;
    pub fn folder(&self) -> Result<FolderRef>;
}

impl<E: Entry> SessionCx<'_, E> {
    pub fn location<I>(&mut self, name: &str) -> Result<Option<Location>>
    where
        E::Access: Has<files::Location, I>;
}
```

| Call | Operation | Returns | Limit | Errors |
|---|---|---|---|---|
| `cx.files().pick_open(filter)` | `files::Open` | `Option<FileRef>`; `None` when the user cancels | none | `NeedsUser` with nobody present |
| `cx.files().pick_save(filter, name)` | `files::Save` | `Option<Destination>`: a move-only output target with only `name()`. It has no metadata, read or snapshot, so reading a save pick does not compile (X42) | none | `NeedsUser` with nobody present |
| `cx.files().pick_folder()` | `files::Folder` | `Result<Option<FolderRef>>` with a read-only content root on success or `Ok(None)` on cancel | none | `NeedsUser` |
| `file.read(range)` | `files::Open` | The bytes of that range. Nothing is copied first, and the file has no size cap | `file.read` (4 MiB) a read | `File(FileError::Changed)` when size, modification time or identity moved since the handle was made |
| `file.snapshot()` | `files::Open` | A handle to a stable private copy | `file.snapshot` (512 MiB) | `TooLarge`; `Quota` |
| `folder.list(page)` | `files::Folder` | A page of files and folders, by name | `folder.page` (1,000 entries); `folder.depth` (32 levels) | `File(FileError::Missing)`, `File(FileError::Offline)` |
| `cx.files().create(destination)` | `files::Save` | `Writer`: `write`, then `publish()`. The host streams it. Consumes the `Destination`, so a second `create` does not compile. A `Destination` replayed after its action or session, or after revocation, gets `StaleHandle` and writes no bytes (X42) | `output.file`: no cap; `disk.reserve` is kept free | `Quota` |
| `cx.location(name)`, `location.folder()` | `files::Location` | The `Location` the user saved under that name for this package in this app profile, or `None`; then its folder | none | `NeedsUser` outside a run the user started |
| `cx.clipboard().read_text()`, `write_text(&text)` | `clipboard::Read`, `clipboard::Write` | Plain text | `clipboard.text` (1 MiB) per gesture | `Unsupported` for any other format (D99, X-077) |
| `cx.media().frames(&input, range)`, `frame(&media, time, size)` | `common::OwnFrames` for a bound input, else `media::Frames` | `ReadState<Vec<Frame>>` or `ReadState<Frame>` | `span.bytes` (64 MiB) per page | `Denied` outside scope, `TooLarge` when one frame cannot fit |
| `cx.media().samples(&media, span)` | `common::OwnFrames` for a bound input, else `media::Samples` | `ReadState<AudioSamples>` | `span.bytes` (64 MiB) | `Denied` |

For a scan use `frames(&input, start..end)` with half-open placement frame indices. Advance
only by the [ready prefix](document-api.md#10-assets-and-media) consumed. Reacquire the input
after a checkpoint. For an admitted placement input, `frame(&input, time, FrameSize::Longest(n))?` returns
`ReadState<Frame>` at the requested placement time. Limit the longest edge to `n` pixels. The host
resolves the actual source tick, available as `frame.source_time()` on the same clock as
`Input::source_time`. For two ready frames `cx.services().flow(&a, &b)?.mean(region)?` returns
`[f32; 2]` in full-resolution layer pixels. Map the layer rectangle into the analysis grid and invert
that grid's scale on the displacement. Reject an empty or unsupported measurement. Never treat a
non-ready frame as a duplicate. See example (h).

A picker opens only from a command, a view or a tool, where the user is present. A handle lasts at most through
the approved action or session. A saved location supplies a fresh handle only for its reviewed run.
An unavailable operation can return `Denied` without inspecting a selector. For an admitted operation
return `StaleHandle` uniformly for absent, expired, foreign or wrong-kind handles. Only a live authorized
read can report `FileError::Changed`. Ask the user to pick again through the host.

For output declare `files::Save`. In a user turn call `cx.files().pick_output_folder()?`
for an optional create-new root. A saved output root also requires `files::Location` and
a user-started run. `cx.files().stage_folder(root, relative)?` opens a private new directory.
`stage.create(relative)?` returns a child writer. Call `child.write(bytes)?` and
`child.finish()?` for each. Only `stage.publish()?` submits the complete set for review,
returning a [provisional publication key](#file-outcomes). Enforce canonical relative components, depth, folded-name
uniqueness and confinement. Abandoning a child invalidates the stage. No child publish.

For an existing saved root declare `files::Mirror` as well. Use
`cx.files().mirror(location, run)?`, page `prior(cursor)?` over the current entry's
ledger, then stage `create(key, relative)`, `replace(previous)` or `remove(previous)`.
The key binds the immutable source occurrence and output role. The first two return
child writers. A rename creates the replacement and removes the prior object in the same
reviewed set. `publish()?` seals that set. Read removal outcomes later under the
[mirror rules](permissions.md#output). A prior record is an opaque single-use reference.
No guest chooses a run identity or passes an old filename as authority.

A saved location (D64) is a folder grant the user chose to keep, shown and removable in the Plugins window. A
`Location` parameter (section 4.2) and a document store the location's name, never authority. A recipe or a watch
that uses one runs only after the user starts it in the current session (D24). The host keeps a ledger of the
files a package wrote; a mirror may replace or delete only those.

Other clipboard formats are refused in the core and wait behind the app's offer. Moving a value to another Craft
app is `transfer` (`transfer.value`, 64 MiB, consumed once); a larger hand-off is a file the host moves (D92).
"Show in folder" is the host's button on a receipt.

For [static vector transfer](document-api.md#static-vector-transfer) the user chooses both
endpoints through trusted host UI. Declare `vector-paths@1` and `transfer::Send` with the scoped
vector read at the source. Call `cx.transfer().offer(&paths, units, tolerance)?` on ordered
`PathId` values. The host supplies the reviewed destination and returns a status receipt.
The receiving command declares `transfer::Receive` and the vector path creation operation.
`cx.transfer().receive()?` consumes its host-selected offer and returns a non-cloneable
`IncomingPaths` for this invocation. In `doc.edit` call `tx.vector()?.insert_transfer(incoming)?`.
This consumes the staged reference at the reviewed place and returns ordered draft path handles.
No raw bytes, caller-chosen replacement destination or persistent channel. A receipt reports
release separately from destination adoption. On `OutcomeUnknown` consult host activity for that
offer ID. Repeating a receipt lookup never returns paths. Undo cannot reset consumption.

### 7.9 Pixels in session code

Large pixels never travel through a draft or a reply. Session code holds a `RasterSource`: a host-owned, tiled
image bound to the caller and a revision (D77, D79).

```rust
impl<E: Entry> SessionCx<'_, E> {
    pub fn render(&mut self, graph: impl FnOnce(&Graph<'_>) -> Result<Image>) -> Result<RasterSource>;
    pub fn raster_writer(&mut self, size: Size2, layout: Layout) -> Result<RasterWriter<'_>>;
    pub fn pixels<I>(&mut self, target: impl Into<RenderTarget>, spec: RenderSpec) -> Result<ReadState<RasterSource>>
    where
        E::Access: Has<media::Pixels, I>;
    pub fn stats<I>(&mut self, target: impl Into<RenderTarget>, spec: StatSpec) -> Result<ReadState<Stats>>
    where
        E::Access: Has<media::Stats, I>;
}

pub struct RenderSpec { pub region: Option<Rect>, pub scale: f32, pub isolate: bool, pub trim: bool }

impl RasterSource {
    pub fn size(&self) -> Size2;
    pub fn grid(&self) -> RasterGrid;
    pub fn layout(&self) -> Layout;
    pub fn read(&self, region: Rect) -> Result<Tile>;
}

impl RasterWriter<'_> {
    pub fn write_tile(&mut self, at: Point2, tile: &Tile) -> Result<()>;
    pub fn finish(self) -> Result<RasterSource>;
}
```

| Call | Does | Needs | Limit | Errors |
|---|---|---|---|---|
| `cx.render(graph)` | Runs a Processor graph over sources the entry already holds and returns the result | none beyond the sources | The compute budget of the calling shape; `plan.graph` | `OverBudget`, `Unavailable` when the device is lost |
| `cx.raster_writer(size, layout)` | Tiles written by the entry. `finish` checks complete, non-overlapping coverage and finite values. `Layout::Rgba32f` by default (section 5.1.7) | none | `span.bytes` (64 MiB) a tile; `disk.reserve` is kept free | `InvalidArgument` for a short, repeated or missing tile; `Quota` |
| `cx.pixels(target, spec)` | The evaluated pixels of a node, group, frame or catalogue item. `isolate` renders the target alone over transparent black; `trim` crops transparent borders | `media.read` | `span.bytes` (64 MiB) a chunk read with `source.read(region)` | `Denied` when the result would show hidden inputs; `Pending` is a state, never black pixels |
| `cx.stats(target, spec)` | Host reductions over pinned versions and regions: histogram, mean, extrema, contrast of a sampled pair. No pixels cross | `media.read` | `probe.histogram` (1,024 bins) | `Empty` for no contributing samples |

`source.grid()` returns the actual half-open bounds in the scaled grid, signed origin, scale,
map to target, time and plane descriptors including stride, association, role and profile.
`read(region)` is local to that origin. Use the returned map even after clipping and trim.

A `RasterSource` is taken by reference by the image edits of section 7.7, by `cx.recognise` (section 6.6) and by
`g.source(&raster)` in a later `cx.render`. It is charged to document storage, not to `draft.bytes`.

### 7.10 The render queue

A Command or Job stages a queue row (D72). The host drives the render. Use the versioned
`RenderPresetRef` for frame production and `OutputPresetRef` for encoding. Each identifies
one preset and revision in its target registry. Obtain them from the respective classes of
[`queue.presets`](document-api.md#motion-host-operations) under separate read authority.
A bound exporter replaces the encoding choice only. An unrelated preset with the same title
cannot replace either reference.

```rust
pub struct RenderRequest {
    pub composition: CompId,
    pub range: Span,
    pub render: RenderPresetRef,
    pub output: RenderOutput,
    pub destination: Location,
    pub name: String,
    pub batch_row: Option<Symbol>,
}

pub enum RenderOutput { Preset(OutputPresetRef), Exporter { entry: EntryId, settings: Value } }
pub struct RenderNotice { pub stamp: RenderStamp, pub event: RenderEvent }
pub enum RenderEvent {
    Started, Progress(Ratio), Paused, Resumed, Stopped, Finished, Failed(ErrorCode),
}
pub struct RenderFile {
    pub stamp: RenderStamp,
    pub output: OutputId,
    pub file: FileId,
    pub outcome: Outcome<()>,
}

impl<E: Entry> Tx<'_, E> {
    pub fn enqueue<I, J>(&mut self, request: RenderRequest) -> Result<Made<QueueId>>
    where
        E::Access: Has<motion::Enqueue, I> + Has<files::Location, J>;
}
```

| Part | Rule | Errors |
|---|---|---|
| `tx.enqueue(request)` | Stages a queue row against the composition as the transaction leaves it. A failed transaction creates no row. Needs `document.edit` and a live saved write grant (`files`) | `InvalidArgument` for a bad range, preset class, exporter or name, `Conflict` on a changed preset revision, `Denied` for missing authority |
| Start | The host starts a queued render after the user confirms it, or inside the reviewed run of a `batch@1` | `NeedsUser` |
| Events | `cx.watch(Topic::Render)`, then `cx.render_events()`: `RenderNotice` records for this entry's submissions. A hook on `events::Render` names submitters with `.render_sources(&["queue"])`. Each route passes the [reader check](permissions.md#who-can-observe-a-result) | none |
| Reading | `doc.motion()?.queue()` pages status, progress and authorized queue outcomes. A running row cannot be edited | `StaleSnapshot` |

A terminal `RenderNotice` is the run summary. Keep its `RenderStamp` with row, run,
frozen queue version, composition revision and optional batch token even on failure before
the first output. A new attempt gets a fresh stamp. Never attach a publisher's `Receipt`
or an unbounded list to a notice. `Finished` alone cannot attest to a particular file.

With a separate queue read, `doc.motion()?.runs()?` pages admitted run records after
reconnect or row removal. Each record exposes its stamp, status and, once terminal,
`run.files()?` yields a `Page<RenderFile>` of visible outcomes. Join by stamp, output and
opaque file identity. Zero rows is valid. `Published(())` omits the publisher's delivery
details. Authorize error codes separately. Omit a row if its required fields are withheld.
Only the host can reconcile a disputed destination before a fresh attempt. For versioned idle edits and separately approved host actions see
[the queue contract](document-api.md#render-queue). No ticket or event grants media or file access.

An exporter that takes `Streams` receives picture and sound together and may return a `MuxPlan` (section 5.11). A
Processor reads rendered sound as a buffer with `sound@1` (section 5.1.5).

## 8. Shared small types

### 8.1 Errors, reports and logging

There is one error type. `Result<T>` is `core::result::Result<T, craft::Error>`.

```rust
pub struct Error { pub code: ErrorCode, pub message: Text }
```

| Constructor | Code | Use |
|---|---|---|
| `Error::user(text)` | `Failed` | The action cannot be done; the text is for the user |
| `Error::invalid(text)` | `InvalidArgument` | A parameter, a file or an input is not acceptable |
| `Error::unsupported(text)` | `Unsupported` | This app or slot cannot do it |
| `Error::new(code, text)` | any | Everything else |

| `ErrorCode` | Raised when |
|---|---|
| `Failed`, `InvalidArgument`, `Unsupported` | The entry said so |
| `MissingOperation`, `Denied` | A plan target is missing, or the gate refused a known action respectively |
| `NeedsUser`, `AnswerMissing`, `StaleAnswer` | A picker or question in a headless run; a replayed answer no longer resolves |
| `StaleHandle`, `StaleSnapshot`, `StaleRevision`, `StaleAnchor` | Something read earlier no longer exists in that form |
| `Conflict`, `Locked`, `Constraint` | The app refused a transaction, or a source stamp changed under stored data |
| `WrongType`, `OutOfRange`, `TimeRequired`, `TooLarge`, `NotFound` | A value did not fit, or a named thing does not exist |
| `OutOfMemory` | A memory reservation failed. Only the authorized host sees shared capacity (§8.5) |
| `Quota` | A store, a document's plugin data or the disk reserve is full. Include only the public limit and caller-known request size where available |
| `File(FileError)` | A broker file moved, vanished or went offline: `Changed`, `Missing`, `Offline`, `Denied` (section 7.8) |
| `Busy`, `Unavailable`, `NotReady` | A lane is busy, an operation or dependency is unavailable, or work is pending. Resolve a missing dependency before retry. |
| `OverBudget`, `Timeout`, `Cancelled`, `Paused` | Output or host-call count exceeded, CPU or wall time expired, cancellation or a confirmed Job pause respectively |
| `OutcomeUnknown` | A transfer or publish may or may not have happened |

Use the [wire registry](engine.md#76-errors-panics-and-traps) for numeric codes. Wire 18
`NeedsUserAction` surfaces as `NeedsUser`. Missing optional operation 7 is `Unavailable`.
A missing optional extension yields `None` or the documented convenience method's
`Unsupported`. A missing required operation prevents entry. See the
[denial matrix](permissions.md#denial-visible-to-the-caller). Host-only outcomes such
as `Retired` can end a call without delivery. A returned error is attributed to the guest,
even when it propagates an operation failure. It cannot instruct the host to grant, retry,
pause, quarantine or publish. Treat any displayed guest text as a scoped report.

A panic is not an error value. The engine traps it, ends the call, and the host treats the entry as failed. Author
code should not panic; `craft-ext check` warns on `unwrap`, `expect` and indexing in Processor code.

`cx.report(Report::info(text))`, `Report::warning` and `Report::error` show a message to the user in the host's
own place, attributed to the entry and visible only to the authorized audience.
`log!("tracked {} frames", count)` produces a developer line only for an admitted
[synthetic fixture](permissions.md#diagnostics-and-replay). Apply `log.rate` (200 lines a second
per entry). In a Processor it costs no host call. In `Audio::process` it writes nothing.

### 8.2 Cancellation and budgets

| Call | Where | Meaning |
|---|---|---|
| `cx.cancelled()` | Every context except audio | The result is no longer wanted. Return within `cancel.latency` (100 ms) |
| `cx.cancel()` | Session contexts | Builds the `Cancelled` error to return |
| `cx.deadline()` | `ProviderCx`, `HookCx` | The time left for this call |
| `cx.progress(fraction, text)` | `JobCx` | Progress for the host's job list |
| `cx.checkpoint(&cursor)` | `JobCx` | Ends a unit and starts a fresh unit budget (section 5.14) |

A host call made after cancellation returns `Cancelled`, so `?` unwinds a long command without extra checks.
Use the [shape budgets](limits.md#3-one-call-by-shape) and [engine fault rules](engine.md#106-failure-memo-and-quarantine).
Outside live audio the engine discards a stopped instance. Only an attributed budget overrun
counts toward `call.overruns`. An expired host queue alone cannot suspend the entry.

### 8.3 Localisation

`t!("key")` and `t!("key", count = n, name = value)` return a `Text` looked up in `locales/<language>.toml` at
display time. `Text::data(string)` wraps text that must not be translated: a file name, a layer name. Every
function that shows text takes `impl Into<Text>`, and a bare `&str` does not convert, so untranslated interface
text is a compile error. `craft-ext check` reports a key that no locale defines. Entry and parameter names come
from the keys `entry.<id>.name` and `param.<id>.name` without any code.

### 8.4 Time

| Type | Holds | Notes |
|---|---|---|
| `Time` | `clock: ClockId`, `count: i64` | Exact. Processors use the tick clock: 705,600,000 ticks per second |
| `Span` | `start`, `end` | Half-open, one clock |
| `Rate` | `num`, `den` | Frames or samples per second as a reduced fraction |
| `Round` | `Exact`, `Floor`, `Ceil`, `NearestEven` | Stated at every conversion |
| `TimeValue` | A span with a display unit | The parameter type |

`time.seconds()` gives an `f64` for maths. `a + b`, `a - b` and `a * n` on times of one clock,
`time.scale(factor, round)`, `span.steps(step)` and `doc.convert(time, clock, round)` stay exact. Drop-frame is a
label, not a different time.

### 8.5 Settings and the store

Three places hold a package's own data outside a document. None needs a permission.

```rust
pub enum Scope { User, Library, Project }

impl<E: Entry> SessionCx<'_, E> {
    pub fn settings<T: Params>(&mut self) -> Settings<'_, T>;
    pub fn store(&mut self, scope: Scope) -> Result<Store<'_>>;
}

impl Store<'_> {
    pub fn cache(&mut self) -> Part<'_>;
    pub fn index(&mut self) -> Part<'_>;
    pub fn vectors(&mut self, column: &VectorColumn) -> Result<VectorIndex<'_>>;
}

impl Part<'_> {
    pub fn get<T: Data>(&self, key: &str) -> Result<Option<T>>;
    pub fn set<T: Data>(&mut self, key: &str, value: &T) -> Result<()>;
    pub fn remove(&mut self, key: &str) -> Result<()>;
    pub fn keys(&self, prefix: &str) -> Result<Page<String>>;
    pub fn write(&mut self, key: &str) -> Result<BlobWriter<'_>>;
    pub fn read(&self, key: &str, range: Range<u64>) -> Result<Bytes>;
    pub fn usage(&self) -> Result<Usage>;
    pub fn rebuildable(&mut self, yes: bool) -> Result<()>;
}
```

| Call | Holds | Scope | Limit | Errors |
|---|---|---|---|---|
| `cx.settings::<T>()` | A `Params` struct of typed preferences. `get()` returns the approved values. Only trusted host controls commit changes | Per installation, digest, entry, app, profile and execution variant | `settings.value` (1 MiB), `settings.entry` (8 MiB and 1,024 keys), `settings.install` (32 MiB) | `TooLarge`, `Quota` |
| `cx.store(scope).cache()` | Data the entry can make again: thumbnails, decoded tables. The host may evict it at any time | One store per package, per scope | `store.cache` (1 GiB a package, never more than 5 % of free disk) | `Quota`; a `get` may return `None` after eviction |
| `cx.store(scope).index()` | Data that is kept: a library index, simulation checkpoints. `rebuildable(true)` tells the user that Clear loses time, not work | One store per package, per scope | `store.index` (256 MiB a package a library or project); `store.index.user` (256 MiB a package an app profile) | `Quota`: the host asks the user to raise the quota and states the size; `Unsupported` when the declared index pair is absent or mismatched; `Conflict` on a write bearing an older generation |
| `cx.store(scope)?.vectors(&column)` | Vector column in the kept index. `put(row, revision, &[f32])`, `remove(row)`, `nearest(&[f32], k)` return checked results. Bind both encoder pins, transforms and ports to one [space](compute.md#10-caching-and-invalidation), positive dimension and metric. Reject non-finite values and zero norm for cosine. Rank only authorized current rows by distance then stable row ID | Bound library or project, D97 applies | Shares index quota, bounded k and paged replies | `Quota`, `InvalidArgument`, `Conflict`, `Unsupported` when the declared index pair is absent or mismatched |
| `cx.shared::<T>()` | Local session state | One instance and exact live authority | `call.memory` | none |

| Rule (D65) | Detail |
|---|---|
| Scope | `Scope::User` is the user's app profile. `Scope::Library` and `Scope::Project` are the library or project the host has bound; `store` returns `Unsupported` where the app has none |
| Keys and values | Logical keys of at most `wire.key` (128 bytes): no paths, and no access to another package or profile. A value is a `Data` value, or bytes written by page with `write` (`blob.page`, 1 MiB) and read by range |
| What the user sees | Usage and quota per scope and part in the Plugins window, with Clear. `Craft.toml` states the expected index size (`store.index_expected`, section 3.4) |
| Jobs and views | A Job and a view with equivalent store bindings can exchange values. One writes and the other watches `Topic::Store(scope)` (§7.4) |
| Key lookup | The host selects the [partition](permissions.md#package-resources-settings-and-store) first. The same key in a different partition names a different value. Usage covers this partition only. [Shared capacity](limits.md#1-rules) stays in the trusted host |
| Sensitivity (D97) | Partition by app, profile and installation. Inherit the restrictions of every private input available to the producing instance. When that grant is revoked or expires, the host retires the derived data first |
| Data about people | An entry that makes signatures or embeddings of people from pixels declares it with `.derives(Derived::People)`. Such data lives only in the scoped store, is cleared with it, and leaves only through an action the user reviews. It may not be copied into settings, parameters or placement data |

A Processor has no settings call and no store: what it needs arrives as parameters, placement data or blobs. A
simulation's older checkpoints may use a host-only partition of `store.index` beyond `replay.offline` (section 5.1.5).

### 8.6 Colour, geometry and spaces

| Type | Holds |
|---|---|
| `Colour` | `r`, `g`, `b`, `a` as `f32`, straight alpha, with a `ColourSpace` tag. `Colour::WHITE`, `Colour::BLACK`, `to_srgb8()`, `premultiplied()` |
| `ColourSpace` | `Working`, `Srgb`, `DisplayP3`, `Rec709`, `Rec2020`, `AcesCg`, `FilmLog` |
| Pixel | `[f32; 4]`, premultiplied, linear, working space |
| `Point2`, `Vec2`, `Size2` | `f64` pairs with `new(x, y)`. `Point2 - Point2` is a `Vec2`; `Vec2` has `length`, `normalised`, `* f64` |
| `Point3`, `Vec3`, `Quad` | `f64` triples for 3D positions and directions; four `Point2` corners of a rotated box |
| `Rect` | `f64` `x0`, `y0`, `x1`, `y1`: document geometry. `new`, `width`, `height`, `centre`, `overlaps`, `inflate`, `nearest(point)` |
| `PixelRect` | `i32` `x0`, `y0`, `x1`, `y1`, half-open: a region of a pixel grid. The origin may be negative |
| `Length` | A value with a unit. `px()` gives document pixels |
| `Angle` | Radians with whole turns kept. `radians()`, `turns()`, `Angle::ZERO`, `Angle::TURN` |
| `Percent` | A fraction. `fraction()`, `Percent::FULL` |
| `Reach` | `Reach::None`, `Reach::uniform(px)`, `Reach { left, right, top, bottom }`, `Reach::Whole` |
| `Plane` | `Colour`, `Coverage`, `Depth`, `Motion`, `Normal`, `Id` |
| `Layout` | The colour layout of a buffer: `Rgba32f` (the default), `Cmyka32f`, `Lab32f`, `Gray32f`, `Spot(n)` (section 5.1.7) |
| `Ink` | Element paint: a colour role such as `Ink::Text`, a colour, or a named ink with a tint (section 5.16) |

| `Space` | Coordinates of |
|---|---|
| `Document`, `Layer(id)`, `BoundLayer`, `Comp` | Document, named layer, placement’s own layer or composition |
| `Page(id)`, `Spread(id)` | A page or spread in layout apps |
| `Timeline`, `Track(id)` | Time by track in editing apps |
| `Cell`, `Graph`, `Uv(tile)`, `Scene3d` | A table, a node graph, a texture tile, a 3D scene |
| `Screen` | Logical pixels of the view; for marks only, never saved |

`doc.transform(from, to, at)` and `viewport.map(from, to)` convert between spaces. A point parameter stores its
space, so a value copied between layers still means the same place.

### 8.7 Entitlement

A package may name a publisher key in `Craft.toml` (`licence.key`, section 3.4). The user adds a `.craftlicence`
file in the Plugins window; the host verifies its signature, package and term offline (D68).

```rust
pub enum Entitlement {
    Licensed { features: Vec<Symbol>, until: Option<Date> },
    Trial { features: Vec<Symbol>, until: Date },
    None,
}
```

| Call | Where | Returns | Notes |
|---|---|---|---|
| `cx.entitlement()` | `SessionCx`, `PlanCx`, `PrepareCx` | The calling package's current state | No permission. In `plan` the state is part of the cache key, so an expiry invalidates earlier plans. `features` are names from `licence.features` |

In both valid states check membership for each named feature. The sorted list can be
empty. A trial never implies all names. Dates include the last UTC day shown. Use the
[host snapshot](permissions.md#licence-files) for the invocation. The entry decides
how to respond, for example by limiting a feature or drawing a notice. There is no activation
service, no dongle and no network. For machine binding the host shows an opaque per-installation code that the
user copies to the vendor; the plugin gets neither the code nor any machine identifier. Errors: none; a missing,
expired, tampered or wrong-package file is `Entitlement::None`.

## 9. Testing

`craft-plugin-test` is a fake host that runs the built module in the real engine, with no app. The reference is
[tooling.md](tooling.md). `craft-ext test` runs the author's tests and then the conformance checks of each kind.

```rust
use craft_plugin_test::prelude::*;

#[test]
fn glow_does_not_depend_on_tiling() -> Result<()> {
    let host = TestHost::new(plugin()).offer("effectcraft");
    let glow = host.effect("glow").input(Image::pattern(Pattern::Ramp, 512, 256));
    let whole = glow.render()?;
    check(arb::tilings(512, 256), |tiling| Ok(glow.render_tiled(&tiling)? == whole))?;
    whole.assert_golden("tests/golden/glow.exr", Tolerance::cpu())
}
```

| Shape | Harness | Conformance checks run for every entry |
|---|---|---|
| Processor | `host.effect(id)`, `generator`, `transition`, `color_transform`, `vector_effect`, `node`, `brush`, `modifier`, `function` | Same output for any tiling and for two runs; scale invariance within tolerance; `plan` makes no host call; every declared layout gives finite output |
| Audio | `host.audio(id)` | Same output across equivalent splits with the same control schedule and supply; no allocation in `process`; `reset` equals a fresh instance; a `pending` stream read fades and never traps |
| Command | `host.command(id)` | One undo step; replay with recorded answers gives the same document; a headless run asks nothing |
| Provider | `host.checker(id)`, `importer`, `exporter`, `connector`, `codec`, `source` | A stale reply is dropped; every fix applies to the revision it was made for; refuse unsafe `AllOrNone` destinations and preserve external replacements during recovery |
| View, Tool | `host.view(id).mount()`, `host.tool(id)` | An idle view takes no turns; every control has a name; cancel restores the base; hover makes no edit |
| Job | `host.job(id)` | Cancel is honoured within `cancel.latency` (100 ms); an eligible run interrupted at any checkpoint and resumed from `cx.cursor` gives the same result as an uninterrupted run |
| Hook | `host.hook(id)` | A repeated event changes nothing; a check answers inside `hook.check.each` (250 ms) |
| Element | `host.element(id)` | The measured fallback matches the rendition's size, ascent, descent and baseline |
| Every entry | `host.denials(id)` | No call outside `Access`; a declared operation that no test used is a warning |

A golden test stores an image, a buffer or a document and compares within `Tolerance::cpu()` (exact) or
`Tolerance::gpu()` (`compute.agreement`). `arb::params::<P>()` generates parameter values inside their declared
ranges, so one property test covers the whole parameter space. `host.entitlement(state)` sets the licence state,
`host.data_state(state)` the state of placement data, and `host.file_changed(&file)` moves a file under a handle,
so the paths of sections 8.7, 5.14 and 7.8 are tested without an app.

## 10. Module map

| Module | Main types | API 3 |
|---|---|---|
| `prelude` | Everything an entry normally names; the alias `craft` | kept |
| `plugin` | `Plugin`, `Entry`, `Req`, `Opt`, `Offer`, `Icon`, `Format`, `PageSlot`, `Entitlement` | `Plugin` kept; the run-time `Describe` call is gone |
| `params` | `Params`, `ParamEnum`, `ParamId`, `Anim`, `Migrate`, `SavedState`, `SavedValue`, `Unit`, `Scale`, `Dynamic`, `IdMatte`, `Location`, `PresetMode`, every parameter type | replaces `params!`, `options!`, `typed`, `options`, `saved`, `ParamKind`; `curve` and `gradient` move here |
| `data` | `Data`, `Plain`, `Projection` | replaces author use of `wire` |
| `raster` | `Raster`, `Source`, `FromTo`, `TransitionDirection`, `SrcDst`, `PlanCx`, `RunCx`, `Graph`, `Image`, `Input`, `ShaderNode`, `KernelNode`, `Kernels`, `Tile`, `TileMut`, `Reach`, `Plane`, `Layout`, `Coverage`, `Handles`, `DataState`, `TimeMap`, `Temporal`, `Feedback`, `Initial`, `Origin`, `Step`, `Nest`, `Nested`, `Compound`, `Child`, `ChildId`, `PublishedId`, `Setting`, `Published`, `PublishedParam`, `ChildField` | replaces `effect` (`Effect`, `EffectSpec`, `Layout`, `Cx`), `kernels`, `mask`, `Plan`, `PlanPass` |
| `input` | `Source`, the declared input points | new |
| `color` | `ColorTransform`, `PointGraph`, `Lut1d` | new |
| `geometry` | `Vector`, `Paths`, `PathsMut`, `Anchor`, `PieceId`, `Curves`, `Curve64`, `MeshEffect`, `Mesh`, `MeshMut`, `Feature`, `Picks`, `ModelPlan` | new |
| `material` | `MaterialNode`, `Ports`, `Socket`, `Output` | new |
| `paint` | `Brush`, `BrushStages`, `Sample`, `Tilt`, `Dab`, `Step`, `SampleSink`, `DabSink`, `StrokeTarget` | new |
| `modifier` | `Modifier`, `Units`, `Deltas`, `Delta` | new |
| `function` | `Function`, `Value`, `table::Range` | new |
| `audio` | `Audio`, `AudioLayout`, `ClipMap`, `Channels`, `Port`, `PrepareCx`, `Prepared`, `Block`, `Bus`, `BusMut`, `Timed`, `Event`, `Transport`, `ParamTrack`, `Status`, `Tail`, `FeedSpec`, `MeterKind`, `NoteId`, `VoiceInfo`, `Reserved`, `StreamSpec`, `StreamSlot`, `Stream`, `StreamFrames`, `StreamError`, `PageState`, `Full`, `Expression`, `TransportChange` | new |
| `simd`, `dsp` | Sections 6.4 and 5.9 | new |
| `math` | Deterministic scalar functions | kept, narrowed |
| `command` | `Command`, `CommandCx`, `AskChoice`, `AskNode`, `AskText`, `AskNumber`, `AskPoint`, `AskDistance`, `AskAngle`, `Answer`, `ChoiceItem`, `EditDraft`, `Bind`, `EditMode`, `Flow` | replaces closure commands and `command_on` |
| `provider` | `TextChecker`, `TextCompletion`, `DocChecker`, `CompletionRequest`, `Snap`, `Decorations`, `Library`, `Importer`, `Exporter`, `Connector`, `Codec`, `FilePreview`, `ProviderCx`, `TextFinding`, `DocFinding`, `Fix`, `Paragraph`, `Staged`, `Publish`, `Publication`, `Receipt`, `FileId`, `Outcome`, `Delivery`, `FamilyPlan`, `MuxPlan`, `Streams` | replaces `hook_files` |
| `ui` | `View`, `ViewCx`, `Ui`, `ParamEditor`, `Draft`, `Overlay`, `Lane`, `Marks`, `Viewport`, `Preview`, `PreviewSource`, `EntryRef`, `Overrides`, `Bound`, `SessionRecord`, `RecordId`, `ListSource`, `ListFilter`, `ListSelection`, `InfoProjection`, `SizeClass`, `Taps`, `Tap`, `TapFormat`, `TapFrame`, `ImageData`, `ImageHandle`, `HitShape`, `CanvasEvent`, `Cursor`, `Role`, `Size`, `Stroke`, `TextStyle` | replaces `ui` (`Panel`, `Ui`), `viewer` |
| `tool` | `Tool`, `ToolCx`, `Gesture`, `GestureTx`, `Phase`, `PointerEvent`, `Hit`, `Part`, `AppState`, `KeyFlow`, `Samples`, `SnapPolicy`, `StrokeTarget`, `SurfaceHit` | replaces `Tool`, `Overlay`, `Bind` of API 3 |
| `job` | `Job`, `JobCx`, `JobEnd`, `JobHandle`, `JobTicket`, `Placement`, `Blob`, `BlobWriter`, `StaleReason` | replaces `task`, `Task::progress` |
| `hook` | `EventHook`, `TimerHook`, `CheckHook`, `HookCx`, `HookEvent`, `Reply`, `Verdict`, `Moment`, `events` | replaces `on(topics)`, `HookKind`, `Continue`, `Veto` |
| `element` | `Element`, `Widget`, `Chart`, `ElementCx`, `Rendition`, `Target`, `Measured`, `ElementEvent`, `ShowEvent`, `VisitId`, `RevealId`, `EntityId`, `PublicChoice`, `ChoiceId` | new |
| `doc` | `Doc`, `Node`, `Prop`, `Tx`, `Target`, `Query`, `Page`, `Selection`, `SelectionDomain`, `SelectionEdit`, `SelectionTarget`, `SavedNode`, `Topic`, `ReadState`, `Propose`, `Proposing`, `CopyMode`, `IdMap`, `Place`, `common`, the family modules | replaces `doc`, `doc_core`, `Reads`, `AppCap` |
| `doc::motion` | Queue types include `RenderRequest`, `RenderPresetRef`, `RenderOutput`, `OutputPresetRef`, `RenderStamp`, `RenderNotice`, `RenderEvent` and `RenderFile` (§7.10) | new |
| `app` | One generated module per app | new |
| `files`, `clipboard`, `media`, `store`, `services`, `licence` | `FileRef`, `Destination`, `FolderRef`, `FolderItem`, `FileError`, `Reader`, `Writer`, `Frame`, `FrameSize`, `RasterSource`, `RasterWriter`, `RenderSpec`, `StatSpec`, `Store`, `Scope`, `Fonts`, `Word`, the service calls | replace the free functions of `host`; `host::cache_*` is gone because the host caches |
| `ext` | The extension markers | new |
| `types` | `Error`, `ErrorCode`, `Result`, `Text`, `Report`, `Time`, `Span`, `Rate`, `Colour`, `Ink`, `Point2`, `Point3`, `Vec2`, `Vec3`, `Rect`, `PixelRect`, `Angle`, `Percent`, `Space` | replaces `Error(pub String)` and `words::tr` |

`abi`, `wire` and `manifest` are no longer public. An author never sees the ABI, the wire or the manifest types.

## 11. Twelve examples

[Worked packages](sdk-examples.md) pair author code with expected outcomes and refusals.

| Author task | Examples | Reference |
|---|---|---|
| Plan or process pixels | (a) Glow, (b) Ripple, (c) Film grain, (d) Retime | §§5.1, 6.2–6.4 |
| Process live sound | (e) Compressor, (l) [Bells with streamed regions and a preset bank](sdk-examples.md#l-bells-a-streaming-instrument-with-a-preset-bank) | §§4.6, 5.9, 5.17, 7.8 |
| Suggest a change or edit a selection | (f) Doubled words, (g) Distribute, (j) [One package with four entries](sdk-examples.md#j-one-package-four-entries) | §§5.8, 5.10–5.11, 7.2–7.3 |
| Analyse a placement | (h) Stabilise | §§5.14, 7.8 |
| Coordinate views | (i) Ruler and Measurements, (k) [Diffusion with a designer](sdk-examples.md#k-diffusion-filter-with-a-placement-bound-designer) | §§5.12–5.13 |

## 12. Other languages, the script tier, and what is left out

The Rust crate is one client of a small ABI (D3). Any language that compiles to core Wasm can be another.

| The ABI promises | |
|---|---|
| Profile | `craft-wasm-1`: core Wasm with `simd128`, bulk memory, sign extension, saturating conversions, multi-value, mutable globals. No WASI, threads, memory64, exceptions or GC |
| Exports | `memory`, `craft_abi() -> 4`, `craft_alloc(size) -> ptr` (16-byte aligned), `craft_free(ptr, size)`, `craft_call(ptr) -> status`. Optional `_initialize` and build-only `craft_descriptor` follow [engine §7.1](engine.md#71-exports-and-the-import) |
| Import | None or `craft.host_call` |
| Messages | The kit's wire codec, with headers generated by `craft-ext doc --header c\|zig\|assemblyscript` |
| Stability | API 4 compatibility lasts for the support window of O2. Each slot still needs a matching offer, execution profile and limits |

A portable module in another language can export `craft_descriptor` or declare its entries in
`Craft.toml` under `[[static_entry]]`, and `craft-ext check` verifies them against the kind schemas. Everything else is
the same: the same manifest, gate, permissions and conformance tests. The typed guarantees of this chapter are
Rust-only; other languages get the run-time gate.

The script tier comes after the core (decisions O4, D94). It is itself a plugin, `org.craft.script`, that hosts
Rhai scripts as commands and expressions with the same access sets. It adds nothing to this crate. A macro is not
a script: it is typed data, an `asset.macro`.

Deliberately not in the SDK:

| Left out | Why |
|---|---|
| Network, local services, devices | Plugins get no network. The three brokers are specified and refused (D67): the operation types are reserved and the gate refuses them |
| File paths, environment variables, process spawning, naming a program to run | Files come only as broker handles the user picked; "Edit in" is a host action (D92) |
| Threads and `async` | The host schedules. A Processor is parallel because the host calls many instances |
| A GPU device, a window, a native widget, the app's UI toolkit | Shaders go through the validator; UI goes through `Ui` |
| Host calls in Processors, clocks, global state | Rule R8 |
| Reading another package's private data, settings, store or placement state | Packages are isolated from each other |
| Loading code or downloading models at run time | A package is what was built, checked and digested; a model pack is a file the user installs (D66) |
| Licence servers, dongles, machine identifiers | The host verifies a licence file offline (D68) |
| Foreign plugin discovery, execution, bridges and export as a foreign plugin | D163 |
| A dynamic `call(name, bytes)` escape hatch | Rule R2 |
| Changing resolution in a saved slot | D12. Resizing belongs to commands and exporters |

## 13. Qualification still needed

Use the stable compiler pinned by the kit revision in the [generated project](tooling.md).
Publish a lower supported compiler version only after exercising its derives, access errors,
target features and all examples. Require the failed build in §7.6 even if diagnostic wording differs.

Check the [feature list](#12-crate-layout) against generated bindings. Keep the raster input
struct `Source` distinct from `input::Source::PreEffect`, colour `Layout` from audio
`Channels`, and `Block::reprepare()` from streaming requests. Test a mapped pedal and an
unmapped one against [§5.9.2](#592-contexts-and-events). Only the latter may produce
a raw `Midi` event. There is no second feed of all device messages.
