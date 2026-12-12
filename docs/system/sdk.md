# The author SDK

12 December 2026 · Design, not yet built · Chapter of `docs/system/`, under [the spine](00-spine.md)

Nothing in this chapter is built. It specifies `craft-plugin`, API 4: the one crate an author uses to write a plugin
for any of the 22 Craft apps. It evolves the API 3 crate of the same name. Performance numbers are measurements from
[research/engine-perf.md](research/engine-perf.md) on one machine. They are not promises.

Authority: [decisions.md](decisions.md), then the spine, then [kinds.md](kinds.md) for what each kind must do. This
chapter fixes the Rust names. Where another chapter shows a different name for the same thing, the name here is the
one to build, and the difference is listed in section 13.

Contents: 1 the SDK in one page · 2 design rules · 3 packages and entries · 4 parameters · 5 the nine shapes ·
6 compute · 7 document access · 8 shared small types · 9 testing · 10 module map · 11 ten plugins on paper ·
12 other languages and what is left out · 13 spine change requests and open questions.

## 1. The SDK in one page

### 1.1 Ten concepts

| Concept | Meaning for an author |
|---|---|
| Package | One `.craftplugin` file built from one Cargo project. Holds code, shaders, assets, presets and locales |
| Entry | One thing the package adds: an effect, a command, a panel. It has an id that never changes |
| Kind | The contract an entry follows, such as `raster.effect@1`. The kind decides which apps can host it |
| Shape | One of nine families of kinds. A shape decides the Rust trait style and the execution context |
| Slot and offer | A slot is a place in an app that hosts a kind. An offer is the list of slots, kinds and extensions an app serves |
| Parameters | A `#[derive(Params)]` struct. The host draws, animates, saves and migrates the values |
| Plan | A Processor does not compute pixels by default. It returns a graph of host kernels, shaders and its own kernels |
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
| `craft::prelude` | `Plugin`, `Entry`, every kind trait, every context, `Params`, `Result`, `Error`, `t!`, `log!`, the small types, the alias `craft`, and the modules `math`, `dsp`, `common`, `media`, `files`, `kind` plus each enabled family | all |
| Processor modules | `raster`, `color`, `geometry`, `material`, `paint`, `modifier`, `function`, `audio` | 5.1 to 5.9 |
| Compute helpers | `simd`, `math`, `dsp` | 6 |
| Session modules | `command`, `provider`, `ui`, `tool`, `job`, `hook`, `element` | 5.10 to 5.16 |
| Document | `doc` with one sub-module per family, `app` with one sub-module per app | 7 |
| System | `files`, `clipboard`, `storage`, `media`, `services`, `ext` | 7, 8 |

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

A glow effect. It runs in every app with a `raster.effect@1` slot, on the CPU and the GPU, with no code of its own
in the pixel loop.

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
        g.output(g.add(src, soft))
    }
}

fn plugin() -> Plugin {
    Plugin::new().effect("glow", Glow)
}

craft_plugin::export!(plugin);
```

`Craft.toml` needs three lines: `[package]`, `id = "com.example.glow"`, `name = "Glow"`. `craft-ext build` produces
`glow.craftplugin`. The user sees "Glow" in the effects list with one slider labelled in pixels.

## 2. Design rules of the SDK

| # | Rule | Reason | What it forbids |
|---|---|---|---|
| R1 | One way to do each thing | An author learns one path and a reviewer checks one path | Two builder forms, two context styles, attribute macros beside the builder, a "raw" escape hatch |
| R2 | Undeclared access does not compile | A permission the user never saw must be impossible, not merely refused | Stringly typed host calls, a dynamic `call(name, json)`, a context that offers everything |
| R3 | No `unsafe` in author code | The sandbox contains faults, but a plugin that corrupts its own memory still breaks the user's work | Raw pointers in any public signature; `craft::simd` wraps every intrinsic |
| R4 | No `async`, and no lifetimes an author must name | Host calls look like plain function calls. A context lifetime is always the elided `'_` | Futures, callbacks that outlive the call, stored borrows of a context |
| R5 | Stable Rust only | An author installs one toolchain. Every block in this chapter compiles on stable | Associated type defaults, specialisation, nightly features |
| R6 | Simple things are short, hard things are possible | A blur is ten lines. A tracker is three entries in one package | Mandatory boilerplate beyond `Entry` and one kind trait |
| R7 | The description is data, produced once at build | A host never runs code to learn what a package is (D1) | Any `describe` call at run time, any entry list that depends on the machine |
| R8 | A Processor is a pure function of what the plan named | Caching, tiling, preview and export must agree | Host calls, clocks, globals and files inside `plan` and `run` |

Rust in this repository carries no comments. The examples follow that rule: names, types and the prose around a
block carry the intent.

The SDK has four derive macros (`Params`, `ParamEnum`, `Data`, `Ports`) and four function macros (`export!`, `t!`,
`shader!`, `log!`). It has no attribute macros.

## 3. Package and entry model

### 3.1 The `Plugin` builder

Registration is the API 3 builder, kept (D2). `plugin()` is ordinary Rust and returns a value.

```rust
fn plugin() -> Plugin {
    Plugin::new()
        .effect("glow", Glow)
        .panel("glow-looks", GlowLooks::default)
        .menu("window.panels")
}

craft_plugin::export!(plugin);
```

`export!` generates the four ABI exports and the descriptor export. At build time `craft-ext build` calls the
descriptor export once, inside the engine, with no host call served. It runs `plugin()`, walks the entries and
writes their static facts to `plugin.json`: ids, kinds, parameter schemas, access sets, extension sets, port
layouts, kernel names, placements. At run time the host reads `plugin.json` and never asks the code to describe
itself. A function that takes no `self` and no context, such as `Audio::layout`, is a declaration function: only the
descriptor export calls it.

Three rules cover every method:

1. The first argument is the entry id. The id is the saved identity of the entry, so it is written where the entry
   is registered and nowhere else.
2. A stateless entry is passed by value (`Glow`). The host shares it between threads. Processors, commands and
   elements are stateless.
3. A stateful entry is passed as a constructor (`GlowLooks::default`, any `Fn() -> T`). Each mount, run or
   placement gets a fresh value. Views, tools, jobs, hooks, providers and audio processors are stateful.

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
| `function(id, f)` | `expr.function` and `table.function` | `impl Function<Args>` | new |
| `audio_effect(id, make)` | `audio.effect` | `Fn() -> impl Audio` | new |
| `instrument(id, make)` | `audio.instrument` | `Fn() -> impl Audio` | new |
| `note_effect(id, make)` | `note.effect` | `Fn() -> impl Audio` | new |
| `command(id, c)` | `command` | `impl Command` | kept; `command_on` becomes `.when(..)` |
| `text_checker(id, make)` | `text.checker` | `Fn() -> impl TextChecker` | new |
| `text_completion(id, make)` | `text.completion` | `Fn() -> impl TextCompletion` | new |
| `doc_checker(id, make)` | `doc.checker` | `Fn() -> impl DocChecker` | new |
| `snap(id, make)` | `geometry.snap` | `Fn() -> impl Snap` | new |
| `cite_source(id, make)`, `asset_source(id, make)`, `connector(id, make)` | `cite.source`, `asset.source`, `data.connector` | `Fn() -> impl Library<K>` | new |
| `importer(id, make)`, `exporter(id, make)` | `io.importer`, `io.exporter` | `Fn() -> impl Importer`, `Fn() -> impl Exporter` | replaces `hook_files` |
| `codec(id, make)` | `io.codec` | `Fn() -> impl Codec` | new |
| `preview(id, make)` | `io.preview` | `Fn() -> impl Preview` | new |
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
| `object(id, e)`, `field(id, e)`, `widget(id, e)` | `element.object`, `element.field`, `element.widget` | `impl Element` | new |
| `chart(id, e)` | `element.chart` | `impl Chart` | new |

The sixteen `asset.*` kinds have no method. They are files listed in `Craft.toml` (section 5.17).

Options of an entry are modifiers. A modifier applies to the entry registered just before it.

| Modifier | Applies to | Meaning |
|---|---|---|
| `name(text)`, `help(text)`, `icon(icon)`, `category(path)` | every entry | Display data. Without `name` the host uses the locale key `entry.<id>.name` |
| `menu(path)`, `context(path)`, `toolbar(path)`, `shortcut(keys)` | command, panel, page, tool | Where the entry is placed. Paths come from the app's offer |
| `when(predicate)` | command, tool, inspector | Enablement over selection kind and count, such as `Selected::at_least(3)`, evaluated by the host with no call |
| `formats(list)` | importer, exporter, codec, preview | File formats, with `.magic(bytes)` for detection |
| `replaces(panel)` | panel | The built-in panel this view can replace when the user chooses it |
| `slot(slot)`, `size(size)` | views | The slot a view asks for and its preferred size |
| `targets(kinds)` | inspector, overlay, decorations | The node types the view attaches to |
| `cursor(c)`, `samples(s)`, `snap(s)` | tool | Pointer cursor, sample delivery, snapping |
| `editor(page_id)` | elements, instruments | The `ui.page` entry that edits a placement |
| `data::<T>()` | processors | The placement data type the entry reads (section 5.14) |
| `output(name, plane)`, `main(plane)` | raster kinds | Named extra outputs and a non-colour main output (D11) |
| `args(names)` | function | Argument names for help and autocomplete |
| `apps(ids)` | every entry | Narrows the entry to named apps. Rarely needed |

Mistakes the type system cannot catch are build errors. The descriptor export reports them with the file and line
of the call (`#[track_caller]`), and `craft-ext check` runs on every build: a duplicate id, a modifier on a kind it
does not apply to, a `menu` path no app offers, a default outside its range, a kernel name used in a plan and never
registered, an output named in a plan and not declared. None of these can reach a user.

### 3.2 Entry ids

An entry id matches `[a-z][a-z0-9-]{0,62}` and is unique in the package. The full id is `<package id>/<entry id>`,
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
| `Access` | The operations the entry calls on the document and the system (section 7.6) | The entry touches nothing. A Processor is always `()` |
| `Ext` | The extensions the entry requires or uses when offered (section 3.6) | The entry uses the kind's core only |

Every context is generic over the entry: `PlanCx<'_, Self>`, `CommandCx<'_, Self>`. That is how a context knows the
parameter type and refuses, at compile time, an operation or extension the entry did not declare.

### 3.4 `Craft.toml` in brief

`Craft.toml` holds what is not Rust. The version comes from `Cargo.toml`. Full reference in
[tooling.md](tooling.md).

```toml
[package]
id = "com.example.glow"
name = "Glow"
description = "Soft highlights"
license = "MIT"
icon = "assets/icon.svg"

[entry.glow-looks.permissions.files]
reason = "Open a look file you choose"
optional = true

[[asset]]
id = "warm"
kind = "asset.lut"
file = "assets/warm.cube"
name = "Warm"
```

A permission table can add a reason, narrow a scope or mark a permission optional. It cannot add a permission: the
set comes from `Entry::Access` and `Entry::Ext`.

### 3.5 One package, several apps

An entry binds wherever an app offers a slot for its kind and every extension it requires. Nothing in the code names
an app. A `raster.effect` binds in EffectCraft, FilmCraft and PhotoCraft from one build. A package may also hold
entries of different kinds, each binding where it fits; an app shows the entries it can host and lists the others as
"needs another app". Example (j) in section 11 shows this.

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
| `cx.offer()` | always | `&Offer`: `app()`, `slot()`, `kind_version()`, `has::<X>()`, `limits()` |

An entry with `Req<X>` binds only in slots that offer `X`. An entry with `Opt<X>` binds everywhere and tests at run
time. The extensions used in this chapter:

| Marker | Extension | Adds |
|---|---|---|
| `Temporal` | `temporal@1` | Reads of an input at other times; parameters at other times |
| `Feedback` | `feedback@1` | The previous output as an input, with host checkpoints |
| `Layers` | `layers@1` | Reads of another layer chosen by a `NodeRef<kind::Layer>` parameter. Needs `media.read` |
| `AuxChannels` | `aux-channels@1` | Depth, motion, normal and id planes of the input |
| `Draw` | `draw@1` | Shader draws of host-owned vertex, index and instance buffers with depth (D34) |
| `Sidechain`, `MultiOut`, `NoteExpression` | audio extensions | Key inputs, extra buses, per-note expression |
| `LivePreview` | `preview@1` | A staged live preview while a command or page is open |
| `Inference` | `inference@1` | Running a packaged model through the host |

The full list of forty is in kinds.md section 3.2. Each marker's methods are in the section of the shape that uses
it. A contract only one app needs is named `app.<app>.<name>@1` and lives in `craft::app::<app>::ext`.

## 4. Parameters

Parameters are the values a user sets. An author describes them once, as a struct. The host owns everything else:
the control, the keyframes, expressions and links, undo, copy and paste, presets, saving and migration. The same
struct serves effect parameters, command arguments, tool options, job arguments and element properties.

### 4.1 `#[derive(Params)]`

```rust
#[derive(Params)]
#[params(version = 2, migrate)]
struct GlowParams {
    #[param(range = 0.0..=500.0, soft = 0.0..=100.0, default = 24.0, unit = Unit::Px, step = 0.5)]
    radius: f32,
    #[param(default = Colour::WHITE, group = "colour")]
    tint: Colour,
    #[param(default = Mode::Add, group = "colour")]
    mode: Mode,
    #[param(range = 0.0..=1.0, default = 0.8, show_if = eq(mode, Mode::Screen), group = "colour")]
    threshold: f32,
    #[param(handle = point(Space::Layer), default = Point2::CENTRE)]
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
| `range = a..=b`, `soft = a..=b` | The hard limits and the slider's limits. A typed value outside `range` is clamped |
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
| `Colour` | 4 × `f32` plus space tag | Swatch and picker | yes |
| `ColourWheels` | 3 × `Colour` plus master | Lift, gamma, gain wheels | yes |
| `Gradient` | Stop list, at most 256 | Gradient editor | yes, by stop id |
| `Curve` | Knot list, at most 256 | Curve editor | yes, by knot id |
| `Envelope` | Stage list (time, level, shape) | Envelope editor | no |
| `Steps` | Step list, at most 256 | Step sequencer row | no |
| `impl ParamEnum` | Choice id | Menu or segmented control | stepped |
| `Flags<E: ParamEnum>` | Set of choice ids | Check list | stepped |
| `Choice` | Item id from a list the entry supplies at run time | Menu, filled by `Dynamic` (below) | stepped |
| `String` | UTF-8, at most 64 KiB | Text field, or text area with `multiline` | stepped |
| `Font` | Font handle | The app's font menu | stepped |
| `Date` | Days plus optional time | Date field | stepped |
| `NodeRef<K>` | Node handle | Picker of nodes of type `K` | no |
| `ParamRef<T>` | Parameter handle | Parameter picker | no |
| `AssetRef<K>` | Asset handle | Picker of an asset of type `K` | no |
| `FileRef` | Broker handle | File button; the picker is the grant | no |
| `PathValue` | Path buffer handle | Draw-on-canvas path | yes, by anchor id |
| `Button` | none | Button; starts the `action` entry | no |
| `Seed` | `u64` | Number with a "new seed" button | no |
| `Group<T: Params>` | nested | Collapsible group | per field |
| `List<T: Params>` | Items with stable ids, at most 256 | Repeating group with add, remove, reorder | per field |
| `Custom<T: Data>` | Encoded value, at most 256 KiB | Requires `editor = "…"` | no |

`K` is a marker from `craft::params::kind`. For `NodeRef<K>`: `kind::Layer`, `Clip`, `Track`, `GraphNode`, `Page`,
`Path`, `Mask`, `Camera`, `Light`, `Mesh`, `Bus`, `Cells`. For `AssetRef<K>`: `kind::Lut`, `Swatch`, `Palette`,
`Pattern`, `BrushTip`, `Model`. A reference survives renames and reordering. A missing target reads as `None` and
the host shows the control as unresolved. A Processor never follows a reference itself: the plan turns it into an
input (section 5.1.5). A session entry resolves it with `cx.doc().node(r.id()?)`.

`FileRef` is the only way to name a file. It holds no path. A Processor passes it to the plan, which names the
decoded content as an input. A session entry opens it through `cx.files()` (section 7.8).

Data larger than 256 KiB does not belong in a parameter. It is placement data: at most 16 MiB, typed, versioned,
written by a session entry and read by the Processor (section 5.14).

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

A point or rectangle carries a `Space` (section 8.6). `handle = point(Space::Layer)` stores layer coordinates;
`cx.to_pixels(point)` maps it into the render grid, including scale and pixel aspect.

### 4.4 Animation

Every type marked "yes" animates unless the field is `static`. The host owns keys, interpolation, expressions and
links. An entry receives resolved values:

| Call | Where | Returns |
|---|---|---|
| `cx.params()` | Every context | `&E::Params` at the time of the call |
| `cx.params_at(time)` | `PlanCx`, when `Ext` holds `Req<Temporal>` | `E::Params` at another time inside the declared window |
| `block.params()` | Audio | One `ParamTrack` per field: sample-accurate segments (section 5.9) |
| `cx.is_animated(GlowParams::RADIUS)` | `PlanCx` | `bool`, so a plan can skip work for a constant |

### 4.5 State versions and migration

Add a parameter, remove one, widen a range or change a default without a version bump: the host fills a new
parameter with its default, keeps an unknown one, clamps and reports. Renaming a field keeps the saved id through
`id = "…"`. A change of type or meaning needs a version and a migration.

```rust
impl Migrate for GlowParams {
    fn migrate(old: SavedState, from: u32) -> Result<SavedState> {
        let mut state = old;
        if from < 2 {
            let size: f64 = state.take("size")?.unwrap_or(48.0);
            state.set("radius", size / 2.0)?;
        }
        Ok(state)
    }
}
```

`#[params(version = 2, migrate)]` records the version and tells the derive to call `Migrate::migrate`. The host
runs it in a fresh instance with no host calls and small limits (64 MiB, one second). `SavedState` is a typed map:
`get`, `take`, `set`, `remove`, `rename`. A migration that fails leaves the saved state untouched and the placement
shows its fallback ([persistence.md](persistence.md)). Old versions stay migratable for as long as the package
declares them; `craft-ext check` runs every migration against saved fixtures in `tests/states/`.

### 4.6 Presets

A preset is a file, not code. The author writes `presets/<entry-id>/<preset-id>.toml` with a name and parameter
values by id. `craft-ext pack` checks each against the schema and writes the canonical `.craftpreset` form into the
package. A preset holds parameters only, so applying one is a parameter merge and one undo step. Presets saved by
users use the same form.

```toml
name = "Dream"
[values]
radius = 80.0
mode = "screen"
threshold = 0.6
```

### 4.7 Plain data: `#[derive(Data)]`

`Data` is the derive for a value that crosses the wire or is saved and is not a parameter: a `Custom<T>` value,
placement data, audio state, a shared session value, a stored setting.

```rust
#[derive(Data, Clone, Default)]
#[data(id = "track", version = 1)]
struct TrackData {
    start: Time,
    step: Time,
    offsets: Vec<[f32; 2]>,
}
```

Fields may be numbers, `bool`, `String`, the small types of section 8, arrays, `Vec`, `Option`, and other `Data`
types. The encoding is the kit's wire codec; an author never writes a serialiser and does not depend on one.

## 5. The nine shapes

### 5.0 Every kind in one table

| Shape | Kind | Trait | Contexts | Example |
|---|---|---|---|---|
| Processor | `raster.effect` | `Raster` | `PlanCx`, `RunCx` | Glow 11(a), Grain 11(c), Retime 11(d) |
| Processor | `raster.generator`, `raster.transition`, `raster.blend` | `Raster` | `PlanCx`, `RunCx` | Clouds, Zoom 5.2 |
| Processor | `color.transform` | `ColorTransform` | `PlanCx`, `RunCx` | Film look 5.3 |
| Processor | `vector.effect`, `vector.generator` | `Vector` | `RunCx` | Roughen 5.4 |
| Processor | `mesh.effect` | `MeshEffect` | `RunCx` | 5.4 |
| Processor | `cad.feature` | `Feature` | `PlanCx` | 5.4 |
| Processor | `material.node` | `MaterialNode` | `PlanCx`, `RunCx` | Splatter 5.5 |
| Processor | `paint.brush` | `Brush` | `RunCx` | Steady 5.6 |
| Processor | `motion.modifier` | `Modifier` | `RunCx` | Wiggle 5.7 |
| Processor | `expr.function`, `table.function` | `Function<Args>` | none | Ease 5.8 |
| Processor | `audio.effect`, `audio.instrument`, `note.effect` | `Audio` | `PrepareCx`, `Block` | Compressor 11(e) |
| Command | `command` | `Command` | `CommandCx` | Distribute 11(g) |
| Provider | `text.checker`, `text.completion` | `TextChecker`, `TextCompletion` | `ProviderCx` | Doubled words 11(f) |
| Provider | `doc.checker` | `DocChecker` | `ProviderCx` | Overlaps 5.11 |
| Provider | `geometry.snap`, `ui.decorations` | `Snap`, `Decorations` | `ProviderCx` | 5.11 |
| Provider | `cite.source`, `asset.source`, `data.connector` | `Library<K>` | `ProviderCx` | 5.11 |
| Provider | `io.importer`, `io.exporter`, `io.codec`, `io.preview` | `Importer`, `Exporter`, `Codec`, `Preview` | `ProviderCx` | Palette file 5.11 |
| View | `ui.panel`, `ui.inspector`, `ui.page`, `ui.status` | `View` | `ViewCx` | Measurements 11(i) |
| View | `ui.param`, `ui.overlay`, `ui.lane` | `ParamEditor`, `Overlay`, `Lane` | `ViewCx` | 5.12 |
| Tool | `tool.pointer` | `Tool` | `ToolCx` | Ruler 11(i) |
| Job | `job` | `Job` | `JobCx` | Track 11(h) |
| Hook | `hook.event`, `hook.timer`, `hook.check` | `EventHook<Ev>`, `TimerHook`, `CheckHook` | `HookCx` | Relink 5.15 |
| Element | `element.object`, `element.field`, `element.widget` | `Element` | `ElementCx` | Callout 5.16 |
| Element | `element.chart` | `Chart` | `ElementCx` | 5.16 |
| Asset | the sixteen `asset.*` kinds | none: a file | none | Ripple 11(b) |

`device.script` is reserved and has no trait. Twelve context types cover everything. Six of them are session
contexts and share one surface, `SessionCx` (section 5.10). Examples inside section 5 are fragments: they leave
out the parameter struct and the `impl Entry` block where those add nothing. Section 11 has whole files.

Budgets are the classes of kinds.md section 1.7. A call that passes its budget is stopped, and the entry shows its
fallback.

| Class | Applies to | Budget |
|---|---|---|
| P | `plan`; a kernel tile | `plan` ≤ 1 ms; a kernel ≤ 2 ms for a 256 × 256 tile |
| RT | `Audio::process` | p99 ≤ 25 % of the block; zero allocations |
| I | Views, tools, param editors | Echo ≤ 16 ms; commit ≤ 100 ms; a UI turn ≤ 50 ms |
| K | Text providers | ≤ 20 ms for a paragraph |
| O | Jobs, importers, exporters, long commands | Progress every 500 ms; cancel honoured within 100 ms |
| E | Hooks | `hook.check` ≤ 2 s; an event inside a transaction (`reactor@1`) ≤ 50 ms |

### 5.1 `raster.effect`

An effect turns one image into another: a blur, a key, a grain, a stylise filter, a retime. It corresponds to the
classic effect plugin class of compositing and editing hosts.

#### 5.1.1 The trait

```rust
pub trait Raster: Entry + Sync {
    type Inputs: RasterInputs;

    fn plan(&self, cx: &PlanCx<'_, Self>, inputs: &Self::Inputs, g: &Graph<'_>) -> Result<()>;
    fn kernels(_k: &mut Kernels<Self>) {}
    fn overlay(&self, _params: &Self::Params, _marks: &mut Marks<'_>) {}
}

pub struct Source { pub source: Input }
pub struct FromTo { pub from: Input, pub to: Input, pub progress: f32 }
pub struct SrcDst { pub src: Input, pub dst: Input }

pub type TileKernel<E> = fn(cx: &RunCx<'_, E>, src: &[Tile<'_>], out: &mut TileMut<'_>) -> Result<()>;
```

`plan` is the whole effect unless it uses a kernel of its own. It is given the parameters, the time and what the
host knows about each input. It returns a graph. It never touches pixels.

| `PlanCx<'_, E>` | Returns |
|---|---|
| `params()` | `&E::Params` at `time()` |
| `time()`, `frame_duration()`, `frame()` | `Time`, on the tick clock; the frame index as `i64` |
| `request()` | `PixelRect`: the region the host wants, in the output grid |
| `grid()` | `Grid`: scale, pixel aspect, origin |
| `scale()`, `px(v)`, `to_pixels(point)` | Render scale; a document length or point in render-grid pixels |
| `quality()` | `Quality::Draft` or `Quality::Final` |
| `seed()` | `u64`: the placement's seed, stable across machines |
| `data::<T>()` | `Option<&T>`: placement data (section 5.14) |
| `file(&file_ref)` | `Option<FileInput>`: the content of a `FileRef` parameter as a plan input |
| `require::<X>()`, `optional::<X>()`, `offer()` | Section 3.6 |

| `Input` (copyable) | Returns |
|---|---|
| `bounds()` | `PixelRect` of defined pixels; may be empty |
| `grid()`, `format()` | The input's pixel grid and plane format |
| `time_range()`, `rate()` | `Option<Span>`, `Option<Rate>`; `None` for a still |

#### 5.1.2 The graph path

`Graph` is the builder. Every node method takes `&self` and returns an `Image`, a copyable handle, so calls nest.
Nothing runs while the graph is built. The host fuses the nodes, picks CPU or GPU, tiles and caches.

| `Graph<'_>` | Does |
|---|---|
| `read(input)` | The input at the current time |
| `constant(colour)`, `empty()` | A flat image; nothing |
| about eighty host kernels: `blur`, `blend`, `warp`, … | Section 6.2 |
| `shader(shader!("name"))` | A shader pass of the package (5.1.3) |
| `kernel("name")` | A CPU kernel of the package (5.1.4) |
| `native("name")` | A native variant (6.5) |
| `probe_bounds`, `probe_statistics`, `probe_histogram`, `probe_thumbnail`, `defer()` | Probes (5.1.6) |
| `output(image)` | Names the result and checks the graph. Returns `Result<()>` |
| `named_output(name, image)` | A declared extra output (5.1.7) |

The reach of a host kernel is known: a blur of radius `r` reads `r` pixels beyond the request and grows the bounds
by `r`. An author states reach only for a shader or kernel of their own. The output keeps the requested pixel grid;
bounds may grow by reach (D12). An effect cannot change resolution.

#### 5.1.3 The shader path

A shader pass is a WGSL fragment or compute function in `shaders/<name>.wgsl`. `shader!("name")` checks at compile
time that the file exists; `craft-ext build` validates it against the core profile (D34): full-screen fragment and
compute, no vertex stage, no depth.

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
| `set(name, value)` | A plan-computed uniform. Parameters are uniforms already (section 6.3) |
| `reach(reach)` | How far the pass reads beyond a pixel. `Reach::None` by default; `Reach::Whole` reads the full input |
| `targets(n)` | Up to four colour targets; `run_all()` then returns `[Image; N]` |
| `run()` | The result |

A shader pass runs on the GPU. On a machine or build without one the host runs the same WGSL through its software
path. The result agrees within tolerance T, not bit for bit (section 6.7).

#### 5.1.4 The kernel path

A kernel is a Rust function over tiles, compiled to Wasm. Use it when no host kernel and no shader fits, or when
the result must be bit-exact.

`kernels` registers each kernel by name (`k.tile("grain", grain_tile)`), and the plan places it with
`g.kernel("grain")`. Example 11(c) shows both.

| `KernelNode` | Does |
|---|---|
| `input(image, reach)` | Adds an input; the kernel sees it as `src[i]`, grown by `reach` |
| `args(&value)` | A plan-computed value the kernel reads with `cx.args::<T>()`. `T: Plain`: a number, or an array or tuple of numbers |
| `mode(mode)` | `KernelMode::Any` (default: tiles in any order), `Bands`, `Frame`, `Items` |
| `run()` | The result |

| `RunCx<'_, E>` | Returns |
|---|---|
| `params()`, `args::<T>()` | Parameters at the call's time; the plan's `args` value |
| `time()`, `scale()`, `px(v)`, `quality()`, `seed()` | As in `PlanCx` |
| `rng(stream)` | A counter-based `Rng` seeded from the placement seed and the stream number |
| `scratch::<T>(count)` | A zeroed scratch slice from the instance arena, freed after the call |
| `data::<T>()` | Placement data |
| `cancelled()` | `true` when the host no longer wants the result |

| `Tile<'_>`, `TileMut<'_>` | Returns |
|---|---|
| `rect()` | `PixelRect`: the half-open integer rectangle covered. `out.rect()` is the tile to fill |
| `row(y)`, `row_mut(y)` | One row as `&[[f32; 4]]`: premultiplied linear RGBA |
| `get(x, y)` | One pixel; transparent black outside the input's bounds |
| `plane::<T>()` | For a non-colour plane: `&[T]` with `T` one of `f32`, `u32`, `[f32; 2]` |

A kernel must give the same pixels whatever the tiling. It may use absolute pixel coordinates and the seed. It may
not use statics, tile indices or the order of calls. The complete grain kernel is example 11(c).

#### 5.1.5 Extensions: other times, other layers, files

```rust
impl Temporal {
    pub fn at(&self, g: &Graph<'_>, input: Input, time: Time) -> Image;
    pub fn frame(&self, g: &Graph<'_>, input: Input, offset: i32) -> Image;
    pub fn around(&self, input: Input, time: Time) -> Around;
    pub fn clamp(&self, time: Time) -> Time;
    pub fn shutter(&self) -> Option<Shutter>;
}

pub struct Around { pub before: Time, pub after: Time, pub weight: f32 }

impl Layers {
    pub fn layer(&self, g: &Graph<'_>, layer: &NodeRef<kind::Layer>, stage: LayerStage) -> Option<Image>;
}

impl AuxChannels {
    pub fn plane(&self, g: &Graph<'_>, plane: Plane) -> Option<Image>;
}

impl Feedback {
    pub fn previous(&self, g: &Graph<'_>, initial: Initial) -> Image;
    pub fn keep(&self, g: &Graph<'_>, image: Image);
}
```

`Temporal` reads at most 32 samples within ten seconds either side of the current time. `around` returns the two
source frames next to a time and the weight between them, so a retime needs no frame arithmetic. `LayerStage` is
`Source`, `Masked` or `Composited`. `Layers` derives the `media.read` permission, because the pixels are not the
entry's own input. `Feedback` hands back the output of the previous local frame; the host checkpoints it so that a
seek gives the same result as playing to that frame.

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
| `probe_histogram(image, bins)` | `Histogram`, at most 1,024 bins |
| `probe_thumbnail(image, max_side)` | `Thumbnail`, at most 64 × 64, readable in `plan` |

The probed image is an input or a small graph of host kernels over inputs. Limits: two rounds, eight probes, 64 KiB
of answers. Answers are cached like any result. A plan that would need a third round over-requests instead.

#### 5.1.7 Extra outputs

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

#### 5.1.8 The overlay function

`overlay` describes handles and guides as data bound to parameters. The host draws them and drags them with no call
to the plugin, so a handle follows the pointer inside one frame.

```rust
fn overlay(&self, _params: &GlowParams, marks: &mut Marks<'_>) {
    marks.space(Space::Layer);
    let centre = Pt::param(GlowParams::CENTRE);
    marks.circle(centre, Len::param(GlowParams::RADIUS));
    marks.handle(centre).bind(Bind::param(GlowParams::CENTRE));
}
```

A parameter with `handle = …` gets a handle without this function. Write `overlay` for guides and for handles that
depend on several parameters. `Marks` is described in [ui.md](ui.md).

#### 5.1.9 Errors and rules

| Error from `plan` or a kernel | Effect |
|---|---|
| `Error::invalid(text)` | The placement shows the text and passes its input through |
| `Error::unsupported(text)` | Same, marked as "not available here" |
| A panic | Trapped by the engine. The placement shows its fallback and the failure is counted |

The host raises `TooLarge` for a graph beyond the admission limits (128 nodes, 64 inputs, 16 named outputs, 16
shader nodes of the package) and `BadOutput` for a kernel that leaves pixels unwritten.

Rules. `plan` and kernels make no host calls, read no clock and keep no state. They run on render threads in pooled
instances, so two calls may run at once in different instances. The result depends only on parameters, time, seed,
inputs, placement data and quality. Draft and Final may differ only in sampling quality, never in layout.

### 5.2 `raster.generator`, `raster.transition`, `raster.blend`

The same trait, with a different `Inputs` type. A generator has none. A transition has `from`, `to` and `progress`
in `0.0..=1.0`. A blend mode has `src` and `dst`.

```rust
impl Raster for Clouds {
    type Inputs = ();

    fn plan(&self, cx: &PlanCx<'_, Self>, _inputs: &(), g: &Graph<'_>) -> Result<()> {
        let p = cx.params();
        let noise = g.fractal(Fractal {
            scale: cx.px(p.scale),
            octaves: p.detail,
            evolution: p.evolution.turns() as f32,
            seed: cx.seed(),
        });
        g.output(g.lut1d(noise, Lut1d::from_gradient(&p.colours)))
    }
}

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
their position or order.

### 5.4 `vector.effect`, `vector.generator`, `mesh.effect`, `cad.feature`

Geometry kinds have a fixed plan: the whole input in, the whole output out. An author writes `run`.

```rust
pub trait Vector: Entry + Sync {
    fn run(&self, cx: &RunCx<'_, Self>, input: &Paths<'_>, out: &mut PathsMut<'_>) -> Result<()>;
}

pub trait MeshEffect: Entry + Sync {
    fn run(&self, cx: &RunCx<'_, Self>, input: &Mesh<'_>, out: &mut MeshMut<'_>) -> Result<()>;
}

pub trait Feature: Entry + Sync {
    fn plan(&self, cx: &PlanCx<'_, Self>, picks: &Picks<'_>, model: &ModelPlan<'_>) -> Result<()>;
}
```

`Paths` is the path buffer of D22: contours of `f64` cubic anchors with in and out handles, a closed flag per
contour, a fill rule, document space. A generator receives an empty input. An effect may also return painted
pieces through `out.painted(paint)`.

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
| `painted(paint)` | Starts a painted piece: later contours carry this fill or stroke |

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

`Mesh` gives indexed positions, normals, UV sets and attribute planes; `MeshMut` takes the same. A `cad.feature`
does not build geometry. It plans exact host modelling operations (`model.extrude`, `model.fillet`,
`model.boolean`) over `picks`, the named topology the user chose (D16). The host's kernel executes the plan, so
the result stays exact and editable.

Errors: `Error::invalid` for parameters or picks that cannot produce a result; the host raises `TooLarge` beyond
the slot's anchor or vertex limit. Rules are those of 5.1.9; exact arithmetic in `f64`, output order fixed by input
order.

### 5.5 `material.node`

A node in a material or texture graph: a pattern, a filter, a scatter. It is a `Raster` with named sockets instead
of one source and one output.

```rust
pub trait MaterialNode: Entry + Sync {
    type Ports: Ports;

    fn plan(&self, cx: &PlanCx<'_, Self>, ports: &Self::Ports, g: &Graph<'_>) -> Result<()>;
    fn kernels(_k: &mut Kernels<Self>) {}
}

#[derive(Ports)]
struct SplatterPorts {
    #[port(input, socket = Socket::Grey)]
    pattern: Input,
    #[port(input, socket = Socket::Grey, optional)]
    mask: Option<Input>,
    #[port(output, socket = Socket::Colour)]
    colour: Output,
    #[port(output, socket = Socket::Grey)]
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

`Socket` is `Grey`, `Colour`, `Vector`, `Label`, `Spline` or `Mesh` (D22). The host works out which inputs each
output depends on from the graph, so changing the mask does not recompute an output that never read it. A node
must tile when the slot asks for it: `cx.offer().limits().tiling` is true in TextureCraft and MaterialCraft.
Errors and rules are those of 5.1.9.

### 5.6 `paint.brush`

A brush has two stages (D17). The stroke stage turns pointer samples into pointer samples: a stabiliser, a
symmetry, a snap to a guide. The dab stage turns samples into dabs: position, size, angle, opacity, tip. Either
stage may be left to the host.

```rust
pub trait Brush: Entry + Sync {
    type Stroke: Data + Default;

    fn stroke(&self, cx: &RunCx<'_, Self>, state: &mut Self::Stroke, input: &[Sample], out: &mut SampleSink<'_>)
        -> Result<()>;
    fn dabs(&self, cx: &RunCx<'_, Self>, state: &mut Self::Stroke, input: &[Sample], out: &mut DabSink<'_>)
        -> Result<()>;
}

pub struct Sample {
    pub at: Point2,
    pub pressure: f32,
    pub tilt: Option<Tilt>,
    pub speed: f32,
    pub seconds: f32,
}
```

`Stroke` is the ordered stroke state. The host creates it with `Default` at pen down, passes it to every call of
that stroke in order, and drops it at pen up. It is the only state a brush has. Both methods have default bodies:
`stroke` passes its samples through, and `dabs` writes none, which means the host's dab engine with the tip the
user chose.

```rust
#[derive(Data, Default)]
#[data(id = "steady", version = 1)]
struct Lag {
    tip: Option<Point2>,
}

impl Brush for Steady {
    type Stroke = Lag;

    fn stroke(
        &self,
        cx: &RunCx<'_, Self>,
        state: &mut Lag,
        input: &[Sample],
        out: &mut SampleSink<'_>,
    ) -> Result<()> {
        let rope = f64::from(cx.params().rope);
        for sample in input {
            let tip = state.tip.get_or_insert(sample.at);
            let pull = sample.at - *tip;
            let slack = pull.length() - rope;
            if slack > 0.0 {
                *tip = *tip + pull.normalised() * slack;
                out.push(Sample { at: *tip, ..*sample })?;
            }
        }
        Ok(())
    }
}
```

Errors: a sink returns `TooLarge` when a batch passes the slot's limit; the host then ends the stroke cleanly.
Rules: samples arrive in order, in batches at a fixed step. `tilt` is `None` on devices without it. A brush reads
the canvas only with `canvas-read@1`, and then sees the state before the current batch. Class I: a batch must
return inside one display frame.

### 5.7 `motion.modifier`

A modifier offsets units of an animated thing: the characters of a text layer, the copies of a repeater, the
shapes of a group. It corresponds to text animators and procedural motion presets.

```rust
pub trait Modifier: Entry + Sync {
    fn modify(&self, cx: &RunCx<'_, Self>, units: &Units<'_>, out: &mut Deltas<'_>) -> Result<()>;
}
```

`Units` lists the units in order: `index`, `count`, `bounds`, `centre`, and for text `line` and `word`. `Deltas`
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

A function is a plain Rust function. One registration serves both kinds: the expression language of the animation
apps and the formula language of GridCraft.

```rust
fn ease_out_back(t: f64, overshoot: f64) -> f64 {
    let u = t - 1.0;
    1.0 + u * u * ((overshoot + 1.0) * u + overshoot)
}

fn plugin() -> Plugin {
    Plugin::new().function("ease-out-back", ease_out_back).args(&["t", "overshoot"])
}
```

`Function<Args>` is implemented for every `Fn` of up to eight arguments whose types are `f64`, `i64`, `bool`,
`String`, `Colour`, `Point2`, `Time`, `Vec<f64>` or `table::Range`, returning one of those or a `Result` of one.
An author never implements the trait by hand. The host calls the function by its id in the spelling of its
language: `ease_out_back(t, 1.7)` in an expression, `EASE_OUT_BACK(A1, 1.7)` in a formula.

Rules: no context, no host calls, no state, no randomness without an explicit seed argument. A function is
deterministic, so the host may cache it and recalculate in any order. Errors: `Error::invalid(text)` becomes the
host's error value for that cell or expression.

### 5.9 `audio.effect`, `audio.instrument`, `note.effect`

Audio differs from every other Processor in one way (D9). Pixel processors run in pooled instances and keep
nothing. An audio processor is one instance pinned to its placement. Its signal state (filter memory, delay
lines, voices) lives in its own memory between blocks. The audio thread cannot wait, allocate or call out, so the
contract is stricter than anywhere else in the SDK.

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
| `layout()` | At build, by the descriptor export | Return the ports, feeds and voice rules. Static data |
| `prepare` | Off the audio thread, before the first block and after any change of rate, block size or port layout | Allocate through `cx.reserve`, compute tables, fail with an error |
| `process` | On the audio thread, once per block | Read inputs and events, write outputs and events. Nothing else |
| `reset` | At a transport jump or bypass | Clear signal state without allocating |
| `restate` | At a block boundary, when the saved state changed | Read the new state without allocating |

The three kinds share the trait and differ in layout. The builder method checks it at build:

| Method | Layout must have |
|---|---|
| `audio_effect` | A main audio input and a main audio output |
| `instrument` | A note input and a main audio output; no main audio input |
| `note_effect` | A note input and a note output; no audio |

```rust
impl AudioLayout {
    pub fn effect() -> Self;
    pub fn instrument(output: Layout) -> Self;
    pub fn notes() -> Self;
    pub fn key_input(self) -> Self;
    pub fn aux_output(self, name: &'static str, layout: Layout) -> Self;
    pub fn control_output(self, id: &'static str) -> Self;
    pub fn feed(self, id: &'static str, spec: FeedSpec) -> Self;
    pub fn voices(self, spec: VoiceSpec) -> Self;
    pub fn oversampling(self, factor: u8) -> Self;
}

pub enum Layout { Mono, Stereo, Speakers(SpeakerSet), Ambisonic { order: u8 }, Discrete(u8) }
pub enum FeedSpec { Meter(MeterKind), Spectrum { bins: u16 }, Scope { frames: u16 }, Values { count: u8 } }
```

`AudioLayout::effect()` has one main input and one main output whose layouts match whatever the track gives.
Ports are named by `Port::MAIN`, `Port::KEY` and `Port::aux(n)`. A
control output and a note port are port types, not separate kinds (D10). A value written to a control output
applies from the start of the next block, so render order cannot change the result.

#### 5.9.2 Contexts

| `PrepareCx<'_, E>` | Returns |
|---|---|
| `sample_rate()`, `max_frames()` | `f64`, `usize` |
| `mode()` | `RenderMode::Realtime` or `Offline` |
| `ports()` | `&ResolvedPorts`: the layout each port actually has |
| `state()` | `&E::State`: the saved state |
| `reserve::<T>(count)` | `Reserved<[T]>`: zeroed memory that lives until the next `prepare` |
| `seed()`, `params()` | The placement seed; parameters at prepare time |

| `Block<'_, E>` | Returns |
|---|---|
| `frames()` | `usize`: at most `max_frames`, possibly zero |
| `input(port)`, `output(port)`, `io(port)` | `Bus`, `BusMut`, or both for one port pair |
| `connected(port)` | `bool` |
| `params()` | One `ParamTrack` per field of `E::Params` |
| `events()` | Input events in time order |
| `emit(event)` | Writes a note or parameter event |
| `control(id, value)` | Writes a control output |
| `transport()` | `&Transport`: playing, tempo, signature, position in samples and beats |
| `feed(id)` | A lock-free writer for a declared meter, spectrum, scope or value feed |
| `request(AudioRequest::Reprepare)` | Asks for a `prepare` before the next block |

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

An event has a frame `offset` and a body: `NoteOn`, `NoteOff`, `Choke`, `Expression`, `Midi`, `Param`, `Tempo`,
`Signature`. Events at one offset arrive in this order: tempo, signature, parameter, note off, choke, note on,
expression, MIDI. Audio parameter attributes: `smooth = 20.ms()` (the host ramps the value), `taper =
Taper::Log`, `modulate` and `modulate(per_note)`, `structural` (a change calls `prepare` instead of arriving in
`process`).

#### 5.9.3 Rules for `process`

| Forbidden | Why | Instead |
|---|---|---|
| Allocating, growing a `Vec`, formatting a string | The allocator can block | `cx.reserve` in `prepare` |
| `log!`, host calls, files | There is no host to call | A feed, read by the editor view |
| Locks, waiting | Priority inversion | Feeds and `restate` are lock-free and host-owned |
| Panicking, indexing out of bounds | A trap silences the placement | Clamp indices; return `Status` |
| Denormals, NaN in the output | They spread downstream | The host flushes denormals; `craft::dsp` clamps |

There is no error status. A trap or a missed deadline is counted. A placement that keeps missing is bypassed by
policy and marked; only a runaway call is interrupted. `craft-ext test` runs every audio entry under an allocator
that fails the test on any allocation inside `process`.

An instrument holds its voices in reserved memory. `craft::dsp::Voices<V>` allocates, steals and releases them
without allocating; `voices()` reports how many sound, so the host can show it and sleep an idle instrument. A
note effect reads note events and emits note events; its `Block` has no buses. The complete compressor is
example 11(e).

`craft::dsp` is the only library an audio processor needs. Host services are not available to it.

| `craft::dsp` | Contents |
|---|---|
| Conversions | `db_to_gain`, `gain_to_db`, `note_to_hz`, `smoothing_coefficient(seconds, rate)` |
| Filters | `Biquad`, `OnePole`, `StateVariable`, `DcBlocker` |
| Time | `DelayLine`, `Smoother`, `EnvelopeFollower`, `Adsr` |
| Rate | `Oversampler`, `Resampler` |
| Spectrum | `Fft`, `Window`; sized in `prepare` |
| Blocks | `copy`, `mix`, `multiply`, `scale`, `peak`, `rms`; SIMD inside |
| Voices | `Voices<V>`, `VoiceSpec`, `VoiceInfo` |

On the web an audio processor runs inside the audio worklet from a metered module. A native audio variant runs as
a node with one block of latency, which the host reports.

### 5.10 Session entries and `command`

Commands, providers, views, tools, jobs and hooks run in the session context. One actor per package per app
session: calls are serialised, off the app's UI and render threads. A host call looks like a function call and
blocks the plugin's own thread only. The app never waits; it shows a pending state and applies the reply.

The six session contexts dereference to `SessionCx<'_, E>`:

| `SessionCx<'_, E>` | Returns | Section |
|---|---|---|
| `params()` | `&E::Params` | 4 |
| `doc()` | `Doc<'_, E>`: the open document, limited to `E::Access` | 7 |
| `app::<A>()` | `Option<&A>`: one app's generated bindings | 7.5 |
| `files()`, `clipboard()`, `media()` | Brokered files, the clipboard, frames and samples of media | 7.8 |
| `services()` | Host services: decode, shape, FFT, flow, inference | 6.6 |
| `settings::<T>()`, `storage()` | Per-user settings and private storage | 8.5 |
| `shared::<T>()`, `shared_mut::<T>()` | One value per type per package per session; a change wakes the package's views | 5.12 |
| `watch(topic)` | `Watched`: `changed()` is true once after each committed change | 7.4 |
| `start_job::<J>(id, &args)` | `Result<JobHandle>`: starts a job of this package | 5.14 |
| `report(report)` | Shows a message in the host's own place for messages | 8.1 |
| `cancelled()` | `true` when the user or the host gave up on this call | 8.2 |
| `require::<X>()`, `optional::<X>()`, `offer()` | Extensions and the offer | 3.6 |

| Context | Adds |
|---|---|
| `CommandCx` | `ask(question)`, `target()`, `invocation()` |
| `ProviderCx` | `fix(label, build)`, `deadline()` |
| `ViewCx` | `instance::<P>()`, `size_class()`, `first_turn()`, `close(result)` |
| `ToolCx` | `viewport()`, `instance::<P>()` |
| `JobCx` | `progress(fraction, text)`, `target()` |
| `HookCx` | `deadline()`, `in_background()` |

A command is one action the user starts from a menu, a shortcut, the palette, a button or a macro.

```rust
pub trait Command: Entry + Sync {
    fn run(&self, cx: &mut CommandCx<'_, Self>, args: &Self::Params) -> Result<()>;
}
```

`Params` are the command's arguments. With none, the command runs at once. With some, the host shows a generated
form first, and a macro stores the values. A command commits at most one transaction, so it is one undo step.

While it runs, a command may ask the user typed questions, one at a time (D18). The host shows each in its own UI:
the prompt line and pick cursor in a canvas app, a small dialog elsewhere.

```rust
impl<E: Command> CommandCx<'_, E> {
    pub fn ask<Q: Question>(&mut self, question: Q) -> Result<Answer<Q::Value>>;
}

pub enum Answer<T> { Given(T), Cancelled }
```

| Question | Value | The user |
|---|---|---|
| `AskChoice::new(prompt, &items)` | `ChoiceKey` | Picks one of the listed options |
| `AskNode::new(prompt, filter)` | `NodeId` | Picks a node of a declared type with the host's own picking |
| `AskPoint::new(prompt)`, `.from(base)` | `PointAnswer` | Clicks or types a position; the host snaps it |
| `AskDistance::new(prompt)`, `.from(base)` | `Length` | Types a length or picks it from a base point |

Every answer is recorded with the step. A macro or a test replays the command with the recorded answers and asks
nothing. A point answer records its coordinate frame and, when snapped, the nodes it snapped to, so replay
resolves it again. Questions come before or between reads, never inside `edit`. They need no permission: the
answer is the user's act.

| Error | Meaning |
|---|---|
| `Error::user(text)` | The command cannot run as asked. The host shows the text; nothing was changed |
| `Cancelled` | Returned by host calls after the user cancels. Pass it up with `?` |
| `AnswerMissing`, `StaleAnswer` | A headless run met an unrecorded question; a recorded snap target is gone |
| `Conflict`, `StaleRevision` | The document changed under the command. The transaction did not commit |

Rules: class I when the user waits on it, class O with `cx.report` progress otherwise. A long command belongs in a
job. The complete example is 11(g).

### 5.11 Providers

A provider answers a question the host asks again and again: check this paragraph, list these assets, write this
file. The host owns when and how often. Every provider is constructed per document and may keep state between
calls.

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
    fn export(
        &mut self,
        cx: &mut ProviderCx<'_, Self>,
        opts: &Self::Params,
        out: &mut Staged<'_>,
    ) -> Result<ExportReport>;
}
```

A finding names a rule, a severity, a message, an anchor and its fixes. A fix is a staged transaction (D30): the
entry builds it, the user reviews it, the app applies it. The entry never commits it, and building it makes no
host call.

```rust
impl<E: Entry> ProviderCx<'_, E> {
    pub fn fix(&mut self, label: impl Into<Text>, build: impl FnOnce(&mut Tx<'_, E>) -> Result<()>) -> Result<Fix>;
}
```

Inside `fix`, a transaction method compiles when `Access` holds the operation plainly or as `Propose<Op>`. An
entry that lists only `Propose<…>` operations needs `document.propose`, never `document.edit`.

```rust
struct Overlaps;

impl Entry for Overlaps {
    type Params = ();
    type Access = (common::SelectedBounds, Propose<common::Translate>);
    type Ext = ();
}

impl DocChecker for Overlaps {
    fn check(&mut self, cx: &mut ProviderCx<'_, Self>, _scope: &CheckScope) -> Result<Vec<DocFinding>> {
        let rows = cx.doc().selection()?.nodes().project(common::BOUNDS).limit(64).all()?;
        let mut findings = Vec::new();
        for (index, first) in rows.iter().enumerate() {
            let a = first.get(common::BOUNDS)?;
            for second in rows.iter().skip(index + 1) {
                let b = second.get(common::BOUNDS)?;
                if a.overlaps(&b) {
                    let (id, shift) = (second.id(), Vec2::new(a.x1 - b.x0, 0.0));
                    let fix = cx.fix(t!("overlap.fix"), |tx| tx.translate(id, shift))?;
                    let anchor = second.anchor(&[common::BOUNDS.key()])?;
                    findings.push(
                        DocFinding::warning("overlap", t!("overlap.message"), anchor).related(first.id()).fix(fix),
                    );
                }
            }
        }
        Ok(findings)
    }
}
```

An exporter writes bytes to a staged sink, which the host publishes after it succeeds, or returns a typed plan the
host's own writer executes (D21). File formats are manifest data: `.formats(&[Format::new("csv", "text/csv")])`,
with `.magic(bytes)` for an importer, so the host chooses an importer without running it.

```rust
impl Exporter for SwatchCsv {
    fn export(&mut self, cx: &mut ProviderCx<'_, Self>, _opts: &(), out: &mut Staged<'_>) -> Result<ExportReport> {
        let swatches = cx.doc().catalogue(&[CatalogueKind::Swatch])?;
        out.write(b"name,r,g,b\n")?;
        for swatch in swatches.items() {
            let [r, g, b] = swatch.colour()?.to_srgb8();
            out.write(format!("{},{r},{g},{b}\n", swatch.name()).as_bytes())?;
        }
        Ok(ExportReport::items(swatches.len()))
    }
}
```

The other providers follow the same pattern. Each method takes `&mut self` and `cx: &mut ProviderCx<'_, Self>`.

| Trait | Methods after `cx` | Returns |
|---|---|---|
| `TextCompletion` | `complete(at: &Caret<'_>)` | Up to eight `Proposal`s, each a staged text fix |
| `Snap` | `candidates(query: &SnapQuery)` | `Vec<SnapPoint>`: position, label, the nodes it refers to |
| `Decorations` | `decorate(items: &[NodeId])` | `Vec<Decoration>`: badge, tint or note per item (D33) |
| `Library<K>` | `search(query: &Search)`, `fetch(item: &ItemId)` | A page of items; one item's content. `K` is `Cite`, `Asset` or `Rows` |
| `Preview` | `preview(file: &mut Reader<'_>, size: Size2)` | `Thumbnail` |
| `Codec` | `open(stream)`, `decode(packet, out)`, `encode(frame, out)`, `seek(to)`, `flush(out)` | Frames or packets through bounded sinks |

Errors: `Error::invalid` for bad input (the host shows it against the file or item); `Unavailable` when a source
cannot answer now; `Cancelled`. Rules: text providers are class K and see one paragraph per call; a newer edit
discards a stale reply. Checkers make no edits. Importers, exporters and codecs are class O and must poll
`cx.cancelled()`. The complete text checker is example 11(f).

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
user acts in it, and when something it watches changes. It is never called every frame.

| Kind | Trait | Where it appears |
|---|---|---|
| `ui.panel` | `View` | A docked panel |
| `ui.inspector` | `View` | A section of the inspector for the `.targets(..)` node types or for a placement of this package |
| `ui.page` | `View` | A host-owned frame: `.slot(PageSlot::Dialog)`, `Workspace`, `ClipEditor`, `InstrumentWindow`, `Settings` (D35, D36) |
| `ui.status` | `View` | One item in the status bar |
| `ui.param` | `ParamEditor` | The control of a parameter that names it with `editor = "…"` |
| `ui.overlay` | `Overlay` | Marks over the app's canvas for the `.targets(..)` node types |
| `ui.lane` | `Lane` | A lane in the app's timeline |

`Draft` is the edited value of a parameter editor: `get`, `begin`, `set`, `commit`, `cancel`, `set_once`. A drag
is one undo step: `begin` at press, `set` while moving, `commit` at release.

`cx.instance::<P>()` gives an inspector or a page the placement it was opened for: `get()` returns its parameters
as `P`, `set(id, value)` changes one through the host, and `data::<T>()` reads its placement data. Entries of
one package share session state through `cx.shared::<T>()`, where `T: Default + 'static`; changing it through
`shared_mut` gives every mounted view of the package a turn. Rules: class I; a turn is two passes at most; a view
that fails shows the host's error card with a reload button. The complete example is 11(i).

### 5.13 `tool.pointer`

A tool takes over the pointer in the app's canvas: a gradient tool, a warp pin tool, a measure tool.

```rust
pub trait Tool: Entry {
    fn gesture(&mut self, cx: &mut ToolCx<'_, Self>, g: &Gesture<'_>, tx: &mut GestureTx<'_, Self>) -> Result<()>;
    fn overlay(&mut self, _cx: &ToolCx<'_, Self>, _view: &Viewport, _marks: &mut Marks<'_>) {}
    fn key(&mut self, _cx: &mut ToolCx<'_, Self>, _key: &KeyPress) -> KeyFlow {
        KeyFlow::Pass
    }
}
```

`Params` are the tool options, shown in the app's options bar. A `Gesture` has a `phase` (`Begin`, `Update`,
`Commit`, `Cancel`), the pointer samples in the tool's space, the start point and the modifier keys. On every
update the tool restates its whole change from the gesture's base; the host replaces the previous preview, so a
dropped update cannot leave a half-applied edit. At `Commit` the last restated change becomes one undo step.
`GestureTx` has the transaction methods of section 7.3, limited to `E::Access`. `Viewport` gives the zoom, the
visible rectangle and `map(from, to)` between spaces.

Errors: an error from `gesture` cancels the gesture and restores the base. Rules: class I. With
`.samples(Samples::Latest)` the tool gets one coalesced update per frame; with `Samples::All` it gets every
sample, for brushes and pens.

### 5.14 `job` and placement data

A job is long work with progress and cancel: analysis, tracking, a render, a batch.

```rust
pub trait Job: Entry {
    fn run(&mut self, cx: &mut JobCx<'_, Self>, args: &Self::Params) -> Result<JobOutcome>;
}

pub enum JobOutcome { Done, DoneWith(Text), Partial(Text) }
```

A job is started by a command, a view (`cx.start_job`), or a `Button` parameter with `action = "job-id"`. It
calls `cx.progress(fraction, text)` at least every 500 ms and checks `cx.cancelled()` at least every 100 ms.
Returning `Err(cx.cancel())` after a cancel is a normal end.

Placement data is how the result of a job reaches a pure Processor (D32). A placement may carry one typed,
versioned value of at most 16 MiB. Session entries of the same package write it in a transaction. The Processor
receives it as an input, so it is part of the cache key and of the saved document.

| Side | Call |
|---|---|
| Registration | `.effect("stabilise", Stabilise).data::<TrackData>()` |
| Job, command, view | `cx.target()` returns the `Placement` the entry was started for |
| Read in a session | `placement.data::<T>()?` |
| Write in a session | `tx.set_placement_data(&placement, &value)?`, operation `common::OwnData` |
| Read in a Processor | `cx.data::<T>()` in `PlanCx` and `RunCx` |

A `Placement` also gives `node()`, `span()`, `frame_duration()`, `params::<P>()` and `input()`, the media the
placement processes. Frames of that
input are read with `cx.media().frame(..)` under the operation `media::OwnFrames`, which needs no permission.
The complete example is 11(h).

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
`SelectionChanged`, `AssetMissing`, …) and, for one app's events, in `craft::app::<app>`. One entry listens to one
event: `.on("relink", events::AssetMissing, Relink::default)`.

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
        if step.frame == p.last && self.rounds < p.repeats {
            self.rounds += 1;
            reply.push(player::Action::GoTo(p.first))?;
            reply.push(player::Action::Play)?;
        }
        Ok(())
    }
}
```

Rules: class E. A hook with no view open needs the `background` permission, derived from registering `every` or
an event marked background. A `hook.check` returns `Allow`, `Warn` or `Block` inside its deadline and makes no
edits. A check the host consumes before an irreversible action (a send, a publish) gets no transaction and no
question. Handling must be idempotent: a reload delivers an event once per generation. Errors: an error is
logged and counted; a `hook.check` that fails or misses its deadline follows the moment's policy.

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
```

`Rendition` is a display list, the same on screen, in print and in a plot (D20). Text is laid out by the host
after `render` returns, so geometry that depends on a text box is anchored to it: `label.frame()` is a rectangle
the host fills in after layout.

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
| `path`, `line`, `text`, `image` | Display-list items with fill, stroke and ink |
| `grip(name, at)` | A handle the host draws and drags; bound to a property or reported to `edit` |
| `snap_point(name, at)` | A named point other objects can snap and attach to |
| `fallback(measured)` | Size, baseline and accessible text for a host without the plugin |

`ElementCx` gives `scale()`, `audience()` and `resolved(&node_ref)`, the bounds and anchors of a referenced node.
`edit` turns a grip drag or a text edit into new properties; the host commits them as one undo step.
`element.chart` uses `Chart`, whose `render` also receives the `Series` with their stable roles; the host keeps the
last good data when a source is unavailable. Errors: `Error::invalid` shows the measured fallback with a badge.

### 5.17 Assets: entries without code

An asset entry is a file and a few lines of `Craft.toml`. No Rust, no Wasm, no permission.

| Kind | File | Kind | File |
|---|---|---|---|
| `asset.preset` | `.toml` parameter values | `asset.theme` | `.toml` colour roles |
| `asset.lut` | `.cube` | `asset.workspace` | `.toml` panel layout |
| `asset.palette` | `.toml` colour list | `asset.keymap` | `.toml` shortcut table |
| `asset.gradient` | `.toml` stop list | `asset.shader` | `.wgsl` (section 6.3) |
| `asset.brush` | `.toml` plus tip image | `asset.dictionary` | `.txt` word list |
| `asset.pattern` | `.png` or `.svg` | `asset.snippet` | `.toml` text with fields |
| `asset.template` | The app's own document file | `asset.macro` | `.toml` recorded steps |
| `asset.model` | `.onnx`, the host's operator subset | `asset.locale` | `.toml` messages |

```toml
[[asset]]
id = "teal-orange"
kind = "asset.lut"
file = "assets/teal-orange.cube"
name = "Teal and orange"
```

An `asset.shader` is a complete effect, generator or transition written as one WGSL function with its parameters
declared in `Craft.toml`. It is the shortest way to ship a GPU effect. Example 11(b) is one.

## 6. Compute for authors

[compute.md](compute.md) is the reference for the runtime. This section is what an author needs.

### 6.1 Which path

| The effect is | Path | Runs | Agreement |
|---|---|---|---|
| A combination of standard operations | Graph | Host kernels, fused, on CPU or GPU. No plugin code per pixel | Exact on CPU, tolerance on GPU |
| Custom per-pixel maths that suits a GPU | Shader | The package's WGSL on the GPU; the host's software path elsewhere | Tolerance |
| Custom maths that must be exact, or loops that depend on data | Kernel | The package's Wasm with SIMD on render threads | Exact |
| An existing native library | Native | The helper process, with a required fallback | Declared per variant |

Start at the top and move down only when the row above cannot express the effect. One plan may mix paths: a kernel
for the part that needs it, host kernels around it. A plan that crosses between CPU and GPU pays one budgeted
transfer per crossing, so keep each side contiguous.

Measured on one laptop: a SIMD Wasm kernel ran at 0.96 to 1.14 times the speed of the same native code on the fast
engine. A host-to-guest call cost about 30 ns and a new instance about 8 µs. Copying a 4K frame into and out of a
helper process cost 18.7 ms and 19.2 ms, which is why Native is the last row.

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
| Particles and 3D | `splat`, `particles`, `sprites`, `raster3d`, `ray_cast` |
| Services | `decode_image` |

`add`, `add_scaled`, `multiply` and `mix` are shorthands for `arithmetic`. `exposure`, `saturation` and
`lift_gamma_gain` are shorthands for `matrix` and `curves`. Blend modes: `Over`, `Add`, `Subtract`, `Multiply`,
`Screen`, `Overlay`, `Darken`, `Lighten`, `Difference`, `ScreenHdr`. A kernel with several settings takes a struct
of plain fields (`Fractal`, `Sprites`, `Lens`), so adding a setting later does not change a signature.

Lengths passed to a kernel are in render-grid pixels. Convert parameters with `cx.px` and `cx.to_pixels`. This one
habit makes an effect look the same at half resolution, at 4K and in a proxy.

### 6.3 Writing WGSL

A shader is written against one of three interfaces (D23):

| Interface | Used by | Entry function |
|---|---|---|
| `image` | `g.shader(..)` passes and `asset.shader` | `fn craft_pixel(p: CraftPixel) -> vec4<f32>` or `fn craft_compute(id: vec3<u32>)` |
| `canvas` | A view's canvas (`ui.canvas`), with a required non-shader fallback drawing | `fn craft_pixel(p: CraftPixel) -> vec4<f32>` |
| `surface` | `material.node` viewport shading | `fn craft_surface(s: CraftSurface) -> vec4<f32>` |

The author writes only the entry function and helpers. The build prepends the prelude and the bindings. There is
no vertex stage and no depth in the core profile; `draw@1` adds draws of host-owned buffers.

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

Limits the validator enforces: loops have constant bounds, no recursion, at most eight inputs and four targets,
no derivatives across tile edges. An `asset.shader` uses a shorter convention so that a file is one function:
`fn effect(p: vec2<i32>) -> vec4<f32>`, `fn generate(p: vec2<i32>) -> vec4<f32>` or
`fn transition(p: vec2<i32>, progress: f32) -> vec4<f32>`, with `from_load`, `to_load`, `from_sample` and
`to_sample` in a transition. The build wraps it in `craft_pixel`.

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

| Avoid in a pixel loop | Measured | Write instead |
|---|---|---|
| `a.max(b)`, `a.min(b)`, `clamp` on `f32` | Becomes compare and select with mispredicted branches: 9.10 ms against 0.917 ms native | `F32x4::max` (0.350 ms against 0.336 ms native) or `math::max` |
| `powf`, `exp`, `ln`, `sin` from the standard library | Software routines in Wasm: `powf` took 56.68 ms against 6.51 ms native on 512 × 512 | `math::pow_positive`, `exp2`, `log2`, `sin_cos` |
| `if` on pixel data | Mispredicts on noisy data | `select(mask, a, b)` |
| `row[x]` indexing | Bounds checks block vector code | `iter`, `zip`, `chunks_exact`, `simd::pixels` |
| Hoping the compiler vectorises | Changes between compiler versions | `craft::simd`, explicitly |
| `Vec::new()` per tile | Allocator on the hot path | `cx.scratch::<T>(n)` |
| `f64` pixel maths | Half the lanes | `f32` |

`craft-ext bench` runs each kernel as Wasm and as native code and flags a ratio above 1.5.

Tiles are 256 × 256 by default. `KernelMode::Bands` gives full-width bands in order, for error diffusion.
`KernelMode::Frame` gives the whole frame in one call, limited to 64 MiB per buffer. `KernelMode::Items` calls
once per item of a list input, for particles. An instance has 128 MiB by default.

### 6.5 Native variants

A native variant is the same kernel compiled for a real target, for a library that cannot be built to Wasm. It is
declared in `Craft.toml` (`[build] native = ["x86_64-linux", "aarch64-macos"]`) and registered beside the Wasm
one: `k.native_tile("denoise", denoise_tile, Agreement::Tolerance)`. In the plan,
`g.native("denoise").input(src, reach).run_or(fallback)` names the image to use where the variant is missing,
refused or failed. The fallback is required, so a document always renders.

A native variant runs in the helper process and needs the `native` permission, which the user grants with a
warning. `craft-ext check` refuses a native variant without a fallback.

### 6.6 Host services

A service is work the host does better than a plugin: codecs, text, geometry, models. A Processor reaches a
service only as a plan node. A session entry calls it through `cx.services()`. Audio processors use `craft::dsp`.

| Service | Gives |
|---|---|
| `fft`, `resample`, `rate`, `convert` | Transforms and conversions of buffers |
| `decode_image`, `encode_image`, `decode_audio`, `encode_audio`, `decode_video`, `encode_video` | The host's codecs |
| `shape` | Text shaping and layout with the app's fonts |
| `raster`, `boolean`, `offset` | Path rasterising, path booleans, path offset |
| `bvh`, `raycast` | Spatial queries over a mesh |
| `flow` | Optical flow between two frames |
| `infer` | Running an `asset.model` of the package (`inference@1`) |
| `random` | A seeded stream with the same definition as `cx.rng` |

### 6.7 Caching and determinism

The host caches every plan and every result. The key is made of the package digest, the entry id, the parameter
values, the time when the plan used it, the seed, the digest of each input, the placement data, the quality and
the grid. An author never writes a key and cannot get one wrong, provided the entry follows rule R8.

| Rule | Reason |
|---|---|
| Read only what the context gives | Anything else is missing from the key |
| Random numbers only from `cx.rng(stream)` or `hash2` with `cx.seed()` | Same frame on every machine and every run |
| Use absolute pixel coordinates, never tile-relative ones | Output must not depend on tiling |
| Do not branch on `cx.quality()` for layout | Preview and export run the same plan |
| Do not read the plan's `time()` unless the look changes with time | A plan that ignores time is cached across frames |

Bit-exact, written E: for the same key, CPU output has the same bits on every machine, tile layout and thread
count, NaN payloads aside. Graph nodes on CPU and Wasm kernels are E. Tolerance, written T: GPU output agrees
with CPU output within a maximum relative error of 0.001 and an RMS error of 0.0001. The render path is a project
setting; the host never falls back silently from one to the other in the middle of an export.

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

`cx.doc()` returns a `Doc<'_, E>`: a cheap view of one snapshot. Everything read through it is consistent.

```rust
let doc = cx.doc();
let names = doc.selection()?.nodes().project(common::NAME).all()?;
for node in &names {
    let name: String = node.get(common::NAME)?;
}
let keys = doc.motion()?.selected_keys()?.collect_all()?;
```

| Type | Main calls |
|---|---|
| `Doc<'_, E>` | `revision`, `root`, `active`, `own`, `node(id)`, `selection`, `query`, `catalogue(kinds)`, `convert(time, clock, round)`, `transform(from, to, at)`, `batch`, `edit`, one accessor per enabled family |
| `Node<'_>` | `id`, `ty`, `parent`, `children`, `get(prop)`, `at(prop, time)`, `source(prop)`, `anchor(fields)` |
| `Prop<T>` | A typed property constant such as `common::NAME: Prop<String>`, `common::BOUNDS: Prop<Rect>` |
| `Selection<'_>` | `nodes`, `len`, `primary` |
| `Query<'_>` | `of_type`, `filter`, `project(prop)`, `limit(n)`, `all`, `page(cursor)` |
| `ReadState<T>` | `Ready(T)`, `Empty`, `Missing`, `Pending`: for reads that may lack data (D14) |

`project` names the properties a query will return, so one host call fetches them for every row. A read of a
property that was not projected is an error in tests and a second host call in release. `doc.batch()` groups
unrelated reads into one call.

### 7.3 Transactions

All edits go through one transaction. It is atomic, validated by the app, and one undo step with the given label.

```rust
cx.doc().edit(t!("rename.undo"), |tx| {
    for (index, node) in names.iter().enumerate() {
        tx.set(node.id(), common::NAME, format!("Item {:03}", index + 1))?;
    }
    Ok(())
})?;
```

| `Tx<'_, E>` | Does |
|---|---|
| `create(ty, place)`, `duplicate(id, place)` | Returns `Made<T>`, a handle usable later in the same transaction |
| `set(id, prop, value)`, `set_value(id, path, value)` | Sets a property |
| `translate(id, delta)`, `move_to(id, place)`, `delete(id)`, `link(id, edge, target)` | Structure and position |
| `select(ids)` | Sets the selection as part of the step |
| `set_placement_data(&placement, &value)` | Section 5.14 |
| `require(revision)` | Fails with `StaleRevision` when the document moved on |
| one accessor per enabled family, such as `tx.motion()?` | The family's typed edits |

If the closure returns an error, nothing is applied. If the app rejects a step (a locked layer, a constraint), the
whole transaction fails with that error. Staging is local: steps are recorded in the plugin and sent once. A
transaction and a file write are separate (D26): files are staged through the broker and published after the
transaction commits, with an outcome per file.

### 7.4 Watching

A view or hook learns about change by topic, not by polling.

```rust
if cx.watch(Topic::Selection).changed() {
    self.rows = load_rows(cx)?;
}
```

| `Topic` | Fires after |
|---|---|
| `Selection`, `Document`, `Time`, `Tool` | The selection, any committed transaction, the playhead, the active tool changed |
| `Node(id)`, `Prop(id, key)` | One node or one property changed |
| `Instance` | The placement a view was opened for changed |
| `Shared` | A `shared_mut` value of the package changed |

Changes are coalesced: a view gets one turn after a transaction, whatever its size. `cx.changes()` returns the
`ChangeSet` since the view's last turn, for a view that updates incrementally.

### 7.5 App commands

Each app publishes a registry of its own commands. The kit generates bindings from it: one module per app, one
function and one operation type per command.

```rust
use craft::app::effectcraft::{self, layer};

if cx.app::<effectcraft::App>().is_some() {
    cx.doc().edit(t!("rig.undo"), |tx| {
        let null = layer::new_null(tx, layer::NewNull { name: "Control".into(), ..Default::default() })?;
        tx.link(target, common::PARENT, null.id())
    })?;
}
```

`layer::new_null` compiles when `Access` holds `layer::NewNullOp`. An entry that lists an app operation binds
only in that app unless the operation is wrapped: `Opt<layer::NewNullOp>` binds everywhere and the call returns
`Unsupported` elsewhere.

### 7.6 Typed access

`Entry::Access` is a tuple of operation types. An operation type is a zero-sized marker, one per operation in the
registry: `common::SelectedBounds`, `common::Translate`, `motion::SelectedKeys`, `files::Open`. Tuples hold up to
sixteen members and nest, so a large set is written as a few named groups.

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
contain `Op`; `Index` is inferred. A call whose operation is missing does not compile, and the error names the
fix:

```text
error[E0277]: `Tidy` does not declare the operation `common::Translate`
  --> src/lib.rs:41:20
   |
41 |             tx.translate(node.id(), shift)?;
   |                ^^^^^^^^^ add `common::Translate` to `type Access` of `Tidy`
   = note: this adds the permission `document.edit`
```

`type Ext` works the same way for extensions (section 3.6). The descriptor export writes both sets to the
manifest, and the permissions follow from them. The author never lists a permission and cannot ask for one the
code does not use. At run time the host's gate checks every call against the same sets, so a hand-built module
gains nothing.

| In `Access` or `Ext` | Permission |
|---|---|
| Nothing; `common::OwnData`; `media::OwnFrames`; settings and storage | none |
| A read named `Selected…` | `document.read`, selection scope |
| Any other document read | `document.read`, whole document |
| A read of location, faces or contacts | `document.read` with its own consent line (D15) |
| `Propose<Op>` | `document.propose` |
| An edit operation | `document.edit` |
| `media::Frames`, `media::Samples`, `Layers` | `media.read` |
| `files::Open`, `files::Save`, `files::Folder` | `files`; the picker is the grant |
| `clipboard::Read`, `clipboard::Write` | `clipboard` |
| `transfer::Send`, `transfer::Receive` | `transfer` |
| `every(..)`, an event marked background | `background` |
| `.replaces(panel)` | `ui.replace` |
| A native variant | `native` |
| `net::Fetch`, `local::Connect`, `devices::Midi` | `network`, `local-service`, `devices`: designed, refused until a later phase. `craft-ext check` says so |

### 7.7 The single naming

Other chapters wrote this surface before the names were fixed. The names to build are:

| Thing | Name here | Seen elsewhere |
|---|---|---|
| The operation set of an entry | `type Access: AccessSet` on `Entry` | `type Ops: OpSet` on each kind trait |
| The extension set | `type Ext: ExtSet` on `Entry` | on each kind trait |
| Session contexts | `CommandCx`, `ProviderCx`, `ViewCx`, `ToolCx`, `JobCx`, `HookCx`, generic over the entry | `CommandContext<'_, Ops>`, `DocCheckContext`, `CheckCx`, `ExportCx`, `JobCx<'_, Ops>` |
| Starting an edit | `cx.doc().edit(label, \|tx\| ..)` | `ui.doc().transaction(..)` |
| A propose-only operation | `Propose<Op>` | `common::ProposeAlignment` |
| A fix | A staged transaction from `cx.fix` | `Fix { edits: vec![NodeFix::..] }` |
| Crate alias | `craft`, from the prelude | `use craft_plugin as craft;` |

### 7.8 Files, clipboard, media

A plugin never sees a path. The broker hands out `FileRef` handles for files the user picked.

| Call | Operation | Returns |
|---|---|---|
| `cx.files().pick_open(filter)` | `files::Open` | `Option<FileRef>`; `None` when the user cancels |
| `cx.files().pick_save(filter, name)` | `files::Save` | `Option<FileRef>` |
| `cx.files().open(&file)` | `files::Open` | `Reader`: `read`, `read_all(limit)`, `len` |
| `cx.files().create(&file)` | `files::Save` | `Writer`: `write`, then `publish()` |
| `cx.clipboard().read::<T>()`, `write(&value)` | `clipboard::Read`, `clipboard::Write` | Text, image or a `Data` value |
| `cx.media().frame(media, time, size)` | `media::OwnFrames` or `media::Frames` | `ReadState<Frame>` |
| `cx.media().samples(media, span)` | `media::Samples` | `ReadState<AudioSamples>` |

A picker opens only from a command, a view or a tool, where the user is present. A `FileRef` stored in a
parameter or in storage stays valid across sessions for as long as the grant stands.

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
| `MissingOperation`, `Denied` | The slot does not serve the operation; the user did not grant it |
| `NeedsUser`, `AnswerMissing`, `StaleAnswer` | A picker or question in a headless run; a replayed answer no longer resolves |
| `StaleHandle`, `StaleSnapshot`, `StaleRevision`, `StaleAnchor` | Something read earlier no longer exists in that form |
| `Conflict`, `Locked`, `Constraint` | The app refused a transaction |
| `WrongType`, `OutOfRange`, `TimeRequired`, `TooLarge` | A value did not fit |
| `Busy`, `Unavailable`, `NotReady` | Try later |
| `OverBudget`, `Cancelled` | The call ran too long; the user or host gave up |
| `OutcomeUnknown` | A transfer or publish may or may not have happened |

A panic is not an error value. The engine traps it, ends the call, and the host treats the entry as failed. Author
code should not panic; `craft-ext check` warns on `unwrap`, `expect` and indexing in Processor code.

`cx.report(Report::info(text))`, `Report::warning` and `Report::error` show a message to the user in the host's
own place. `log!("tracked {} frames", count)` writes a developer line: visible in `craft-ext dev` and in the
package's log, never shown to users. In a Processor it costs no host call. In `Audio::process` it writes nothing.

### 8.2 Cancellation and budgets

| Call | Where | Meaning |
|---|---|---|
| `cx.cancelled()` | Every context except audio | The result is no longer wanted. Return soon |
| `cx.cancel()` | Session contexts | Builds the `Cancelled` error to return |
| `cx.deadline()` | `ProviderCx`, `HookCx` | The time left for this call |
| `cx.progress(fraction, text)` | `JobCx` | Progress for the host's job list |

A host call made after cancellation returns `Cancelled`, so `?` unwinds a long command without extra checks.
Budgets are in section 5.0. A call over budget is interrupted by the engine. The entry's instance is discarded
and a new one is made for the next call.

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

### 8.5 Settings and storage

| Call | Holds | Scope |
|---|---|---|
| `cx.settings::<T>()` | A `Params` struct shown on the package's settings page | Per user, per package |
| `cx.storage().get::<T>(key)`, `set(key, &value)`, `remove(key)` | `Data` values | Per user, per package, 64 MiB quota |
| `cx.shared::<T>()` | Session state | One app session |

None needs a permission. A Processor has no storage: what it needs arrives as parameters or placement data.

### 8.6 Colour, geometry and spaces

| Type | Holds |
|---|---|
| `Colour` | `r`, `g`, `b`, `a` as `f32`, straight alpha, with a `ColourSpace` tag. `Colour::WHITE`, `Colour::BLACK`, `to_srgb8()`, `premultiplied()` |
| `ColourSpace` | `Working`, `Srgb`, `DisplayP3`, `Rec709`, `Rec2020`, `AcesCg`, `FilmLog` |
| Pixel | `[f32; 4]`, premultiplied, linear, working space |
| `Point2`, `Vec2`, `Size2` | `f64` pairs. `Point2 - Point2` is a `Vec2`; `Vec2` has `length`, `normalised`, `* f64` |
| `Rect` | `f64` `x0`, `y0`, `x1`, `y1`: document geometry. `new`, `width`, `height`, `centre`, `overlaps`, `inflate`, `nearest(point)` |
| `PixelRect` | `i32` `x0`, `y0`, `x1`, `y1`, half-open: a region of a pixel grid. The origin may be negative |
| `Length` | A value with a unit. `px()` gives document pixels |
| `Angle` | Radians with whole turns kept. `radians()`, `turns()`, `Angle::ZERO`, `Angle::TURN` |
| `Percent` | A fraction. `fraction()`, `Percent::FULL` |
| `Reach` | `Reach::None`, `Reach::uniform(px)`, `Reach { left, right, top, bottom }`, `Reach::Whole` |
| `Plane` | `Colour`, `Coverage`, `Depth`, `Motion`, `Normal`, `Id` |

| `Space` | Coordinates of |
|---|---|
| `Document`, `Layer(id)`, `Comp` | The document; one layer; the composition |
| `Page(id)`, `Spread(id)` | A page or spread in layout apps |
| `Timeline`, `Track(id)` | Time by track in editing apps |
| `Cell`, `Graph`, `Uv(tile)`, `Scene3d` | A table, a node graph, a texture tile, a 3D scene |
| `Screen` | Logical pixels of the view; for marks only, never saved |

`doc.transform(from, to, at)` and `viewport.map(from, to)` convert between spaces. A point parameter stores its
space, so a value copied between layers still means the same place.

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

#[test]
fn distribute_is_one_undo_step_and_replays() -> Result<()> {
    let host = TestHost::new(plugin()).offer("vectorcraft").doc(Doc::vector().rects(4).select_all());
    let run = host.command("distribute").answer(ChoiceKey::new("even")).run(DistributeArgs::default())?;
    assert_eq!(host.undo_steps(), 1);
    host.undo();
    host.replay(&run)?;
    host.denials("distribute").assert_clean()
}
```

| Shape | Harness | Conformance checks run for every entry |
|---|---|---|
| Processor | `host.effect(id)`, `generator`, `transition`, `color_transform`, `vector_effect`, `node`, `brush`, `modifier`, `function` | Same output for any tiling and for two runs; scale invariance within tolerance; `plan` makes no host call |
| Audio | `host.audio(id)` | Same output for any block size; no allocation in `process`; `reset` equals a fresh instance |
| Command | `host.command(id)` | One undo step; replay with recorded answers gives the same document; a headless run asks nothing |
| Provider | `host.checker(id)`, `importer`, `exporter`, `source` | A stale reply is dropped; every fix applies to the revision it was made for |
| View, Tool | `host.view(id).mount()`, `host.tool(id)` | An idle view takes no turns; every control has a name; cancel restores the base |
| Job, Hook | `host.job(id)`, `host.hook(id)` | Cancel is honoured within 100 ms; a repeated event changes nothing |
| Element | `host.element(id)` | The measured fallback matches the rendition's size and baseline |
| Every entry | `host.denials(id)` | No call outside `Access`; a declared operation that no test used is a warning |

A golden test stores an image, a buffer or a document and compares within `Tolerance::cpu()` (exact) or
`Tolerance::gpu()`. `arb::params::<P>()` generates parameter values inside their declared ranges, so one property
test covers the whole parameter space.

## 10. Module map

| Module | Main types | API 3 |
|---|---|---|
| `prelude` | Everything an entry normally names; the alias `craft` | kept |
| `plugin` | `Plugin`, `Entry`, `Req`, `Opt`, `Offer`, `Icon`, `Format`, `PageSlot` | `Plugin` kept; the run-time `Describe` call is gone |
| `params` | `Params`, `ParamEnum`, `ParamId`, `Migrate`, `SavedState`, `Unit`, `Scale`, `Dynamic`, every parameter type | replaces `params!`, `options!`, `typed`, `options`, `saved`, `ParamKind`; `curve` and `gradient` move here |
| `data` | `Data`, `Plain` | replaces author use of `wire` |
| `raster` | `Raster`, `Source`, `FromTo`, `SrcDst`, `PlanCx`, `RunCx`, `Graph`, `Image`, `Input`, `ShaderNode`, `KernelNode`, `Kernels`, `Tile`, `TileMut`, `Reach`, `Plane` | replaces `effect` (`Effect`, `EffectSpec`, `Layout`, `Cx`), `kernels`, `mask`, `Plan`, `PlanPass` |
| `color` | `ColorTransform`, `PointGraph`, `Lut1d` | new |
| `geometry` | `Vector`, `Paths`, `PathsMut`, `Anchor`, `MeshEffect`, `Mesh`, `MeshMut`, `Feature`, `Picks`, `ModelPlan` | new |
| `material` | `MaterialNode`, `Ports`, `Socket`, `Output` | new |
| `paint` | `Brush`, `Sample`, `Tilt`, `Dab`, `SampleSink`, `DabSink` | new |
| `modifier` | `Modifier`, `Units`, `Deltas`, `Delta` | new |
| `function` | `Function`, `Value`, `table::Range` | new |
| `audio` | `Audio`, `AudioLayout`, `Layout`, `Port`, `PrepareCx`, `Prepared`, `Block`, `Bus`, `BusMut`, `Event`, `Transport`, `ParamTrack`, `Status`, `Tail`, `FeedSpec`, `Reserved` | new |
| `simd`, `dsp` | Sections 6.4 and 5.9 | new |
| `math` | Deterministic scalar functions | kept, narrowed |
| `command` | `Command`, `CommandCx`, `AskChoice`, `AskNode`, `AskPoint`, `AskDistance`, `Answer`, `ChoiceItem` | replaces closure commands and `command_on` |
| `provider` | `TextChecker`, `TextCompletion`, `DocChecker`, `Snap`, `Decorations`, `Library`, `Importer`, `Exporter`, `Codec`, `Preview`, `ProviderCx`, `TextFinding`, `DocFinding`, `Fix`, `Paragraph`, `Staged` | replaces `hook_files` |
| `ui` | `View`, `ViewCx`, `Ui`, `ParamEditor`, `Draft`, `Overlay`, `Lane`, `Marks`, `Viewport`, canvas types | replaces `ui` (`Panel`, `Ui`), `viewer` |
| `tool` | `Tool`, `ToolCx`, `Gesture`, `GestureTx`, `Phase`, `KeyFlow`, `Samples` | replaces `Tool`, `Overlay`, `Bind` of API 3 |
| `job` | `Job`, `JobCx`, `JobOutcome`, `JobHandle`, `Placement` | replaces `task`, `Task::progress` |
| `hook` | `EventHook`, `TimerHook`, `CheckHook`, `HookCx`, `HookEvent`, `Reply`, `Verdict`, `Moment`, `events` | replaces `on(topics)`, `HookKind`, `Continue`, `Veto` |
| `element` | `Element`, `Chart`, `ElementCx`, `Rendition`, `Measured`, `ElementEvent` | new |
| `doc` | `Doc`, `Node`, `Prop`, `Tx`, `Query`, `Selection`, `Topic`, `ReadState`, `Propose`, `common`, the family modules | replaces `doc`, `doc_core`, `Reads`, `AppCap` |
| `app` | One generated module per app | new |
| `files`, `clipboard`, `media`, `storage`, `services` | `FileRef`, `Reader`, `Writer`, `Frame`, the service calls | replace the free functions of `host`; `host::cache_*` is gone because the host caches |
| `ext` | The extension markers | new |
| `types` | `Error`, `ErrorCode`, `Result`, `Text`, `Report`, `Time`, `Span`, `Rate`, `Colour`, `Point2`, `Vec2`, `Rect`, `PixelRect`, `Angle`, `Percent`, `Space` | replaces `Error(pub String)` and `words::tr` |

`abi`, `wire` and `manifest` are no longer public. An author never sees the ABI, the wire or the manifest types.

## 11. Ten plugins on paper

Each is a whole package: `src/lib.rs`, the `Craft.toml` lines beyond `[package]`, and what the user sees. Every
call is defined in this chapter. `use craft_plugin::prelude::*;` is the first line of each file and
`craft_plugin::export!(plugin);` the last; they are shown once, in (a).

### (a) Glow, as a graph

The classic multi-pass glow of compositing hosts. No pixel code: the host fuses the blurs and runs them on the GPU
when there is one.

```rust
use craft_plugin::prelude::*;

#[derive(Params)]
struct GlowParams {
    #[param(range = 0.0..=1.0, default = 0.7)]
    threshold: f32,
    #[param(range = 0.0..=500.0, soft = 0.0..=120.0, default = 32.0, unit = Unit::Px)]
    radius: f32,
    #[param(range = 0.0..=8.0, soft = 0.0..=2.0, default = 1.0)]
    intensity: f32,
    #[param(default = Colour::WHITE)]
    tint: Colour,
    #[param(range = 1..=6, default = 3, static)]
    layers: u32,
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
        let p = cx.params();
        let src = g.read(inputs.source);
        if p.intensity <= 0.0 || p.radius <= 0.0 {
            return g.output(src);
        }
        let bright = g.multiply(g.highlights(src, p.threshold), g.constant(p.tint));
        let mut glow = g.empty();
        let mut radius = cx.px(p.radius);
        for _ in 0..p.layers {
            glow = g.add(glow, g.blur(bright, radius));
            radius *= 0.5;
        }
        g.output(g.add_scaled(src, glow, p.intensity / p.layers as f32))
    }
}

fn plugin() -> Plugin {
    Plugin::new().effect("glow", Glow).category("stylise").icon(Icon::asset("assets/glow.svg"))
}

craft_plugin::export!(plugin);
```

The user sees "Glow" under Stylise in EffectCraft, FilmCraft and PhotoCraft, with four animatable controls and a
layer count. Bounds grow by the radius, so the glow is not cut at the layer edge.

### (b) Ripple, a shader with no Rust

A distortion written as one WGSL function. The package has no `src/` and no Wasm.

```toml
[[shader]]
id = "ripple"
kind = "raster.effect"
file = "shaders/ripple.wgsl"
name = "Ripple"
category = "distort"
reach = { param = "amplitude" }
params = [
    { id = "centre", type = "point", default = "centre", name = "Centre" },
    { id = "amplitude", type = "length", default = 12.0, range = [0.0, 200.0], name = "Amplitude" },
    { id = "wavelength", type = "length", default = 80.0, range = [4.0, 2000.0], name = "Wavelength" },
    { id = "speed", type = "float", default = 1.0, range = [-10.0, 10.0], name = "Speed" },
]
```

```wgsl
fn effect(p: vec2<i32>) -> vec4<f32> {
    let at = vec2<f32>(p) + vec2<f32>(0.5);
    let away = at - params.centre;
    let distance = length(away);
    let phase = distance / params.wavelength - frame.seconds * params.speed;
    let push = sin(phase * 6.2831853) * params.amplitude;
    let direction = away / max(distance, 0.001);
    return src_sample((at + direction * push) / frame.size);
}
```

The user sees "Ripple" under Distort with a centre handle on the canvas and three sliders. `reach` tells the host
how far the function reads, so tiles and bounds are right.

### (c) Film grain, a kernel with SIMD

Grain must be identical on every machine and every render, so it is a CPU kernel. The plan computes the cell size
and the seed once; the kernel does four pixels per step.

```rust
use craft::simd::{self, F32x4, I32x4};

#[derive(Params)]
struct GrainParams {
    #[param(range = 0.0..=1.0, default = 0.25)]
    amount: f32,
    #[param(range = 0.5..=16.0, default = 1.5, unit = Unit::Px)]
    size: f32,
    #[param(default = true)]
    animate: bool,
    #[param(static, default = Seed::FIXED)]
    seed: Seed,
}

struct Grain;

impl Entry for Grain {
    type Params = GrainParams;
    type Access = ();
    type Ext = ();
}

impl Raster for Grain {
    type Inputs = Source;

    fn plan(&self, cx: &PlanCx<'_, Self>, inputs: &Source, g: &Graph<'_>) -> Result<()> {
        let p = cx.params();
        let src = g.read(inputs.source);
        if p.amount <= 0.0 {
            return g.output(src);
        }
        let frame = if p.animate { cx.frame() as i32 } else { 0 };
        let seed = math::hash2(frame, 0, (cx.seed() ^ p.seed.value()) as u32);
        let cell = 1.0 / math::max(cx.px(p.size), 1.0);
        g.output(g.kernel("grain").input(src, Reach::None).args(&(cell, seed)).run())
    }

    fn kernels(k: &mut Kernels<Self>) {
        k.tile("grain", grain_tile);
    }
}

fn grain_tile(cx: &RunCx<'_, Grain>, src: &[Tile<'_>], out: &mut TileMut<'_>) -> Result<()> {
    let (cell, seed) = *cx.args::<(f32, u32)>();
    let amount = cx.params().amount;
    let rect = out.rect();
    let luma = F32x4::new(0.2126, 0.7152, 0.0722, 0.0);
    let lanes = F32x4::new(0.0, 1.0, 2.0, 3.0);
    for y in rect.y0..rect.y1 {
        let cell_y = I32x4::splat((y as f32 * cell).floor() as i32);
        let input = simd::pixels(src[0].row(y));
        let output = simd::pixels_mut(out.row_mut(y));
        for (step, (quad_in, quad_out)) in input.chunks(4).zip(output.chunks_mut(4)).enumerate() {
            let x = F32x4::splat((rect.x0 + step as i32 * 4) as f32) + lanes;
            let cell_x = (x * F32x4::splat(cell)).floor().to_i32();
            let noise = (simd::hash2(cell_x, cell_y, seed).to_unit() - F32x4::splat(0.5)).to_array();
            for ((pixel, result), n) in quad_in.iter().zip(quad_out).zip(noise) {
                let alpha = pixel.lane(3);
                let level = (*pixel * luma).sum();
                let weight = math::max(4.0 * level * (alpha - level) / math::max(alpha, 1.0e-6), 0.0);
                let grain = F32x4::new(n, n, n, 0.0) * F32x4::splat(amount * weight);
                *result = (*pixel + grain).max(F32x4::splat(0.0));
            }
        }
    }
    Ok(())
}

fn plugin() -> Plugin {
    Plugin::new().effect("grain", Grain).category("noise")
}
```

The user sees "Grain" with amount, size, an animate switch and a seed. The grain is strongest in the midtones,
keeps its size at any preview resolution, and an export on another machine matches bit for bit.

### (d) Retime, with `temporal@1`

A speed change with frame blending or motion interpolation, as an effect. It binds only where the slot offers
`temporal@1`.

```rust
#[derive(Params)]
struct RetimeParams {
    #[param(range = 0.05..=4.0, default = 0.5)]
    speed: f32,
    #[param(default = Blend::Mix)]
    blend: Blend,
}

#[derive(ParamEnum, Clone, Copy, PartialEq)]
enum Blend {
    #[choice(id = "nearest")]
    Nearest,
    #[choice(id = "mix")]
    Mix,
    #[choice(id = "flow")]
    Flow,
}

struct Retime;

impl Entry for Retime {
    type Params = RetimeParams;
    type Access = ();
    type Ext = (Req<Temporal>,);
}

impl Raster for Retime {
    type Inputs = Source;

    fn plan(&self, cx: &PlanCx<'_, Self>, inputs: &Source, g: &Graph<'_>) -> Result<()> {
        let p = cx.params();
        let temporal = cx.require::<Temporal>();
        let Some(range) = inputs.source.time_range() else {
            return g.output(g.read(inputs.source));
        };
        let elapsed = cx.time() - range.start;
        let wanted = range.start + elapsed.scale(f64::from(p.speed), Round::NearestEven);
        let near = temporal.around(inputs.source, temporal.clamp(wanted));
        let before = temporal.at(g, inputs.source, near.before);
        if p.blend == Blend::Nearest || near.weight == 0.0 {
            return g.output(before);
        }
        let after = temporal.at(g, inputs.source, near.after);
        let blended = match p.blend {
            Blend::Flow => {
                let motion = g.flow(before, after);
                let forward = g.warp(before, motion, near.weight);
                let backward = g.warp(after, motion, near.weight - 1.0);
                g.mix(forward, backward, near.weight)
            }
            _ => g.mix(before, after, near.weight),
        };
        g.output(blended)
    }
}

fn plugin() -> Plugin {
    Plugin::new().effect("retime", Retime).category("time")
}
```

The user sees "Retime" under Time in EffectCraft and FilmCraft. PhotoCraft does not list it: its slots have no
other frames to offer. `temporal.clamp` keeps the read inside the ten-second window the extension allows.

### (e) Compressor, an `audio.effect`

A feed-forward compressor with an optional key input and a gain-reduction meter. It corresponds to the dynamics
plugin class of audio workstations.

```toml
[dependencies]
craft-plugin = { git = "<kit repository>", rev = "<kit revision>", features = ["dsp"] }
```

```rust
#[derive(Params)]
struct CompressorParams {
    #[param(range = -60.0..=0.0, default = -18.0, unit = Unit::Db, smooth = 20.ms())]
    threshold: f32,
    #[param(range = 1.0..=20.0, default = 4.0, taper = Taper::Log)]
    ratio: f32,
    #[param(range = 0.0001..=0.2, default = 0.01, unit = Unit::Seconds, taper = Taper::Log)]
    attack: f32,
    #[param(range = 0.005..=2.0, default = 0.15, unit = Unit::Seconds, taper = Taper::Log)]
    release: f32,
    #[param(range = 0.0..=24.0, default = 0.0, unit = Unit::Db, smooth = 20.ms())]
    makeup: f32,
}

#[derive(Default)]
struct Compressor {
    rate: f32,
    reduction: f32,
    gain: Reserved<[f32]>,
}

impl Entry for Compressor {
    type Params = CompressorParams;
    type Access = ();
    type Ext = ();
}

impl Audio for Compressor {
    type State = ();

    fn layout() -> AudioLayout {
        AudioLayout::effect().key_input().feed("reduction", FeedSpec::Meter(MeterKind::GainReduction))
    }

    fn prepare(&mut self, cx: &mut PrepareCx<'_, Self>) -> Result<Prepared> {
        self.rate = cx.sample_rate() as f32;
        self.reduction = 0.0;
        self.gain = cx.reserve::<f32>(cx.max_frames());
        Ok(Prepared { latency: 0, tail: Tail::None })
    }

    fn process(&mut self, block: &mut Block<'_, Self>) -> Status {
        let frames = block.frames();
        let p = block.params();
        let threshold = p.threshold.value();
        let slope = 1.0 - 1.0 / p.ratio.value();
        let makeup = p.makeup.value();
        let attack = dsp::smoothing_coefficient(p.attack.value(), self.rate);
        let release = dsp::smoothing_coefficient(p.release.value(), self.rate);
        let port = if block.connected(Port::KEY) { Port::KEY } else { Port::MAIN };
        let detector = block.input(port);
        for (frame, gain) in self.gain[..frames].iter_mut().enumerate() {
            let over = math::max(dsp::gain_to_db(detector.peak(frame)) - threshold, 0.0);
            let target = over * slope;
            let speed = math::select(target > self.reduction, attack, release);
            self.reduction += (target - self.reduction) * speed;
            *gain = dsp::db_to_gain(makeup - self.reduction);
        }
        let (input, mut output) = block.io(Port::MAIN);
        for channel in 0..output.channels() {
            dsp::multiply(output.channel_mut(channel), input.channel(channel), &self.gain[..frames]);
        }
        block.feed("reduction").meter(self.reduction);
        Status::Continue
    }

    fn reset(&mut self) {
        self.reduction = 0.0;
    }
}

fn plugin() -> Plugin {
    Plugin::new().audio_effect("compressor", Compressor::default).category("dynamics")
}
```

The user sees "Compressor" on a track in SoundCraft, LoopCraft and FilmCraft, with five automatable controls, a
side-chain selector the host adds because of the key input, and a gain-reduction meter in the generated editor.
`process` allocates nothing: the gain buffer was reserved in `prepare`.

### (f) Doubled words, a `text.checker` with a fix

Flags "the the" and offers to remove the repeat. It needs the `doc-text` feature and gets one permission,
`document.propose`.

```rust
#[derive(Default)]
struct DoubledWords;

impl Entry for DoubledWords {
    type Params = ();
    type Access = (Propose<text::Replace>,);
    type Ext = ();
}

impl TextChecker for DoubledWords {
    fn check(&mut self, cx: &mut ProviderCx<'_, Self>, para: &Paragraph<'_>) -> Result<Vec<TextFinding>> {
        let mut findings = Vec::new();
        let mut previous: Option<(usize, &str)> = None;
        for (start, word, ends_clause) in words(para.text()) {
            if let Some((last_start, last)) = previous {
                if word.len() > 1 && last.to_lowercase() == word.to_lowercase() {
                    let repeat = para.anchor(last_start + last.len()..start + word.len());
                    let fix = cx.fix(t!("doubled.fix"), |tx| tx.text()?.replace(repeat, ""))?;
                    let place = para.anchor(start..start + word.len());
                    findings.push(
                        TextFinding::warning("doubled-word", t!("doubled.message", word = word), place).fix(fix),
                    );
                }
            }
            previous = (!ends_clause).then_some((start, word));
        }
        Ok(findings)
    }
}

fn words(text: &str) -> impl Iterator<Item = (usize, &str, bool)> {
    let mut offset = 0;
    text.split_inclusive(char::is_whitespace).filter_map(move |piece| {
        let start = offset;
        offset += piece.len();
        let token = piece.trim_end();
        let word = token.trim_end_matches(|c: char| !c.is_alphanumeric());
        (!word.is_empty()).then_some((start, word, word.len() < token.len()))
    })
}

fn plugin() -> Plugin {
    Plugin::new().text_checker("doubled-words", DoubledWords::default)
}
```

The user sees an underline on the second word in WordCraft, in DesignCraft text frames and in any other text slot.
The context menu offers "Remove repeated word". Accepting it is the user's act and the app applies it; the plugin
never edits. Offsets are UTF-8 byte offsets inside the paragraph, and the anchor ties them to the revision, so a
fix made for old text is refused, not misapplied.

### (g) Distribute, a command with typed questions

Spaces the selected objects evenly, or by a gap the user types or picks. One undo step, and it replays in a macro
with the recorded answers.

```rust
#[derive(Params, Default)]
struct DistributeArgs {
    #[param(default = Axis::Horizontal)]
    axis: Axis,
}

#[derive(ParamEnum, Clone, Copy, PartialEq, Default)]
enum Axis {
    #[default]
    #[choice(id = "horizontal")]
    Horizontal,
    #[choice(id = "vertical")]
    Vertical,
}

struct Distribute;

impl Entry for Distribute {
    type Params = DistributeArgs;
    type Access = (common::SelectedBounds, common::Translate);
    type Ext = ();
}

impl Command for Distribute {
    fn run(&self, cx: &mut CommandCx<'_, Self>, args: &DistributeArgs) -> Result<()> {
        let rows = cx.doc().selection()?.nodes().project(common::BOUNDS).all()?;
        if rows.len() < 3 {
            return Err(Error::user(t!("distribute.need-three")));
        }
        let mut items = Vec::with_capacity(rows.len());
        for node in &rows {
            let bounds = node.get(common::BOUNDS)?;
            let (start, end) = match args.axis {
                Axis::Horizontal => (bounds.x0, bounds.x1),
                Axis::Vertical => (bounds.y0, bounds.y1),
            };
            items.push((node.id(), start, end));
        }
        items.sort_by(|a, b| a.1.total_cmp(&b.1));
        let (first, last) = (items[0].1, items[items.len() - 1].2);

        let modes = [
            ChoiceItem::new("even", t!("distribute.even")),
            ChoiceItem::new("fixed", t!("distribute.fixed")),
        ];
        let Answer::Given(mode) = cx.ask(AskChoice::new(t!("distribute.mode"), &modes))? else {
            return Ok(());
        };
        let gap = if mode == "fixed" {
            let Answer::Given(length) = cx.ask(AskDistance::new(t!("distribute.gap")))? else {
                return Ok(());
            };
            length.px()
        } else {
            let used: f64 = items.iter().map(|item| item.2 - item.1).sum();
            (last - first - used) / (items.len() - 1) as f64
        };

        cx.doc().edit(t!("distribute.undo"), |tx| {
            let mut cursor = first;
            for (id, start, end) in &items {
                let shift = cursor - start;
                let delta = match args.axis {
                    Axis::Horizontal => Vec2::new(shift, 0.0),
                    Axis::Vertical => Vec2::new(0.0, shift),
                };
                tx.translate(*id, delta)?;
                cursor += end - start + gap;
            }
            Ok(())
        })
    }
}

fn plugin() -> Plugin {
    Plugin::new()
        .command("distribute", Distribute)
        .menu("arrange.distribute")
        .when(Selected::at_least(3))
}
```

The user sees Arrange › Distribute, enabled with three or more objects selected. A small form asks for the axis.
The prompt line asks "Even or fixed?" and, for fixed, for a gap that can be typed or picked with two clicks.
Undo restores every object in one step. The permission shown at enable is "read and change the selection".

### (h) Stabilise: a job, placement data and an effect

Three parts in one package. A button on the effect starts a job. The job reads the layer's frames, measures
motion and writes a track into the placement. The effect is pure: it reads the track and shifts the frame.

```rust
#[derive(Data, Clone, Default)]
#[data(id = "track", version = 1)]
struct TrackData {
    start: Time,
    step: Time,
    offsets: Vec<[f32; 2]>,
}

#[derive(Params)]
struct StabiliseParams {
    #[param(handle = rect(Space::Layer))]
    region: Rect,
    #[param(action = "track")]
    analyse: Button,
    #[param(range = 0.0..=1.0, default = 1.0)]
    strength: f32,
}

struct Stabilise;

impl Entry for Stabilise {
    type Params = StabiliseParams;
    type Access = ();
    type Ext = ();
}

impl Raster for Stabilise {
    type Inputs = Source;

    fn plan(&self, cx: &PlanCx<'_, Self>, inputs: &Source, g: &Graph<'_>) -> Result<()> {
        let src = g.read(inputs.source);
        let Some(track) = cx.data::<TrackData>() else {
            return g.output(src);
        };
        let index = (cx.time() - track.start).count / track.step.count.max(1);
        let Some(offset) = usize::try_from(index).ok().and_then(|i| track.offsets.get(i)) else {
            return g.output(src);
        };
        let amount = f64::from(cx.params().strength * cx.scale());
        let shift = Vec2::new(f64::from(-offset[0]), f64::from(-offset[1])) * amount;
        g.output(g.transform(src, Transform2::translate(shift)))
    }
}

#[derive(Default)]
struct Track;

impl Entry for Track {
    type Params = ();
    type Access = (media::OwnFrames, common::OwnData);
    type Ext = ();
}

impl Job for Track {
    fn run(&mut self, cx: &mut JobCx<'_, Self>, _args: &()) -> Result<JobOutcome> {
        let placement = cx.target().ok_or_else(|| Error::user(t!("track.no-layer")))?;
        let region = placement.params::<StabiliseParams>()?.region;
        let (span, step) = (placement.span(), placement.frame_duration());
        let frames = span.steps(step);
        let mut offsets = Vec::with_capacity(frames);
        let mut drift = [0.0f32; 2];
        let mut previous = None;
        for index in 0..frames {
            if cx.cancelled() {
                return Err(cx.cancel());
            }
            let time = span.start + step * index as i64;
            let frame = cx.media().frame(placement.input(), time, FrameSize::Longest(960))?;
            if let ReadState::Ready(frame) = frame {
                if let Some(last) = &previous {
                    let motion = cx.services().flow(last, &frame)?.mean(region);
                    drift = [drift[0] + motion[0], drift[1] + motion[1]];
                }
                previous = Some(frame);
            }
            offsets.push(drift);
            cx.progress(index as f32 / frames as f32, t!("track.progress"));
        }
        let track = TrackData { start: span.start, step, offsets };
        cx.doc().edit(t!("track.undo"), |tx| tx.set_placement_data(&placement, &track))?;
        Ok(JobOutcome::Done)
    }
}

fn plugin() -> Plugin {
    Plugin::new()
        .effect("stabilise", Stabilise)
        .data::<TrackData>()
        .job("track", Track::default)
}
```

The user adds "Stabilise", drags the region rectangle on the canvas and presses Analyse. The job appears in the
app's job list with progress and a cancel button. When it ends, the layer is steady, the track is saved with the
document, and undo removes it. Nothing asks for a permission: the job reads only its own layer and writes only
its own placement.

### (i) Ruler: a tool, an overlay and a panel with a canvas

A measuring tool. Dragging in the viewport draws a line with its length. A panel lists the measurements as bars;
clicking a bar removes it. The tool and the panel share session state and touch no document.

```rust
#[derive(Default)]
struct Measurements {
    lines: Vec<(Point2, Point2)>,
}

#[derive(Default)]
struct Ruler {
    live: Option<(Point2, Point2)>,
}

impl Entry for Ruler {
    type Params = ();
    type Access = ();
    type Ext = ();
}

impl Tool for Ruler {
    fn gesture(&mut self, cx: &mut ToolCx<'_, Self>, g: &Gesture<'_>, _tx: &mut GestureTx<'_, Self>) -> Result<()> {
        match g.phase() {
            Phase::Begin | Phase::Update => self.live = Some((g.start(), g.latest())),
            Phase::Cancel => self.live = None,
            Phase::Commit => {
                if let Some(line) = self.live.take() {
                    cx.shared_mut::<Measurements>().lines.push(line);
                }
            }
        }
        Ok(())
    }

    fn overlay(&mut self, cx: &ToolCx<'_, Self>, _view: &Viewport, marks: &mut Marks<'_>) {
        marks.space(Space::Document);
        for (from, to) in cx.shared::<Measurements>().lines.iter().chain(self.live.iter()) {
            marks.line(*from, *to);
            marks.label(*to, Text::data(format!("{:.1} px", (*to - *from).length())));
        }
    }
}

#[derive(Default)]
struct MeasurePanel;

impl Entry for MeasurePanel {
    type Params = ();
    type Access = ();
    type Ext = ();
}

impl View for MeasurePanel {
    fn ui(&mut self, ui: &mut Ui<'_>, cx: &mut ViewCx<'_, Self>) {
        cx.watch(Topic::Shared);
        let lengths: Vec<f64> =
            cx.shared::<Measurements>().lines.iter().map(|(from, to)| (*to - *from).length()).collect();
        if lengths.is_empty() {
            ui.label(t!("ruler.empty"));
            return;
        }
        let longest = lengths.iter().copied().fold(1.0e-9, f64::max);
        let canvas = ui.canvas(Size::fill_width(24.0 * lengths.len() as f64), |c| {
            for (row, length) in lengths.iter().enumerate() {
                let top = 24.0 * row as f64;
                let bar = Rect::new(0.0, top + 4.0, c.width() * length / longest, top + 20.0);
                c.rect(bar).fill(Ink::Accent);
                c.text(Point2::new(6.0, top + 16.0), Text::data(format!("{length:.1} px")));
                c.hit(row as u64, Hit::rect(bar))
                    .cursor(Cursor::Pointer)
                    .role(Role::Button)
                    .name(t!("ruler.remove", index = row + 1));
            }
        });
        for event in canvas.events() {
            if let CanvasEvent::Click { hit, .. } = event {
                let lines = &mut cx.shared_mut::<Measurements>().lines;
                if (hit as usize) < lines.len() {
                    lines.remove(hit as usize);
                }
            }
        }
        if ui.button(t!("ruler.clear")).clicked() {
            cx.shared_mut::<Measurements>().lines.clear();
        }
    }
}

fn plugin() -> Plugin {
    Plugin::new()
        .tool("ruler", Ruler::default)
        .cursor(Cursor::Crosshair)
        .samples(Samples::Latest)
        .shortcut("R")
        .panel("measurements", MeasurePanel::default)
        .menu("window.panels")
}
```

The user sees a Ruler tool in the toolbar of every app with a canvas, and a Measurements panel. Lines stay on the
canvas while the tool is active. Each bar is a button to a screen reader, with a name. The package asks for no
permission at all.

### (j) One package, three apps

One build, three entries, each binding where its kind is offered.

```rust
#[derive(Params)]
struct VignetteParams {
    #[param(handle = point(Space::Layer), default = Point2::CENTRE)]
    centre: Point2,
    #[param(range = 0.0..=4000.0, default = 300.0, unit = Unit::Px)]
    inner: f32,
    #[param(range = 0.0..=8000.0, default = 900.0, unit = Unit::Px, min_from = inner)]
    outer: f32,
    #[param(range = 0.0..=1.0, default = 0.6)]
    amount: f32,
    #[param(default = Colour::BLACK)]
    tint: Colour,
}

struct Vignette;

impl Entry for Vignette {
    type Params = VignetteParams;
    type Access = ();
    type Ext = (Opt<AuxChannels>,);
}

impl Raster for Vignette {
    type Inputs = Source;

    fn plan(&self, cx: &PlanCx<'_, Self>, inputs: &Source, g: &Graph<'_>) -> Result<()> {
        let p = cx.params();
        let src = g.read(inputs.source);
        let ramp = g.ramp(Ramp::radial(cx.to_pixels(p.centre), cx.px(p.inner), cx.px(p.outer)));
        let edge = match cx.optional::<AuxChannels>().and_then(|aux| aux.plane(g, Plane::Depth)) {
            Some(depth) => g.multiply(ramp, depth),
            None => ramp,
        };
        let dark = g.multiply(src, g.constant(p.tint));
        g.output(g.blend(src, g.mask(dark, edge), BlendMode::Over, p.amount))
    }
}

fn ease_out_back(t: f64, overshoot: f64) -> f64 {
    let u = t - 1.0;
    1.0 + u * u * ((overshoot + 1.0) * u + overshoot)
}

struct NumberItems;

impl Entry for NumberItems {
    type Params = ();
    type Access = (common::SelectedNames, common::SetName);
    type Ext = ();
}

impl Command for NumberItems {
    fn run(&self, cx: &mut CommandCx<'_, Self>, _args: &()) -> Result<()> {
        let items = cx.doc().selection()?.nodes().project(common::NAME).all()?;
        cx.doc().edit(t!("number.undo"), |tx| {
            for (index, node) in items.iter().enumerate() {
                let name = format!("{:03} {}", index + 1, node.get(common::NAME)?);
                tx.set(node.id(), common::NAME, name)?;
            }
            Ok(())
        })
    }
}

fn plugin() -> Plugin {
    Plugin::new()
        .effect("vignette", Vignette)
        .function("ease-out-back", ease_out_back)
        .args(&["t", "overshoot"])
        .command("number-items", NumberItems)
        .menu("edit.rename")
}
```

| Entry | Kind | Binds in | What differs by app |
|---|---|---|---|
| `vignette` | `raster.effect` | EffectCraft, FilmCraft, PhotoCraft | Where the slot offers `aux-channels@1` with a depth plane, the vignette follows depth. Elsewhere it is flat |
| `ease-out-back` | `expr.function`, `table.function` | EffectCraft and AniCraft expressions, GridCraft formulas | The spelling of the call: `ease_out_back(..)` or `EASE_OUT_BACK(..)` |
| `number-items` | `command` | Every app that serves the common node model | The menu path resolves to each app's own Edit menu |

GridCraft shows the package with two usable entries, the function and the command, and notes the effect as "for
other Craft apps". Nothing in the code names an app.

## 12. Other languages, the script tier, and what is left out

The Rust crate is one client of a small ABI (D3). Any language that compiles to core Wasm can be another.

| The ABI promises | |
|---|---|
| Profile | `craft-wasm-1`: core Wasm with `simd128`, bulk memory, sign extension, saturating conversions, multi-value, mutable globals. No WASI, threads, memory64, exceptions or GC |
| Exports | `memory`, `craft_abi() -> 4`, `craft_alloc(size) -> ptr` (16-byte aligned), `craft_free(ptr, size)`, `craft_call(ptr) -> status` |
| Import | One: `craft.host_call` |
| Messages | The kit's wire codec, with headers generated by `craft-ext doc --header c\|zig\|assemblyscript` |
| Stability | A module built for API 4.x loads in every host that serves API 4, for the support window of decisions O2 |

A module not written with `craft-plugin` has no descriptor export, so its entries are declared by hand in
`Craft.toml` under `[[entry]]`, and `craft-ext check` verifies them against the kind schemas. Everything else is
the same: the same manifest, gate, permissions and conformance tests. The typed guarantees of this chapter are
Rust-only; other languages get the run-time gate.

The script tier comes after the core (decisions O4). It is itself a plugin, `org.craft.script`, that hosts Rhai
scripts as commands and expressions with the same access sets. It adds nothing to this crate.

Deliberately not in the SDK:

| Left out | Why |
|---|---|
| Network, local services, devices | Designed, with operation types reserved. The gate refuses them until a later phase |
| File paths, directory listing, environment variables, process spawning | Files come only as broker handles the user picked |
| Threads and `async` | The host schedules. A Processor is parallel because the host calls many instances |
| A GPU device, a window, a native widget, the app's UI toolkit | Shaders go through the validator; UI goes through `Ui` |
| Host calls in Processors, clocks, global state | Rule R8 |
| Reading another package's data, settings or placements | Packages are isolated from each other |
| Loading code at run time | A package is what was built, checked and digested |
| A dynamic `call(name, bytes)` escape hatch | Rule R2 |
| Changing resolution in a saved slot | D12. Resizing belongs to commands and exporters |

## 13. Spine change requests and open questions

### Spine change requests

1. **Entry ids in the builder (the brief's example for D2).** The example `Plugin::new().effect(Glow).panel(GlowPanel)`
   omits ids. With no `describe` call (D1) an id must be written somewhere, and kinds.md, compute.md and ui.md
   already write it first. This chapter fixes `effect("glow", Glow)` for every method. Please confirm in D2.
2. **"One method per shape family" (decisions.md D2).** This chapter reads it as one method per kind role (about
   forty methods, section 3.1), which is what kinds.md does. A literal nine methods could not be type-checked
   against the kind trait. Please reword D2.
3. **`Entry` (kinds.md section 1, every kind's "Author" block; compute.md section 6).** They put `type Params`,
   `type Ext` and `type Ops` on each kind trait. Stable Rust cannot then give one context type to several kind
   traits. This chapter moves the three declarations to one `Entry` trait and makes every context generic over the
   entry. kinds.md and compute.md examples need the extra `impl Entry` block.
4. **`type Ops: OpSet` (kinds.md, document-api.md sections 1 and 16).** Renamed `type Access: AccessSet`.
5. **Context names.** `CommandContext<'_, Ops>`, `DocCheckContext` (document-api.md), `PlanContext` (tooling.md),
   `TileCx`, `ModCx`, `RenderCx`, `CheckCx`, `ExportCx`, `JobCx<'_, Ops>` (kinds.md, compute.md) become the twelve of
   section 5.0: `PlanCx`, `RunCx`, `PrepareCx`, `Block`, `CommandCx`, `ProviderCx`, `ViewCx`, `ToolCx`, `JobCx`,
   `HookCx`, `ElementCx`, and `SessionCx` beneath the session six.
6. **`Plan` and kernel nodes (kinds.md section 4 `plan.node(host::blur(..))`; compute.md section 6 `Plan<'_>`,
   `g.fragment(..)`, `g.source()`).** One builder named `Graph`, taken by shared reference so calls nest; kernels
   are methods; inputs arrive as a typed `inputs` argument; `g.shader(..)` replaces `g.fragment(..)`;
   `g.named_output` and `g.probe_*` as in section 5.1.
7. **`Ab` (kinds.md).** Renamed `FromTo`, matching the `from_` and `to_` names of the shader prelude.
8. **`RasterEffect`, `#[entry(..)]`, `export![..]`, the `craft.desc` const section (tooling.md sections 2, 5, 9, 10;
   engine.md sections 3.2, 4 and 7).** Superseded by D1 and D2. engine.md still has the verifier compare a
   `craft.desc` custom section with the manifest; under D1 there is no such section, and `craft-ext pack` writes
   the descriptor export's output.
9. **A run-time `describe` phase (kinds.md section 1; engine.md section 7 mentions it as static data).** Removed
   by D1. This chapter calls functions such as `Audio::layout` and `Raster::kernels` declaration functions, run
   only at build.
10. **Audio traits (kinds.md `Audio { activate, process, reset }`; soundcraft.md section 3 `AudioEntry`,
    `AudioEffect`, `AudioInstrument`, `NoteEffect`, `describe()`, `Patch`).** One trait `Audio` with `layout`,
    `prepare`, `process`, `reset`, `restate`, `voices`. The three kinds differ by layout, checked at build.
    `describe()` becomes the declaration function `layout()`. `Patch` is dropped: saved state is replaced whole
    at a block boundary (D25). `Tail::Samples` and `Tail::Frames` both appear; this chapter uses `Frames`.
11. **Point and distance questions (kinds.md `command@1`, `prompts@1`).** D18 lists all four question types for
    `command`. This chapter makes them core; a host without a canvas answers a point or distance with typed
    fields. `prompts@1` should go, or D18 should say two are optional.
12. **`badges@1` and `extent@1` (kinds.md section 3.2).** Superseded by D33 and D12; not in this chapter.
13. **`#[craft::function(..)]` (kinds.md `expr.function`).** An attribute macro. This chapter registers a plain
    function with `.function(id, f).args(..)`, so the SDK has no attribute macros.
14. **`View::ui(&mut self, ui: &mut Ui<'_>)`, `ui.doc().transaction(..)`, `ui.watch`, `ui.report`, `ViewCx` as the
    viewport (ui.md sections 2, 5, 14).** `ui` gains a second argument, `cx: &mut ViewCx<'_, Self>`, which carries
    document access, watching and reports. The viewport type is `Viewport`. The drawing target is `Marks` for the
    processor overlay, tools and `ui.overlay`; ui.md calls it `Overlay` in two places. `Tool::options(ui)` is
    replaced by the tool's `Params`. `export!(|| Plugin::new()..)` in ui.md section 14 should be `export!(plugin)`.
15. **Old kind names (ui.md sections 5.4 and 6.1).** `tool.viewport@1` and `ui.dialog@1` remain; D16 and D36
    removed them.
16. **Hook registration (kinds.md `.on(id, &[Event::..], h)` and `.on_event::<Ev>(id, h)`).** One form:
    `.on(id, event, make)`, one event per entry, typed by `EventHook<Ev>`.
17. **Fixes (document-api.md section 6 `Fix { edits: Vec<NodeFix> }`, `TextFix`, `common::ProposeAlignment`).** D30
    makes a fix a staged transaction. This chapter builds it with `cx.fix(label, |tx| ..)` and marks propose-only
    operations as `Propose<Op>`. document-api.md also needs `Tx::translate` and `Tx::set_placement_data`, and
    should type `Doc` and `Tx` by the entry.
18. **Registration in document-api.md section 16 (`Plugin::new().entry(Entry::command(..))`).** Not the D2 form.
19. **Placement data (kinds.md `cx.placement::<E>().set_data(..)`; document-api.md `tx.set_data(owner, key, bytes)`).**
    One typed call, `tx.set_placement_data(&placement, &value)`, with the type declared by `.data::<T>()`.
20. **Time (compute.md section 4 tick clock; document-api.md section 2 `Time { clock, count }`).** Both hold if
    Processors always receive times on the tick clock. Please state that in compute.md.
21. **`asset.shader` function names (kinds.md asset table says `craft_pixel`; tooling.md and compute.md say
    `effect`, `generate`, `transition`).** This chapter keeps both with distinct roles (section 6.3).
22. **Preset files (tooling.md `presets/<entry-id>/<preset-id>.toml`; persistence.md `presets/<id>.craftpreset`).**
    Both, in sequence: the author writes TOML, `craft-ext pack` writes `.craftpreset`. `MigrateState`
    (persistence.md section 4) is named `Migrate` here.
23. **Path buffer (engine.md section 8 `f32` point pairs; D22 `f64` cubic anchors).** engine.md should follow D22.
24. **Error names (engine.md section 7.6 `OverBudget`, `Trapped`, `NeedsUserAction`; document-api.md section 14
    `BudgetExceeded`, `Trap`, `InteractionRequired`).** One list, section 8.1.
25. **`Custom<T: Serialize>` (ui.md section 5).** `Custom<T: Data>`, so an author does not depend on a
    serialisation crate.
26. **`Color` and `Colour` (document-api.md `Value::Color`; ui.md `Colour`).** Identifiers taken from a kind name
    keep its spelling (`ColorTransform`, `color_transform`). Value types are `Colour`, `ColourSpace`.
27. **Names that collide in one prelude.** kinds.md `Node` (the `material.node` trait) collides with the document
    `Node`; it is `MaterialNode` here. The provider trait for `cite.source`, `asset.source` and `data.connector`
    is `Library<K>`, because `Source` is the raster input. The `preview@1` marker is `LivePreview`, because
    `Preview` is the `io.preview` trait. The parameter types are `TimeValue` and `TempoSync`, not `Duration` and
    `Sync` (ui.md section 5, requirements.md part 3), which shadow standard names. Reference markers live in
    `craft::params::kind`, so `kind::Mesh` and `kind::Bus` do not collide with the buffer types.

### Open

1. Is the extra `impl Entry` block acceptable? It costs four lines per entry and buys one context type per shape.
   The alternative is one context type per kind trait, about twenty-five in all.
2. Should families export ready-made access groups (all reads of a family, all edits) for large plugins, or must
   every operation be listed? Listing is exact for consent but long for a tool with fifty operations.
3. `cx.shared::<T>()` is session state shared by the entries of one package. kinds.md lists `shared@1` without a
   definition. Is this the same thing, and is it core?
4. Which Rust version is the floor? The access error message of section 7.6 needs `#[diagnostic::on_unimplemented]`
   (1.78).
5. May a point or distance question fall back to typed fields in a host with no canvas (change request 11)?
6. Feature names: `doc-<family>` and `app-<app>` are proposed here; document-api.md names no scheme.
7. Storage quota (64 MiB per user per package) and the `Custom` limit (256 KiB) are data caps and so the owner's
   call.
8. This chapter is about 3,200 lines against a target of 1,600 to 2,200. The brief asks for full signatures, a
   worked example per shape and ten complete plugins; section 11 alone is about 800 lines. If a shorter chapter is
   wanted, sections 5.2 to 5.8 could move to kinds.md and section 11 to its own file.
