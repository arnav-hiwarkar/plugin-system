# The Craft plugin system: spine

12 December 2026 · Design, not yet built · Lead document for `docs/system/`

This page fixes the shape of the whole system and the words every other page uses. When another page in
`docs/system/` disagrees with this one, this one wins until it is changed here. It builds on the kit that already
exists (API 3, eleven crates, the EffectCraft adapter and 17 plugins on `archive/pre-redesign-20261212`) and on the
two research passes in `docs/redesign/`. It replaces [ADR 0002](../decisions/0002-portable-plugin-kit.md) where the two
differ; the differences are listed in section 12.

Revision 2 (12 December 2026) applies decisions D56 to D99, which came from testing the design against real plugins of
the source products ([needs/](needs/README.md)). Every numeric limit lives in [limits.md](limits.md) and nowhere else.

## 1. What we are building

One plugin system for every Craft app.

- An author writes Rust against one SDK crate, `craft-plugin`, and ships one file, `name.craftplugin`.
- The file holds one or more **entries**. An entry is one thing a user can use: an effect, a transition, a panel, a
  tool, a text checker, an instrument, an exporter, a preset pack.
- Each entry has a **kind**. A kind is a contract shared by every app that can host it. An app says which kinds it
  hosts. A glow is a `raster.effect`, so it runs in EffectCraft, FilmCraft, PhotoCraft and every other app that hosts
  `raster.effect`, from the same bytes.
- Plugins run sandboxed as WebAssembly by default. Heavy work runs at native speed because the host does it: the
  plugin describes the work (a graph of host kernels and its own shaders) or runs its own SIMD kernel on memory the
  host shares with it. A native tier exists for the few workloads that need it.
- A plugin can only touch what the user granted. A pure effect needs no grant and shows no prompt.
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

### Crates (kit repo, evolved from the existing eleven)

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

`ext-store` stays as the local install store inside `craft-plugin-host`. `ext-market`, `ext-core` signing and the
catalogue stay parked: nothing in L0 to L3 depends on them.

## 3. The plugin model

### Package

A `.craftplugin` is a deterministic ZIP: `plugin.json`, `wasm/<name>.wasm`, optional `native/<target>/<lib>`,
`shaders/*.wgsl`, `assets/`, `presets/`, `locales/`. Its identity is the SHA-256 of its content index. Nothing in it
runs at install. The manifest is generated from the code and `Craft.toml`; authors do not write it by hand.
`craft-ext build` asks the freshly built module for its descriptor once, on the author's machine, in the engine with
no host call served, and `craft-ext pack` writes the result into `plugin.json`. A host reads only `plugin.json`: it
never runs code to learn what a package contains, and it refuses any call, entry, parameter or permission the
manifest does not list. A package with no code (presets, LUTs, templates, brushes, palettes, shaders with a declared
interface) is a first-class plugin. Two more files install the same way and carry no code: a model pack
(`name.craftmodel`, large model weights) and a licence file (`name.craftlicence`, checked offline by the host).

### Entry, kind, slot

- **Entry**: one contribution in a package, with a stable id (`com.example.paper/soft-light`).
- **Kind**: the contract an entry implements, named `family.role` with a version: `raster.effect@1`,
  `audio.instrument@1`, `text.checker@1`, `ui.panel@1`.
- **Slot**: a place in an app that hosts a kind. EffectCraft's layer effect stack is a slot for `raster.effect`.
  PhotoCraft's smart filters are another slot for the same kind. An app publishes its slots as its **offer**
  (`offers/<app>.<target>.json`, one per build target, generated from its adapter).
- **Binding**: an entry matched to a slot in one app. Binding is per entry, so an app can run a package's effect and
  ignore its timeline panel.

A kind version is a promise. The core of a kind is what every host of that kind must do. Anything only some hosts
can do, and anything added after release, is an **extension**: a named, versioned addition (`temporal@1` for frames
at other times, `outputs@1` for extra outputs). A slot lists the extensions it offers, an entry lists the ones it
requires and the ones it can use, and binding compares the two without running code. An entry that uses no
extension runs on every host of its kind. A change every entry must follow is a new kind version
(`raster.effect@2`), and an app may host both. A contract only one app needs starts as `app.<app>.<name>@1` in that
app's adapter and is promoted to the shared registry when a second app needs it.

### The nine shapes

Every kind is a specialisation of one of nine shapes. The engine and the SDK are built around the shapes, so a new
kind costs a schema and a driver, not a new mechanism.

| Shape | What it is | Examples of kinds | Runs | Host calls while running |
|---|---|---|---|---|
| **Processor** | A pure function over buffers the host schedules | `raster.effect`, `raster.generator`, `raster.transition`, `audio.effect`, `audio.instrument`, `note.effect`, `material.node`, `paint.brush`, `vector.effect`, `table.function`, `expr.function` | Compute pool or audio thread | None |
| **Command** | Something the user or automation invokes; reads and edits the document in one transaction | menu commands, keyframe assistants, batch actions, macros, CAD commands | Plugin session | Yes |
| **Provider** | The host asks, the plugin answers | `text.checker`, `text.completion`, `doc.checker`, `geometry.snap`, `cite.source`, `asset.source`, `data.connector`, `io.importer`, `io.exporter`, `io.codec` | Plugin session or compute pool | Declared reads only. A propose-only provider returns findings and fixes in its reply and gains no call rights |
| **View** | UI the host renders from a tree the plugin describes | `ui.panel`, `ui.inspector`, `ui.param`, `ui.page`, `ui.status`, `ui.overlay`, `ui.lane` | Plugin session | Yes |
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

Install never runs code. An entry with no permissions turns on without a prompt. State is per user profile, per app,
per entry, keyed by package digest. A new digest that asks for more needs a new grant; one that asks for the same or
less keeps the grant when it comes from the same local source or the same signer.

## 4. The engine

The engine knows five things.

| Concept | Meaning |
|---|---|
| **Package** | Verified, immutable, addressed by digest. |
| **Module** | The compiled code of a package for one runtime. Compiled once per digest and cached on disk. |
| **Instance** | One live copy of a module with its own memory. Belongs to one plugin in one authority context: a package's session entries under one user profile share one session instance, a running Job has its own, and the gate still checks every call against the entry that made it. |
| **Call** | `call(instance, entry, phase, message, buffers) -> reply`. The only way code runs. |
| **Budget** | Memory, work time, elapsed time, output size and call count for one call. Exceeding it ends the call, never the app. Admission is relative to the machine and a refusal states the bytes ([limits.md](limits.md)). |

### Runtimes

One trait, three implementations, the same wire messages on all three.

| Runtime | Where | Notes |
|---|---|---|
| Wasmtime | Desktop | Cranelift at speed, SIMD on, compiled code cached by digest. Two engine configurations: **fast** (no interruption checks) for pixel tiles and offline audio on worker threads the kit owns, and **guarded** (epoch interruption) for everything else, including every thread the kit does not own. A stuck fast call is stopped by protecting its memory. A loop that touches no memory cannot be stopped that way: its worker is parked at idle priority and replaced, the plugin is turned off, and a second such loop moves the package to the guarded engine for good. The fast configuration is enabled per platform only after the memory-protection stop passes its qualification test there; until then that platform runs guarded. |
| Browser | Web builds | The browser's own WebAssembly engine in a worker (an audio worklet for audio), driven through a thin bridge. Session entries that make host calls need a worker that can block (a cross-origin isolated page or stack switching); where the page has neither, they bind as not hosted and say why. wasmi is kept only for pinned replay checks. |
| Native helper | Desktop, opt in | A contained child process per plugin and document that loads `native/<target>` and speaks the call protocol over shared memory. Placements are instances inside it. It serves one authority context at a time and is retired and reaped before it serves another. It is a 64-bit process whose memory and worker threads are declared and admitted. There is no in-process native tier. |

Measured on one laptop ([research/engine-perf.md](research/engine-perf.md)): Wasm kernels written with SIMD operations
run at 0.96 to 1.14 times native on the fast engine, a host-to-guest call costs about 30 ns, and a new instance
is ready in about 8 µs. The earlier 8.3 times figure came from one scalar code pattern, not from the engine. These
become promises only when the CI benchmarks pass on all three desktop systems.

### ABI

A plugin is a core WebAssembly module. No WASI. It exports `craft_abi`, `craft_alloc`, `craft_free` and
`craft_call`, and imports exactly one function, `craft.host_call`. API 4 keeps API 3's alloc, free and call
pattern. One more export, `craft_descriptor`, returns the module's description; only `craft-ext` calls it, at build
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
buffers in the instance's memory before the call and reads output buffers from it after, with no intermediate copy
and no encoding. Layouts are fixed and versioned (`rgba32f premultiplied linear`, `f32 planar audio`, `utf8 text with
run table`, `path segments`). The guest sees safe slices. An edge whose two ends are on the GPU never brings pixels to
the CPU. A plan that mixes CPU and GPU passes, or ends in a CPU sink, pays one explicit, budgeted transfer per
crossing.

### Two execution contexts

| Context | Used by | Threading | State | Host calls |
|---|---|---|---|---|
| **Session** | Commands, views, tools, hooks, providers; Jobs, each in its own instance | One actor per plugin per app session: calls are serialised, never on the app's UI or render thread | Lives for the session; the plugin's own state | Synchronous from the author's side; the guest thread blocks, the app never does |
| **Compute** | Processors | Pixels, geometry and values: a pool of interchangeable instances, one call per tile or frame, on render threads. Audio: one instance pinned to each placement, one call per block, on the thread that renders audio | Pooled instances keep nothing between calls except a declared state the host owns and checkpoints. A pinned audio instance keeps its signal state in its own memory; what must survive a save is declared and host-owned | None. Everything was resolved by the plan |

The app never waits on a session call. It sends, shows the pending state and applies the reply when it arrives. This
removes the deadlock and re-entrancy problems of API 3 and makes the same protocol work in a browser worker and a
helper process.

A Job is a sequence of **units**. Each unit is one call with the unit budget, ends at a checkpoint and commits its
own transaction into one undo group for the run. A Job that keeps checkpointing has no total time or call limit; the
user can pause or cancel at any unit, and resume is always the user's action, never the result of opening a document.
On cancel the host offers to keep the last checkpoint's result.

A processor has up to two phases at run time: **plan** (given parameters, time and output request, return what to
read and what graph to run; pure, cheap, cached) and **run** (only for custom CPU kernels: fill output buffers from
input buffers). Its static description (identity, parameters, operations, permissions) is in the manifest and costs
no call.

`plan` always receives what the host already knows about each input: bounds, pixel grid, format, time range, rate.
When a plan depends on an input's content (an emitter that needs the alpha bounds, a look that needs the histogram),
it answers with a **probe**: a short list of reductions from a fixed set (content bounds, statistics, histogram, a
thumbnail of bounded size, the result of a small graph). The host computes them, caches them like any result, and
calls `plan` again. Two probe rounds at most; an entry that needs more over-requests instead.

The deadline of an audio call is the device period of the path it runs in. The output of a call that finishes late
is kept, and the meter marks the overload; lateness never switches a plugin off. The host substitutes the dry signal
or silence only when there is no output: a trap, or a call still running long after its deadline, which is ended.
Either one bypasses the placement and tells the user. On the web an audio
processor runs inside the audio worklet from a module metered at install. A native audio processor is a node with
exactly one block of added latency, because the audio callback never waits on another process. A sampled instrument
keeps the head of each sample in memory and starts streams without waiting; a host loader reads ahead of each voice
into a page pool outside the instance's memory and copies in only the frames the next block will use.
[engine.md](engine.md) holds the one definition every chapter cites.

## 5. Compute: how plugins get native speed

An author picks per pass. One effect can mix all four.

| Path | The plugin supplies | The host runs | Cost against built-in code |
|---|---|---|---|
| **Graph** | A plan: nodes from the host kernel library (blur, convolve, warp, composite, colour, keying, noise, distance fields, optical flow, FFT, resample) wired together with parameters | Its own optimised CPU and GPU kernels, fused and tiled | About the same |
| **Shader** | WGSL fragment functions with a declared interface; parameters arrive as uniforms. Compute passes are the `gpu-compute@1` extension, draws of geometry the `draw@1` extension | The shader on its own device, in passes the plan lists, with feedback buffers, mips and multiple targets | GPU speed. No readback between GPU passes |
| **Kernel** | A Wasm function over tiles or blocks, written with the SDK's vector and math types | Calls it on the compute pool with buffers lent in the guest's own memory | Measured 0.96 to 1.14 times native with SIMD operations; ceiling 1.3 |
| **Native** | The same kernel built for the host triple | Calls it in the helper over shared memory | Native, plus transport |

Rules that keep it fast and honest:

- The plan is data. The host can fuse, cache, tile, reorder and run it on GPU or CPU without calling the plugin.
- Preview and export run the same plan. A shader runs on a real or software wgpu device, so it needs no CPU twin.
- Every pass declares its region of interest and what it reads, so the host renders only what is needed.
- A plan can name extra typed outputs beside the main one (coverage, object ids, depth, motion vectors). Another
  placement takes one as an input by reference, so mattes and id planes travel without a detour through colour.
- In a slot the document saves and re-evaluates, a processor keeps the pixel grid the host asked for; its bounds
  may grow by a declared reach. Changing resolution belongs to commands, exporters and export-only slots.
- The core shader profile is full-screen fragment passes, which every host and the web build can run. The
  `gpu-compute@1` extension adds compute passes and storage buffers. The `draw@1` extension adds draws of host-owned
  vertex, index and instance buffers with a depth attachment, for particles and scene-style effects. The plugin
  never holds the device.
- Results are cached by content: package digest, entry, parameters, input identities, time, region, quality.
- Audio processors run on the audio thread in a pre-grown instance: no allocation, no host call, events with sample
  offsets, declared latency and tail.
- Host **services** give Wasm plugins native-speed building blocks: FFT, resampling, colour transforms, image and
  audio decode, text shaping, a font resolver, text recognition, geometry booleans, and tensor inference on the
  operator profile `craft-nn-1` with a model from the package or from an installed model pack. They are plan nodes
  or session calls. An audio processor cannot call out, so its FFT, resampling and oversampling come from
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
   constraints), `catalog` (library items, versions, collections, keywords, ratings). A plugin written against a
   family runs in every app that offers it. A read that may not have data yet answers ready, empty, missing or
   pending, never a silent blank.
3. **App commands.** Every app command the app chooses to expose is callable by its id with typed arguments. Bindings
   are generated from the app's command registry. This gives plugins the app's full power without the kit modelling
   it, at the price of being app specific.

Propose-only kinds (checkers, preflight, snaps) need no edit grant: they return findings and fixes; the app applies a
fix when the user accepts it.

Four rules make this scale. Reads are paged, and a projection read returns plain values with no handles, so a scan of
100,000 rows costs a few dozen calls. Edits take lists (keys, rows, items), so one user action is one step and one
undo. Large pixels never pass through a transaction: session code gets a host-owned `RasterSource` by running a graph
or writing tiles, and image edits take it by reference. Session code can ask the host for the evaluated pixels or
statistics of a node, item or region.

The `motion` family is the first to ship and is specified furthest: ordered shape contents, keys with ease and stable
ids, expressions that can be written, read back and sampled, markers, pins, stored animation fragments, relink, deep
duplicate and the render queue. The `cad` family carries exact curves (`curves64`), not cubic approximations.

## 7. Plugin UI

The plugin describes; the host draws with Craft UI. Nothing is drawn by guest code on the UI thread.

| Layer | What the author writes | What the host does |
|---|---|---|
| **Parameters** | A parameter struct with a derive | Builds the inspector, keyframing, presets, undo, automation, dynamic visibility |
| **Views** | `fn ui(&mut self, ui: &mut Ui)`, the existing immediate-style builder; it produces a keyed tree of host widgets | Keeps the tree, diffs it, lays out, draws, scrolls, edits text, animates, exposes accessibility. Runs `ui` again only when the plugin's state changed or an event it handles fired. An idle panel costs no plugin calls |
| **Canvas** | A display list (paths, text, images, gradients, clips, hit regions) or a shader, inside a view | Draws it natively; hit-tests without a call |
| **Viewport** | Overlays, handles and tools in the app's coordinate spaces | Draws over the document view, captures the pointer, snaps |
| **Slots** | Where a view goes: dock panel, inspector section, toolbar, tool palette, menu, context menu, command palette, status bar, dialog, import page, export page, preferences page, welcome screen, workspace (a full-window page), timeline row, clip editor, instrument window, node palette, element properties | Places it, saves layout, keeps a placeholder when the plugin is missing |

A plugin can **add** to any slot, **extend** a built-in panel through named extension points, and **replace** a
replaceable built-in panel when the user chooses it in the Plugins window. The built-in stays one click away.
Consent, save prompts and the Plugins window are never replaceable. Full design in [ui.md](ui.md).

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
| `network` | Reach named hosts through the host's broker | On enable, with the host list |
| `local-service` | Reach a named local port | On enable |
| `devices` | Use a named device class through the host (MIDI, control surface) | On enable |
| `transfer` | Receive or send a typed value between two Craft apps | Each transfer |
| `background` | Run hooks and timers with no UI open | On enable |
| `ui.replace` | Replace a built-in panel | When the user chooses it |
| `native` | Run native code in the helper | On enable, with a warning |

Private settings and a private store (an evictable cache and a kept index, with a quota the user sees) need no
permission. `network`, `local-service` and `devices` are designed in full and ship after the core; until then the
gate refuses them. A paid plugin reads `cx.entitlement()`: the host checks a licence file offline. Sending a file to
another program is a host action the user sets up; a plugin never names a program.

Grants are per entry, per app, per profile. The consent sheet lists entries with what each asks, in plain words.
Files are reached only through broker handles; a path is never an argument. Everything a plugin did with a grant is
in a local activity log. Full design in [permissions.md](permissions.md).

## 9. Documents that use plugins

- A document stores, for each plugin instance: package id, entry id, entry version, package digest, parameter values
  and animation by stable parameter id, an opaque state blob, and a fallback.
- A placement pins four things: the kind version, the entry's saved-state version, the package version and the
  package digest. Updating an installed plugin leaves every document's pin alone until the user upgrades the
  placement, which is one undoable step.
- Opening a document never runs or enables a plugin, even one that is already on. The app shows saved or cached
  results. Plugin code runs when the app next evaluates (a render, a recalculation, playback), and only for entries
  this user already turned on. A document cannot turn a plugin on.
- A placement record separates what the app can merge (parameter values by stable id) from the entry's opaque
  state, which is replaced whole. Apps with live collaboration merge the first and pick one writer for the second.
- A fallback an app must lay out without the plugin (an inline field, an anchored object) carries its measured
  size, baseline, ascent, descent and accessible text.
- Where the app's own file cannot carry records (a signed PDF), they live in a sidecar inside a portable bundle.
- An app raises its file format version before it first writes placement records, so an older app version refuses
  the file instead of dropping them.
- A placement may own named **blobs** beside its typed data: paged, content-addressed, stored with the document,
  counted against a quota the user sees. Stored analysis is keyed by source time and carries a source stamp; an edit
  that changes what it was computed from marks it stale, and the placement shows it.
- An export is one **publication**: staged, then moved into place. A single file or a new folder lands whole; a set
  of files lands all or none unless the entry declared per-item outcomes. Every file has a receipt.
- With the plugin missing or off, the document opens, the instance shows as missing, the fallback is used where the
  kind has one, everything is kept on save, and export warns or stops according to the kind.
- Every app format keeps plugin records it does not understand. This is fixed once, in craft-libs.
- An entry migrates its own saved state between versions with a pure function.

Full design in [persistence.md](persistence.md).

## 10. What each app does

An app adds one crate, `crates/plugin-adapter`, that implements the host traits for the kinds it hosts, and registers
its slots. The kit supplies everything else. Target: under 2,500 handwritten lines for a second app that hosts kinds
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
| Unit | One budgeted step of a Job, ending at a checkpoint |
| Location | A folder grant the user saved by name for one package |
| Store | A package's private cache and index, with a quota |
| Model pack | A separately installed file of model weights |
| Publication | One export: staged files moved into place together, with receipts |
| Limit | A named number in limits.md |

## 12. What changes from the existing kit and from ADR 0002

| Topic | API 3 kit | ADR 0002 | This design |
|---|---|---|---|
| Starting point | — | New repository, old kit is evidence | Evolve the existing kit; API 4 |
| Kinds | Effect, panel, tool, command, task, hook, shaped by EffectCraft | Four axes per entry | Nine shapes, a registry of kinds, slots per app |
| Host calls | Synchronous, re-entrant on the caller's thread | No imports, request and resume turns | Synchronous for the author, one import, guest on its own thread, none in processors |
| Pixels | Copied in and out, JSON control | Arena spans | Shared buffers, binary control |
| GPU | Host kernels plus guarded passes | Third-party shaders deferred | Plugin WGSL shaders are a first-class path |
| Web | Not covered | wasmi worker | Browser engine in a worker; wasmi for replay only |
| Native | Helper, partial containment | Deferred until proofs | Designed in full, off until each OS passes its containment tests |
| Permissions | Five, per plugin | Many, per entry with generations | Thirteen families with scopes, plus none; per entry, one gate |
| Document access | Motion-shaped `doc_core` | Typed operations per family | Common node model, families, app commands |
| UI | Retained panels and forms | Trusted Craft UI integration | View trees over Craft UI, canvas, viewport, slots, replace |
| Network | None | None | Brokered, off unless granted |

## 13. Adapter levels

An app adopts the system in levels. The Plugins window shows the level of the app it is open in. The offer is the
truth and the level is a summary: an app with no pipeline to extend (a word processor whose first use is a
`text.checker`) skips L1 and is still L2; it supplies the headless runner at the first level where it runs code.
One step comes before any level in every app: keep plugin records the build does not understand, because an older
build will open files a newer one wrote.

| Level | The app hosts | Typical cost |
|---|---|---|
| L0 | The Plugins window, install from file, Asset kinds (presets, LUTs, palettes, themes, templates) | Days. No engine work |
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
- An effect whose plan is a pass-through is a **controls** entry: parameters a rig or expression reads, at no render
  cost.
- `asset.model` is model weights for inference; `asset.mesh` is 3D geometry, with timed sequences.
- `ui.page` is a view in a frame the host owns: import, export and preferences pages, welcome cards, modal dialogs
  and full-window workspaces. `ui.panel` is a view the user docks. There is no separate dialog kind.
- The extensions of each kind are listed in [kinds.md](kinds.md) section 3.2. A kind or extension missing from this
  appendix or that list cannot be offered.
- A stateful Processor (simulation, feedback) declares its state; the host owns, checkpoints and restores it.
- `cad.feature` is a parametric modelling step: named topology in, a plan of exact host modelling operations out.
- Control outputs (modulation sources) and note ports are port types on processor kinds, not kinds. A control
  output takes effect at the start of the next block in every host, so render order never changes the result.
- `paint.brush` has two stages in one kind: a stroke stage (samples in, samples out) and a dab stage (samples in,
  dabs out). An entry implements either or both.
- `command` can ask typed questions while it runs: a choice, a node, text or a number everywhere; a point, a
  distance or an angle where the app offers `prompts`, each with optional keywords. Answers are recorded, so a
  macro or a test replays the command without the user.
- `io.exporter` writes bytes to a staged sink, takes picture and sound together, returns a typed plan the host
  previews and executes (imposition, toolpath, placement), or filters another exporter's staged output (`chain`).
- A hook event can define a typed, bounded reply (an ordered list of actions from that event's vocabulary) that the
  host applies. A check the host consumes before an irreversible action (send, publish) gives the entry no
  transaction and no confirmation route.
- `asset.shader` and shader passes name an interface: `image`, `canvas` or `surface` (material shading in a lit
  viewport).
- `asset.template` covers symbol libraries and reusable graph instances; graphic styles are `asset.preset`.
- `device.script` (hardware controller scripts) is reserved. It ships with the `devices` permission, after the core.
