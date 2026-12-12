# PhotoCraft

12 December 2026 · Design, not yet built · App chapter of `docs/system/`, under [the spine](../00-spine.md)

PhotoCraft is the Craft raster editor; its reference ecosystem is Photoshop's. This chapter says which kinds it
hosts, where they attach, what the app must gain, and which of its 100 reference workflows become buildable.
Nothing in it is built. Shared contracts live in [adapter.md](../adapter.md), [document-api.md](../document-api.md),
[ui.md](../ui.md), [persistence.md](../persistence.md), [compute.md](../compute.md), [engine.md](../engine.md),
[kinds.md](../kinds.md) and [permissions.md](../permissions.md); this chapter links to them and does not restate them.

Paths are relative to the PhotoCraft repo at upstream `6f2c920b2f23` (mirror `plugins-photocraft`, branch
`plugin-system`). Paths starting `L/` are in craft-libs at the reference checkout `10b2df659eae`. Line numbers were
checked by reading the source on 12 December 2026 or come from [app-seams.md](../research/app-seams.md) at the same
commit. No build, run or benchmark was done.

## 1. Snapshot

| Fact | Value | Source |
|---|---|---|
| Layers of crates | L0 `geom color raster ipp raw`, L1 `doc`, L2 `ops paint algo text vector`, L3 `compose gpu format`, L4 `io plugins`, L5 `engine engine-core engine-paint engine-vector`, L6 `ui-egui automation`; checked by `cargo xtask layers` | `AGENTS.md` (This repository), `xtask/src/layers.rs` |
| Apps | `photocraft` (desktop), `photocraft-cli` (headless, MCP), `photocraft-web`, `photocraft-web-boot` | `apps/` |
| craft-libs pin | `fe49a1892664`, one rev for every craft crate | `Cargo.toml:15-31` |
| Craft UI | `craft` 0.1.0 at that rev | `Cargo.lock:2490` |
| egui, wgpu | egui 0.37.0 fork `c4550042e06a`; wgpu 30.0.1 | `Cargo.toml:375`, `Cargo.lock:10032` |
| Web build | Same code to WebAssembly; `WebRunner` boot | `apps/photocraft-web/src/web.rs:52,87` |
| Commands | 708 distinct literal ids by the app-seams source scan; `CommandSpec { id, label, menu, shortcut, params, enabled, run, journal }` | `crates/engine-core/src/registry.rs:16-30` |
| Document | `Document` with `mode: ColorMode` (8 modes), `depth: SampleType` (U8, U16, F32), ICC profile, `LayerTree`, alpha channels, selection as a coverage `Surface`, paths, Quick Mask, layer comps, variables, timeline | `crates/doc/src/lib.rs:1036`, `crates/color/src/lib.rs:28,51` |
| Layers | `Layer { id: LayerId, blend, opacity, mask, vector_mask, effects, content, psd_blocks, … }`; `LayerContent` = Raster, Group, Adjustment, Fill, Text, Shape, Smart | `crates/doc/src/lib.rs:716,749` |
| Smart filters | `SmartObject.smart_filters: Vec<SmartFilter { command, params: JSON, blend, opacity, visible }>` plus a filter mask | `crates/doc/src/lib.rs:618,693` |
| Pixels | Sparse tiled `Surface`, tile 256 px, native format per document | `crates/geom/src/lib.rs:37` |
| Native format | `.pcraft` ZIP: `manifest.json` (envelope v1 around typed `DocM`), zstd tiles and blobs; a newer version is refused with `TooNew` | `L/crates/pcraft-format/src/lib.rs:52,112`, `L/crates/pcraft-format/src/migrate.rs:13`, `crates/format/src/manifest.rs:26` |
| Undo | `DocState` owns a `History` of document snapshots; `Session::edit_with` clones the document, runs the change, checks scratch errors, then publishes one state | `crates/engine-core/src/doc_state.rs:5`, `crates/engine-core/src/session/execute.rs:291-323` |
| CPU render | `render`, `render_tiled`, `render_cached` (with `PrefixCache`), `render_bands`; output is straight-alpha f32 RGBA `Buffer` | `crates/compose/src/render.rs:28,38,54,259`, `crates/compose/src/lib.rs:100-104` |
| Reduced render | Area-averaged bands and proxy documents for thumbnails and zoomed-out views | `crates/compose/src/reduced.rs:40-60` |
| GPU render | `Compositor` per device; `plan(&Document)` mirrors the CPU compositor pass for pass and returns `Unsupported` to fall back to CPU | `crates/gpu/src/lib.rs:71`, `crates/gpu/src/plan.rs:59-87` |
| Smart object render | `apply_smart_filters` runs the stack, then the filter mask; a blake3 stage cache (64 entries, 768 MiB desktop, 256 MiB web) reruns only from the edited filter up | `crates/engine-core/src/cmd/smart_cmds/rendering.rs:132,213`, `…/stack_cache.rs:14-70` |
| Brush engine | `Stroke` to `Dab`s, `BrushSettings` with dynamics, texture, dual brush, smoothing, pose | `crates/paint/src/lib.rs:151,158,213`, `crates/paint/src/brush.rs:537,563` |
| Existing plugin system | Wasm ABI 1 on wasmi, import-free, band filters only (`crates/plugins`, 1,546 lines); `plugin.run` command and smart-filter branch; generated filter menu; folder auto-activation; example `examples/plugins/invert-rs` | `crates/plugins/src/runtime.rs:14`, `crates/engine-core/src/cmd/plugin_cmds.rs:105-249`, `crates/engine-core/src/filters.rs:227-229`, `crates/ui-egui/src/menus/plugin_ui.rs` |
| Scripts | Command lists (`id {json}` per line); ExtendScript refused | `crates/engine-core/src/cmd/automate_cmds.rs:34-39` |

Two facts shape the whole chapter. First, every filter, smart filter and replayed action already funnels through one
function, `apply_filter_to_surface_in` (`crates/engine-core/src/filters.rs:207`), and every pixel output funnels
through the compose renderer. The adapter attaches at those two points and inherits every preview and export path.
Second, the GPU compositor is a mirror of the CPU one with an explicit `Unsupported` escape. A plugin pass that the
planner cannot lower costs a CPU composite for that document, never a wrong picture.

## 2. Kinds hosted and slots

Kind names are the spine's Appendix A. "Mirrors" is the built-in registration the adapter copies. Grades: S bounded
projection, M adds a catalogue or lifecycle hook, L crosses editing, persistence or evaluation, XL changes scheduling
or fidelity.

| Kind | Slot, in user terms | Mirrors | Level | Grade and reason |
|---|---|---|---|---|
| `raster.effect` | Filter menu: applies to the target layer, channel, layer mask, filter mask or Quick Mask, inside the selection | `plugin_cmds.rs:105` run; `cmd/channel_cmds/targeting.rs:14-130` | L1 | M: targeting, locks and selection blend exist; only the dispatch changes |
| `raster.effect` | Smart Filters on a smart object (live, reorderable, per-filter blend and opacity, shared filter mask) | `rendering.rs:213` `apply_smart_filter`; `stack_cache.rs:51` | L1 | L: saved placement, stage keys, missing-plugin export block |
| `raster.effect` | Adjustment layer "Plugin adjustment" (live, clipped, masked, affects layers below) | `crates/doc/src/adjust.rs:34`; `crates/gpu/src/plan/lower.rs` `adjustment_on_gpu` | L1 | XL: closed `Adjustment` enum in CPU compose, GPU planner, prefix and suffix caches |
| `color.transform` | Same three slots, plus the Color Lookup adjustment's look list | `crates/doc/src/adjust.rs:233`; `layer.newAdjustmentLayer.colorLookup` | L1 | M: pointwise, lowers to one GPU pass |
| `raster.generator` | Filter › Render into the target; new Fill layer type "Generated" | `Fill` `crates/doc/src/lib.rs:344`; `crates/compose/src/scripted_pattern.rs:461` | L1 | M: no input read, needs a fill cache and seed |
| `paint.brush` | Brush engine for Brush, Pencil, Mixer, Eraser, History Brush: a stroke stage (samples in, samples out) and a dab stage (samples in, dabs out) | `crates/paint/src/lib.rs:213` `dabs`, `:352` `smooth`; `brush.rs:563` | L1 | L: per-dab hot path, action recording, pen pose |
| `raster.blend` | Layer and smart-filter blend mode menu | `BlendMode` in `crates/color`, `plan.rs` `mode_index` | L3 | XL: closed enum in CPU and GPU compositors and PSD; low demand |
| `io.importer` | File › Open and Place for formats the app lacks | `crates/io/src/lib.rs:576,581` | L2 | M: detection and preflight before decode |
| `io.exporter` | File › Export As, Save a Copy, Export Layers, Image Processor, batch output | `crates/io/src/lib.rs:1181,1194,1213`; `file_cmds/save.rs:265,328`; `file_cmds/export.rs:67,260` | L2 | L: five sinks with different preparation |
| `io.codec` | Format registry used by every open and save path | `crates/io/src/lib.rs:576,1181` | L2 | M |
| `io.preview` | Thumbnails in the open dialog and start screen | `crates/ui-egui/src/canvas/start_screen.rs:32` | L2 | S |
| `command` | Menus, command palette, context menus, shortcuts, actions, batch, MCP | `registry.rs:75-80`; `menus/bar.rs:30`; `dialogs/palette.rs:48`; `input/shortcuts.rs:69` | L2 | M: dynamic descriptors beside the static table |
| `ui.panel` | Window menu: docked or floating panel | `panels/registry.rs:24,106`; `panels/panel_docking.rs:28,85,314,412` | L2 | M: static `PANELS` slice becomes a session catalogue |
| `ui.inspector` | Properties panel section for the selected layer, adjustment or smart filter | `panels/properties.rs:74,136,151`; `panels/registry.rs:129,131` | L2 | M |
| `ui.param` | Custom editor cell in the filter dialog and in Properties | `dialogs/filter_dialog.rs:150,1772` | L2 | M |
| `ui.page` | Export dialog page; Preferences page | `dialogs/export_dialog.rs:152,340`; `prefs/prefs_ui/dialogs.rs:198` | L2 | S |
| `ui.status` | Status bar item | `panels/status_bar.rs:123` | L2 | S |
| `ui.overlay` | Canvas overlay over the document | `canvas/tile_overlay.rs:269`; `tools/vector_ui/overlay.rs:123,140` | L2 | M: shared canvas coordinates |
| `tool.pointer` | Tools rail tool with options bar | `state/tool.rs:4,181`; `panels/toolbar.rs:452`; options beside `tools/slice_ui.rs:352` | L2 | L: closed `Tool` enum, pen input, capture |
| `job` | Background task with progress in the status bar | `crates/engine-core/src/jobs.rs:74,297` | L2 | M |
| `hook.event` | After open, save, export, layer or selection change | dispatch in `session/execute.rs:14-90` | L2 | M: events derived from journaled dispatch |
| `hook.check` | Before save, before export, before close | `file_cmds/save.rs:265`; `crates/io/src/lib.rs:1222,1273` | L2 | S |
| `hook.timer` | Timers while the app runs (needs `background` with no UI open) | none | L2 | S |
| `element.object` | Smart object whose source is a plugin: a live generated layer with an embedded baked fallback | `SmartObject` `crates/doc/src/lib.rs:618`, `SmartSource` `:686` | L3 | L: new source variant, render, PSD bake |
| `asset.preset` | Preset pickers of filters, tools, adjustments, documents | `tool.presets.*`, `document.presets.*` | L0 | S |
| `asset.lut` | Color Lookup adjustment | `layer.newAdjustmentLayer.colorLookup` | L0 | S |
| `asset.palette`, `asset.gradient`, `asset.pattern` | Swatches, Gradients, Patterns panels | `cmd/pattern_cmds.rs:379` | L0 | S |
| `asset.brush` | Brushes panel (sampled tips, dynamics; `.abr` subset through the host reader) | `brush.presets.importAbr`; `crates/io/src/abr_map.rs:37-59` | L0 | S |
| `asset.macro` | Actions panel sets (`.atn` through the host converter) | `cmd/atn_cmds/convert.rs:392` | L0 | S |
| `asset.template`, `asset.theme`, `asset.workspace`, `asset.keymap`, `asset.locale` | New Document presets, theme list, workspaces, keyboard shortcuts, language | `document.presets.*`; `app.rs:34` | L0 | S |
| `asset.shader` | Becomes a `raster.effect` or `raster.generator` with generated parameters | as `raster.effect` | L1 | S once L1 exists |
| `asset.model` | Model files that entries in the same package use through the host inference service | none | L1 | S |

**Not hosted.** `raster.transition`: the video timeline has no A/B clip model; revisit when the timeline gains clip
transitions. `vector.effect`, `vector.generator`: shape layers carry a path and a stroke, not an appearance stack;
VectorCraft owns vector effects, and its art enters PhotoCraft as a smart object. `mesh.effect`, `material.node`: no
mesh or material document. `motion.modifier`, `expr.function`: the timeline has frame keys but no expression
evaluator. `table.function`, `audio.*`, `note.effect`: no such content. `text.checker`, `text.completion`: type
layers are short labels; defer until a text family proves itself in WordCraft. `geometry.snap`: snapping stays a host
service. `cite.source`, `data.connector`, `asset.source`: Variables reads CSV through the host importer, and no plugin
gets network. `ui.lane`: the video timeline rows wait for the timeline family. `element.field`, `element.widget`,
`element.chart`, `asset.dictionary`, `asset.snippet`: no matching content.

## 3. Document API

### Families offered

`image` (layers, masks, channels, selections, adjustments, smart filters) is PhotoCraft's family; it is the first
implementation of it, and EffectCraft, FilmCraft and LightCraft offer subsets. The common model is offered in full.
App commands are offered under the classification below. The family contract is in
[document-api.md](../document-api.md).

### Common model outline

Node ids are the existing `DocId`, `LayerId` and `SmartContentsId` (`crates/doc/src/lib.rs:64,74,89`), wrapped in
handles bound to the document incarnation. Channels, paths and comps get adapter-issued ids, because today they are
indexed by position and reorder would retarget them.

| Node type | Key properties |
|---|---|
| `document` | size, resolution, mode, depth, profile, ruler origin, active layer, selection bounds |
| `layer.pixel`, `layer.group`, `layer.text`, `layer.shape`, `layer.fill`, `layer.adjustment`, `layer.smart` | name, visible, locks, blend, opacity, fill opacity, clipped, label, bounds, link group, blend-if, kind-specific content |
| `mask.layer`, `mask.vector`, `mask.filter` | enabled, density, feather, linked, bounds |
| `smart.filter` | entry or built-in id, visible, blend, opacity, parameter values |
| `channel.alpha`, `channel.spot` | name, color indicates, opacity, ink color, solidity |
| `selection` | bounds, mode (pixels or none), feather state |
| `path`, `guide`, `comp`, `slice`, `note`, `frame` | as their panels show them |

Reads of pixels are not properties. They go through region leases with `media.read` (pixels of an item other than
the bound input) or through the bound input of a processor.

### Typed edit operations plugins most need

| Operation | Maps to | Notes |
|---|---|---|
| `write_region(target, region, staged)` | `Session::edit_with` writing a `Surface` region | Target is pixels, channel, layer mask, filter mask or Quick Mask; locks checked at commit |
| `create_layer(spec, above)` | `layer.new.layer` path | Pixels from a staged surface; blend and opacity in the same op |
| `create_adjustment(spec)` | `layer.newAdjustmentLayer.*` | Typed specs for curves, hue/saturation, gradient map, color lookup, levels |
| `insert_smart_filter(layer, placement)` | smart filter stack | Converts to a smart object first only with an explicit flag |
| `replace_selection(coverage, mode)` | selection surface | New, add, subtract, intersect |
| `write_mask(target, coverage)` | `layer.layerMask.replace` | Separate scope from selection writes |
| `create_channel(spec)` | `channel.new`, `channel.newSpot` | Spot channels through the existing command |
| `set_layer_props(layer, props)` | `layer.setProps` | One op for many props |
| `group(layers)` | `layer.groupLayers` | Keeps order |
| `resize(document, size, resample)` | `image.imageSize`, `image.canvasSize` | Geometry ops; scope `document.edit` with `geometry` |
| `set_frame(frame, layer_visibility)` | `timeline.setFrame` and props | Frame animation workflows |

All ops of one transaction commit as one `edit_with` call: one history state, one journal entry, one undo.

A transaction captures the document revision (`DocState::revision`, `crates/engine-core/src/doc_state.rs:17`) and
the target layer ids when it opens. At commit the adapter rechecks revision, locks, mode, depth and the job-conflict
rules of `Session::execute` (`session/execute.rs:14,34,90`). A pending gesture or open dialog never holds the
editor's mutation lock; the guest works on a snapshot and the host applies the reply.

### Watching and events

The adapter emits `selection.changed`, `layer.changed` (ids and changed property names), `document.opened`,
`document.saved`, `document.closed` and `tool.changed`, coalesced per frame and per document. Events come from
journaled dispatch, so previews and rolled-back edits never fire them. A handler that edits the selection in reply
to `selection.changed` is refused, which closes the feedback loop that VectorCraft guards by hand
(`plugins-vectorcraft/crates/engine/src/plugin_events.rs:41,48`).

### App commands

708 literal ids by the source scan; the live registry is counted by the adapter at start and published in the
offer. Each `CommandSpec` gains an `exposure` field; nothing is exposed by default.

| Class | Rule | Approx. share |
|---|---|---|
| `edit` | Journaled, changes the document, all params typed and bounded, no path params | about 55% |
| `read` | `journal: false`, returns data about the open document | about 15% |
| `state` | Tool, color, brush and view state (`tool.presets.select`, `brush.presets.setCurrent`) | about 10% |
| `refused` | Files, preferences, installs, plugin management, scripts, actions playback of files, automation, window management | about 20% |

A command with a `path` parameter is refused until it takes a broker handle instead. Parameter-level checks are
part of the class, not a table beside it: the EffectCraft census ignored parameters (`effectcraft-audit.md`, "Where
the kit ran out").

The 20 most valuable for plugins:

| Id | Why |
|---|---|
| `layer.new.layer` | Output of every retouch helper |
| `layer.duplicate` | Frequency separation, non-destructive setups |
| `layer.groupLayers` | Panels that build stacks |
| `layer.setProps` | Blend, opacity, name, visibility in one call |
| `layer.newAdjustmentLayer.curves` (and siblings) | Look-building panels |
| `layer.setAdjustment` | Edit those adjustments |
| `layer.smartObjects.convertToSmartObject` | Make a target live before a filter |
| `layer.smartFilter.setParams` | Panels that drive a smart filter |
| `layer.layerMask.replace` | Mask panels |
| `layer.layerMask.revealSelection` | Mask from selection |
| `select.colorRange` | Range selections by host code |
| `select.loadLuminosity` | Luminosity masks |
| `select.modify.feather` | Mask refinement |
| `select.subject` | Subject selection by the host model |
| `channel.new`, `channel.newSpot` | Channel panels, spot colors |
| `image.applyImage`, `image.calculations` | Channel math panels |
| `edit.fill` | Fills with color, pattern or content-aware |
| `edit.contentAwareFill` | Content-aware style helpers that delegate to the host |
| `image.imageSize` | Upscalers and export helpers |
| `timeline.setFrame` | Frame animation panels |

## 4. Compute integration

### Where processors attach

Every pixel path ends in one of two places. The adapter replaces the `plugin.run` branch in the first and adds a
layer kind to the second.

| Path | Function | What changes |
|---|---|---|
| Destructive filter | `plugin_cmds.rs:105` then `filters.rs:207` `apply_filter_to_surface_in` | Dispatch `plugin.effect.<entry>` to the kit; keep channel targeting, locks and the host's single selection blend |
| Filter dialog preview | `dialogs/filter_dialog.rs:150` with `scale_for_preview` (`plugin_cmds.rs:64-79`) | Same plan at preview scale; length params scaled by the host from their declared unit |
| Smart filter render | `rendering.rs:132,213` | Same dispatch; result typed as rendered, missing, denied, incompatible or failed |
| Smart filter stage cache | `stack_cache.rs:14-70` `filter_key` | Key adds package digest, entry id and version, canonical parameter bytes, and the identity of every declared extra input |
| Recorded actions, Last Filter | `actions_record.rs:218`; `filters.rs:683-701` | Plugin effects become `filter.*`-class commands so Last Filter repeats them |
| Adjustment layer, CPU | compose adjustment path in `crates/compose/src/adjust.rs` | New `Adjustment::Plugin(PlacementId)` evaluated through the kit |
| Adjustment layer, GPU | `crates/gpu/src/plan.rs:59`, `plan/lower.rs` `adjustment_on_gpu` | Graph and shader plans lower to planner passes; a kernel or native plan returns `Unsupported` and the document composites on CPU |
| Prefix and suffix caches | `crates/compose/src/prefix.rs`; `crates/gpu/src/prefix.rs`, `suffix.rs` | Layer state hash includes the placement's cache identity |
| Reduced and proxy render | `crates/compose/src/reduced.rs:40-60`, `proxy.rs` `proxy_faithful` | A plugin layer makes the proxy unfaithful unless the plan declares scale invariance |
| Export and save | `crates/io/src/lib.rs:1181-1273`, `file_cmds/save.rs:265,328`, `file_cmds/export.rs:67,260`, `raw_save_images.rs:229`, `batch_run.rs:831`, `video_cmds.rs:121,660` | All flatten through compose; each checks the placement report and blocks on missing or failed stages |
| Thumbnails, Navigator, Histogram workers | reduced render | Same placements; a missing stage shows the input with a badge |
| Brush dabs | `crates/paint/src/lib.rs:213,347` | Stroke and dab stages (below) |

There is no path that renders a smart object or adjustment layer outside these functions: PSD export, layer
export and video export all call the compose renderer. The cache bypass that matters is `FillCache`
(`crates/doc/src/lib.rs:708`), used for Photoshop-rendered fill pixels; a generated fill uses its own placement
cache and never `FillCache`.

### Pixel and geometry formats at the boundary

- The kit buffer layout is `rgba32f premultiplied` (spine, Buffers). PhotoCraft composites in straight alpha in the
  document's own space. The adapter converts per tile with a host colour service: straight to premultiplied, and
  document space to the entry's declared working space (`document` or `linear`).
- Modes. RGB and Gray map to `rgba32f`. CMYK, Lab and Multichannel are offered as declared native layouts
  (`cmyka32f`, `laba32f`) only to entries that list them. An entry that lists only RGB is shown as "works in RGB and
  Gray" in a CMYK document and stays off there. No silent round trip through RGB. Bitmap, Indexed and Duotone are
  presented as Gray or RGB, as the legacy loader did (`docs/redesign/apps/photocraft.md` §2, pixel contract).
- Depth. U8 and U16 documents are widened to f32 and clamped on return; F32 keeps values above 1. Non-finite output
  samples are replaced by input samples and the instance is marked failed for that call.
- Alpha and selection. The host applies selection coverage, Lock Transparency and the filter mask exactly once,
  after the entry. An entry that needs the selection as data (inpaint, retouch) declares a `selection` input plane.
- Regions. The plan declares the halo per pass. The host tiles on the 256 px grid with the halo, replacing the 4 MiB
  bands and 256 px overlap cap of `crates/plugins/src/apply.rs`. Whole-image entries (reprojection, Flexify) declare
  a whole footprint with a pixel cap; output size different from input is only allowed in a command, never in a
  live slot.
- Coordinates. A smart filter's handles live in the smart object's source space or the canvas, declared per
  parameter, as `PIN_SPACE` does for the built-in Blur Gallery (`rendering.rs:160-200`). The adapter supplies the
  placement transform to the plan; a non-invertible placement disables on-canvas handles.

### Selections, masks and channels

| Thing | Storage | Boundary rule |
|---|---|---|
| Selection | `Document.selection: Option<Surface>`, grey coverage in document pixels (`crates/doc/src/lib.rs:1053`) | Input plane `coverage8` or `coverage32f` on request; host blends output by it once |
| Layer mask | `Layer.mask: Option<LayerMask>` with density and feather (`:250`) | Target of `write_mask`, or input plane through a layer parameter with `media.read` |
| Filter mask | `SmartObject.filter_mask` (`:637`), applied after the whole stack (`rendering.rs:142-145`) | Never seen by the entry; host-owned |
| Alpha and spot channels | `Document.channels: Vec<AlphaChannel>` (`:957`) | Read through `AlphaChannel::selection_strength` (`:992`), which accounts for saved polarity; handles are bound to the document generation, never to a list index |
| Quick Mask | `Document.quick_mask` (`:1065`) | A target like a channel; writes go through the same edit path |

### Colour management

The document carries its ICC profile (`Document.icc_profile`). Display transforms and profile conversions stay in
the host. An entry declares one working space per pass: `document` (no conversion), `linear` (the document's
primaries with a linear transfer) or `scene-linear Rec.2020` (shared with LightCraft). The adapter converts with the
kit colour service on the way in and out, and the conversion is part of the cache identity. Proofing and gamut
warning views never feed plugin inputs.

### GPU and CPU paths

| Plan path | Destructive and smart filter | Adjustment layer | Web |
|---|---|---|---|
| Graph | Host kernels, CPU or GPU per kit scheduler | Lowered into planner passes | CPU kernels until the browser GPU path is proven |
| Shader | kit shader runner on the app device | Planner pass | WebGPU when available, software device otherwise |
| Kernel | Wasm on the compute pool | CPU composite of the document | Browser worker |
| Native | Helper process | CPU composite | Not available; entry shows as desktop only |

The GPU compositor and the kit share one wgpu device: the adapter hands the kit the `Compositor`'s device through
the compute host trait ([compute.md](../compute.md)). PhotoCraft already locks wgpu 30.0.1, the version the kit
must match.

### Caches and keys

One rule from EffectCraft holds here: the cache key is computed by the kit from the plan, not by the app
(`effectcraft-audit.md`, decision 5). PhotoCraft's stage cache, prefix cache and GPU prefix and suffix caches take
that key as an opaque 32-byte value. Authorization runs before any cache lookup, as `authorize_render_command`
already does (`rendering.rs:218`).

### Brush engines

`paint.brush` attaches at two points in `crates/paint`:

1. **Stroke stage.** `StrokePoint` samples (position, pressure, tilt, time) in, samples out. Stabilisers, rulers,
   perspective guides. Runs in the session context on the tool's input batch, never on the UI thread; a missed
   deadline shows the raw stroke and flags it, never mixes the two.
2. **Dab stage.** Samples in, `Dab`s out (position, size, angle, flow, colour, tip id). The host renders dabs with
   its own tip and blend code (`apply_stroke`, `crates/paint/src/lib.rs:347`). A procedural tip is an
   `asset.shader` or a kernel that fills a tip mask once per tip change, not per dab.

The brush record in `BrushSettings` gains an optional placement for each stage. Tool recording stores the accepted
samples and seed, so replay never runs the stabiliser twice.

## 5. UI integration

| Slot | Site | Behaviour |
|---|---|---|
| Filter dialog | `dialogs/filter_dialog.rs:150,1772` | Generated parameters ([ui.md](../ui.md) §2) with live preview on the canvas and in the dialog's zoomable preview; OK commits one history state, Cancel and Escape none |
| Properties | `panels/properties.rs:136,151` | Parameters of the selected smart filter or plugin adjustment; edits use the draft path and commit on release |
| Layers panel badges | `panels/layers.rs:18,233` | Missing, failed or slow placement badge on the smart filter row |
| Dock panels | `panels/registry.rs:24,106`; `panel_docking.rs:28,85,314,412` | Session catalogue of built-in and contribution keys; unknown keys become inert placeholders instead of being reconciled away |
| Tools rail | `state/tool.rs:4,181`; `panels/toolbar.rs:452` | `Tool` gains `Plugin(ContributionKey)`; options bar from the tool's parameters |
| Canvas overlays | `canvas/tile_overlay.rs:269` | Declared handles and overlay display lists, in document or layer pixels |
| Menus and palette | `menus.rs:129`, `menus/bar.rs:30`, `dialogs/palette.rs:48`, `canvas/layer_pick_ui.rs:220` | Contribution rows from the same catalogue as commands |
| Status bar | `panels/status_bar.rs:123` | Jobs and `ui.status` items |
| Export and preferences | `dialogs/export_dialog.rs:152,340`; `prefs/prefs_ui/dialogs.rs:198` | `ui.page` entries |
| Histogram replacement | `panels/histogram_panel.rs:404,589` | L3: the worker update and frame projection move out of the body before the body is switchable |

**Viewport coordinate spaces.** Document pixels (canvas), layer pixels (same axes, layer offset), smart object
source space (through the placement transform), selection coverage (document pixels). A rotated or mirrored view
changes the pen basis; the adapter maps pointer samples through the canvas view inverse once
(`ui-audit.md`, viewport adapters, raster).

**Live preview with a dialog open.** The host renders the draft parameters into a private preview layer on the
canvas, at screen resolution, superseding older requests. The preview is never cached under the committed key.

**Brush and tool options.** A `tool.pointer` entry declares its options as parameters; the options bar renders
them. A `paint.brush` entry adds a section to the Brush Settings panel through `ui.inspector`.

**Replaceable panels.** Histogram (L3). Info and Navigator later. The Layers, Channels and History panels are not
replaceable: their selection, lock and history semantics are trusted ([ui.md](../ui.md), replacement rules).

## 6. Persistence

| Place | Today | Change |
|---|---|---|
| `.pcraft` manifest | Typed `DocM`; unknown fields are dropped on rewrite (`crates/format/src/manifest.rs:26,340`) | Manifest v2 adds a `plugins` member: the placement table (package id, entry id, entry version, digest, parameter values by stable id, state blob, fallback) keyed by placement id. `SmartFilter`, `Adjustment::Plugin`, `Fill::Generated`, `BrushSettings` and `SmartSource::Plugin` reference placement ids |
| Legacy smart filter | `plugin.run` + plugin id + params, no digest (`crates/format/src/convert.rs:185,580`) | Read as a placement with reason "legacy plugin", never executed |
| Fallback | None; a missing v1 plugin returns `None` and the stage passes input through (`rendering.rs:229`) | Each placement saves its last full-resolution result as a tile blob when the kind's fallback policy is `raster` (smart filters, plugin adjustments, generated fills) |
| PSD | `psd_blocks` and layer XMP preserved (`crates/doc/src/lib.rs:749-800`) | PSD save bakes plugin smart filters into the smart object's rendered pixels and writes the placement records into the layer's XMP packet under a Craft namespace; PhotoCraft restores them on open |
| Recovery | `Autosaver`, `RecoveryStore` (`crates/format/src/lib.rs:48-49`) | Same records; recovered work keeps missing placements |

The opaque record codec and the "keep what you do not understand" rule come from craft-libs once
([persistence.md](../persistence.md)). Old app versions refuse a v2 manifest with `TooNew`, naming the generator
(`L/crates/pcraft-format/src/migrate.rs:13`): a clear refusal, not silent loss. A v2 file written without any
placement is written as v1 so older apps still open it.

## 7. Required changes

Sizes: S under 200 lines, M under 800, L under 2,500, XL more. Lines are handwritten Rust including tests.

### Once in craft-libs

| # | Change | Files | Size | Unlocks | Proving test |
|---|---|---|---|---|---|
| C1 | `craft-pcraft-format` manifest v2 with a `plugins` member and a v1 to v2 migration step | `L/crates/pcraft-format/src/{lib.rs,migrate.rs,read.rs}` | S | Saved placements | v1 file migrates; v2 with unknown record fields round-trips byte-equal in the `plugins` member; a v1 reader refuses v2 with `TooNew` |
| C2 | Shared plugin record codec: bounded, opaque round trip, newer-reader refusal (app-seams "Changes to make once", item 7) | `L/crates/format` | M | Same rule in every app format | Property test: any record with unknown fields survives decode and encode |
| C3 | Dynamic panel keys and inert placeholders in docking reconciliation | `L/crates/ui-panels/src/docking/panels.rs:20,82,101`, `L/crates/behavior/src/dock/workspace.rs:90,501` | M | `ui.panel` without losing layouts | Relaunch without the provider keeps the place; restoring the provider reopens there |
| C4 | Command catalogue exposure flag and generation-aware contribution set | `L/crates/ui-contract/src/runtime/commands/mod.rs:74,88`, `L/crates/menu/src/lib.rs:105` | S | Commands in menus, palette and keys from one set | Duplicate id rejected; contribution withdrawn on disable from all three |
| C5 | Typed surface conversion checks (stride, alpha, precision, colour, halo) | `L/crates/frame`, `L/crates/texture` | M | Shared by every raster adapter | Property test over every PhotoCraft mode and depth |

### In PhotoCraft

| # | Change | Files and modules | Size | Unlocks | Proving test |
|---|---|---|---|---|---|
| P1 | Adapter crate `photocraft-plugin-adapter` at layer L5, registered in `xtask/src/layers.rs`; implements the host traits of [adapter.md](../adapter.md) and writes `offers/photocraft.json` | `crates/plugin-adapter` (new) | M | Everything | Kit conformance suite passes; offer snapshot test |
| P2 | Plugins window and install from file; asset kinds routed to existing importers (brushes, patterns, LUTs, swatches, gradients, actions, document presets, workspaces, keymaps, themes) | `crates/ui-egui/src/menus`, `crates/engine-core/src/brush_defs.rs`, `preset_store.rs`, `cmd/preset_import_cmds.rs`, `cmd/pattern_cmds.rs` | M | L0 | Code-free package with one asset of each kind appears in each picker and leaves on uninstall; documents keep embedded copies |
| P3 | Destructive filter dispatch `plugin.effect.<entry>` through the kit; Filter menu rows from the catalogue | `cmd/plugin_cmds.rs` (rewritten), `filters.rs:207-229`, `menus/plugin_ui.rs` | M | `raster.effect` in the Filter menu | Ported invert matches legacy output on 24 MP RGBA, CMYK, Lab, 16-bit, locked transparency, alpha channel and Quick Mask |
| P4 | Tile and colour boundary: tiles to kit buffers with halo, mode layouts, depth clamp, non-finite substitution, selection blend once | adapter `pixels.rs`; replaces `crates/plugins/src/apply.rs` | M | All L1 slots | Identity entry lossless for every mode and depth; 64 px halo blur across tile seams equals the whole-image result |
| P5 | Smart filter placement, typed stage results, kit cache identity in `filter_key`, authorization before lookup | `crates/doc/src/lib.rs:693`, `cmd/smart_cmds/{rendering,stack_cache,filters}.rs` | L | Live filters | Digest change misses the cache; removed package keeps the row as missing, never exports the evicted stage, and export names the entry; restoring the package gives identical pixels |
| P6 | Plugin adjustment layer in CPU compose and GPU planner, with cache identity in prefix and suffix caches | `crates/doc/src/adjust.rs`, `crates/compose/src/adjust.rs`, `prefix.rs`, `crates/gpu/src/plan/{lower,planner}.rs`, `prefix.rs`, `suffix.rs` | XL | Live adjustment layers | Shader entry: GPU and CPU composites agree within tolerance; kernel entry: planner returns `Unsupported`, CPU result equal; hiding the layer reruns only the suffix |
| P7 | `color.transform` and `asset.lut` in Color Lookup and as smart filter | `crates/doc/src/adjust.rs:233`, `cmd/adjust_cmds.rs` | S | Looks | A `.cube` asset and the equivalent transform give equal pixels |
| P8 | Generated fill layer and Filter › Render generators | `crates/doc/src/lib.rs:344`, `crates/compose/src/fill_layout.rs`, `gradient_fill.rs` | M | `raster.generator` | Canvas resize re-renders; missing generator shows saved fallback with badge |
| P9 | Brush stroke and dab stages, placement in `BrushSettings`, recorded samples and seed | `crates/paint/src/{lib.rs,brush.rs,dynamics.rs}`, `crates/engine-paint` | L | `paint.brush` | Stabilised stroke replays identically from an action; missing engine falls back to the built-in tip with a warning; dab rate measured against built-in |
| P10 | Dynamic command descriptors merged into the registry, `exposure` field on every `CommandSpec`, action recording and Last Filter for plugin commands | `crates/engine-core/src/registry.rs:16-80`, `actions_record.rs:218`, `cmd/actions_cmds.rs:77,132`, `filters.rs:683-701` | L | `command` | A plugin command records and replays over a 20-file batch; Last Filter repeats a plugin effect on another target; a refused command fails the same way from UI, MCP and action |
| P11 | Common model and `image` family over `Document`, transactions on `Session::edit_with`, revision and target checks at commit | adapter `doc/` | L | Panels, commands, tools | Failure in the second op leaves document, selection, history and journal unchanged; stale revision refused |
| P12 | Panel catalogue, Properties sections, filter dialog driven by the kit parameter model, overlays, status, pages, tools rail | `panels/registry.rs`, `panel_docking.rs`, `properties.rs`, `dialogs/filter_dialog.rs`, `canvas/tile_overlay.rs`, `state/tool.rs`, `panels/toolbar.rs`, `panels/status_bar.rs` | L | All View and Tool kinds | Placeholder survives relaunch; Escape in a dialog leaves no history; tool lease cancels on document switch |
| P13 | Codec registry entries in open, place, export, Save a Copy, layer export, Image Processor and batch, with staged atomic writes | `crates/io/src/lib.rs:576-1273`, `file_cmds/{save,export,batch_run,raw_save_images}.rs` | L | `io.*` | Cancel during a multi-part export leaves no file; built-in formats win unless the user picks the plugin |
| P14 | Jobs and hooks: kit jobs on `jobs.rs` lanes; `hook.check` before save and export; `hook.event` from journaled dispatch | `crates/engine-core/src/jobs.rs:74,297`, `session/execute.rs` | M | `job`, `hook.*` | A blocking check refuses export with the same reason in GUI and CLI |
| P15 | Format mapping for placements, fallbacks and PSD XMP records | `crates/format/src/{manifest.rs,convert.rs}`, PSD writer in `crates/io` | M | Saved work | `.pcraft` round trip with unknown record fields; PSD round trip restores the placement in PhotoCraft |
| P16 | `SmartSource::Plugin` live generated smart object | `crates/doc/src/lib.rs:686`, `cmd/smart_cmds/rendering.rs` | L | `element.object` | Reopen without the plugin shows the baked fallback; Replace Contents works on it |
| P17 | Histogram body switch with the worker hoisted out of the body | `panels/histogram_panel.rs:404,589`, `panels/region_versions.rs:36,192` | M | `ui.replace` | Replacement shows; disabling restores native body in place with the worker still running |
| P18 | Web: kit browser runtime in a worker; installed packages in their own IndexedDB store with quota and consent | `apps/photocraft-web/src/web.rs`, new store beside `indexed_presets.rs` | M | Web parity | Same digest renders the same tiles on desktop and web within the precision policy |
| P19 | Remove the legacy system: `crates/plugins` (1,546 lines), `plugin_cmds.rs` install, folder load and `sync_prefs` (`:169-249`), the process-wide registry, generated menu rows; port `examples/plugins/invert-rs` to a `.craftplugin`; port the behaviour checks of `crates/plugins/tests/it/abi.rs` to kit conformance fixtures | `crates/plugins`, `cmd/plugin_cmds.rs`, `menus/plugin_ui.rs`, `examples/plugins` | M (net −2,000) | One plugin system | A v1 document with a legacy plugin smart filter opens, shows it missing, blocks export and keeps the record on save |
| P20 | Headless reach: plugin commands in `photocraft-cli` and MCP under the same exposure; parity marks | `crates/ui-egui/src/menus/parity.rs`, `crates/automation` | S | Automation | `cargo xtask parity` marks the dispatch command headless; MCP denial matches GUI denial |

Estimate: adapter crate about 2,200 lines; edits in app crates about 6,500 lines, of which P6 and P12 are half;
removal about 2,000 lines. PhotoCraft's scripts (command lists) and scripted patterns stay: they are app features,
not plugin systems.

## 8. Reference plugins

Compute paths: G graph, S shader, K kernel, N native helper, I host inference service with a packaged
`asset.model`. API levels: none, common, `image` family, app commands (cmd). Level is the lowest adapter level at
which the whole workflow is buildable.

| Ref | Reference | Kinds | Compute | API | Permissions | Level |
|---|---|---|---|---|---|---|
| PC003 | Nik Collection | `raster.effect` ×7, `ui.param` control-point editor, `ui.overlay`, `asset.preset` | G + S; control points as parameters | none | none | L2 |
| PC001 | Topaz Photo AI | `raster.effect` (denoise, sharpen), `command` (upscale), `asset.model` | I, or N | image, cmd `image.imageSize` | `document.edit` | L2 |
| PC002 | Gigapixel | `command`, `job`, `asset.model` | I or N, tiled | image (`resize`) | `document.edit` | L2 |
| PC007 | Luminar Neo | `raster.effect`, `ui.panel` editor, `command` (sky layer and mask), `asset.model`, `asset.pattern` (skies) | I + G | image | `document.edit` | L2 |
| PC015 | Portraiture | `raster.effect`, `command` (skin mask out) | I + G | image (`write_mask`) | `document.edit` for the mask | L2 |
| PC012 | Exposure | `raster.effect` ×n, `asset.preset` | G + S (grain, bokeh) | none | none | L1 |
| PC004 | FilmPack | `raster.effect`, `asset.lut` | G + LUT node | none | none | L1 |
| PC031 | Filter Forge | `raster.effect` with graph state, `ui.panel` node editor, `asset.preset` | G (graph built from the user's nodes) + S | none | none | L2 |
| PC008 | ON1 Effects | `raster.effect` with an internal stack, `ui.panel`, mask brush `ui.overlay` | G + S | none | none | L2 |
| PC010 | ON1 NoNoise | `raster.effect`, `asset.model`, split-view in `ui.param` | I | none | none | L1 |
| PC020 | Boris Optics | `raster.generator` (flares), `raster.effect`, flare designer `ui.panel`, `command` (new Screen layer) | S | image | `document.edit` | L2 |
| PC021 | Retouch4me Heal | `command` producing a layer, `asset.model` | I | image | `document.edit` | L2 |
| PC023 | Frequency separation | `command` (two layers and a group in one transaction) | G (blur, subtract) | image | `document.edit` | L2 |
| PC059 | Beauty retouch panel | `ui.panel`, `command`s | G | image, cmd `layer.duplicate`, `layer.groupLayers`, `brush.presets.setCurrent` | `document.edit` | L2 |
| PC052 | Lumenzia | `ui.panel`, `ui.overlay` preview, `command`s | G (luminance, range, blur) | image (channel reads, `replace_selection`, `write_mask`) | `document.read`, `document.edit` | L2 |
| PC053 | TK9 | `ui.panel`, `command`s, `asset.macro` | G | image, cmd `channel.new`, `image.calculations` | `document.edit` | L2 |
| PC055 | Raya Pro | `ui.panel`, `job` (blend brackets) | G | image | `document.edit` | L2 |
| PC056 | Infinite Color | `ui.panel`, `command` | none | image (`create_adjustment`), seeded | `document.edit` | L2 |
| PC035 | AKVIS Retoucher | `raster.effect` with a `selection` input plane | K (patch synthesis) | none | none | L1 |
| PC099 | OpenFill-style generative fill | `ui.panel`, `command`, `asset.model` | N with a packaged model | image | `document.edit`, `native` | Partial: local model only; a loopback service waits for `local-service` |
| PC068 | Lazy Nezumi Pro | `paint.brush` stroke stage, `ui.overlay` guides | K | none | none | L2 |
| PC070 | Kyle T. Webster brushes | `asset.brush` | none | none | none | L0 |
| PC074 | ParticleShop | `paint.brush` dab stage, `asset.brush` | K + S tip | none | none | L1 |
| PC086 | Actions panel | host; plugin commands are recordable | none | cmd | per command | L2 |
| PC087 | Batch and droplets | host; plugin effects run headless | as entry | cmd | `files` (source and output) | L2 |
| PC085 | Dr. Brown's scripts | `command`s, `ui.panel` | none | cmd, image | `document.edit`, `files` | L2 |
| PC062 | Web Sharp Pro | `job`, `ui.panel`, `raster.effect` (sharpen) | G + host codecs | image (flattened copy) | `files` | L2 |
| PC083 | Layer Exporter Pro | `job`, `ui.panel` | host render service per layer | image (layer walk) | `document.read`, `files` | L2 |
| PC084 | Cutterman | `job`, `ui.panel` | host render at scales | image | `document.read`, `files` | L2 |
| PC077 | Exr-IO | `io.importer`, `io.exporter` | K (channel packing) + host EXR codec service | image (document builder) | `files` (picker) | L2 |
| PC081 | NVIDIA Texture Tools Exporter | `io.exporter` | K (BCn), G (mips) | image (flattened) | `files` | L2 |
| PC006 | DxO PureRAW | `io.importer` | I or N | none | `files` | L2 |
| PC005 | DxO ViewPoint | `raster.effect` (whole footprint), declared handles | G (warp) | none | none | L1 |
| PC028 | Flexify | `raster.effect` (whole footprint) | S | none | none | L1 |
| PC050 | Lenscare-style depth blur | `raster.effect` with a layer parameter for the depth map | G | none | `media.read` | L1 |
| PC029 | LunarCell (plate generator) | `raster.generator`, `asset.preset` | S | none | none | L1 |
| PC063 | MagicPicker | `ui.panel`, HUD `ui.overlay` | none | cmd (foreground colour state) | none for colour state | L2 |
| PC089 | Variables and data sets | host feature; `command` for templating | none | image, cmd | `files` (CSV) | L2 |
| PC091 | Vanishing Point (mockup planes) | `element.object` (plane data), `tool.pointer` | K (plane-mapped dabs) | image | `document.edit` | L3 |
| PC100 | RadLink live texture | `hook.event` after save | host flatten | image | `files` (one chosen file), `background` | L2 |

Mockup generators (replace-contents mockups) are PC091's planes plus `element.object` and
`layer.smartObjects.convertToSmartObject`; they need nothing beyond the rows above.

### All 100 rows

| Outcome | Count | Rows |
|---|---:|---|
| Buildable at L0 | 6 | PC051, PC070–PC073, PC092 (the Plugins window itself) |
| Buildable at L1 | 30 | PC004, PC005, PC010, PC012, PC014, PC016, PC017, PC019, PC025–PC030, PC032, PC035, PC037, PC040–PC050, PC074, PC090 |
| Buildable at L2 | 53 | PC001–PC003, PC006–PC009, PC011, PC013, PC015, PC018, PC020–PC024, PC031, PC033, PC034, PC036, PC038, PC039, PC052–PC065, PC068, PC069, PC075–PC081, PC083–PC089, PC100 |
| Buildable at L3 | 1 | PC091 |
| Partially buildable | 3 | PC066 (offline colour book import and spot channel; no vendor service), PC082 (local encoder only; the service needs network), PC099 (packaged model only) |
| Not buildable | 7 | PC067 (monitor calibration is a host and OS job); PC093–PC096 (control surfaces need `devices`, designed but shipping after the core); PC097, PC098 (need a loopback service through `local-service`, same) |

Native helper rows (PC001, PC006, PC007, PC018, PC021, PC099) are buildable on the inference service path first;
the native path follows each OS's containment proof ([native.md](../native.md)).

## 9. The first five plugins to prove

1. **Glow** (`lumen-glow`, the package already proven in EffectCraft and the planned FilmCraft pair). Filter menu,
   then smart filter. Proves one package across three apps, graph path on CPU and GPU, the premultiplied boundary,
   CMYK refusal, saved placement, removal and reinstall with identical pixels, export block when missing.
2. **Invert, ported from `examples/plugins/invert-rs`.** Kernel path. Proves legacy parity on every mode and depth,
   halo across tile seams, Lock Transparency, alpha channel and Quick Mask targets; it is the gate for P19.
3. **Luminosity mask panel** (PC052 shape). `ui.panel`, channel reads, `replace_selection` and `write_mask` in one
   transaction, action recording and replay. Proves L2, the `image` family and the edit path.
4. **Brush pack plus stabiliser** (PC070 and PC068 shapes). `asset.brush` at L0 and the `paint.brush` stroke stage.
   Proves the brush hot path, pen pose and replay without double processing.
5. **Export for web job** (PC062 shape). `job`, `io.exporter` through host codecs, `files` folder grant, batch.
   Proves staged atomic output, cancellation, and identical results from GUI, action and CLI.

## 10. Risks and open questions

1. **One kernel adjustment layer drops the whole document to CPU compositing.** Measure frame time on a 50-layer
   24 MP document with one kernel plugin adjustment, GPU on. If it exceeds twice the GPU time, add a per-layer GPU
   checkpoint (CPU result uploaded as a slot) in the planner.
2. **Brush dab rate through Wasm.** Measure dabs per second for a 30 px soft brush with a kernel dab stage against the
   built-in engine. Under 50% of built-in, restrict the dab stage to graph and shader plans.
3. **CMYK and Lab coverage.** Count how many first-wave entries declare CMYK. If few, decide with the owner whether
   the host offers a reviewed RGB round trip with a warning for CMYK documents.
4. **Stage cache pressure.** Plugin stages are larger than built-in ones (whole-footprint entries). Measure hit rate
   and peak memory at the 768 MiB budget with five plugin smart filters on a 50 MP smart object.
5. **PSD interop.** Photoshop and other readers see baked pixels only. Decide with the owner whether that is enough
   or a warning on PSD save is required when plugin smart filters exist.
6. **Classification of 708 commands.** Measure the hours to classify with the `exposure` field and the parameter
   rules; if over two days, ship L2 with the top 100 commands exposed and the rest refused.
7. **Web memory.** The stage cache drops to 256 MiB in the browser. Run the Glow proof on a 24 MP image in the web
   build and record peak memory and whether any tile request is refused.
8. **Smart object handle spaces.** Built-in Blur Gallery pins keep fractions of the object box and do not follow a
   rotation (`rendering.rs:150-160`). Decide whether plugin handles follow the full placement transform (proposed)
   and test a rotated, skewed smart object.

## Spine change requests

This chapter follows the spine as written. These requests would remove workarounds in the body.

1. **`paint.brush` has two stages.** Section 4 hosts a stroke stage (samples in, samples out) and a dab stage
   (samples in, dabs out). Stabilisers (PC068) and dab emitters (PC074) need both. [kinds.md](../kinds.md) should
   state the two stages in the one kind rather than adding a kind.
2. **Dialogs.** Section 3 of the spine lists `ui.dialog` in the View shape, but Appendix A does not. This chapter
   treats the filter dialog and full-window editors (PC003) as a dialog slot for `ui.panel` and `ui.param`, as
   [ui.md](../ui.md) does. Remove `ui.dialog` from the section 3 table, or add it to Appendix A.
3. **Named non-colour outputs for `raster.effect`.** Mask generators (PC015 skin mask, PC036) and LightCraft's mask
   components want a coverage output beside or instead of colour. Confirm in [kinds.md](../kinds.md) that a
   `raster.effect` may declare a single-channel `coverage` output.
4. **Output size in live slots.** This chapter forbids a `raster.effect` from changing output size in a live slot
   and routes upscalers through `command`. The spine should say so once, for every app.
