# VectorCraft

12 December 2026 · Design, not yet built · App chapter of `docs/system/`, under [the spine](../00-spine.md)

VectorCraft is the Craft vector illustration app; its reference ecosystem is Illustrator's. Its plugins are mostly
live effects on path geometry, precision tools, production checks and file formats. It already has the largest
plugin system of any Craft app: a WebAssembly and JavaScript plugin runtime with six plugin kinds, panels, observers
and generated art. This chapter replaces that system with the kit and keeps every capability it had. Nothing here is
built. Shared contracts are in [adapter.md](../adapter.md), [document-api.md](../document-api.md) (§7.4 Vector),
[ui.md](../ui.md), [persistence.md](../persistence.md), [compute.md](../compute.md), [engine.md](../engine.md),
[kinds.md](../kinds.md) and [permissions.md](../permissions.md).

Paths are relative to the VectorCraft repo at upstream `98524ed58d7e` (mirror `plugins-vectorcraft`, branch
`plugin-system`). `L/` is craft-libs at `6eb5aad6c738`. Line numbers were read from source on 12 December 2026 or come
from [app-seams.md](../research/app-seams.md) at the same commit. No build, run or benchmark was done.

## 1. Snapshot

| Fact | Value | Source |
|---|---|---|
| Crates | `affinity apischema brush cad color cut doc effects engine eps format js mcp metafile pdf plugins quicklook render scriptcheck svg testkit text three-d tools trace ui-egui` | `crates/` |
| Apps | `vectorcraft`, `vectorcraft-cli`, `vectorcraft-plugin-worker` (37 lines), `vectorcraft-thumbnail-handler`, `vectorcraft-web` | `apps/` |
| craft-libs pin | One rev, `6eb5aad6c738`, for Craft UI and `craft-geom` | `Cargo.toml:60,67` |
| egui, wgpu | egui 0.37.0 fork `c81dc5608eb5`; wgpu 30.0.1, used for presentation only | `Cargo.toml:234`, `Cargo.lock:9494` |
| Web build | Same code to WebAssembly; plugin jobs on page workers | `apps/vectorcraft-web/src/web.rs:87,104`, `plugin_workers.rs` |
| Commands | 1,120 distinct literal ids; `CommandSpec { id, label, menu, shortcut, params, enabled, run, journal, schema }` | `crates/engine/src/cmd.rs:143` |
| Document | `Document { version, units: Unit, color_mode, unknown, extra (flatten), … }`; tree of `Node` with `NodeKind` | `crates/doc/src/lib.rs:186,194,208,281,332`; `node.rs:63`; `node/kind.rs:32` |
| Node kinds | Layer, Group, Path, Compound, Text, Image, SymbolInstance, Blend, Envelope, Mesh, Repeat, PlacedDocument, Intertwine, RulerGuide | `crates/doc/src/node/kind.rs:34-128` |
| Geometry | `PathData { subpaths }` of cubic anchors (`p`, `h_in`, `h_out`, `kind`), f64, absolute document points, y down; no per-node transform | `L/crates/geom/src/path.rs:22,34,686`; `crates/doc/src/node.rs:63` |
| Units | Points canonical; display units Points, Picas, Inches, mm, cm, px, FeetInches, m, yd, ft, Q | `crates/doc/src/units.rs:7` |
| Colour | Document mode RGB or CMYK; spot inks; ICC profiles | `crates/doc/src/units.rs:495`; `inks.rs`; `profiles.rs:13` |
| Appearance | `Appearance` of fill and stroke rows, each with effects; object effects; `Effect { id, params, visible }` | `crates/doc/src/appearance.rs:20,94,261`; `appearance/layers.rs:7` |
| Live effects | Geometry effects (`apply_geometry`), raster effects painted by the renderer on RGBA8 at the document's raster-effect resolution, colour adjustments; seeded and deterministic | `crates/effects/src/lib.rs:1-33`; `geometry.rs:135,543`; `raster.rs:22,271`; `crates/doc/src/lib.rs:260` |
| Renderer | `vello_cpu` on the CPU with selectable thread counts; premultiplied RGBA8 out; frame-stamped caches; stacked-layer cache keys | `crates/render/src/lib.rs:1-4`; `renderer.rs:149,161,377,423,560`; `stacked.rs:52,184`; `threads.rs:5,31` |
| Undo | `Session::edit(label, f)` restores document and selection on error; interactions defer the push; `HistoryEntry` holds the selection | `crates/engine/src/session/edit.rs:28,176,232`; `history.rs:11,206` |
| Native format | Document version 3; container written in a version range and refusing newer files | `crates/doc/src/limits.rs:20`; `crates/format/src/lib.rs:140,144,184` |
| Legacy plugins | `crates/plugins` 17,462 lines: Wasm ABI 1 on `wasmi` and `runtime: "js"` filters; kinds Filter, Effect, Exporter, Importer, Generator, Panel; observers, overlays, storage, safe mode | `crates/plugins/src/manifest.rs:230-250,749`; `runtime.rs:18`; `js.rs:39` |
| Legacy plugin glue | `cmd/plugin.rs` 2,665, `cmd/plugin_call.rs` 1,170, `cmd/plugin_generated.rs` 275, `plugin_events.rs` 1,077; UI `plugin_panel.rs`, `plugin_overlays.rs`, `plugin_runs.rs` | `crates/engine/src`, `crates/ui-egui/src` |
| Scripting | `script.run` for `.js`, `.mjs`, `.jsx` on `crates/js` (63,918 lines); `script.check` for reference-app scripts; startup scripts; script palettes | `crates/engine/src/cmd/scripts.rs:18,21`; `crates/engine/src/script/mod.rs:91`; `crates/ui-egui/src/script_palettes.rs` |

Two facts shape this chapter. Geometry is absolute f64 cubic anchors in document points with no node transform, so
the vector boundary is cheap and exact. And every pixel VectorCraft draws comes from a CPU renderer that works in
premultiplied RGBA8, so raster plugin stages need a conversion at the boundary and never get a GPU device by default.

## 2. Kinds hosted and slots

| Kind | Slot, in user terms | Mirrors | Level | Grade and reason |
|---|---|---|---|---|
| `vector.effect` | Effect menu › Plugin, as an object effect or on one fill or stroke row of the Appearance panel | `Appearance::effects_at` `appearance.rs:261`; `effects/src/geometry.rs:543` | L1 | L: row scope, reshape for text and symbols, stack keys |
| `vector.generator` | Object › Generate: editable generated art that keeps its parameters | `GeneratedArt` `generated.rs:56`; `cmd/plugin_generated.rs` | L1 | M: fallback model already exists |
| `raster.effect` | Effect menu › Plugin (painted): object or row effect rasterised at the document raster-effect resolution | `RasterFx` `effects/src/raster.rs:22`; `render/src/fx/raster.rs:56` | L1 | L: RGBA8 to float, reach outset, PDF and SVG export |
| `color.transform` | Edit › Edit Colors › Plugin, and a colour-adjustment effect on paint values | `effects/src/adjust.rs:123` | L1 | M: works on colour values, CMYK and spot |
| `geometry.snap` | Snap candidates for every drawing and moving tool | `PointSnap` `tools/src/guides/snap.rs:100,112` | L2 | M: per-move latency |
| `tool.pointer` | Toolbar tool with pen pose, overlays and numeric entry | `Tool` `tools/src/lib.rs:138`; `PointerEvent` `input.rs:38`; `PenPose` `:98`; `ToolContext` `context.rs:200`; `ui-egui/src/canvas/tool_adapter.rs:58,84` | L2 | L: rotated views, pressure, cancel |
| `command` | Menus, context menus, command palette | `menus/model.rs:410`; `context.rs:9`; `palette.rs:986` | L2 | M |
| `job` | Long batches (variable data, cut layouts) with progress and cancel | `cmd/fileio/action_batch.rs:202` | L2 | M |
| `hook.event` | Selection, layer, open, save, document changed | `plugin_events.rs:41,48` | L2 | M: replaces the observer queue |
| `hook.check` | Before save, export and print | `cmd/preflight.rs` | L2 | S |
| `hook.timer` | Timers with `background` | none | L2 | S |
| `doc.checker` | Window › Preflight: findings that select objects and offer fixes | `cmd/preflight.rs` | L2 | M |
| `text.checker` | Spelling and wording checks on text objects | `cmd/spelling.rs` | L2 | S |
| `io.importer` | File › Open and Place for new formats | `cmd/fileio/importer.rs:60,75,124` | L2 | M: 64 KiB sniffing, Place vs Open |
| `io.exporter` | File › Export, Export for Screens, cutter and plotter outputs | `cmd/fileio/export.rs:94,367,398`; `encode.rs:1053`; `screens.rs:761` | L2 | L: three preparation paths, multi-file |
| `io.codec` | Image codecs for placed images | `crates/format` | L2 | S |
| `io.preview` | Thumbnails for formats in Place and in the OS thumbnail handler | `apps/vectorcraft-thumbnail-handler` | L2 | S |
| `data.connector` | Variables panel data sets from a picked local file | `DataSet` `doc/src/variables.rs:90` | L2 | M |
| `ui.panel` | Dock panel | `panel_docking.rs:130,493,1316,1334,1476`; `dock.rs:85` | L2 | M: replaces `plugin_panel.rs` |
| `ui.inspector` | Properties and Appearance panel sections for the selection | `panels/properties.rs:55`; `panels/appearance.rs:106,458` | L2 | M: mixed selections keep `RowKey` |
| `ui.param` | Custom editor for an effect or generator's parameters | effect dialogs | L2 | M |
| `ui.overlay` | Canvas overlay for the selection or the active tool | `canvas/plugin_overlays.rs` | L2 | M |
| `ui.page` | Preferences page, export options page | `prefs_dialog.rs:274`; `asset_export.rs:517` | L2 | S |
| `ui.status` | Status bar item | `status_bar.rs:21` | L2 | S |
| `element.object` | A plugin-owned object type (barcode, technical callout) with stored art as fallback | `generated.rs:56`; `node/extras.rs:114` | L3 | L |
| `element.field` | Plugin attributes on any object, searchable, exported to SVG data attributes | `ObjectAttributes` `node/attributes.rs:8` | L3 | M |
| `element.chart` | A chart object bound to a table, alongside the native graph tool | `GraphSpec` `doc/src/graph.rs:438` | L3 | L |
| `asset.palette`, `asset.gradient`, `asset.pattern` | Swatch, gradient and pattern libraries | `cmd/swatchlib.rs`, `gradpresets.rs`, `patternlib.rs` | L0 | S |
| `asset.brush` | Brush libraries for the five native brush kinds | `BrushKind` `brush/src/lib.rs:50`; `cmd/brushlib.rs` | L0 | S |
| `asset.template` | Symbol libraries, graphic style libraries, document templates | `cmd/symbollib.rs`, `stylelib.rs`, `newdoc.rs` | L0 | S |
| `asset.preset` | Effect, print and export presets | `cmd/printpresets.rs` | L0 | S |
| `asset.macro` | Action sets | `cmd/actionset.rs` | L0 | S |
| `asset.dictionary` | Spelling dictionaries, hyphenation | `cmd/spelling.rs` | L0 | S |
| `asset.keymap`, `asset.theme`, `asset.workspace`, `asset.locale` | Shortcuts, theme, workspace, language | `cmd/shortcutset.rs`, `colortheme.rs` | L0 | S |
| `asset.shader` | Becomes a painted `raster.effect` | as above | L1 | S once L1 exists |

**Not hosted.** `paint.brush`: VectorCraft brushes are vector strokes, not dabs; a plugin vector brush is a
`vector.effect` on a stroke row plus an `asset.brush`, and freehand capture is a `tool.pointer`. `raster.generator`,
`raster.transition`, `raster.blend`: placed images are not generated, there is no timeline, and blend modes are the
renderer's. `mesh.effect`, `material.node`: 3D extrude and revolve are native appearance effects
(`crates/three-d`); packaging mock-ups are a `ui.panel` preview or a `transfer` to a 3D Craft app. `motion.modifier`,
`expr.function`, `table.function`, `audio.*`, `note.effect`: no such content. `text.completion`, `cite.source`,
`asset.source`: no network. `ui.lane`, `element.widget`: no timelines or interactive documents. `asset.lut`,
`asset.model`, `asset.snippet`: no matching feature.

## 3. Document API

### Families offered

| Family | Coverage | Reason |
|---|---|---|
| `vector` | Full, as [document-api.md §7.4](../document-api.md) | Paths, compounds, groups and appearance are the document |
| `text` | Point, area and path text as stories with runs | Captions, callouts, translation round trips |
| `page` | Artboards as pages with physical boxes, bleed and order; no flowing frames | Multi-artboard export and layout |
| `cad` | Read only: dimensions as entities with measured values | Associative dimensions are native objects (`doc/src/dimension.rs:730`) |

Not offered: `image` (placed images are opaque nodes with read access to pixels through `media.read`), `table`
(variable data sets are offered through `data.connector`, not as a table document), `motion`, `timeline`, `audio`,
`graph`, `scene`.

### Common model outline

Ids wrap `NodeId` (u64, `doc/src/node/ids.rs:6`) with the document instance and generation. A path handle carries a
**topology revision** that changes when anchors are added, removed or reordered, so a segment reference from an old
read is refused instead of landing on the wrong segment.

| Node type | Key properties |
|---|---|
| `document` | units, colour mode, raster-effect resolution, profiles, artboards |
| `artboard` | name, rectangle, bleed, order |
| `layer` | name, visible, locked, printable, colour |
| `group`, `clip-group` | children, clip, isolate, knockout, opacity, blend |
| `path` | geometry (contours of cubic segments), fill rule, closed, live shape, guide |
| `compound` | children, fill rule |
| `text` | story, frame kind (point, area, path), styles |
| `image` | size, effective resolution, colour space, link or embed |
| `symbol-instance` | symbol, overrides, transform |
| `blend`, `envelope`, `mesh`, `repeat`, `placed-document`, `intertwine` | read as their source children plus generated output; edited through app commands |
| `appearance` | fill and stroke rows, paint, stroke width and profile, effects with ids, parameters and visibility |
| `dimension`, `graph` | read only in the common model |

### Typed edit operations plugins most need

| Operation | Maps to | Notes |
|---|---|---|
| `vector.path(parent, init)` | new `Path` node | Inherits the current default appearance when asked |
| `vector.replace(path, geometry)` | `Path.path` swap | Refused across a topology revision change unless `force` |
| `set_anchor(segment, anchor)`, `split(segment, t)` | path edit | Exact cubic split |
| `vector.combine(paths, op, tolerance)` | `craft-pathops` | Sibling result, inputs kept |
| `vector.stroke(path, stroke)` | stroke row | Width profile knots by arc length |
| `set_paint(node, row, paint)` | appearance row | RGB, CMYK, spot, gradient, pattern |
| `add_effect(node, row, placement)` | `Appearance` effects | Plugin or built-in by id |
| `set_effect_params(node, row, index, params)` | effect params | Typed against the entry's schema |
| `group`, `ungroup`, `clip`, `reorder` | structural ops | z-order preserved within one transaction |
| `replace_text(range, text)` | text story | Keeps run styles |
| `set_attributes(node, key, value)` | `ObjectAttributes` | Namespaced by entry |
| `set_selection(nodes)` | selection | State, not undoable |

A transaction stages edits on a copy-on-write document (`Shared<…>` nodes) and commits through `Session::edit` as
one undo entry with the plugin's label; on error the document and selection are restored (`session/edit.rs:28`). The
history entry gains the document revision so stale plans are refused.

### App commands

1,120 ids; the adapter enumerates the live registry. Each `CommandSpec` gains an `exposure` field; commands without a
`schema` are `refused` until they have one, since `Session::execute` checks parameters only against a schema
(`cmd.rs:143-160`).

| Class | Rule | Examples |
|---|---|---|
| `edit` | Journaled, schema present, acts on the document | `path.offsetPath`, `object.expand`, `object.pathfinder.unite` |
| `read` | Queries | `document.info`, `object.expand.info`, `plugin.generatedInfo` until removed |
| `state` | Selection, view, tool | `select.all`, `select.same.fillColor`, `view.zoomIn` |
| `refused` | Paths and file system, preferences, plugin and script management, `script.run`, printing to devices, quitting | `document.save`, `document.open`, `script.run`, `dataset.import` |

The 20 most valuable for plugins, by the reference rows they unlock: `path.offsetPath`, `path.outlineStroke`,
`object.path.simplify`, `path.join`, `object.path.addAnchorPoints`, `object.pathfinder.unite`,
`object.pathfinder.divide`, `object.expand`, `effect.expandAppearance`, `object.flattenTransparency`, `object.group`,
`object.clippingMask.make`, `object.transform`, `symbol.place`, `symbol.replace`, `swatch.new`, `recolor.apply`,
`type.createOutlines`, `artboard.new`, `dataset.select`.

## 4. Compute integration

### Where Processor kinds attach

| Kind | Attach point | Input | Output |
|---|---|---|---|
| `vector.effect` | `apply_one` (`effects/src/geometry.rs:543`) in stack order, for an object or one row; `reshape.rs` for text, images, symbols and live objects through their outlines | `path segments` for the row's path, bounds, the row's paint, a seed, the tolerance | `PassThrough`, replaced geometry, or painted pieces (paths with paint drawn from the input paint and declared resources) |
| `vector.generator` | `GeneratedArt::place` (`generated.rs:113`) | parameters, artboard, declared reads | children of the generated group |
| `raster.effect` | renderer painted-effect chain (`render/src/fx/raster.rs`) after the object is drawn into its own surface | object surface at the raster-effect resolution plus outset | same-size surface |
| `color.transform` | `adjust.rs:123` over paint values; recolour command over swatches | list of colour values in their own space | list of colour values |

### Geometry boundary

- **Layout.** `path segments`: per contour a closed flag and a list of cubic anchors `{p, h_in, h_out, kind}` as f64
  in document points, y down, absolute coordinates. Lines are anchors with coincident handles; arcs arrive as cubics.
  Fill rule and contour order come with the path. A view transform is never applied; the effect sees document space.
- **Precision.** f64 throughout; the host refuses NaN, infinities and coordinates beyond the document limits
  (`doc/src/limits.rs`). Each entry declares a tolerance in points; the host passes the document's working tolerance.
- **Units.** Parameters with a length type are stored in points and shown in the document's display unit
  (`units.rs:7`). An entry never sees display units.
- **Budgets.** The host caps output contours, anchors and painted pieces per call and per document. An effect over
  budget is drawn as pass-through with a badge, never truncated silently.
- **Determinism.** Every call gets the seed stored on the effect row; output depends only on inputs and seed, as for
  the built-in random effects (`effects/src/lib.rs:31-33`).

### Pixel boundary for painted effects

The renderer works in premultiplied RGBA8 in the document's colour mode working space; the built-in painted effects
take `&mut [u8]` (`effects/src/raster.rs:271`). The adapter converts the object's surface to `rgba32f premultiplied
linear` before the call and back after, with the conversion part of the cache identity. Resolution is the document's
raster-effect setting (`Document::raster_effects_ppi`, `lib.rs:260`); length parameters are in points and converted at
that resolution, so a preview at 400 % and an export at 300 ppi agree. CMYK documents convert through the document
profile; spot channels are not passed to raster effects in this design.

### GPU and CPU

VectorCraft renders on the CPU. Graph and kernel compute paths run on the kit's CPU executors on the render
threads (`render/src/threads.rs`). Shader-path entries run on the kit compute host with a wgpu device borrowed from
eframe when one exists; with none (web worker, headless CLI) they use the entry's declared graph path, and an entry
with only a shader path is shown as unavailable in VectorCraft. Readback is one per painted object per frame.

### Caches and keys

| Cache | Today | Change |
|---|---|---|
| Geometry effect results | Evaluated per draw; reshape caches outlines | Kit cache by content: input geometry digest, parameters, seed, package digest, tolerance |
| Renderer node caches | Frame stamps evict unused entries (`renderer.rs:377,423`) | Plugin effect output is one more entry; a package change bumps a provider generation that clears them |
| Stacked layers | `stack_keys` and clipping fingerprints (`stacked.rs:52,184,295`) | Keys include each plugin effect's identity |
| Generated art | Stored children plus `art_hash` (`generated.rs:185`) | Unchanged; regeneration is explicit |

### Export and every other output path

Every path that evaluates appearance calls the same effect functions: screen render (`renderer.rs:149,161`), region
and thumbnail renders (`:560,602`), SVG and PDF writers (`cmd/fileio/svg.rs:207`, `crates/pdf`), DXF
(`crates/cad`), cut and plot outputs (`crates/cut`), Export for Screens (`screens.rs:761`), print, and the OS
thumbnail handler. A missing plugin effect leaves geometry as it is today (`effects/src/lib.rs:24-26`); export with a
missing effect asks the user, as in [persistence.md](../persistence.md).

## 5. UI integration

| Slot | Site | Behaviour |
|---|---|---|
| Effect menu and Appearance rows | `menus/model.rs:410`; `panels/appearance.rs:106,458` | Plugin effects listed by category; rows show name, visibility, missing badge |
| Effect parameters | effect dialogs; `ui.param` | Generated form with live preview through the interaction path (`session/edit.rs:232,738`), so cancel restores paint |
| Panels | `panel_docking.rs:130,1316`; `dock.rs:85` | Kit panels replace `plugin_panel.rs`; unknown panels keep their place as placeholders |
| Tools | `toolbar.rs:41,177`; `canvas/tool_adapter.rs:58,84` | Pointer lease per canvas, pen pose, host-owned capture and coalescing, numeric entry, keyboard equivalents |
| Overlays | `canvas/plugin_overlays.rs` | Declared handles and guides in document space; host draws them |
| Snap | `tools/src/guides/snap.rs:100` | Provider candidates merged with native ones, nearest wins |
| Preflight | `cmd/preflight.rs` | Findings with node references and proposed fixes |
| Pages, status | `prefs_dialog.rs:274`; `status_bar.rs:21` | `ui.page`, `ui.status` |
| Script palettes | `ui-egui/src/script_palettes.rs` | Stay for user scripts; plugin panels never use them |

The canvas and the Layers panel are not replaceable. Web uses the same UI with plugin calls on the kit's worker
lanes, replacing `plugin_workers.rs` and `plugin_runs.rs`.

## 6. Persistence

| Place | Today | Change |
|---|---|---|
| Effect rows | `Effect { id: "plugin.<id>", params, visible }` | `Effect` gains `placement: Option<PluginPlacement>` (package id, entry, version, digest, schema revision, seed, state blob, fallback policy); `id` becomes `ext` for plugin rows |
| Generated art | `GeneratedArt { plugin, name, params, art hash, state }` (`generated.rs:43,56`) | Same structure with a placement record; the stored children are the fallback |
| Plugin objects and fields | none per node; document-level `pluginData` in `Document::unknown` (`plugin_data.rs:15`) | `element.object` record in `NodeExtras` beside `generated` (`node/extras.rs:11,114`); fields in `ObjectAttributes` |
| Document-level plugin data | `pluginData` map, 64 KiB params, 16 MiB art caps (`plugin_data.rs:30,33`) | Replaced by the shared bounded record codec |
| Native format | Document version 3; container refuses newer | Document version 4; old app refuses with its existing error (`format/src/lib.rs:140`); saving down to 3 drops plugin placements after a warning |
| SVG, PDF, EPS | Effects baked on export | Same; SVG writes plugin attributes as `data-` attributes when asked |

Legacy records open as missing: a `plugin.<id>` effect row is read, shown with a "legacy plugin, not available"
badge, its geometry passes through, and it is kept on save until the user removes or replaces it. Legacy generated
art keeps its children. Nothing from the old system runs. Top-level unknown keys keep surviving through `extra`
(`lib.rs:332`); nested preservation inside effect rows is unverified, so the proof in section 9 round-trips one.

## 7. Required changes

### Once in craft-libs

| # | Change | Files | Size | Unlocks | Proving test |
|---|---|---|---|---|---|
| C1 | `craft-geom` conversion between `PathData` and the kit `path segments` layout, with validation | `L/crates/geom/src/path.rs` | S | Every vector kind in every app | Property test: round trip is exact for random contours, closed and open |
| C2 | Shared plugin record codec | `L/crates/format` | M (shared) | Effect rows, generated art | Property test: unknown fields survive |
| C3 | Dynamic panel keys and placeholders in docking | `L/crates/ui-panels` | M (shared) | `ui.panel` | Relaunch without the provider keeps the place |

### In VectorCraft

| # | Change | Files and modules | Size | Unlocks | Proving test |
|---|---|---|---|---|---|
| V1 | Adapter crate `vectorcraft-plugin-adapter`; offer `offers/vectorcraft.json` | `crates/plugin-adapter` (new) | M | Everything | Conformance suite; offer snapshot |
| V2 | Plugins window and install from file; assets routed to swatch, brush, symbol, style, preset, action and dictionary importers | `cmd/swatchlib.rs`, `brushlib.rs`, `symbollib.rs`, `stylelib.rs`, `actionset.rs`, `spelling.rs`, menus | M | L0 | A code-free package of swatches, brushes, symbols and an action set installs, appears in each library, uninstalls; documents keep the copied values |
| V3 | `vector.effect` in `apply_one` and `reshape`, row scope, budgets, seed, pass-through on missing | `crates/effects/src/{geometry,reshape,params}.rs` | M | Live vector effects | Same effect on object, fill row and stroke row gives the documented differences; over-budget output passes through with a badge |
| V4 | Painted `raster.effect` in the renderer chain with RGBA8 to float conversion, outset declared by the plan | `crates/render/src/fx/*`, `crates/effects/src/raster.rs` | M | Painted effects | Glow at 72 and 300 ppi agrees after scaling; reach outset never clips |
| V5 | Cache identity: plugin effects in `stack_keys`, provider generation clears renderer caches | `crates/render/src/{renderer,stacked}.rs` | S | Correct redraws | Package update redraws; same-digest reinstall does not |
| V6 | `vector.generator` on `GeneratedArt` with placement records | `crates/doc/src/generated.rs`, `cmd/plugin_generated.rs` | M | Generated art | Edit parameters regenerates; missing entry keeps the art and refuses regenerate |
| V7 | `color.transform` on paint values and the recolour command | `crates/effects/src/adjust.rs`, `cmd/recolor.rs` | S | Colour plugins | CMYK and spot values come back in their space or are refused |
| V8 | Common model, `vector`, `text`, `page`, `cad` read; topology revision on paths; typed ops; history revision | adapter `doc/`, `crates/engine/src/session/edit.rs`, `history.rs` | L | Panels, commands, tools | A stale segment reference is refused; a failing op leaves document, selection and undo unchanged |
| V9 | `exposure` on every `CommandSpec`; schema required for `edit`; plugin commands in CLI and MCP | `crates/engine/src/cmd.rs:143,304,438` | M | `command` | Same refusal from UI, CLI and MCP |
| V10 | `tool.pointer` and `geometry.snap` through `Tool`, `ToolContext`, `PointSnap` | `crates/tools/src/{lib,input,context}.rs`, `guides/snap.rs`, `canvas/tool_adapter.rs` | L | Precision tools | Rotated view: anchors land in document space; cancel restores; snap provider latency recorded |
| V11 | Panels, inspectors, overlays, pages, status through the kit; remove the legacy panel renderer | `panel_docking.rs`, `panels/appearance.rs`, `panels/properties.rs`, `canvas/plugin_overlays.rs` | L | All View kinds | Mixed selection keeps rows; overlay follows zoom and rotation |
| V12 | Hooks and jobs on the kit; preflight `doc.checker` and `hook.check` | `plugin_events.rs` (replaced), `cmd/preflight.rs`, `cmd/fileio/action_batch.rs` | M | Observers, preflight, batches | A save veto blocks save from menu, shortcut, CLI and autosave |
| V13 | Importer and exporter registry through the kit with staged writes, multi-file results and warnings | `cmd/fileio/{importer,export,encode,screens,svg}.rs` | L | File formats | A half-written output is never left; an import with one undeclared object is refused whole |
| V14 | `element.object`, `element.field`, `element.chart` with stored-art fallback | `crates/doc/src/node/{extras,attributes}.rs`, renderer, exporters | L | Plugin objects | Missing provider draws stored art; export uses it with a warning |
| V15 | Format version 4, placement records, legacy records read as missing | `crates/doc/src/{limits,appearance/layers,generated,plugin_data}.rs`, `crates/format` | M | Persistence | v3 file with `plugin.<id>` rows opens, saves, and keeps the rows; v4 file is refused by an old build |
| V16 | **Remove the legacy plugin system**: `crates/plugins` (Wasm ABI 1 on `wasmi`, `runtime: "js"` filters, loader, registry, safe mode), `cmd/plugin.rs`, `cmd/plugin_call.rs`, `plugin_events.rs`, `ui-egui` `plugin_panel.rs`, `plugin_overlays.rs`, `plugin_runs.rs`, `apps/vectorcraft-plugin-worker`, `apps/vectorcraft-web/src/plugin_workers.rs`, the `vectorcraft_plugins` calls in `crates/effects/src/params.rs:41,129,151,334,384,395`, and `docs/plugins.md` | listed | XL removal (about 24,000 lines) | One plugin system | No crate depends on `vectorcraft-plugins`; legacy fixtures open as missing |
| V17 | Port the example plugins to kit packages before V16 lands | `examples/` | M | Capability parity | Each old example has a kit package with the same output on its fixture |

**Scripting stays.** `script.run` (`.js`, `.mjs`, `.jsx`), `crates/js`, `crates/engine/src/script` and script
palettes are the app's user automation, not a plugin system: a user runs their own script with the app's command
surface. They are kept. What moves to the kit is every packaged, installed extension: `runtime: "js"` filter packages
go with V16, and startup scripts that act as installed observers become `hook.event` entries in a package. This
keeps one plugin system and one automation surface. The owner decides whether `script.run` later becomes a script-tier
plugin, as the spine allows (§5, ABI).

Estimate: adapter about 2,400 lines; app edits about 7,000 lines; removal about 24,000 lines.

## 8. Reference plugins

Compute: V vector effect in the guest, G graph, K kernel, H host geometry through app commands. API: common, vector
(family), text, page, cmd (app commands). Level is where the whole workflow becomes buildable.

| Ref | Reference | Kinds | Compute | API | Permissions | Level |
|---|---|---|---|---|---|---|
| VC097 | Pattern library pack | `asset.pattern`, `asset.palette` | none | none | none | L0 |
| VC043 | Technical symbol packs | `asset.template` (symbols) | none | none | none | L0 |
| VC005 | Phantasm colour and halftone | `vector.effect`, `color.transform` | V | none | none | L1 |
| VC098 | Vector halftone | `vector.effect` with painted pieces | V | none | `media.read` (placed image) | L1 |
| VC009 | Stipplism | `vector.effect` with symbol pieces | V | none | none | L1 |
| VC022 | Live offset | `vector.effect` | V | none | none | L1 |
| VC034 | Trail and tiling effects | `vector.effect` | V | none | none | L1 |
| VC096 | Symbol texture | `vector.generator` | V | none | none | L1 |
| VC057 | Dynamic barcodes | `vector.generator` | V | none | none | L1 |
| VC080 | EAN-13 maker | `vector.generator` | V | none | none | L1 |
| VC044 | Repeat pattern builder | `vector.generator`, `ui.panel` | V | vector | `document.edit` | L2 |
| VC001 | Contour snapping and rotation | `tool.pointer`, `geometry.snap` | V | vector | `document.edit` | L2 |
| VC002 | Pressure sketching with trim | `tool.pointer` | V + H | vector | `document.edit` | L2 |
| VC003 | Pen with handle constraints | `tool.pointer`, `ui.overlay` | V | vector | `document.edit` | L2 |
| VC008 | Push reshape | `tool.pointer` | V | vector | `document.edit` | L2 |
| VC010 | Drag effect controls | `tool.pointer` on effect parameters | none | common | `document.edit` | L2 |
| VC011 | Tangent and arc construction | `tool.pointer`, `geometry.snap` | V | vector | `document.edit` | L2 |
| VC014 | Anchor slide and live corners | `tool.pointer`, `ui.inspector` | V | vector | `document.edit` | L2 |
| VC015 | Width brushing | `tool.pointer` | V | vector (stroke profile) | `document.edit` | L2 |
| VC012 | Texture mask painting | `tool.pointer`, `raster.effect` | G | common | `document.edit` | L2 |
| VC013 | Path repair | `command`, `doc.checker` | V + H | vector, cmd | `document.edit` | L2 |
| VC017 | Ink coverage check | `doc.checker` | K | common | `document.read` | L2 |
| VC018 | Find and replace art | `ui.panel` | none | common, cmd `symbol.replace` | `document.edit` | L2 |
| VC026 | Swipe cut | `tool.pointer` | V | vector | `document.edit` | L2 |
| VC031 | Text round trip | `command`, `ui.panel` | none | text | `files`, `document.edit` | L2 |
| VC035 | Grid guides | `ui.panel` | none | page, common | `document.edit` | L2 |
| VC041 | DXF exchange | `io.importer`, `io.exporter` | K | vector, page | `files` | L2 |
| VC061 | Production PDF import | `io.importer` | K | vector, text | `files` | L2 |
| VC062 | Packaging preflight | `doc.checker`, `hook.check` | K | common, page | `document.read`, `document.propose` | L2 |
| VC065 | White underprint | `command` | V + H | vector, cmd `object.pathfinder.unite`, `path.offsetPath` | `document.edit` | L2 |
| VC070 | Trapping | `command`, `job` | V + H | vector | `document.edit` | L2 |
| VC066 | Variable data versions | `data.connector`, `job` | none | common, cmd `dataset.select` | `files`, `document.edit` | L2 |
| VC081 | Cut layout with registration | `io.exporter`, `job` | K | vector, page | `files` | L2 |
| VC087 | HP-GL plotter output | `io.exporter` | K | vector | `files` | L2 |
| VC099 | Optimised SVG export | `io.exporter` | K | vector, page | `files` | L2 |
| VC088 | GIS map making | `io.importer`, `element.field`, `ui.panel` | K | vector, common | `files`, `document.edit` | L3 |
| VC039 | Associative dimensions | `element.object`, `tool.pointer` | V | vector, cad | `document.edit` | L3 |
| VC091 | Data-driven charts | `element.chart`, `data.connector` | V | common | `files`, `document.edit` | L3 |
| VC072 | Carton preview | `ui.panel` with shader preview | G | vector, page | `document.read` | Partial |
| VC093 | Photoreal surface mock-up | `transfer` to a 3D app | none | page | `transfer`, `files` | L3 |

### All 100 rows

| Outcome | Count | Rows |
|---|---:|---|
| Buildable at L0 | 3 | VC042, VC043, VC097 |
| Buildable at L1 | 8 | VC005, VC009, VC022, VC034, VC057, VC080, VC096, VC098 |
| Buildable at L2 | 74 | VC001–VC004, VC006–VC008, VC010–VC021, VC023–VC033, VC035–VC038, VC040, VC041, VC044–VC056, VC058–VC067, VC069–VC071, VC079, VC081–VC087, VC089, VC094, VC095, VC099 |
| Buildable at L3 | 6 | VC039, VC088, VC090, VC091 (`element.object`, `element.field`, `element.chart`); VC092, VC093 (`transfer`) |
| Partially buildable | 9 | VC072–VC078, VC100 (preview panels only; folding and mesh export belong to a 3D app); VC068 (local trap-job files only; remote automation needs network) |
| Not buildable | 0 | Cutter rows (VC081–VC087) are buildable as file outputs; sending to a device needs `devices`, which ships after core. Font building (VC046) is a plugin-side encoder behind `io.exporter` |

## 9. The first five plugins to prove

1. **Glow as a painted effect** (`lumen-glow`, the same package proven in EffectCraft and planned for PhotoCraft,
   FilmCraft and LightCraft). Proves the RGBA8 boundary, raster-effect resolution, row scope, SVG and PDF export
   baking, and cross-app bytes.
2. **Live offset** (VC022). The first `vector.effect`: `path segments` round trip, tolerance, budgets, a missing
   provider passing geometry through, and the legacy `plugin.<id>` row read as missing in the same file.
3. **Barcode generator** (VC057). `vector.generator` on `GeneratedArt`: parameters, regeneration, stored-art
   fallback, format version 4.
4. **Tangent arc tool** (VC011). `tool.pointer` with `geometry.snap`, rotated view, pen pose, cancel, one undo step.
5. **Packaging preflight with white underprint** (VC062, VC065). `doc.checker`, `hook.check` before export,
   typed fixes through app commands in one transaction, and a save veto across every save entry point.

## 10. Risks and open questions

1. **Removal size.** V16 removes about 24,000 lines and every existing plugin. Decide with the owner whether V16
   lands with V17 in one release, and measure that each ported example matches its old output.
2. **`.jsx` and `script.run`.** This chapter keeps user scripting. If the owner wants scripts inside the kit, the
   script tier needs a JavaScript engine as a plugin; measure `crates/js` startup inside a Wasm guest first.
3. **Painted effect cost.** A float round trip per painted object per frame. Measure frame time on a 2,000-object
   document with 100 painted plugin effects against built-in glow; cache by content if over 10 %.
4. **Geometry budgets.** Halftone and stipple outputs can reach millions of anchors. Measure render time against
   piece count and set the default caps from it.
5. **Snap latency.** A snap provider runs on every pointer move. Measure p95 per move with three providers; drop
   providers that exceed the frame budget for that gesture, with a badge.
6. **CMYK and spot through `color.transform`.** The spine's layouts are pixel layouts. Decide the colour-value layout
   (see below) before V7.
7. **Nested unknown fields.** Effect-row preservation in an older app is unverified. Round-trip test before V15.
8. **Web.** The legacy system already runs on web workers. Measure that kit worker lanes keep effect previews
   interactive on web before V16 removes the old path there.

## Spine change requests

1. **Define `path segments` exactly.** f64 cubic anchors with in and out handles and an anchor kind, closed flag per
   contour, fill rule, contour order, document space, plus a topology revision on the handle. Name this layout in §5
   so VectorCraft, FigCraft and EffectCraft shape paths share one buffer.
2. **A colour-value layout for `color.transform`.** Vector apps transform paint values (RGB, CMYK, spot, gray), not
   pixels. Add `colour values with space tag` to the buffer layouts, and allow `color.transform` to take either.
3. **Painted pieces as `vector.effect` output.** An effect may return paths with paint (halftone dots, stipple), not
   only replaced geometry. State it in the kind's contract in [kinds.md](../kinds.md).
4. **Symbols and graphic styles.** State that `asset.template` covers symbol libraries and graphic style libraries,
   or add `asset.symbol`; this chapter assumes the former.
