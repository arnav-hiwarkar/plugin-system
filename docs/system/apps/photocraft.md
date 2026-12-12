# PhotoCraft

12 December 2026 · Design, not yet built · App chapter of `docs/system/`, under [the spine](../00-spine.md)

**Revision 2 · 12 December 2026.** Applies D17, D36, D51, D56–D66, D68, D76–D81, D91–D95, D97–D99, D102, D104 and
D105, the names of revision 2 and the rows of needs/CONTRADICTIONS.md that name this file (X-029, X-030, X-060,
X-084, X-085, X-102, X-103, X-106). Section 2 now holds the whole offer, section 7.3 says where each revision 2 seam
lands, section 8 recounts coverage against the checked study, and section 9 (was "The first five plugins to prove")
lists the first work packages. The spine change requests are removed: D11, D12, D17 and D36 answered all four.

PhotoCraft is the Craft raster editor; its reference ecosystem is Photoshop's. This chapter says which kinds it
hosts, where they attach, what the app must gain, and which of the checked reference products become buildable.
Nothing in it is built. Shared contracts live in [adapter.md](../adapter.md), [document-api.md](../document-api.md),
[ui.md](../ui.md), [persistence.md](../persistence.md), [compute.md](../compute.md), [engine.md](../engine.md),
[kinds.md](../kinds.md), [permissions.md](../permissions.md) and [limits.md](../limits.md); this chapter links to them
and does not restate them.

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
| Smart contents | Replace, edit and export contents commands; `layer.smartObjects.replaceContents` takes a path today | `crates/engine-core/src/cmd/smart_cmds.rs:228-299`, `…/smart_cmds/contents.rs` |
| Pixels | Sparse tiled `Surface`, tile 256 px, native format per document | `crates/geom/src/lib.rs:37` |
| Native format | `.pcraft` ZIP: `manifest.json` (envelope v1 around typed `DocM`), zstd tiles and blobs; a newer version is refused with `TooNew` | `L/crates/pcraft-format/src/lib.rs:52,112`, `L/crates/pcraft-format/src/migrate.rs:13`, `crates/format/src/manifest.rs:26` |
| Atomic writes | `crate::atomic::AtomicFs` and `RealFs`: flushed temporary file renamed over the target | `crates/format/src/autosave.rs:195-221`, `crates/format/src/atomic.rs` |
| Undo | `DocState` owns a `History` of document snapshots; `Session::edit_with` clones the document, runs the change, checks scratch errors, then publishes one state | `crates/engine-core/src/doc_state.rs:5`, `crates/engine-core/src/session/execute.rs:291-323` |
| CPU render | `render`, `render_tiled`, `render_cached` (with `PrefixCache`), `render_bands`; output is straight-alpha f32 RGBA `Buffer` | `crates/compose/src/render.rs:28,38,54,259`, `crates/compose/src/lib.rs:100-104` |
| Reduced render | Area-averaged bands and proxy documents for thumbnails and zoomed-out views | `crates/compose/src/reduced.rs:40-60` |
| GPU render | `Compositor` per device; `plan(&Document)` mirrors the CPU compositor pass for pass and returns `Unsupported` to fall back to CPU | `crates/gpu/src/lib.rs:71`, `crates/gpu/src/plan.rs:59-87` |
| Smart object render | `apply_smart_filters` runs the stack, then the filter mask; a blake3 stage cache (64 entries, 768 MiB desktop, 256 MiB web) reruns only from the edited filter up | `crates/engine-core/src/cmd/smart_cmds/rendering.rs:132,213`, `…/stack_cache.rs:14-70` |
| Smart filter re-edit | Double-click a filter row reopens its dialog with the recorded parameters | `crates/ui-egui/src/panels/smart_ui.rs:2`, `crates/ui-egui/src/smart_filter_dialog.rs` |
| Brush engine | `Stroke` to `Dab`s, `BrushSettings` with dynamics, texture, dual brush, smoothing, pose | `crates/paint/src/lib.rs:151,158,213`, `crates/paint/src/brush.rs:537,563` |
| Camera raw | `develop`, `develop_sensor` with demosaic, opcodes and tone; Camera Raw dialog | `crates/raw/src/lib.rs:222`, `crates/raw/src/develop.rs:284`, `crates/ui-egui/src/dialogs/camera_raw_ui.rs` |
| Subject selection | Algorithmic segmentation, no trained model | `crates/algo/src/segment/subject.rs:53` |
| Existing plugin system | Wasm ABI 1 on wasmi, import-free, band filters only (`crates/plugins`, 1,546 lines); `plugin.run` command and smart-filter branch; generated filter menu; folder auto-activation; example `examples/plugins/invert-rs` | `crates/plugins/src/runtime.rs:14`, `crates/engine-core/src/cmd/plugin_cmds.rs:105-249`, `crates/engine-core/src/filters.rs:227-229`, `crates/ui-egui/src/menus/plugin_ui.rs` |
| Scripts | Command lists (`id {json}` per line); ExtendScript refused | `crates/engine-core/src/cmd/automate_cmds.rs:34-39` |

Two facts shape the whole chapter. First, every filter, smart filter and replayed action already funnels through one
function, `apply_filter_to_surface_in` (`crates/engine-core/src/filters.rs:207`), and every pixel output funnels
through the compose renderer. The adapter attaches at those two points and inherits every preview and export path.
Second, the GPU compositor is a mirror of the CPU one with an explicit `Unsupported` escape. A plugin pass that the
planner cannot lower costs a CPU composite for that document, never a wrong picture.

## 2. The offer

The offer is the truth (D27); this section is its only statement in this chapter. Kind names are the spine's
Appendix A, extension names those of [kinds.md §3.2](../kinds.md#32-additions-and-the-extension-list). Each row is
offered at the named level or not at all (D95). PhotoCraft publishes `offers/photocraft.desktop.json` and
`offers/photocraft.web.json` (D105); apply the last column and the [platform gates](../adapter.md#61-what-an-app-publishes) to each web row. Grades: S bounded
projection, M adds a catalogue or lifecycle hook, L crosses editing, persistence or evaluation, XL changes scheduling
or fidelity. "Mirrors" is the built-in registration the adapter copies.

### Kinds hosted

| Kind | Slot, in user terms | Mirrors | Level | Grade and reason | Web |
|---|---|---|---|---|---|
| `raster.effect` | Filter menu: applies to the target layer, channel, layer mask, filter mask or Quick Mask, inside the selection | `plugin_cmds.rs:105` run; `cmd/channel_cmds/targeting.rs:14-130` | L1 | M: targeting, locks and selection blend exist; only the dispatch changes | Same |
| `raster.effect` | Smart Filters on a smart object (live, reorderable, per-filter blend and opacity, shared filter mask) | `rendering.rs:213` `apply_smart_filter`; `stack_cache.rs:51` | L1 | L: saved placement, stage keys, rendition rule at export | Same |
| `raster.effect` | Adjustment layer "Plugin adjustment" (live, clipped, masked, affects layers below) | `crates/doc/src/adjust.rs:34`; `crates/gpu/src/plan/lower.rs` `adjustment_on_gpu` | L1 | XL: closed `Adjustment` enum in CPU compose, GPU planner, prefix and suffix caches | Same |
| `raster.effect` | RAW developer at the sensor or balanced camera point (`raw@1`) | `crates/raw/src/develop.rs:284` `develop_sensor` | L1 | XL. Verify fused and full renders | Only with equivalent decoder and worker proofs |
| `color.transform` | The three filter slots, plus the Color Lookup adjustment's look list | `crates/doc/src/adjust.rs:233`; `layer.newAdjustmentLayer.colorLookup` | L1 | M: pointwise, lowers to one GPU pass | Same |
| `raster.generator` | Filter › Render into the target; new Fill layer type "Generated" | `Fill` `crates/doc/src/lib.rs:344`; `crates/compose/src/scripted_pattern.rs:461` | L1 | M: no input read, needs a fill cache and seed | Same |
| `paint.brush` | Brush engine for Brush, Pencil, Mixer, Eraser, History Brush, and the Lasso and Quick Mask paint targets: a stroke stage and a dab stage (D17) | `crates/paint/src/lib.rs:213` `dabs`, `:352` `smooth`; `brush.rs:563` | L1 | L: per-dab hot path, action recording, pen pose | Same |
| `raster.blend` | Layer and smart-filter blend mode menu | `BlendMode` in `crates/color`, `plan.rs` `mode_index` | L3 | XL: closed enum in CPU and GPU compositors and PSD; low demand | Same |
| `io.importer` | File › Open and Place for formats the app lacks | `crates/io/src/lib.rs:576,581` | L2 | M: detection by manifest magic or the user's choice, preflight before decode | Same |
| `io.exporter` | File › Export As, Save a Copy, Export Layers, Image Processor, batch output | `crates/io/src/lib.rs:1181,1194,1213`; `file_cmds/save.rs:265,328`; `file_cmds/export.rs:67,260` | L2 | L: five sinks with different preparation, one publication journal | Same |
| `io.codec` | Format registry used by every open and save path | `crates/io/src/lib.rs:576,1181` | L2 | M | Same |
| `io.preview` | Thumbnails in the open dialog and start screen plus a proof of the sealed encoded item before publication (`FilePreview`, D104) | `crates/ui-egui/src/canvas/start_screen.rs:32` | L2 | S | Same |
| `command` | Menus, command palette, context menus, shortcuts, actions, batch, user buttons, MCP | `registry.rs:75-80`; `menus/bar.rs:30`; `dialogs/palette.rs:48`; `input/shortcuts.rs:69` | L2 | M: dynamic descriptors beside the static table | Same |
| `ui.panel` | Window menu: docked or floating panel | `panels/registry.rs:24,106`; `panels/panel_docking.rs:28,85,314,412` | L2 | M: static `PANELS` slice becomes a session catalogue | Same |
| `ui.inspector` | Properties panel section for the selected layer, adjustment or smart filter; Brush Settings section | `panels/properties.rs:74,136,151`; `panels/registry.rs:129,131` | L2 | M | Same |
| `ui.param` | Custom editor cell in the filter dialog and in Properties | `dialogs/filter_dialog.rs:150,1772` | L2 | M | Same |
| `ui.page` | `dialog` slot (filter designers bound to a draft or a placement, D36, D78), `workspace` slot (full-window editors, D35), import page, export page, preferences page | `dialogs/filter_dialog.rs:150`; `smart_filter_dialog.rs`; `dialogs/export_dialog.rs:152,340`; `prefs/prefs_ui/dialogs.rs:198` | L2 | M: bound page and host preview | Same |
| `ui.status` | Status bar item | `panels/status_bar.rs:123` | L2 | S | Same |
| `ui.overlay` | Passive marks over the canvas: guides, grids, readouts; regions may carry a host-drawn tooltip | `canvas/tile_overlay.rs:269`; `tools/vector_ui/overlay.rs:123,140` | L2 | M: shared canvas coordinates | Same |
| `tool.pointer` | Tools rail tool with options bar | `state/tool.rs:4,181`; `panels/toolbar.rs:452`; options beside `tools/slice_ui.rs:352` | L2 | L: closed `Tool` enum, pen input, capture | Same |
| `job` | Background task with progress in the status bar | `crates/engine-core/src/jobs.rs:74,297` | L2 | M | Same |
| `hook.event` | Layer, selection and tool changes; saved, exported, closed; Opened at the first admitted demand (D99, X-011) | dispatch in `session/execute.rs:14-90` | L2 | M: events derived from journaled dispatch | Same |
| `hook.check` | Before save, before export, before close | `file_cmds/save.rs:265`; `crates/io/src/lib.rs:1222,1273` | L2 | S | Same |
| `hook.timer` | Timers while the app runs (needs `background` with no UI open) | none | L2 | S | Same |
| `element.object` | Smart object whose source is a plugin: a live generated layer with an embedded baked fallback | `SmartObject` `crates/doc/src/lib.rs:618`, `SmartSource` `:686` | L3 | L: new source variant, render, PSD bake | Same |
| `asset.preset` | Preset pickers of filters, tools, adjustments, documents; `PresetMode::{Merge, Replace}` | `tool.presets.*`, `document.presets.*`; `panels/preset_browser.rs` | L0 | S | Same |
| `asset.lut` | Color Lookup adjustment | `layer.newAdjustmentLayer.colorLookup` | L0 | S | Same |
| `asset.palette`, `asset.gradient`, `asset.pattern` | Swatches, Gradients, Patterns panels | `cmd/pattern_cmds.rs:379`; `panels/swatches_ui.rs` | L0 | S | Same |
| `asset.brush` | Brushes panel (sampled tips, dynamics; `.abr` subset through the host reader) | `brush.presets.importAbr`; `crates/io/src/abr_map.rs:37-59` | L0 | S | Same |
| `asset.macro` | Actions panel sets with typed stops and conditions (D94); `.atn` through the host converter | `cmd/atn_cmds/convert.rs:392` | L0 | S | Same |
| `asset.template`, `asset.theme`, `asset.workspace`, `asset.keymap`, `asset.locale` | New Document presets, theme list, workspaces, keyboard shortcuts, language | `document.presets.*`; `app.rs:34` | L0 | S | Same |
| `asset.font` | Fonts a package registers for the session in the type tools (D91) | `crates/text` font set | L0 | S | Same |
| `asset.shader` | Becomes a `raster.effect` or `raster.generator` with generated parameters | as `raster.effect` | L1 | S once L1 exists | Same |
| `asset.model` | Weights for `inference@1` in entries of the same package, or a user-installed `.craftmodel` pack | none | L1 | S | Not offered: `inference@1` is not on the web offer |

**Not hosted, confirmed against kinds.md.** `raster.transition`: the video timeline has no A/B clip model.
`vector.effect`, `vector.generator`: shape layers carry a path and a stroke, not an appearance stack; VectorCraft owns
vector effects and its art enters PhotoCraft as a smart object. `mesh.effect`, `material.node`, `asset.mesh`: no mesh
or material document. `motion.modifier`, `expr.function`: the timeline has frame keys but no expression evaluator.
`table.function`, `audio.*`, `note.effect`, `asset.bank`: no such content. `text.checker`, `text.completion`: type
layers are short labels. `doc.checker`, `ui.decorations`: no audit panel and no plugin badges on layer rows; the
host draws its own placement badges. `geometry.snap`: snapping stays a host service. `cite.source`,
`data.connector`: Variables reads CSV through the host importer. `ui.lane`: video rows wait for the timeline family.
`element.field`, `element.widget`, `element.chart`, `asset.dictionary`, `asset.snippet`: no matching content.

**`asset.source`: not hosted, confirmed.** D95 gives local `asset.source` to every app with an asset browser.
PhotoCraft has preset browsers (`panels/preset_browser.rs`) but no browser that places content into the document, so
there is no slot to bind a source to. A local stock panel (inventory row PC109) is a `ui.panel` that lists a saved
location (D64) and places a picked image with `new_layer`; it needs no `asset.source`. If PhotoCraft gains a
content library panel, that panel offers `asset.source` at L2.

### Extension offers

| Extension | On which kinds and slots | Level | Web |
|---|---|---|---|
| `layers@1` | `raster.effect`, `raster.generator`, `color.transform` in every raster slot: `LayerRef` parameters resolved with source, masks or effects | L1 | Same |
| `aux-channels@1` | `raster.effect` in the Filter menu and Smart Filters: alpha and spot channels as typed planes, `IdMatte` picks over imported id planes | L1 | Same |
| `outputs@1` | `raster.effect` in the Filter menu and Smart Filters: a `coverage` output (D11, D46) that a command can write as a mask, and ids | L1 | Same |
| `raw@1` | `raster.effect` at `SensorCodes` or `BalancedCameraLinear` under D142 | L1 | Only where qualified |
| `interact@1` | `raster.effect` and `raster.generator` in the Filter dialog, Smart Filters and plugin adjustments: control points, pins and warp handles | L1 | Same |
| `gpu-compute@1` | Raster effects, generators and transitions where hosted | L1 | Not offered until the browser GPU path passes its qualification |
| `inference@1` | `raster.effect` and `raster.generator` plans via `inference.infer`, `command` and `job` via `cx.services().infer` (D123) | L1 for Processor nodes, L2 for Session entries | Not offered |
| `nest@1` | `raster.effect` in Smart Filters and plugin adjustments: other entries of the package and host built-in filters as nodes (D84) | L1 | Same |
| `canvas-read@1` | `paint.brush` dab stage in Mixer and Smudge targets | L1 | Same |
| `taps@1` | `ui.panel`, `ui.page`: the canvas view at a reduced rate under `media.read` | L2 | Same |
| `preview@1` | `command` with a bound dialog page or question | L2 | Same |
| `batch@1` | `io.importer`, `io.exporter`, `command`, `job`: Image Processor, batch and droplets | L2 | Same |
| `chain@1` | `io.exporter`: watermark, metadata policy and resize filters over another exporter's staged output (D75) | L2 | Same |

**Refused, against kinds.md.** None of kinds.md's proposed rows for PhotoCraft is refused. `anim@1`: PhotoCraft
keys frame visibility on its timeline, not entry parameters, so no slot can offer it; kinds.md does not list PC.
`temporal@1`, `feedback@1`, `sound@1`: no clip model. `geometry@1`: shape outlines reach Session entries through
the `vector` family reads in section 3; no Processor slot needs them. `draw@1`, `view3d@1`, `pick3d@1`, `rays@1`:
no 3D view. `prompts@1`: PhotoCraft commands ask for a pick through the core questions and tools.

**RAW and models.** Offer the sensor and balanced camera points independently.
Model-backed edits bind [each required asset and helper](../compute.md#inference-service) on the
consumer. For PC097–099 refuse the requested local server. An independent offline fill would need
a selection and layer snapshot, pinned text, denoising and image graphs, a seed, a cancellable Job
and one final new layer with its mask. Revalidate source, selection and canvas before that edit.
Keep previews private. Expansion needs an explicit canvas edit. This route proves no server integration.

## 3. Document API

### Families offered

`image` ([document-api.md §7.3](../document-api.md#73-image)) is PhotoCraft's family; PhotoCraft is its first
implementation, and EffectCraft, FilmCraft and LightCraft offer subsets. It is offered whole at L2, including
selection read and replace, mask write, channel and adjustment creation and Replace Contents (D80, D98, X-084). The
`vector` family ([§7.4](../document-api.md#74-vector)) is offered read-only at L2 for shape layers, vector masks and
paths: `contours`, `segments` and `bounds`, with no edits (G-PHO-18). The common model is offered in full. App
commands are offered under the classification below.

### Common model outline

Node ids are the existing `DocId`, `LayerId` and `SmartContentsId` (`crates/doc/src/lib.rs:64,74,89`), wrapped in
handles bound to the document incarnation. Channels, paths and comps get adapter-issued ids, because today they are
indexed by position and reorder would retarget them.

| Node type | Key properties |
|---|---|
| `document` | display name without path, dirty relative to last successful native save, size, resolution and unit, mode, depth, profile digest or untagged, ruler origin, active layer, selection bounds |
| `layer.pixel`, `layer.group`, `layer.text`, `layer.shape`, `layer.fill`, `layer.adjustment`, `layer.smart` | name, visible, locks, blend, opacity, fill opacity, clipped, label, bounds, link group, blend-if ranges, background role independent of locks, kind-specific content |
| `mask.layer`, `mask.vector`, `mask.filter` | enabled, density, feather, linked, bounds |
| `smart.filter` | entry or built-in id, visible, blend, opacity, parameter values |
| `channel.alpha`, `channel.spot` | name, colour indicates, opacity, ink colour, solidity |
| `selection` | epoch, bounds, mode (pixels or none), feather state |
| `path`, `guide`, `comp`, `slice`, `note`, `frame` | as their panels show them; `guide` is a mutable collection with document-space position and orientation |

Pixels are not properties. A Processor gets them through its declared inputs. Session code gets evaluated pixels and
statistics with `cx.pixels(target, RenderSpec { region, scale, isolate, trim })` and `cx.stats(target, StatSpec)`
under `media.read` (D79), as a `RasterSource` or chunks. With `isolate`, render only the admitted subtree over transparent black, without sibling adjustments.
Refuse an external clipping base. `trim` preserves the signed origin in `source.grid()`. An entry's own bound inputs need only
`common::OwnFrames` (D60).

Bulk reads use `query.project::<T>()` (plain values, pages of `query.page.rows`, 4,096 rows or 1 MiB) or
`query.page()` (leased handles, `query.page.handles`, 512 a page) (D57).

### Typed edit operations

At P11 expose `set_layer_props`, `group`, `set_frame` and `resize` with the typed fields and rejection rules below. The operations are those of [document-api.md §7.3](../document-api.md#73-image). Pixel content travels by
`RasterSource` reference, made by `cx.render(graph)` or `cx.raster_writer(size, layout)` and charged to document
storage, not to `draft.bytes` (D77).

| Operation | Maps to | Notes |
|---|---|---|
| `write_region(target, region, staged)` | `Session::edit_with` writing a `Surface` region | Captured `PixelTarget` including channel, mask or selection identity and revision. Locks checked at commit |
| `new_layer(spec)` | `layer.new.layer` path | Pixels from a `RasterSource`; blend and opacity in the same op |
| `new_adjustment(spec)` | `layer.newAdjustmentLayer.*` | Typed curves, hue/saturation, gradient map, colour lookup and levels. Additional adjustment commands still need individual schemas |
| `insert_smart_filter(layer, placement)` | smart filter stack | Converts to a smart object first only with an explicit flag |
| `replace_selection(coverage, mode)` | selection surface | New, add, subtract, intersect; the epoch is rechecked |
| `write_mask(target, coverage)` | `layer.layerMask.replace` | Separate scope from selection writes |
| `new_channel(spec)` | `channel.new`, `channel.newSpot` | Alpha and spot roles, ink, solidity, plane by reference |
| `replace_contents(target, source)` | `smart_cmds/contents.rs` `replace_contents` | Keeps outer transforms, masks and filters; shared contents need a local copy first (D98) |
| `set_layer_props(layer, props)` | `layer.setProps` | One op for many props |
| `group(layers)` | `layer.groupLayers` | Keeps order |
| `resize(document, size, resample)` | `image.imageSize` | Geometry scope on `document.edit` for resampling existing content. A model can create a separate image (D12) |
| `set_frame(frame, layer_visibility)` | `timeline.setFrame` and props | Frame animation workflows |
| New document | `file.new` then the image edits | The new-document destination of [document-api.md §11](../document-api.md#11-a-second-document-and-another-app) (D98) |

All ops of one transaction commit as one `edit_with` call: one history state, one journal entry, one undo. A Job's
units each commit into the run's undo group, so one run is one undo step (D57, D58). List edits
(`tx.set_many`, `tx.items_patch`) count as one step against `draft.steps` (1,000).

A transaction captures the document revision (`DocState::revision`, `crates/engine-core/src/doc_state.rs:17`) and
the target layer ids when it opens. At commit the adapter rechecks revision, selection epoch, locks, mode, depth and
the job-conflict rules of `Session::execute` (`session/execute.rs:14,34,90`). A pending gesture or open dialog never
holds the editor's mutation lock; the guest works on a snapshot and the host applies the reply.

### Private copies and mask edits

At L2 P11 binds [image targets](../document-api.md#image-targets-and-planes) and
[private copies](../document-api.md#private-image-work) to a detached document state.
P13 publishes derivatives. Use `contents` for the unplaced grid. The existing
`smart_cmds/contents.rs:34–55,112–114,192–231` shares replacements and commits an edited
child through session state. Never dispatch the path command or commit by a window index.
Check the source id and generation plus the complete set for `AllUses`. For `DetachHere`,
copy the occurrence and install its new source in the same parent transaction. Reopening
without the plugin must retain the native child and other instances' original transforms.
A `Merged` copy or `Flatten` step requires a complete final render under §6. Never edit
the source to prepare a derivative. Distinguish an unsaved document from a saved clean one.

P11 exposes `plane`, `set_mask`, `remove_mask` and `clear_selection`. Keep an active
zero plane separate from absence throughout undo and save. Read saved alpha strength
through `selection_strength` (`crates/doc/src/lib.rs:992`) once. Use a captured selection
plane for `write_mask` on the stack or on a just-made adjustment. Keep the host selection
blend on the destructive filter only. A live placement limited to today's selection
must first copy it to a native mask if the limit should survive later selection changes.
A live selection input alone follows the current epoch. For PC003, copy its strength to
`new_channel`, use [`bind_mask`](../document-api.md#image-targets-and-planes) on the intended
effect and call `insert_smart_filter` in the same edit. Only that effect consumes the
imported limit. A panel preview uses mount-local
staging under D119. It grants neither draft pixels nor access to other entries' outputs.
To produce both a retouched layer and its mask, the command computes both sealed sources
from authorized input in its own context and attaches them in one edit.

### Watching and events

The adapter emits `selection.changed`, `layer.changed` (ids and changed property names), `document.saved`,
`document.exported`, `document.closed` and `tool.changed`, coalesced per frame and per document, and the app-state topics
`AppState::{Foreground, Background, Brush}` (D81). Events come from journaled dispatch, so previews and rolled-back
edits never fire them. Opening a document runs nothing (D24): `document.opened` reaches a hook at the first admitted
demand of the session (D99, X-011). A handler that edits the selection in reply to `selection.changed` is refused,
which closes the feedback loop that VectorCraft guards by hand
(`plugins-vectorcraft/crates/engine/src/plugin_events.rs:41,48`).

### App commands

708 literal ids by the source scan; the live registry is counted by the adapter at start and published in the
offer. Each `CommandSpec` gains an `exposure` field; nothing is exposed by default.

| Class | Rule | Approx. share |
|---|---|---|
| `edit` | Journaled, changes the document, all params typed and bounded, no path params | about 55% |
| `read` | `journal: false`, returns data about the open document | about 15% |
| `state` | Tool, colour, brush and view state (`tool.presets.select`, `brush.presets.setCurrent`) | about 10% |
| `refused` | Files, preferences, installs, plugin management, scripts, actions playback of files, automation, window management | about 20% |

A command with a `path` parameter is refused until it takes a broker handle instead;
`layer.smartObjects.replaceContents` is exposed only through `replace_contents` with a `RasterSource`. Parameter-level
checks are part of the class, not a table beside it: the EffectCraft census ignored parameters
(`effectcraft-audit.md`, "Where the kit ran out").

The 20 most valuable for plugins:

| Id | Why |
|---|---|
| `layer.new.layer` | Output of every retouch helper |
| `layer.duplicate` | Frequency separation, non-destructive setups |
| `layer.groupLayers` | Panels that build stacks |
| `layer.setProps` | Blend, opacity, name, visibility in one call |
| `layer.newAdjustmentLayer.*` (every adjustment type, including colour balance, selective colour and channel mixer) | Look-building panels |
| `layer.setAdjustment` | Edit those adjustments |
| `layer.smartObjects.convertToSmartObject` | Make a target live before a filter |
| `layer.smartFilter.setParams` | Panels that drive a smart filter |
| `layer.layerMask.replace` | Mask panels |
| `layer.layerMask.revealSelection` | Mask from selection |
| `select.colorRange` | Range selections by host code |
| `select.loadLuminosity` | Luminosity masks |
| `select.modify.feather` | Mask refinement |
| `select.subject` | Generated `select::subject(tx, image, source_layer, epoch, mode)` uses the pinned layer for host segmentation and returns a selection edit under scoped document and media read and selection edit. Reject stale input before replacing coverage. |
| `channel.new`, `channel.newSpot` | Channel panels, spot colours |
| `image.applyImage`, `image.calculations` | Channel math panels |
| `edit.fill` | Fills with colour, pattern or content-aware |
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
| Smart filter stage cache | `stack_cache.rs:14-70` `filter_key` | Key adds the kit fingerprint: package digest, entry id and version, canonical parameter bytes, selection epoch for a `Coverage::Selection` input, and the identity of every declared extra input |
| Recorded actions, Last Filter | `actions_record.rs:218`; `filters.rs:683-701` | Plugin effects become `filter.*`-class commands so Last Filter repeats them |
| Adjustment layer, CPU | compose adjustment path in `crates/compose/src/adjust.rs` | New `Adjustment::Plugin(PlacementId)` evaluated through the kit |
| Adjustment layer, GPU | `crates/gpu/src/plan.rs:59`, `plan/lower.rs` `adjustment_on_gpu` | Graph and shader plans lower to planner passes; a kernel or native plan returns `Unsupported` and the document composites on CPU |
| Prefix and suffix caches | `crates/compose/src/prefix.rs`; `crates/gpu/src/prefix.rs`, `suffix.rs` | Layer state hash includes the placement's cache identity |
| Reduced and proxy render | `crates/compose/src/reduced.rs:40-60`, `proxy.rs` `proxy_faithful` | A plugin layer makes the proxy unfaithful unless the plan declares scale invariance |
| RAW points | `crates/raw/src/develop.rs:284` `develop_sensor` | [Sensor or balanced camera input](../compute.md#raw-stages) with explicit process version |
| Export and save | `crates/io/src/lib.rs:1181-1273`, `file_cmds/save.rs:265,328`, `file_cmds/export.rs:67,260`, `raw_save_images.rs:229`, `batch_run.rs:831`, `video_cmds.rs:121,660` | All flatten through compose and pass the preflight of [persistence.md §6](../persistence.md#6-export-and-final-output). A placement that cannot render uses its saved rendition only when it matches the exact request, with a warning the user acknowledges; otherwise the export blocks (rendition or block, persistence.md §4, X-106) |
| Thumbnails, Navigator, Histogram workers | reduced render | Same placements; a missing stage shows the saved rendition or the input with a badge |
| Brush dabs | `crates/paint/src/lib.rs:213,347` | Stroke and dab stages (below) |

There is no path that renders a smart object or adjustment layer outside these functions: PSD export, layer
export and video export all call the compose renderer. The cache bypass that matters is `FillCache`
(`crates/doc/src/lib.rs:708`), used for Photoshop-rendered fill pixels; a generated fill uses its own placement
cache and never `FillCache`.

### Pixel and geometry formats at the boundary

- **Layouts (D93).** The kit buffer layout is `Layout::Rgba32f`, premultiplied (spine, Buffers). PhotoCraft
  composites in straight alpha in the document's own space; the adapter converts per tile with the kit colour
  service, straight to premultiplied, and document space to the entry's declared working space. RGB and Gray
  documents map to `Rgba32f` or `Gray32f`. CMYK maps to `Cmyka32f`, Lab to `Lab32f`, and spot channels to
  `Spot(n)`, for entries that declare those layouts. For an entry that declares only RGB in a CMYK, Lab or
  Multichannel document, the host refuses with the reason and offers the conversion the entry accepts; it never
  round-trips silently (X-029). Bitmap, Indexed and Duotone are presented as Gray or RGB, as the legacy loader did.
- **Depth.** U8 and U16 use their full range with nearest-even rounding on return. F32 preserves signed extended colour. A nonfinite result fails the call. Discard the private result and block final output unless §6 admits an exact rendition.
- **Coverage (D80, X-085).** For destructive edits apply selection and Lock Transparency once. For smart filters mix the original and the complete result once by stack coverage before the independent layer mask. An entry that needs the selection as data (inpaint, retouch)
  declares a `Coverage::Selection` input; the selection epoch joins the cache key and a new epoch re-plans. A
  `Coverage::Mask` input binds a layer mask or alpha channel by reference. `input::Source::PreEffect` gives a smart filter
  the smart object's pixels before its stack.
- **Regions.** The plan declares the reach per pass. The host tiles on the 256 px grid with the reach, replacing the
  bands and overlap cap of `crates/plugins/src/apply.rs`. Whole-image entries (reprojection, Flexify) declare a
  whole-footprint span up to `span.bytes` (64 MiB by default, declared up to 1 GiB and admitted against
  `memory.pool`); larger work uses the host `transform` kernel, which tiles. Output keeps the requested grid in every
  live slot (D12): resizing belongs to `command` and `resize`.
- **Coordinates.** A smart filter's handles live in the smart object's source space or the canvas, declared per
  parameter, as `PIN_SPACE` does for the built-in Blur Gallery (`rendering.rs:160-200`). The adapter supplies the
  placement transform to the plan and to `interact@1`; a non-invertible placement disables on-canvas handles.

### Selections, masks and channels

| Thing | Storage | Boundary rule |
|---|---|---|
| Selection | `Document.selection: Option<Surface>`, grey coverage in document pixels (`crates/doc/src/lib.rs:1053`) | `Coverage::Selection` input with epoch; `replace_selection` edit; host blends output by it once |
| Layer mask | `Layer.mask: Option<LayerMask>` with density and feather (`:250`) | Target of `write_mask`; `Coverage::Mask` input on the entry's own layer, or through a `layers@1` parameter with `media.read` |
| Filter mask | `SmartObject.filter_mask` (`:637`), applied after the whole stack (`rendering.rs:142-145`) | Host-owned mix. A separately admitted session can read or edit its stored plane |
| Alpha and spot channels | `Document.channels: Vec<AlphaChannel>` (`:957`) | Read through `AlphaChannel::selection_strength` (`:992`), which accounts for saved polarity; `new_channel` edit; handles bound to the document generation, never to a list index |
| Quick Mask | `Document.quick_mask` (`:1065`) | A target like a channel; writes go through the same edit path |

### Colour management

The document carries its ICC profile (`Document.icc_profile`). Display transforms and profile conversions stay in
the host. An entry declares one working space per pass: `document` (no conversion), `linear` (the document's
primaries with a linear transfer) or `scene-linear Rec.2020` (shared with LightCraft). The adapter converts with the
kit colour service on the way in and out, and the conversion is part of the cache identity. Proofing and gamut
warning views never feed plugin inputs.

At P13 expose still JPEG with integer quality 1–100 and an opaque matte, and PNG with
straight alpha. Carry a verified output profile or an explicitly approved removal.
Import pages freeze options before full decode. For an encoded preview bind the exact
sealed bytes to `FilePreview`. Changing options, source or encoder invalidates the proof.
Layered TIFF, auxiliary IDs and a raw developer output recipe need separate offers.

### Sensor and enlargement checks

At `6f2c920b2f23`, `crates/raw/src/develop.rs:303–353,401–482` selects fused work,
resolves a neutral and computes gains, with different clipping paths. At P4 bind raw
codes before normalization only where the original unsigned mosaic and calibration are
available. For a balanced camera stage expose the RGB result after the declared demosaic
and gain policy before the matrix, tone curve, encoding and orientation. Prove identical
point data in fused bands and the full path or withhold the fused path for that stage.
Never substitute the encoded developer output, missing-calibration default or ordinary
preview. No shared unbalanced camera offer follows from LightCraft.

For PC001–002 admit each model, tensor edge, overlap proof and working space under D123.
A Job declares its own graph assets and reads the source layer and native mask separately.
A saved effect stays on the requested grid. For new-size output use a private blank image
at the model result size and source profile, seal each core tile once, then add that layer
with its separately mapped mask. Map pixel centres and use linear coverage interpolation
with zero outside. Adopt once after rechecking the original. Never resize the inferred
pixels again. Keeping the complete editable stack at a different resolution is a separate
geometry operation. A missing pack, unqualified backend, stale selection or cancelled
final tile must leave the original and its undo history unchanged.

### GPU and CPU paths

| Plan path | Destructive and smart filter | Adjustment layer | Web |
|---|---|---|---|
| Graph | Host kernels, CPU or GPU per kit scheduler | Lowered into planner passes | CPU kernels until the browser GPU path is proven |
| Shader | Kit shader runner on the app device; core fragment passes, compute under `gpu-compute@1` (D39) | Planner pass | Qualified WebGPU or software device only |
| Kernel | Wasm on the compute pool | CPU composite of the document | Browser worker |
| Inference | `Op::Infer` with a qualified graph and backend (D123) | CPU composite unless the planner lowers it | Not offered |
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

`paint.brush` has two stages in one kind (D17). Both run in the compute context, as Processors, with ordered private
stroke state; neither runs in session code or on the UI thread (X-030).

1. **Stroke stage.** `Sample` values (position, pressure, tilt, time) in, samples out. Stabilisers, rulers,
   perspective guides. Ordered stroke state lives in the stage; on overflow the stroke ends or cancels. While the pen rests, the host advances timed dab steps from elapsed time under [SDK §5.6](../sdk.md#56-paintbrush). Only a session tool receives `PointerEvent::Tick`. The stroke target is named: `StrokeTarget::{Layer, Mask, Channel,
   Selection}`, so a stabiliser serves the Lasso and Quick Mask targets as well as paint.
2. **Dab stage.** Samples in, `Dab`s out (position, size, angle, flow, colour, tip id). The host renders dabs with
   its own tip and blend code (`apply_stroke`, `crates/paint/src/lib.rs:347`). A procedural tip is an
   `asset.shader` or a kernel that fills a tip mask once per tip change, not per dab. With `canvas-read@1` the stage
   reads the bounded private target before each step (Mixer, Smudge). Stamp and fence between steps.

The brush record in `BrushSettings` gains an optional placement for each stage. Tool recording stores the accepted
samples and seed, so replay never runs the stabiliser twice. Guides a user drags are a separate `tool.pointer`
entry of the same package; the brush shows them through `ui.overlay` as passive marks.

## 5. UI integration

| Slot | Site | Behaviour |
|---|---|---|
| Filter dialog | `dialogs/filter_dialog.rs:150,1772` | Generated parameters ([ui.md](../ui.md) §2) with live preview on the canvas and in the dialog's zoomable preview; OK commits one history state, Cancel and Escape none |
| Designer page | `dialog` and `workspace` slots; `smart_filter_dialog.rs` and `panels/smart_ui.rs` double-click | An entry's own `ui.page`, bound to a command's draft with `cx.open_page(page, Bind::Draft(draft.id()))` or to a placement with `Bind::Placement(id)` (D78). Page and canvas show the same pending state; OK commits once. A command opens its page as its last act and the host holds the transaction until OK or Cancel (D102) |
| Host preview | inside designer pages and panels | `ui.preview(&Preview { source, overrides, region, scale })` with `PreviewSource::{Placement, Entry, Stack}`; the pixels go to the screen, not to the plugin, and need no permission (D78, D79) |
| Properties | `panels/properties.rs:136,151` | Parameters of the selected smart filter or plugin adjustment; edits use the draft path and commit on release |
| Layers panel badges | `panels/layers.rs:18,233` | Host badges for missing, failed, stale or slow placements on the smart filter row |
| Dock panels | `panels/registry.rs:24,106`; `panel_docking.rs:28,85,314,412` | Session catalogue of built-in and contribution keys; unknown keys become inert placeholders instead of being reconciled away. A panel's staged preview lives until commit, cancel or a document change (D78) |
| Tools rail | `state/tool.rs:4,181`; `panels/toolbar.rs:452` | `Tool` gains `Plugin(ContributionKey)`; options bar from the tool's parameters; `PointerEvent::Hover` and `Hit { part }` on plugin handles (D81) |
| Canvas overlays | `canvas/tile_overlay.rs:269` | Passive marks only: guides, grids, readouts, tooltips. No hits, capture or keys (X-103) |
| On-canvas handles | `canvas/tile_overlay.rs:269`; `blur_pins` handling in `rendering.rs:160-200` | `interact@1` handles of a placement, and declared handles; editable points are never `ui.overlay` |
| Menus and palette | `menus.rs:129`, `menus/bar.rs:30`, `dialogs/palette.rs:48`, `canvas/layer_pick_ui.rs:220` | Contribution rows from the same catalogue as commands; user buttons bound to a command with arguments (D98) |
| Status bar | `panels/status_bar.rs:123` | Jobs with progress, pause, Resume and cancel; `ui.status` items |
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
| `.pcraft` manifest | Typed `DocM`; unknown fields are dropped on rewrite (`crates/format/src/manifest.rs:26,340`) | Manifest v2 adds a `plugins` member: placement records as [persistence.md §2](../persistence.md#2-the-placement-record) defines them (mergeable parameter values, opaque state replaced whole, typed placement data, blob references, source stamps, fallback) keyed by placement id. `SmartFilter`, `Adjustment::Plugin`, `Fill::Generated`, `BrushSettings` and `SmartSource::Plugin` reference placement ids |
| Placement blobs | zstd blobs in the `.pcraft` ZIP | Named, content-addressed placement blobs (D59) stored beside the tiles, counted against `data.document` (1 GiB per package per document); shown per document in the Plugins window with sizes and Clear |
| Legacy smart filter | `plugin.run` + plugin id + params, no digest (`crates/format/src/convert.rs:185,580`) | Read as a placement with reason "legacy plugin", never executed |
| Renditions | None; a missing v1 plugin returns `None` and the stage passes input through (`rendering.rs:229`) | Each smart filter, plugin adjustment and generated fill saves its last full-resolution result as a rendition: tiles plus the request it answers. In the editor a missing entry shows it with a badge. For final output it is used only when it matches the exact request, with a warning; otherwise the export blocks ([persistence.md §4](../persistence.md#4-fallbacks-by-kind), X-106) |
| PSD | `psd_blocks` and layer XMP preserved (`crates/doc/src/lib.rs:749-800`) | PSD save bakes plugin smart filters into the smart object's rendered pixels and writes the placement records into the layer's XMP packet under a Craft namespace; PhotoCraft restores them on open |
| Recovery | `Autosaver`, `RecoveryStore` (`crates/format/src/lib.rs:48-49`) | Same records; recovered work keeps missing placements |

The opaque record codec and the "keep what you do not understand" rule come from craft-libs once
([persistence.md](../persistence.md)). Old app versions refuse a v2 manifest with `TooNew`, naming the generator
(`L/crates/pcraft-format/src/migrate.rs:13`): a clear refusal, not silent loss. A v2 file written without any
placement is written as v1 so older apps still open it. Opening runs no plugin code: saved renditions and
cached results show until the next evaluation (D24).

## 7. Required changes

Sizes: S under 200 lines, M under 800, L under 2,500, XL more. Lines are handwritten Rust including tests.

### 7.1 Once in craft-libs

| # | Change | Files | Size | Unlocks | Proving test |
|---|---|---|---|---|---|
| C1 | `craft-pcraft-format` manifest v2 with a `plugins` member, blob members and a v1 to v2 migration step | `L/crates/pcraft-format/src/{lib.rs,migrate.rs,read.rs}` | S | Saved placements | v1 file migrates; v2 with unknown record fields round-trips byte-equal in the `plugins` member; a v1 reader refuses v2 with `TooNew` |
| C2 | Shared plugin record codec: bounded, opaque round trip, newer-reader refusal (app-seams "Changes to make once", item 7) | `L/crates/format` | M | Same rule in every app format | Property test: any record with unknown fields survives decode and encode |
| C3 | Dynamic panel keys and inert placeholders in docking reconciliation | `L/crates/ui-panels/src/docking/panels.rs:20,82,101`, `L/crates/behavior/src/dock/workspace.rs:90,501` | M | `ui.panel` without losing layouts | Relaunch without the provider keeps the place; restoring the provider reopens there |
| C4 | Command catalogue exposure flag and generation-aware contribution set | `L/crates/ui-contract/src/runtime/commands/mod.rs:74,88`, `L/crates/menu/src/lib.rs:105` | S | Commands in menus, palette and keys from one set | Duplicate id rejected; contribution withdrawn on disable from all three |
| C5 | Typed surface conversion checks (stride, alpha, precision, colour, reach) for every `Layout` | `L/crates/frame`, `L/crates/texture` | M | Shared by every raster adapter | Property test over every PhotoCraft mode and depth |

### 7.2 In PhotoCraft

| # | Change | Files and modules | Size | Unlocks | Proving test |
|---|---|---|---|---|---|
| P1 | Adapter crate `photocraft-plugin-adapter` at layer L5, registered in `xtask/src/layers.rs`; implements the host traits of [adapter.md](../adapter.md) and writes `offers/photocraft.desktop.json` and `offers/photocraft.web.json` | `crates/plugin-adapter` (new) | M | Everything | Kit conformance suite passes; offer snapshot test per target |
| P2 | Plugins window and install from file; asset kinds routed to existing importers (brushes, patterns, LUTs, swatches, gradients, actions, document presets, workspaces, keymaps, themes, fonts); `.craftlicence` import and entitlement display (D68) | `crates/ui-egui/src/menus`, `crates/engine-core/src/brush_defs.rs`, `preset_store.rs`, `cmd/preset_import_cmds.rs`, `cmd/pattern_cmds.rs` | M | L0 | Code-free package with one asset of each kind appears in each picker and leaves on uninstall; documents keep embedded copies |
| P3 | Destructive filter dispatch `plugin.effect.<entry>` through the kit; Filter menu rows from the catalogue | `cmd/plugin_cmds.rs` (rewritten), `filters.rs:207-229`, `menus/plugin_ui.rs` | M | `raster.effect` in the Filter menu | Ported invert matches legacy output on 24 MP RGBA, CMYK, Lab, 16-bit, locked transparency, alpha channel and Quick Mask |
| P4 | Tile and colour boundary: tiles to kit buffers with reach, `Layout` negotiation and refusal (D93), integer depth clamp, refusal of nonfinite output, selection blend once, `Coverage` and `input::Source::PreEffect` inputs (D80) | adapter `pixels.rs`; replaces `crates/plugins/src/apply.rs` | M | All L1 slots | Identity entry lossless for every mode and depth; 64 px reach blur across tile seams equals the whole-image result; an RGB-only entry in a CMYK document is refused with the reason; a new selection epoch re-plans |
| P5 | Smart filter placement, typed stage results, kit cache identity in `filter_key`, authorization before lookup | `crates/doc/src/lib.rs:693`, `cmd/smart_cmds/{rendering,stack_cache,filters}.rs` | L | Live filters | Digest change misses the cache; removed package keeps the row as missing and export uses the matching rendition with a warning or blocks; restoring the package gives identical pixels |
| P6 | Plugin adjustment layer in CPU compose and GPU planner, with cache identity in prefix and suffix caches | `crates/doc/src/adjust.rs`, `crates/compose/src/adjust.rs`, `prefix.rs`, `crates/gpu/src/plan/{lower,planner}.rs`, `prefix.rs`, `suffix.rs` | XL | Live adjustment layers | Shader entry: GPU and CPU composites agree within `compute.agreement`; kernel entry: planner returns `Unsupported`, CPU result equal; hiding the layer reruns only the suffix |
| P7 | `color.transform` and `asset.lut` in Color Lookup and as smart filter | `crates/doc/src/adjust.rs:233`, `cmd/adjust_cmds.rs` | S | Looks | A `.cube` asset and the equivalent transform give equal pixels |
| P8 | Generated fill layer and Filter › Render generators | `crates/doc/src/lib.rs:344`, `crates/compose/src/fill_layout.rs`, `gradient_fill.rs` | M | `raster.generator` | Canvas resize re-renders; missing generator shows the saved rendition with a badge |
| P9 | Brush stroke and dab stages in the compute context (D17), stroke targets, elapsed time, placement in `BrushSettings`, recorded samples and seed | `crates/paint/src/{lib.rs,brush.rs,dynamics.rs}`, `crates/engine-paint` | L | `paint.brush` | Replay accepted samples identically. Vary wakeups without changing timed dabs at rest. Block replay on a missing engine. Measure dab rate against built-in |
| P10 | Dynamic command descriptors merged into the registry, `exposure` field on every `CommandSpec`, action recording and Last Filter for plugin commands | `crates/engine-core/src/registry.rs:16-80`, `actions_record.rs:218`, `cmd/actions_cmds.rs:77,132`, `filters.rs:683-701` | L | `command` | A plugin command records and replays over a 20-file batch; Last Filter repeats a plugin effect on another target; a refused command fails the same way from UI, MCP and action |
| P11 | Common model, `image` family and read-only `vector` reads over `Document`; transactions on `Session::edit_with`; revision, epoch and target checks at commit | adapter `doc/` | L | Panels, commands, tools | Failure in the second op leaves document, selection, history and journal unchanged; stale revision or selection epoch refused |
| P12 | Panel catalogue, Properties sections, filter dialog driven by the kit parameter model, bound pages, overlays, handles, status, tools rail | `panels/registry.rs`, `panel_docking.rs`, `properties.rs`, `dialogs/filter_dialog.rs`, `smart_filter_dialog.rs`, `canvas/tile_overlay.rs`, `state/tool.rs`, `panels/toolbar.rs`, `panels/status_bar.rs` | L | All View and Tool kinds | Placeholder survives relaunch; Escape in a dialog leaves no history; tool lease cancels on document switch |
| P13 | Codec registry entries in open, place, export, Save a Copy, layer export, Image Processor and batch, each a `Publication` with receipts (D76); `chain@1` ordering | `crates/io/src/lib.rs:576-1273`, `file_cmds/{save,export,batch_run,raw_save_images}.rs`, `crates/format/src/atomic.rs` | L | `io.*` | Cancel before commit leaves the folder unchanged. Test [guarded recovery](../permissions.md#output) after a move. A `Publish::PerItem` batch reports one receipt per file. Built-in formats win unless the user picks the plugin |
| P14 | Jobs and hooks: kit Jobs with units, checkpoints and Resume on `jobs.rs` lanes; `hook.check` before save and export; `hook.event` from journaled dispatch | `crates/engine-core/src/jobs.rs:74,297`, `session/execute.rs` | M | `job`, `hook.*` | A blocking check refuses export with the same reason in GUI and CLI; a paused Job resumes from its cursor as one undo step |
| P15 | Format mapping for placements, blobs, renditions and PSD XMP records | `crates/format/src/{manifest.rs,convert.rs}`, PSD writer in `crates/io` | M | Saved work | `.pcraft` round trip with unknown record fields; PSD round trip restores the placement in PhotoCraft |
| P16 | `SmartSource::Plugin` live generated smart object | `crates/doc/src/lib.rs:686`, `cmd/smart_cmds/rendering.rs` | L | `element.object` | Reopen without the plugin shows the baked fallback; Replace Contents works on it |
| P17 | Histogram body switch with the worker hoisted out of the body | `panels/histogram_panel.rs:404,589`, `panels/region_versions.rs:36,192` | M | `ui.replace` | Replacement shows; disabling restores native body in place with the worker still running |
| P18 | Web: kit browser runtime in a worker; installed packages in their own IndexedDB store with quota and consent; web offer without native, `inference@1` or `gpu-compute@1` | `apps/photocraft-web/src/web.rs`, new store beside `indexed_presets.rs` | M | Web parity | Same digest renders the same tiles on desktop and web within the precision policy |
| P19 | Remove the legacy system: `crates/plugins` (1,546 lines), `plugin_cmds.rs` install, folder load and `sync_prefs` (`:169-249`), the process-wide registry, generated menu rows; port `examples/plugins/invert-rs` to a `.craftplugin`; port the behaviour checks of `crates/plugins/tests/it/abi.rs` to kit conformance fixtures | `crates/plugins`, `cmd/plugin_cmds.rs`, `menus/plugin_ui.rs`, `examples/plugins` | M (net −2,000) | One plugin system | A v1 document with a legacy plugin smart filter opens, shows it missing, blocks export and keeps the record on save |
| P20 | Headless reach: plugin commands in `photocraft-cli` and MCP under the same exposure; parity marks | `crates/ui-egui/src/menus/parity.rs`, `crates/automation` | S | Automation | `cargo xtask parity` marks the dispatch command headless; MCP denial matches GUI denial |

Estimate: adapter crate about 2,300 lines against `adapter.lines` (2,500); edits in app crates about 7,000 lines, of
which P6 and P12 are half; removal about 2,000 lines. PhotoCraft's scripts (command lists) and scripted patterns
stay: they are app features, not plugin systems.

### 7.3 Where the revision 2 seams land

[adapter.md §3.1](../adapter.md#31-helpers) lists the seams revision 2 adds. This table names the PhotoCraft module
that carries each one PhotoCraft needs, and its level. Seams it does not need: motion and expressions (D70, D71),
render queue and joined output (D72), the `catalog`, `cad`, `table` and `page` families (D73, D74, D89, D90),
temporal data and simulation (D82, D83), audio (D85, D86), shared widgets (D87), text ranges (D88).

| Seam | Level | PhotoCraft module or type | Work |
|---|---|---|---|
| Paged reads and list edits (D57) | L2 | adapter `doc/` over `LayerTree` and `Document.channels`; `Session::edit_with` | Revision-pinned projections of layers, masks, channels and guides; list edits lowered to one `edit_with` |
| Job units (D58) | L2 | `crates/engine-core/src/jobs.rs:74,297`; `DocState` history | Units commit into one undo group per run; keep eligible cursors in local profile recovery only. Offer Resume in the status bar after pause or interruption |
| Placement data, blobs and source stamps (D59–D61) | L1 | `crates/format/src/manifest.rs`, `L/crates/pcraft-format` blob members; `SmartFilter` and `Adjustment::Plugin` records | Blob pages stored zstd beside tiles; a stamp from the layer's content revision; duplicate layer shares the blob |
| Picked files and saved locations (D63, D64) | L2 | `crates/ui-egui/src/file_dialog`, `file_open.rs`; preferences in `prefs/` | Native pickers return broker handles; location management page; batch and Image Processor store location names |
| Scoped store (D65, D97) | L2 | app profile folder used by `crates/automation/src/live.rs` `config_dir`; one `Library` scope per open document folder | `cx.store(Scope::User)` and `Scope::Project`; no `Library` scope (no catalogue). No people-derived data is offered by any PhotoCraft projection |
| Inference (D66) | L1 Processor nodes, L2 Session | `crates/gpu` device through the compute host trait | Compute context to the kit; `asset.model` install in P2; desktop offer only |
| Licences (D68) | L0 | Plugins window of P2 | `.craftlicence` import, entitlement display |
| Plans and chains, publication (D75, D76) | L2 | `crates/io/src/lib.rs:1181-1273`, `file_cmds/{save,export,batch_run}.rs`, `crates/format/src/atomic.rs` `AtomicFs` | Every writer routes into the kit's staged sink on the destination volume; Image Processor declares `Publish::PerItem` |
| Large pixels, `RasterSource` (D77) | L2 | sparse `Surface` tiles (`crates/geom/src/lib.rs:37`) as the image pool | `new_layer`, `write_region`, `write_mask`, `new_channel`, `replace_contents` take a sealed source by reference |
| Bound pages and host preview (D78, D102) | L2 | placement editor seam: `panels/smart_ui.rs` double-click and `smart_filter_dialog.rs` open the entry's page with `Bind::Placement(id)`; `dialogs/filter_dialog.rs` hosts `Bind::Draft`; preview layer in `canvas/tile_overlay.rs` | Pair page and canvas state; render `Preview` sources through compose |
| Evaluated pixels and statistics (D79) | L2 | `crates/compose/src/render.rs` `render_tiled`; `panels/histogram_panel.rs` worker for statistics | Resolve layer, group and region with isolation, scale and trim |
| Raster inputs (D80) | L1 and L2 | `Document.selection`, `Layer.mask`, `Document.channels`; `crates/raw/src/develop.rs:284` | `Coverage::{Selection, Mask}`, `input::Source::PreEffect`, `IdMatte`, `raw@1` `mosaic16`; selection epoch from the selection journal |
| Tools (D81) | L1 brush, L2 tools | `crates/paint`, `crates/engine-paint`, `state/tool.rs`; colour state in `panels/color.rs` and `color_hud.rs` | Hover, hit parts, stroke targets, timed dabs, `AppState::{Foreground, Background, Brush}` topics |
| Host services (D91) | L2 | `crates/text` font set | `cx.fonts()` handles and outlines; `asset.font` session registration. No recognition model is offered |
| External edit (D92) | L2 | `cmd/smart_cmds/contents.rs` `edit_contents` and `export_contents` | "Edit in" on a layer or smart contents is the host action; an entry calls `cx.edit_in(file_type, EditMode)`. The host creates a new version as a separate embedded layer after explicit acceptance |
| Layouts and ink (D93) | L1 | `ColorMode` (`crates/color/src/lib.rs:28`), `AlphaChannel` spot data | Describe each mode's layout truthfully; offer conversion on refusal |
| Offers (D95, D105) | L0 and up | P1 | Desktop and web offer files generated by the typed builder |

## 8. Coverage

### 8.1 Reference plugins

Compute paths: G graph, S shader, K kernel, I `inference@1` with a `craft-nn-1` model, N native helper. API levels:
none, common, `image` family, `vector` reads, app commands (cmd). Level locates the proposed binding. Use the [workflow checks](../needs/checks/photocraft-workflows.md)
for required authority per action and unresolved gaps. An entry's grants never extend to its siblings.

The L1 entries for PC028 and PC029 describe the live stage only. A changed grid in PC028
needs a separate L2 Job with image and media reads and image edit. PC029 can instead use
an L2 command with a supplied destination and image edit to add generated pixels.

| Ref | Reference | Kinds | Compute | API | Permissions | Level |
|---|---|---|---|---|---|---|
| PC003 | Nik Collection | `raster.effect` ×7 with `interact@1` control points and `Coverage::Mask`, `ui.page` designer bound to the placement, `asset.preset`, `command` for mask import | G + S | image (`plane`, `new_channel`, `insert_smart_filter`) | `document.read`, `media.read`, `document.edit` | L2 |
| PC001 | Topaz Photo | `raster.effect` (denoise, sharpen) with `inference@1`, `job` (new grid by private image adoption), `asset.model` or `.craftmodel` | I | image | `document.read`, `media.read`, `document.edit` for an independent resize | L2 with model and resize proofs pending |
| PC002 | Gigapixel | `command`, `job`, `asset.model` | I, tiled | image (private blank, `new_layer`) | `document.read`, `media.read`, `document.edit` for an independent resize | L2 with model and resize proofs pending |
| PC007 | Luminar Neo | `raster.effect`, `ui.page` designer, `job` (sky layer and mask), `asset.model`, `asset.pattern` (skies) | I + G | image | `document.read`, `media.read`, `document.edit` | L2 |
| PC015 | Portraiture | `raster.effect` with a `coverage` output (`outputs@1`), `command` (retouched layer plus mask in one transaction) | G | image (`new_layer`, `write_mask`) | `document.read`, `media.read`, `document.edit` | L2 |
| PC012 | Exposure | `raster.effect` ×n, `ui.page` designer, `asset.preset` | G + S (grain, bokeh) | none | none | L2 |
| PC004 | FilmPack | `raster.effect`, `asset.lut` | G + LUT node | none | none | L1 |
| PC031 | Filter Forge | `raster.effect` with graph state, `ui.page` node editor in the `workspace` slot, `asset.preset` | G (graph built from the user's nodes) + S | none | none | L2 |
| PC008 | ON1 Effects | `raster.effect` with an internal stack, `ui.page` designer, mask painting `tool.pointer` targeting a native mask | G + S, I for subject masks | none | `document.read`, `media.read`, `document.edit` | L2 |
| PC010 | ON1 NoNoise | `raster.effect`, `asset.model`, split view through `Preview` in a `ui.param` | I | none | none | L2 |
| PC020 | Boris Optics | `raster.generator` (flares) with `interact@1`, `raster.effect`, flare designer `ui.page`, `command` (new Screen layer) | S | image | `document.read`, `media.read`, `document.edit` | L2 |
| PC021 | Retouch4me Heal | `job` producing a layer, `asset.model` | I | image (`new_layer`, `RasterSource`) | `document.read`, `media.read`, `document.edit` | L2 |
| PC023 | Frequency separation | `command` (two layers and a group in one transaction) | G (blur, subtract) | image | `document.read`, `media.read`, `document.edit` | L2 |
| PC059 | Beauty retouch panel | `ui.panel`, `command`s | G | image (`group`, `new_layer`, `write_mask`), host brush choice | `document.read`, `media.read`, `document.edit` | L2 |
| PC052 | Lumenzia | `ui.panel` with a staged preview, `command`s | G (luminance, range, blur) | image (channel reads, `replace_selection`, `write_mask`) | `document.read`, `media.read`, `document.edit` | L2 |
| PC053 | TK9 | `ui.panel` with a staged preview, `command`s, `asset.macro` | G | image (`plane`, `new_channel`, `write_mask`) | `document.read`, `media.read`, `document.edit` | L2 |
| PC055 | Raya Pro | `ui.panel`, `job` (blend brackets) | G | image | `document.read`, `media.read`, `document.edit` | L2 |
| PC056 | Infinite Color | `ui.panel`, `command` | none | image (`new_adjustment` subset), seeded | `document.read`, `document.edit` | L2 |
| PC035 | AKVIS Retoucher | `raster.effect` with a `Coverage::Selection` input | K (patch synthesis) | none | none | L1 |
| PC099 | OpenFill | `ui.panel`, `job`, `asset.model` for a possible offline subset | I, unqualified GPU Job | image | `document.read`, `media.read`, `document.edit` for selected input and new layer | Blocked as requested (D67). See [workflow checks](../needs/checks/model-contract.md#workflow-checks) |
| PC068 | Lazy Nezumi Pro | `paint.brush` stroke stage, `tool.pointer` for guide handles, `ui.overlay` guide display | K | none | none | L2 |
| PC070 | Kyle T. Webster brushes | `asset.brush` | none | none | none | L0 |
| PC074 | ParticleShop | `paint.brush` timed dab stage, `asset.brush`, `ui.page` (paint-only workspace output missing) | K + S tip | none | `document.read`, `media.read`, `document.edit` | L2 |
| PC086 | Actions panel | host; plugin commands are recordable | none | cmd | per command | L2 |
| PC087 | Batch and droplets | host with headless plugin effects | as entry | cmd | `files` for input and output, `document.read`, `media.read` and `document.edit` for private work | L2 |
| PC085 | Dr. Brown's scripts | `command`s, `ui.panel` | none | cmd, image | `document.read`, `media.read`, `document.edit`, `files` | L2 |
| PC062 | Web Sharp Pro | `job`, `ui.panel`, `raster.effect` (sharpen) | G + host codecs | image (`cx.pixels`) | `document.read`, `media.read`, `document.edit`, `files` for private copy and export | L2 |
| PC083 | Layer Exporter Pro | `job`, `ui.panel` | `cx.pixels` per layer with `isolate` and `trim` | image | `document.read`, `media.read`, `files` | L2 |
| PC084 | Cutterman | `job`, `ui.panel` | `cx.pixels` at scales | image | `document.read`, `media.read`, `files` | L2 |
| PC077 | Exr-IO | `io.importer`, `io.exporter` | K (channel packing) + host EXR codec service | image (layers and channels from `RasterSource`) | Import stream, `document.read` and `media.read` for layer export | L2 |
| PC081 | NVIDIA Texture Tools Exporter | `io.exporter` | K (BCn), G (mips) | bound export input | Host destination only | L2 |
| PC006 | DxO PureRAW | `io.codec` for decode only, `raster.effect` with `raw@1` | I only after sensor packing and graph qualification | none | Codec stream only | L2 |
| PC005 | DxO ViewPoint | `raster.effect` (host `transform` kernel), `interact@1` handles, `ui.page`, `command` for private crop | G (warp) | image | `document.read`, `media.read`, `document.edit` for crop | L2 |
| PC028 | Flexify | `raster.effect` (whole footprint) | S | none | none for same grid | L1 |
| PC050 | Lenscare-style depth blur | `raster.effect` with a `layers@1` parameter for the depth map | G | none | `media.read` | L1 |
| PC029 | LunarCell (plate generator) | `raster.generator`, `asset.preset` | S | none | none for fill | L1 |
| PC063 | MagicPicker | `ui.panel` on `AppState::Foreground` | none | cmd (foreground colour state) | none for colour state | L2 |
| PC089 | Variables and data sets | host feature; `command` for templating | none | image, cmd | `document.read`, `media.read`, `document.edit`, `files` | L2 |
| PC091 | Vanishing Point (mockup planes) | `element.object` (plane data), `tool.pointer` | K (plane-mapped dabs) | image | `document.read`, `media.read`, `document.edit` for sampled clone, pending source support | L3 |
| PC100 | RadLink live texture | `hook.event` invalidation, user-started mirror Job | host flatten | image | `document.read`, `media.read`, saved `files` mirror, `background` | L2 |

Mock-up batchers use `replace_contents` on the template's smart objects with a `RasterSource` decoded from each
picked file, then export each result as one publication. PC091's planes are the host's perspective feature.

### 8.2 The checked rows

Use the final arrow, including the [pass 20 correction](../needs/checks/photo-contract.md#product-decisions).
These grades cover the studied task under the stated offer. The [100 inventory checks](../needs/checks/photocraft-workflows.md)
include other tasks. A buildable design still requires verification in the app.

The counts below cover the 28 products torn down in [needs/photo.md](../needs/photo.md) §3 and retested in
[needs/checks/photo.md](../needs/checks/photo.md) §4. The earlier "90 of 100 buildable" table counted the inventory
by level without a check and treated inference as available; it is withdrawn (X-060). The check recounted the
inventory at 40 Buildable, 36 with a loss and 24 Blocked before revision 2; those rows were not retested one by one
and are not recounted here.

| | Buildable | With a stated loss | Blocked |
|---|---:|---:|---:|
| After the check | 1 | 21 | 6 |
| After revision 2 | 14 | 12 | 2 |
| Through D143 | 5 | 21 | 2 |
| Pass 20 | 4 | 22 | 2 |

| § | Product | Check → revision 2 → D143 → pass 20 where changed | Route on paper | Loss that remains |
|---|---|---|---|---|
| 3.1 | Nik Collection 8 | L → B → B | D140 command binds a saved alpha to the effect, D78 placement designer and ordered points. Use a separate scoped command for a masked new layer | — |
| 3.2 | Topaz Photo | X → L → L | D66 inference, D77 `RasterSource`, D68 licence | Fit of the vendor's models to `craft-nn-1` is unproven; upscale is a command, not a live filter (D12) |
| 3.3 | Luminar Neo | X → L → L | D66, D78, D59 | Sky and relight models unproven against `craft-nn-1`; AI quality is the vendor's to show |
| 3.4 | Imagenomic Portraiture | L → B → B → L | D140 recompute colour and skin coverage from the same source, then `new_layer` and `write_mask` on its result | The host picker has no declared source binding to the page preview. A pick from the committed layer can differ |
| 3.5 | Retouch4me Heal and Dodge & Burn | X → L → L | D66, D77, D68 | Model fit and CPU latency unproven |
| 3.6 | TK9 | L → B → L | D140 selection, channel and masked adjustment in one draft | L35–36 have no editable split tonal gate |
| 3.7 | Lumenzia | L → B → L | D119 mount preview and D140 stored planes | A panel cannot read its staged composite to stamp the next result |
| 3.8 | Exposure X7 | L → L → L | D78 designer | D59 requires native painted masks. No per-stage native target inside one placement |
| 3.9 | ON1 Effects 2026 | L → L → L | D78, D66 | Subject and background masks depend on model fit; per-filter painted masks as in Exposure |
| 3.10 | Infinite Color | L → B → L | `new_adjustment` gives editable curves and lookup | No balance, selective or mixer payload or general adjustment revision (J10–13) |
| 3.11 | Beauty Retouch | L → L → L | D66 | The host median stops at its `kernel.*` radius, so a wide median is an author kernel; the AI-assisted skin step depends on a model |
| 3.12 | Fontself Maker | L → B → B | `segments`, isolated pixels, panel glyph layout and a guest font writer through a staged sink | — |
| 3.13 | Lazy Nezumi Pro | L → L → L | D81 `StrokeTarget::Selection`, D17 | Guides are edited with a second tool, not while painting |
| 3.14 | ParticleShop | L → B → L | D140 timed dabs and pickup | The workspace cannot collect multiple strokes and commit only their paint on Done |
| 3.15 | Coolorus and MagicPicker | L → L → L | D81 `AppState::Foreground` | A picker that opens at the pointer and takes picks there has no contract; it is a docked panel |
| 3.16 | GuideGuide | B → B → B | Create and delete `guide` rows by axis and document position with one `doc.edit`. Keep grid templates as presets | — |
| 3.17 | Mock-up batchers | X → B → L | D141 detached template and native child replacement | Existing outer placement survives. No editable perspective construction or nested child chain |
| 3.18 | Layer and web-asset exporters | L → B → L | D140 isolated subtree, mapped trim and D143 folder staging | A clipped export requiring an outside base cannot retain that dependency in isolation |
| 3.19 | AVIF, JPEG XL and WebP codecs | L → L → L | D98 still metadata and auxiliary items, D93 | Gain maps pass through as auxiliary items without editing; animation imports as frame layers only |
| 3.20 | Exr-IO | L → L → L | D77, D98 new document, D80 `IdMatte` | A numeric F32 channel loses adjacent large ids. Exact unsigned ID storage and round-trip are missing |
| 3.21 | Higgsfield | X → X → X | Excluded | Network refused in the core (D67) |
| 3.22 | Local diffusion server bridges | X → X → X | Excluded | Local services refused in the core (D67) |
| 3.23 | Background removal | L → L → L | D66 | The cloud service has ended; a local cut-out depends on model fit |
| 3.24 | Action bundles | L → B → L | Typed steps and parameter replay | No transient settings edit or named subaction branch with a return point |
| 3.25 | Filter Forge | L → L → L | D78 workspace page | No in-app online library (no network); typed PBR map outputs beyond `outputs@1` are not offered |
| 3.26 | Dehancer Photo | L → B → B | D78 placement page and live preview, LUT, blur and absolute-coordinate grain on an admitted GPU | — |
| 3.27 | Photomatix, Helicon Focus, Raya Pro | L → B → L | D141 blank float destination and D140 layer assembly | A rendered composite does not preserve an editable depth plane with units and validity |
| 3.28 | DxO ViewPoint | L → B → L | D78 warp handles and D141 derivative crop | No lens metadata binding or single re-editable correction and crop placement |

Every verdict is on paper. No model has been run against `craft-nn-1`, and no row has been built.

### 8.3 Recommended inventory additions

From [needs/GAPS.md §6](../needs/GAPS.md#6-inventory-additions). The inventories in `docs/redesign/` are not edited
here.

| Row | Product | Why |
|---|---|---|
| PC101 | Fontself Maker | Test `vector` reads, glyph preview and font export. Installation stays separate |
| PC102 | GuideGuide | Guide grids over the common model |
| PC103 | Higgsfield | Cloud generation panel; stays Blocked until the network phase |
| PC105 | Batch smart-object mock-ups | Tests Replace Contents and publication |
| PC106 | A commercial action bundle | Tests typed macro stops and conditions |
| PC107 | Focus stacking | Tests Job units and `RasterSource` output |
| PC108 | Dehancer Photo | Tests the bound designer page |
| PC109 | A stock asset panel | A local saved-location panel; the online part waits for the network phase |

Flags on existing rows: PC104 (remove.bg) is history, the service has ended; PC082 is TinyPNG, not remove.bg; PC023
is a manual frequency separation, not inference; Nik Collection is now version 9.

## 9. First work packages

Follow the [two paired proofs](../roadmap.md#first-dependency-graph). Reuse EffectCraft's
`raster.effect` driver, `ParamBridge`, the kit's `Guarded` sinks, publication journal and
conformance suite. Before L0 complete the record and prior-reader tests in package 1.
Bring forward the native writer guards from P13 before any final filter output.
Use separate binaries for invert comparisons. Defer P19 removal until the replacement
matrix includes smart-filter sinks, legacy v1 missing records, resave and blocked export.

| # | Package | Closing proof |
|---|---|---|
| 1 | P1, C1, C2, P15, then P2 for local install and assets. Adapter crate, target offers and manifest v2 with records and blobs | Offer snapshot tests for desktop and web; a `.pcraft` with unknown records round-trips byte-equal; a v1 reader refuses v2 |
| 2 | P3, P4 and the P19 invert port. Destructive filter dispatch and pixel boundary | Ported invert equals legacy on every mode and depth, across tile seams, on Lock Transparency, alpha channel and Quick Mask; a CMYK refusal states the reason |
| 3 | P5 with the frozen E8 coverage file. Separately repeat with the Lumen port | Compare each supported effect plane with its own EC reference within `compute.agreement`. Removal keeps the record. Export uses a matching rendition with a warning or blocks |
| 4 | P11, P12, P10: `image` family, panels, bound pages, commands | A luminosity-mask panel (PC052 shape) writes a channel and a mask from `RasterSource` in one undo step, with a staged panel preview, and replays from an action |
| 5 | P9 brush stages | Replay a stabiliser and timed dab emitter with different wakeups at rest. Compare pickup before each stamp. Record dab rate against the built-in brush |
| 6 | P13, P14: publication, Jobs, hooks | Image Processor keeps complete items with one receipt per file. Interrupt recovery during a grouped export. Preserve a third version and block retry. Resume a paused Job as one undo step |
| 7 | P6, P8, P16: adjustment layers, generated fills, plugin smart objects | GPU and CPU composites agree; reopen without the plugin shows renditions |
| 8 | Inference on desktop: P2 model install, `inference@1` on a filter and a command | Run [Soften](../sdk-examples.md#local-model-variant) across seams, then resize a derivative with a separately admitted graph. Compare independently admitted devices. Cancel before adoption and check unchanged history |
| 9 | P4 and P13 camera input and codec | Compare sensor phase through odd crops and verify the balanced stage never reapplies gain. Drain the last frame and last packet independently |
| 10 | P11 and P13 private copies | Detach one of two shared instances. Compete with a child save and reject the stale parent. Flatten and convert a copy for export while preserving both original layers |

## 10. Risks and open questions

1. **One kernel adjustment layer drops the whole document to CPU compositing.** Measure frame time on a 50-layer
   24 MP document with one kernel plugin adjustment, GPU on. If it exceeds twice the GPU time, add a per-layer GPU
   checkpoint (CPU result uploaded as a slot) in the planner.
2. **Brush dab rate through Wasm.** Measure dabs per second for a 30 px soft brush with a kernel dab stage against the
   built-in engine. Under 50% of built-in, restrict the dab stage to graph and shader plans.
3. **Stage cache pressure.** Plugin stages are larger than built-in ones (whole-footprint entries). Measure hit rate
   and peak memory at the 768 MiB budget with five plugin smart filters on a 50 MP smart object.
4. **PSD interop.** Recommend a warning before exporting baked smart filters. Offer to
   retain the editable native document. Verify a PhotoCraft round trip and a foreign
   rewrite separately. Never promise a foreign writer preserves our placement metadata.
5. **Classification of 708 commands.** Measure the hours to classify with the `exposure` field and the parameter
   rules; if over two days, ship L2 with the top 100 commands exposed and the rest refused.
6. **Web memory.** The stage cache drops to 256 MiB in the browser and `memory.pool.web` is 1 GiB. Run the Glow
   proof on a 24 MP image in the web build and record peak memory and whether any tile request is refused.
7. **Smart object handle spaces.** Built-in Blur Gallery pins keep fractions of the object box and do not follow a
   rotation (`rendering.rs:150-160`). Plugin handles follow the full placement transform; test a rotated, skewed
   smart object.
8. **Vendor models.** Whether Topaz, Luminar or Retouch4me models fit `craft-nn-1` is unknown (needs/GAPS.md §7,
   item 3). Their rows stay "with a loss" until a vendor model passes the profile's fixtures.
9. **An interactive colour picker at the pointer.** No shared contract places a plugin page at the pointer and
   routes picks to it. Coolorus and MagicPicker ship as docked panels until [ui.md](../ui.md) defines one.
