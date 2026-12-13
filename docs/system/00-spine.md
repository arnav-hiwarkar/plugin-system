# The Craft plugin system: spine

13 December 2026 · API 4 proposal through D196 · Lead document for `docs/system/`

This page defines the architecture and vocabulary. Later [decisions](decisions.md) amend earlier ones
and take precedence over chapter text. [Limits](limits.md) owns resource limits. The [index](README.md)
separates the current proposal from studies and implementation evidence. Section 12 records differences
from [ADR 0002](../decisions/0002-portable-plugin-kit.md) and API 3 on `archive/pre-redesign-20261212`.
The [migration plan](migration.md) identifies mechanisms to reimplement on the clean upstream snapshots.

## 1. What we are building

One plugin system for every Craft app.

- An author writes Rust against one SDK crate, `craft-plugin`, and ships one file, `name.craftplugin`.
- The file holds one or more **entries**. An entry is one thing a user can use: an effect, a transition, a panel, a
  tool, a text checker, an instrument, an exporter, a preset pack.
- Each entry has a **kind**. A kind is a contract shared by every app that can host it. The same `raster.effect`
  bytes can supply a glow in EffectCraft, FilmCraft and PhotoCraft when each target has a compatible slot.
- WebAssembly runs in a sandbox by default. For speed, plugins can describe a graph of host kernels, submit
  validated shaders or run custom SIMD code over bounded buffers. The optional native tier uses a contained helper.
- The gate limits each use to its declared inputs and authority. A pure Wasm effect using only its supplied
  inputs needs no permission grant. Resource raises have their own review.
- Every app has the same Plugins window: what is installed, what each entry can do in this app, what it may access,
  on and off switches, install from file, logs.

### Design rules

1. **One mechanism per need.** One package format, one ABI, one host-call gate, one UI model, one parameter model,
   one permission list.
2. **The host does the heavy lifting.** Plugins decide; the host computes, draws, schedules, saves and undoes.
3. **Kinds are shared, meaning is local.** The kit owns the contract of each kind. The app owns what the kind means
   in its document.
4. **Correct by construction.** A plugin holds handles the host issued, never paths, pointers or raw IDs. A call the
   manifest did not declare cannot be made. An adapter cannot reach a document without passing the gate.
5. **Nothing silent.** A missing, disabled, failed or slow plugin shows as that, in the document and in the export.
6. **Small core, wide edge.** The engine knows packages, instances, calls, buffers and budgets. Everything else is a
   kind built on top, so new kinds do not change the engine.

## 2. Layers

```text
 author code ──► craft-plugin (SDK) ──► .craftplugin
                                            │
 ┌──────────────────────────────────────────▼───────────────────────────────────────────┐
 │ L5  App                 documents, renderer, audio engine, UI shell                    │
 │ L4  App adapter         crates/plugin-adapter in each app: implements host traits      │
 │ L3  Kinds               drivers for each kind · gate · grants · params · view runtime  │
 │                         compute graph, kernel library, shader runner, services         │
 │ L2  Engine              packages · modules · instances · calls · buffers · budgets     │
 │ L1  Runtimes            Wasmtime (desktop) · browser engine (web) · native helper      │
 │ L0  Wire                types, schemas, the ABI. Shared by guest and host. No deps.     │
 └───────────────────────────────────────────────────────────────────────────────────────┘
```

A layer calls only the layer below it. L0 to L3 and the shared UI live in the kit. L4 lives in each app. craft-libs
gains a few small generic pieces (section 10) and never depends on the kit.

### Crates in the kit repo

The “From” column identifies sources and splits for the [migration](migration.md) from API 3.

| Crate | From | Owns |
|---|---|---|
| `craft-plugin-wire` | split out of `plugin-sdk/src/wire*` | Every type that crosses the boundary, the kind and operation registry, schema generation, validators. `no_std` friendly. The single source of truth: SDK, host, CLI and docs are generated from it. |
| `craft-plugin` | `plugin-sdk` | The author SDK and the only crate an author depends on: the `Plugin` builder, kind traits, parameter derive (through a private proc-macro crate it re-exports), `craft::simd` and `craft::math`, families as cargo features, the guest side of the ABI. |
| `craft-plugin-engine` | `plugin-host/src/runtime/*`, `lifecycle` parts | Package reading and verification, module compile and cache, instances and pools, the call protocol, shared buffers, budgets, the three runtimes behind one trait. Knows no kind and no app. |
| `craft-plugin-host` | `plugin-host` | The kinds layer: one driver per kind, the gate, grants and consent state, parameter evaluation, events, jobs, storage, the local install store. |
| `craft-plugin-compute` | `plugin-host/src/kernels/*`, `plugin-wgpu` | The compute graph, the host kernel library (CPU and GPU twins), the shader validator and runner, tiling, caches, host services (FFT, resample, colour, image codecs, inference). |
| `craft-plugin-ui` | `plugin-ui` | The view runtime: tree diffing, widget set over Craft UI, canvas display lists, overlays, the generated parameter inspector, the Plugins window and consent sheets. |
| `craft-plugin-adapter` | `plugin-adapter` | The host traits an app implements, the helpers that make an adapter small, the conformance suite. |
| `craft-plugin-helper` | `plugin-helper` | The contained process that runs native plugins and speaks the same call protocol. |
| `craft-plugin-test` | `plugin-host/src/testing*`, conformance | A fake host for author tests, golden fixtures, the validator. |
| `craft-ext` | `cli` | `new`, `check`, `build`, `test`, `pack`, `inspect`, `validate`, `dev`, `run`, `bench`, `doc`, `offers`, `pin` ([tooling.md](tooling.md)). |

Port local staging and leases into `craft-plugin-host`. The [API 4 dependency graph](migration.md#3-drop-list)
excludes upstream `ext-store` and `ext-core`, the archived market, signing and the catalogue.

## 3. The plugin model

### Package

A `.craftplugin` is a deterministic ZIP with `plugin.json`. It may include `wasm/<name>.wasm`,
`native/<target>/<lib>`, `shaders/*.wgsl`, `assets/`, `presets/` and `locales/`. Its identity is the SHA-256 of its content index. Nothing in it
runs at install. The manifest is generated from the code and `Craft.toml`; authors do not write it by hand.
For a Wasm descriptor export, `craft-ext build` runs it once on the author's machine with no host
calls served. Static entry rows describe native-only code. `craft-ext pack` writes `plugin.json`. A host reads only `plugin.json`: it
never runs code to learn what a package contains, and it refuses any call, entry, parameter or permission the
manifest does not list. A package with no code (presets, LUTs, templates, brushes, palettes, shaders with a declared
interface) is a first-class plugin. Two more files install the same way and carry no code: a model pack
(`name.craftmodel`, one graph and its weights) and a licence file (`name.craftlicence`, checked offline by the host).

### Entry, kind, slot

- **Entry**: one contribution in a package, with a stable id (`com.example.paper/soft-light`).
- **Kind**: the contract an entry implements, named `family.role` with a version: `raster.effect@1`,
  `audio.instrument@1`, `text.checker@1`, `ui.panel@1`.
- **Slot**: a place in an app that hosts a kind. EffectCraft's layer effect stack is a slot for `raster.effect`.
  PhotoCraft's smart filters are another slot for the same kind. An app publishes its slots as its **offer**
  (`offers/<app>.<target>.json`, one per build target, generated from its adapter).
- **Binding**: an entry matched to a slot in one app. Keep eligible implementations per entry and slot, each with its own [proved capabilities](adapter.md#61-what-an-app-publishes).
  Seal one authorized choice for each use. An effect can keep its generated controls when its editor cannot bind.

A kind version is a promise. The core of a kind is what every host of that kind must do. Anything only some hosts
can do, and anything added after release, is an **extension**: a named, versioned addition (`temporal@1` for frames
at other times, `outputs@1` for extra outputs). A slot lists the extensions it offers, an entry lists the ones it
requires and the ones it can use, and binding compares the two without running code. Even a core entry
must match its layouts, operations, limits, execution path and required sinks on the
[qualified target](adapter.md#61-what-an-app-publishes). A change every entry must follow is a new kind version
(`raster.effect@2`), and an app may host both. Start a [new contract](kinds.md#18-adding-a-kind-or-an-extension) in its adapter under
`app.<app>.*`. Qualify the shared part in both apps before promotion.

### The nine shapes

Every kind is a specialisation of one of nine shapes. The engine and the SDK are built around the shapes, so a new
kind costs a schema and a driver, not a new mechanism.

| Shape | What it is | Examples of kinds | Runs | Host calls while running |
|---|---|---|---|---|
| **Processor** | A pure function over buffers the host schedules | `raster.effect`, `raster.generator`, `raster.transition`, `audio.effect`, `audio.instrument`, `note.effect`, `material.node`, `paint.brush`, `vector.effect`, `table.function`, `expr.function` | Compute pool or audio thread | None |
| **Command** | Something the user or automation invokes; reads and edits the document in one transaction | menu commands, keyframe assistants, batch actions, macros, CAD commands | Plugin session | Yes |
| **Provider** | The host asks, the plugin answers | `text.checker`, `text.completion`, `doc.checker`, `geometry.snap`, `cite.source`, `asset.source`, `data.connector`, `io.importer`, `io.exporter`, `io.codec` | Session, Job lane or compute pool by phase | Declared reads and explicitly offered local computation on authorized inputs. A proposal alone grants no calls or edits |
| **View** | Host-rendered widgets, a value editor or retained marks | `ui.panel`, `ui.inspector`, `ui.param`, `ui.page`, `ui.status`, `ui.overlay`, `ui.lane` | Plugin session | Within the slot. A parameter editor receives only a value draft and widgets |
| **Tool** | An interactive tool in a viewport: pointer stream in, overlay and edits out | `tool.pointer` for drawing, selection, gizmo and timeline tools | Plugin session | Yes |
| **Job** | Long background work with progress and cancel | trackers, analysis, bakes, batch export | Job lane | Yes |
| **Hook** | Runs on an app event or a timer | before save, after export, on selection change | Plugin session | Yes |
| **Element** | Content the plugin owns inside a document, stored with a fallback the app can show without the plugin | live objects, fields, widgets, custom entities, generated layers | Processor and View rules apply to its parts | As its parts |
| **Asset** | Data with no code | presets, LUTs, palettes, brushes, templates, themes, shader packs, snippets, dictionaries | Never | None |

The full list of kinds, with each contract, is in [kinds.md](kinds.md).

### Lifecycle

```text
file ─verify─► Installed (off) ─bind to this app's offer─► per entry: Eligible | Not hosted here (why)
Eligible ─user turns on, grants what it asks─► Active ─► Suspended (why) | Off
```

Install never runs code. An entry without standing grants can be enabled without a permission sheet.
Resource increases still need approval where permitted. State is per user profile, per app,
per entry and installation, keyed by package digest. On a verified continuous update carry
only the [approved intersection](permissions.md#10-identity-and-trust-without-a-marketplace)
for an unchanged or narrower request. Preserve refusals, Off and suspension. Never move live
state, pending work or placement pins to the new digest.

## 4. The engine

The engine knows five things.

| Concept | Meaning |
|---|---|
| **Package** | Verified, immutable, addressed by digest. |
| **Module** | The compiled code of a package for one runtime. Compile once per compatible digest and reuse authenticated snapshots where available (D116). |
| **Instance** | One mutable copy of a module for an entry and exact admitted scope. Share scheduling and immutable code. Jobs and live streams own separate instances. See [engine §6.2](engine.md#62-authority-contexts) and D117. |
| **Call** | `call(instance, entry, phase, message, buffers) -> reply`. The only way code runs. |
| **Budget** | Memory, work time, elapsed time, output size and call count for one call. Exceeding it ends the call, never the app. Admission depends on the machine. Only trusted UI can show shared capacity ([limits.md](limits.md)). |

### Runtimes

One trait, three implementations, the same wire messages on all three.

| Runtime | Where | Notes |
|---|---|---|
| Wasmtime | Desktop | Cranelift with SIMD, authenticated compiled cache and epoch checks for all calls (D115–116). Deadlines cover guest execution and host work separately. Qualify offline audio first. A separately qualified live path uses D109’s CPU-time stop and advisory device period. A non-real-time desktop gives no hard wall-clock deadline or glitch-free guarantee. |
| Browser | Web builds | Use the browser engine in a qualified worker with a tested wait or suspension route. Live worklets stay withheld. Qualify mobile browsers separately in the foreground. Offline capture replay uses pinned Wasmtime with fuel and a fixed recorded copy-on-write setting. The bounded pure converter is a separate path. |
| Native helper | Desktop, opt in | A contained child loads `native/<target>` and uses shared memory. Apply [helper slots](native.md#authority-and-placement) separately to document work and documentless sessions. Each process serves exactly one authority context for life. Reap before reusing the slot. It is a 64-bit process whose memory and worker threads are declared and admitted. There is no in-process native tier. |

The [performance review](research/performance-review.md) separates earlier kernel measurements
from production comparisons. Qualify installed packages with guarded execution, output checks,
scheduling, transfers and cancellation enabled on each target.

### ABI

The portable variant is a core WebAssembly module. No WASI. It exports `craft_abi`, `craft_alloc`, `craft_free` and
`craft_call` and one `memory`, and may import only `craft.host_call`. Import-free modules are valid. API 4 keeps API 3's alloc, free and call
pattern. An optional export, `craft_descriptor`, returns the module's description; only `craft-ext` calls it, at build
time, and a host never does. A module must
fit the feature profile **`craft-wasm-1`**: fixed-width SIMD (`simd128`), bulk memory, sign extension, saturating
conversions, multi-value, mutable globals and reference types (function tables only; no host reference crosses
the boundary) are in; relaxed SIMD, threads, shared memory, memory64, exceptions and
garbage collection are out, because they break bit-exact output or the one-memory model. The control
message encoding is a compact binary form generated from `craft-plugin-wire` (JSON stays available for tools and
debugging). Bulk data never goes in a message: it travels in **buffers**.

The ABI is language neutral and documented. The first-party SDK is Rust. Other languages, and a script tier (a small
interpreter shipped as an ordinary plugin), build on the same ABI without the kit knowing.

### Buffers

A buffer is a block of pixels, samples, text, geometry or bytes with a typed layout. The host places a call's input
buffers in the instance's memory before the call and validates output there before consumption. Count
[payload copies](engine.md#87-copy-counts) separately from device transfers. Layouts are fixed and versioned (`rgba32f premultiplied linear`, `f32 planar audio`, `utf8 text with
run table`, `path segments`). The guest sees safe slices. An edge whose two ends are on the GPU never brings pixels to
the CPU. A plan that mixes CPU and GPU passes, or ends in a CPU sink, pays one explicit, budgeted transfer per
crossing.

### Two execution contexts

| Context | Used by | Threading | State | Host calls |
|---|---|---|---|---|
| **Session** | Commands, views, tools, hooks, session providers and Jobs | Serialize ordinary calls through the package actor. Each Job segment runs outside it in a dedicated instance. Keep both off UI and render threads | Entry-local state for the life of the exact binding. Named records link authorized entries | Synchronous for the author. The app continues while the guest waits |
| **Compute** | Processors and compute phases | Pool interchangeable instances only within an identical admitted scope. Pin one audio instance per placement. Splits may require several calls per block | Residual bytes cannot be relied on. Supply declared state from the host. A pinned audio instance keeps transient signal state. The host owns saved data | None. Supply inputs before entry |

The app never waits on a session call. It sends, shows the pending state and applies the reply when it arrives. This
removes the deadlock and re-entrancy problems of API 3 and makes the same protocol work in a browser worker and a
helper process.

A Job is a sequence of **units** in one guest call per uninterrupted segment (D106).
A successful checkpoint commits a unit and [eligible local cursor](permissions.md#job-units-pause-and-resume)
together. Group the run's committed edits for undo. A Job that keeps checkpointing has no total time or call limit; the
user can pause or cancel at any unit, and resume is always the user's action, never the result of opening a document.
A final successful return can submit the last unit without a checkpoint. Cancel ends the run and offers Keep or Undo for committed work. Only eligible paused or interrupted work can resume.

A graph processor has two ordinary compute phases: **plan** (given parameters, time and output request, return what to
read and what graph to run; pure, cheap, cached) and **run** (only for custom CPU kernels: fill output buffers from
input buffers). Its static description (identity, parameters, operations, permissions) is in the manifest and costs
no call.

`plan` always receives what the host already knows about each input: bounds, pixel grid, format, time range, rate.
When a plan depends on an input's content (an emitter that needs the alpha bounds, a look that needs the histogram),
it answers with a **probe**: a short list of reductions from a fixed set (content bounds, statistics, histogram, a
thumbnail of bounded size, the result of a small graph). The host computes them, caches them like any result, and
calls `plan` again. Apply `probe.rounds` (two at most). An entry needing more must over-request instead.

On a qualified live audio path measure each call against its advisory device period. Record cycle totals, misses and late arrivals. Keep valid late output for an open destination. Native adds one fixed quantum per node. Close a
missed slot once and discard its eventual reply. Only a trap or CPU-time stop bypasses a placement.
Web needs a qualified metered worklet with the same stop rule. Offline rendering uses a fresh instance
under a cancellable budget and never publishes an emergency substitute. See [engine §§11.6–7](engine.md#116-live-audio-timing)
and [the event layout](engine.md#81-layouts) under D109 and D120. A sampled instrument keeps the head of
each region resident. The loader reads ahead in a separate host pool and stages bounded intervals for playback.

## 5. Compute paths and their costs

An author picks per pass. One effect can mix all four.

| Path | The plugin supplies | The host runs | Costs to measure |
|---|---|---|---|
| **Graph** | A plan: nodes from the host kernel library (blur, convolve, warp, composite, colour, keying, noise, distance fields, optical flow, FFT, resample) wired together with parameters | Its own optimised CPU and GPU kernels, fused and tiled | Planning, validation, scheduling and any difference in residency or fusion |
| **Shader** | WGSL fragment functions with a declared interface; parameters arrive as uniforms. Compute passes are the `gpu-compute@1` extension, draws of geometry the `draw@1` extension | The shader on its own device, in passes the plan lists, with feedback buffers, mips and multiple targets | Compile, submission, validation and waits. No pixel readback between resident GPU passes |
| **Kernel** | A Wasm function over tiles or blocks, written with the SDK's vector and math types | Calls it on the compute pool with buffers lent in the guest's own memory | Check guarded SIMD and scalar paths against a native build using the full vector set |
| **Native** | The same kernel built for the host triple | Calls it in the helper over shared memory | Process admission, exchange, validation and confirmed disposal |

Rules for scheduling and checking results

- The per-request plan is execution data. It may come from code or a host-native editable graph, which keeps its own saved definition. For a standard host-kernel graph, qualify fusion or offer a qualified custom kernel under the same input, output and delivery contract.
- Preview and export run the same plan. A shader needs a qualified device, hardware or software. No CPU twin is required.
- Derive each input region and tile halo from checked operation footprints, samplers and output demand. Supply only the authorized portions.
- A plan can name extra typed outputs beside the main one (coverage, object ids, depth, motion vectors). Another
  placement takes one as an input by reference, so mattes and id planes travel without a detour through colour.
- In a slot the document saves and re-evaluates, a processor keeps the pixel grid the host asked for; its bounds
  may grow by a declared reach. Changing resolution belongs to commands, exporters and export-only slots.
- The core shader profile is full-screen fragment passes. Withhold it without a qualified device. The
  `gpu-compute@1` extension adds compute passes and storage buffers. The `draw@1` extension adds draws of host-owned
  vertex, index and instance buffers with a depth attachment, for particles and scene-style effects. The plugin
  never holds the device.
- Results are cached by content: package digest, entry, parameters, input identities, time, region, quality.
- Audio processors run on the audio thread in a pre-grown instance: no allocation, no host call, events with sample
  offsets, declared latency and tail.
- Host **services** provide FFT, resampling, colour transforms, image and
  audio decode, text shaping, a font resolver, text recognition, geometry booleans, and tensor inference on the
  operator profile `craft-nn-1`. Bind each model by declared asset and digest. The [inference contract](compute.md#inference-service)
  admits raster plan nodes and specific session calls per slot. Analyze audio in a separate Job (D123). An audio processor cannot call out, so its FFT, resampling and oversampling come from
  `craft::dsp`, a library linked into its module.
- The Graph path is not only for pixels. A family may publish its own node library, so a `cad.feature` plans exact
  modelling operations and a `material.node` plans host graph nodes the same way.
- A plan can bind more than frames: a range of a placement blob, the active selection or a mask as coverage, the
  layer's source before effects, a window of audio samples (`sound`), a few anchor frames anywhere in the clip, one
  layer at many times, and another entry of the same package or a host effect as a node (`nest`).
- An entry may accept other colour layouts than `rgba32f` (CMYK, Lab, grey, spot planes). The host converts, or
  refuses and says why.
- Simulations keep state in feedback history the host checkpoints, and get host sort, bin and scan operations under
  `gpu-compute`.

Details and the performance contract are in [compute.md](compute.md).

## 6. The document API

Plugins that read or change a document use three levels. All three go through the gate and the app's own undo.

1. **Common document model.** Every app exposes its document as a tree of typed **nodes** with stable ids,
   **properties** (static or animated) and a published **schema**. A plugin can walk, query, watch and edit any app's
   document with one API: `doc.selection()`, `node.get(prop)`, `tx.set(node, prop, value)`. Edits happen in a
   **transaction**: staged, validated by the app, committed as one undo step or dropped.
2. **Families.** Typed, portable wrappers over the common model for a domain: `motion` (layers, keyframes), `timeline`
   (tracks, clips), `image` (layers, masks, selection, channels), `vector` (paths), `text` (stories, ranges,
   anchors), `table` (cells, ranges), `audio` (tracks, regions, and one `notes` view shared by MIDI regions and
   patterns), `graph` (nodes, ports), `scene` (cameras, lights, meshes), `page` (spreads, frames), `cad` (entities,
   constraints), `catalog` (library items, versions, collections, keywords, ratings). Match each required operation, projection, version and scope in the target slot. A read that may not have data yet answers ready, empty, missing or
   pending, never a silent blank.
3. **App commands.** Use generated bindings for the exact actions the app exposes to guests. Check the
   declared operation, phase and all resolved effects before dispatch.

Text checkers need both read and proposal authority through acceptance. A whole-word rule
needs evidence of both boundaries inside the admitted projection. Expire a selection fix after
a selection change even when the same bytes are selected again ([D190](sdk.md#511-providers)).
Fixes need declared proposal operations and host review before adoption.
A snap provider returns points. The host ranks them and rechecks the target before use.

Four rules make this scale. Reads are paged, and a projection read returns plain values with no handles, so a scan of
100,000 rows costs a few dozen calls. Edits take lists (keys, rows, items), so one user action is one step and one
undo. Large pixels never pass through a transaction: session code gets a host-owned `RasterSource` by running a graph
or writing tiles, and image edits take it by reference. Session code can ask the host for the evaluated pixels or
statistics of a node, item or region.

The [roadmap](roadmap.md#other-work-in-the-first-hosts) targets `motion` as the first full family.
It covers ordered shape contents, keys with ease and stable IDs, expression reads, writes and samples,
markers, pins, stored animation fragments, relink, deep duplicate and the render queue. The narrow
text pair can proceed after FilmCraft without waiting for that entire family. The `cad` family
carries exact curves (`curves64`).

## 7. Plugin UI

The plugin describes; the host draws with Craft UI. Nothing is drawn by guest code on the UI thread.

| Layer | What the author writes | What the host does |
|---|---|---|
| **Parameters** | A parameter struct with a derive | Builds the inspector, keyframing, presets, undo, automation, dynamic visibility |
| **Views** | `View::ui(&mut self, ui, cx)`, the existing immediate-style builder; it produces a keyed tree of host widgets | Keeps the tree, diffs it, lays out, draws, scrolls, edits text, animates, exposes accessibility. Runs `ui` again only when the plugin's state changed or an event it handles fired. An unchanged panel receiving no events or timers needs no guest calls |
| **Canvas** | A display list (paths, text, images, gradients, clips, hit regions) or a shader, inside a view | Draws it natively; hit-tests without a call |
| **Viewport** | Overlays, handles and tools in the app's coordinate spaces | Draws over the document view, captures the pointer, snaps |
| **Slots** | Where a view goes: dock panel, inspector section, toolbar, tool palette, menu, context menu with quick actions, command palette, status bar, dialog, import page, export page, preferences page, welcome screen, workspace (a full-window page), timeline row, clip editor, instrument window, node palette, element properties | Places it, saves layout, keeps a placeholder when the plugin is missing |

A plugin can **add** to any slot, **extend** a built-in panel through named extension points, and **replace** a
replaceable built-in panel when the user chooses it in the Plugins window. The built-in stays one click away.
The host owns consent, save prompts and the Plugins window. From L0 put each decision on an unobscured host-owned surface with exclusive input and no overlapping guest layer. Accept only a fresh verified action on the current review. Withhold approval if the route cannot prove these conditions. See UI §10 and D119.

A page can be bound to a command's draft or to a placement. The page and the canvas then show the same pending state,
and OK commits once. Inside it the host renders a live preview with the plugin's parameter overrides; those pixels go
to the screen, not to the plugin. This is how a filter with its own designer window is built.

## 8. Permissions

A short list, enforced at one gate, shown in one place.

| Permission | Lets an entry | Prompt |
|---|---|---|
| none | Compute on inputs the host hands it, draw its own UI, keep its own settings and store. When declared: write its own data on its own placements and read the frames of its own inputs | Never; a plain line at consent |
| `document.read` | Read the open document (scope: selection, or whole document; personal fields such as location, faces and contacts only when named) | On enable |
| `document.propose` | Offer findings and fixes the user reviews; the app applies an accepted fix | On enable |
| `document.edit` | Change the open document through transactions | On enable |
| `media.read` | Read pixels, frames and samples of items other than its own input | On enable |
| `files` | Read files the user picks by range, write through a host-streamed sink, or use a folder the user grants and may save as a named location | The picker is the grant |
| `clipboard` | Read and write the clipboard | On enable |
| `network` | Reserved for a later broker | Unavailable |
| `local-service` | Reserved for a later broker | Unavailable |
| `devices` | Reserved for a later broker | Unavailable |
| `transfer` | Receive or send a typed value between two Craft apps | Each transfer |
| `background` | Run hooks and timers with no UI open | On enable |
| `ui.replace` | Replace a built-in panel | When the user chooses it |
| `native` | Run native code in the helper | On enable, with a warning |

Private settings and a private store (an evictable cache and a kept index, with a quota the user sees) need no
additional permission family. The host resolves [store keys](permissions.md#package-resources-settings-and-store)
within the current source restrictions. Only trusted host UI shows shared free space.
Required and optional declarations for `network`, `local-service` and `devices` fail core binding (D67, D69). A paid plugin reads `cx.entitlement()`: the host checks a licence file offline. Sending a file to
another program is a host action the user sets up; a plugin never names a program.

Grants are per entry, per app, per profile. The consent sheet lists entries with what each asks, in plain words.
Files are reached only through broker handles; a path is never an argument. Keep a bounded [local activity log](permissions.md#12-privacy-and-activity)
of checked outcomes. Full design in [permissions.md](permissions.md).

## 9. Documents that use plugins

- The native owner stores one [framed placement](persistence.md#2-the-placement-record) with stable identity,
  pin, authored lanes and keys, references, private state and fallback. Keep typed values as managed assets.
- A placement pins four things: the kind version, the entry's saved-state version, the package version and the
  package digest. Updating an installed plugin leaves every document's pin alone until the user upgrades the
  placement, which is one undoable step.
- Opening a document never runs or enables a plugin, even one that is already on. The app shows saved or cached
  results. Plugin code runs when the app next evaluates (a render, a recalculation, playback), and only for entries
  this user already turned on. A document cannot turn a plugin on.
- Merge independent parameter and key edits only when the full result is valid. Keep opaque writes whole.
  [Shared undo](persistence.md#undo-and-shared-history) checks every accepted write identity in the group.
  For shared widgets keep the latest accepted whole write per verified editor. Recheck the saved
  picture and accessible text against the merged inputs before use ([D134](persistence.md#shared-widget-recovery)).
- A fallback an app must lay out without the plugin (an inline field, an anchored object) carries its measured
  size, baseline, ascent, descent and accessible text.
- Where the app's own file cannot carry records (a signed PDF), they live in a sidecar inside a portable bundle.
- Gate every [reader and cleanup route](research/persistence-review.md#reader-examples) before live writes.
  Include history and recovery. Distinguish committed edits, visible saves and confirmed durability (D168–169).
- A placement may own named **blobs** beside its typed data: paged, content-addressed, stored with the document,
  counted against a quota the user sees. Stored analysis is keyed by source time and carries a source stamp; an edit
  that changes what it was computed from marks it stale, and the placement shows it.
- A rendered file needs proof that the [writer consumed the required output](adapter.md#what-reached-the-writer).
  A file export requires a [qualified destination](permissions.md#output). A browser download alone
  cannot confirm publication. Require a whole switch for a single file or new folder. For a set in an existing
  folder require guarded recovery. Confirm delivery only for a complete set or each complete item
  when per-item outcomes were declared. Check the broker outcome for every file.
  Before broker handoff revocation stops publication. After handoff the broker must
  reconcile the admitted set, even if no file has moved. Stop subsequent items.
  Recovery can leave an unconfirmed result or an outside replacement.
- With the plugin missing or off, the document opens, the instance shows as missing, the fallback is used where the
  kind has one, everything is kept on save, and export warns or stops according to the kind.
- Share opaque record handling in craft-libs. Each app must protect every native reader, save root,
  recovery path and cleanup route. Refuse incompatible work before it can lose data.
- An explicit [upgrade](persistence.md#one-upgrade-plan) uses host mappings and optional pure entry conversions.
  Keep each brokered [transfer](persistence.md#11-copy-drag-and-transfer) single-use across retry and undo.

Full design in [persistence.md](persistence.md).

## 10. What each app does

An app adds one crate, `crates/plugin-adapter`, that implements the host traits for the kinds it hosts, and registers
its slots. The kit supplies everything else. Target `adapter.lines` (2,500 handwritten lines) for a second app that hosts kinds
another app already hosts. The count is handwritten non-test Rust in `crates/plugin-adapter/src`, document
projection included; generated bindings, exposure fields on existing app types and the conformance subject are not
counted.

Shared changes made once in craft-libs: preserve unknown plugin records in the document formats, a parameter and
keyframe bridge, panel and slot registration in Craft UI with placeholders, the command registry exposure flags, and
stable node ids where an app lacks them. Unloading without a restart, staged export sinks and the origin tag the
gate checks add three more; the full list is in [adapter.md](adapter.md) section 9.

Per-app plans are in [apps/](apps/README.md). The adapter contract is in [adapter.md](adapter.md).

## 11. Words

| Word | Meaning |
|---|---|
| Package | One `.craftplugin` file |
| Entry | One contribution in a package |
| Kind | The shared contract an entry implements |
| Shape | One of the nine families of kinds |
| Slot | A place in an app that hosts a kind |
| Offer | The list of slots, families, commands and services an app publishes |
| Binding | An entry matched to a slot |
| Instance (engine) | A live copy of a module |
| Placement | One saved use of an entry in a document (an effect on a layer, a node in a graph) |
| Mount | One live view in one slot in one window |
| Session | A plugin's long-lived actor in one running app |
| Plan | Data describing what a processor reads and what the host should run |
| Gate | The single choke point every host call passes |
| Grant | A permission the user gave an entry in an app |
| Handle | An unforgeable reference the host issued for a resource |
| Transaction | A staged set of edits committed as one undo step |
| Fallback | What a document shows for a placement when its plugin is not there |
| Blob | Large data a placement owns, written and read by page |
| Unit | One budgeted step of a Job, ending at a saved checkpoint or segment end |
| Location | A folder grant the user saved by name for one package |
| Store | A package's private cache and index, with a quota |
| Model pack | A separately installed, verified graph and its weights |
| Publication | One brokered export, committed as a set or by declared whole items. A submission key cannot prove delivery |
| Limit | A named number in limits.md |

## 12. What changes from the existing kit and from ADR 0002

| Topic | API 3 kit | ADR 0002 | This design |
|---|---|---|---|
| Starting point | — | New repository, old kit is evidence | Build API 4 in the kit repo on the clean baseline, porting selected mechanisms |
| Kinds | Effect, panel, tool, command, task, hook, shaped by EffectCraft | Four axes per entry | Nine shapes, a registry of kinds, slots per app |
| Host calls | Synchronous, re-entrant on the caller's thread | No imports, request and resume turns | Synchronous for the author, one import, guest on its own thread, none in processors |
| Pixels | Copied in and out, JSON control | Arena spans | Shared buffers, binary control |
| GPU | Host kernels plus guarded passes | Third-party shaders deferred | Plugin WGSL shaders are a first-class path |
| Web | Not covered | wasmi worker | Browser engine in a worker. Offline Wasmtime fuel replay and a separate bounded pure converter |
| Native | Helper, partial containment | Deferred until proofs | Designed in full, off until each OS passes its containment tests |
| Permissions | Five, per plugin | Many, per entry with generations | Thirteen families with scopes, plus none; per entry, one gate |
| Document access | Motion-shaped `doc_core` | Typed operations per family | Common node model, families, app commands |
| UI | Retained panels and forms | Trusted Craft UI integration | View trees over Craft UI, canvas, viewport, slots, replace |
| Network | None | None | Unavailable in the core (D67) |

## 13. Adapter levels

The Plugins window summarizes the [locally qualified offer](adapter.md#61-what-an-app-publishes).
Recompute the level when a required route disappears. A level grants no authority and promises no specific
slot. An app without a processing pipeline can skip L1 and supply its headless runner at L2 for a `text.checker`.
One step comes before any level in every app: keep plugin records the build does not understand, because an older
build will open files a newer one wrote.

| Level | The app hosts | Typical cost |
|---|---|---|
| L0 | The Plugins window, install from file, Asset kinds (presets, LUTs, palettes, themes, templates) | Package verification and host UI. No guest execution |
| L1 | Processor kinds through its render, audio or evaluation pipeline, with generated parameter UI and saved placements, and the headless runner that `craft-ext test --app` and `validate --app` drive. Every output path (preview, export, thumbnails, proxies, print) goes through the same driver | The main adapter work |
| L2 | Session kinds: commands, panels, tools, jobs, hooks, providers, through the document API and UI slots | Grows with the command registry |
| L3 | Elements, panel extension points and replacement, cross-app transfer | Per app, by demand |

## Appendix A. Kind names, version 1

These names are fixed for all chapters. [kinds.md](kinds.md) owns each contract. A reference-ecosystem workflow
(tracker, keyer, rig, citation manager) is built from one or more of these.

| Shape | Kinds |
|---|---|
| Processor | `raster.effect`, `raster.generator`, `raster.transition`, `raster.blend`, `color.transform`, `vector.effect`, `vector.generator`, `mesh.effect`, `cad.feature`, `material.node`, `paint.brush`, `motion.modifier`, `expr.function`, `table.function`, `audio.effect`, `audio.instrument`, `note.effect` |
| Provider | `text.checker`, `text.completion`, `doc.checker`, `geometry.snap`, `cite.source`, `asset.source`, `data.connector`, `io.importer`, `io.exporter`, `io.codec`, `io.preview`, `ui.decorations` |
| Command | `command` |
| View | `ui.panel`, `ui.inspector`, `ui.param`, `ui.page`, `ui.status`, `ui.overlay`, `ui.lane` |
| Tool | `tool.pointer` |
| Job | `job` |
| Hook | `hook.event`, `hook.timer`, `hook.check` |
| Element | `element.object`, `element.field`, `element.widget`, `element.chart` |
| Asset | `asset.preset`, `asset.lut`, `asset.palette`, `asset.gradient`, `asset.brush`, `asset.pattern`, `asset.template`, `asset.theme`, `asset.workspace`, `asset.keymap`, `asset.shader`, `asset.dictionary`, `asset.snippet`, `asset.macro`, `asset.model`, `asset.mesh`, `asset.font`, `asset.bank`, `asset.locale` |

Notes on the less obvious ones:

- `asset.shader` is a WGSL file plus a parameter table. The host turns it into a `raster.effect`, a
  `raster.generator` or a `raster.transition` with no compiled code, so a shader author needs no Rust.
- `hook.check` runs at a named moment (before save, before export, before close) and answers allow, warn or block.
- `doc.checker` returns findings on nodes; `text.checker` returns findings on text ranges. Both can attach fixes. A
  fix is a staged transaction (it may be structural, such as a tag-tree repair) that the user reviews and the app
  applies; the entry never commits it.
- `motion.modifier` changes property values per element (per glyph, per shape copy, per point) and is what text and
  shape animators are built from.
- `ui.lane` is a row in a timeline, track list or layer list.
- `ui.decorations` supplies badges and marks on items (layers, clips, cells, rows) as data the host draws.
- A Processor entry may also carry one session-side part, the `interact@1` extension, that draws and handles its
  on-canvas controls. It is the only part of a Processor that runs in the session.
- A placement can carry **placement data**: a typed, versioned blob of bounded size saved with it. Session entries
  of the same package write it in a transaction; the Processor reads it as an input. This is how a denoise
  profile, track data or a synth program reaches a pure Processor. Large data goes in named blobs beside it.
- A **controls** entry supplies parameters to a rig or expression. Its pass-through plan avoids a pixel
  pass. Charge planning and evaluation.
- `asset.model` pins an inference graph and its weights, embedded or separately installed; `asset.mesh` is 3D geometry, with timed sequences.
- `ui.page` is a view in a frame the host owns: import, export and preferences pages, welcome cards, modal dialogs
  and full-window workspaces. `ui.panel` is a view the user docks. There is no separate dialog kind.
- The extensions of each kind are listed in [kinds.md](kinds.md) section 3.2. Only listed shared names are eligible.
  [App-specific contracts](kinds.md#18-adding-a-kind-or-an-extension) use their adapter's registered namespace.
- A stateful Processor (simulation, feedback) declares its state; the host owns, checkpoints and restores it.
- `cad.feature` is a parametric modelling step: named topology in, a plan of exact host modelling operations out.
- Control outputs (modulation sources) and note ports are port types on processor kinds, not kinds. A control
  output takes effect at the start of the next block in every host, so render order never changes the result.
- `paint.brush` has two stages in one kind: a stroke stage (samples in, samples out) and a dab stage (samples in,
  dabs out). An entry implements either or both.
- `command` can ask typed questions while it runs: a choice, a node, text or a number everywhere; a point, a
  distance or an angle where the app offers `prompts`, each with optional keywords. Only [eligible values](permissions.md#commands-and-batches)
  enter a macro. Replay repeats the checks. It cannot replay an approval.
- `io.exporter` writes bytes to a staged sink, takes picture and sound together, returns a typed plan the host
  previews and executes (imposition, toolpath, placement), or filters another exporter's staged output (`chain`).
- A hook event can define a typed, bounded reply (an ordered list of actions from that event's vocabulary) that the
  host applies. A check the host consumes before an irreversible action (send, publish) gives the entry no
  transaction and no confirmation route.
- `asset.shader` and shader passes name an interface: `image`, `canvas` or `surface` (material shading in a lit
  viewport).
- `asset.template` covers symbol libraries and reusable graph instances; graphic styles are `asset.preset`.
- `device.script` (hardware controller scripts) is reserved. No core offer.
