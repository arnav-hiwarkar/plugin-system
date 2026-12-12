# VectorCraft

12 December 2026 · Design, not yet built · App chapter of `docs/system/`, under [the spine](../00-spine.md)

**Revision 2 · 12 December 2026.** Applies D12, D16, D22, D24, D31, D33, D42, D51, D56–D65, D67, D68, D75–D81,
D88, D91–D95, D98, D99, D102, D104–D106, the names of revision 2 and the rows of needs/CONTRADICTIONS.md that name
this file (X-064 for `live@1`, X-102, X-103, X-107, and the check's X1, X8 and X9). Section 2 now holds the whole
offer; section 7.3 says where each revision 2 seam lands; section 8 recounts coverage against the checked study;
section 9 (was "The first five plugins to prove") lists the first work packages. The spine change requests are
removed: D22 answered the first three and D16 the fourth (symbols are templates).

VectorCraft is the Craft vector illustration app; its reference ecosystem is Illustrator's. Its plugins are mostly
live effects on path geometry, precision tools, production checks and file formats. It already has the largest
plugin system of any Craft app: a WebAssembly and JavaScript plugin runtime with six plugin kinds, panels, observers
and generated art. This chapter replaces that system with the kit and keeps every capability it had. Nothing here is
built. Shared contracts are in [adapter.md](../adapter.md), [document-api.md](../document-api.md) (§7.4 Vector),
[ui.md](../ui.md), [persistence.md](../persistence.md), [compute.md](../compute.md), [engine.md](../engine.md),
[kinds.md](../kinds.md), [permissions.md](../permissions.md) and [limits.md](../limits.md).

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
| Hit testing | `hit_test` returns `Hit { leaf, ancestry, kind }` with `HitKind::{Fill, Stroke, Outline, Bounds}`; anchor and handle hits live in each tool | `crates/doc/src/hit.rs:17,27`; `crates/tools/src/direct.rs:69` |
| Snapping | `PointSnap` and `snap_draw` per pointer sample, from targets gathered once per gesture | `crates/tools/src/guides/snap.rs:100,112,127,176` |
| Units | Points canonical; display units Points, Picas, Inches, mm, cm, px, FeetInches, m, yd, ft, Q | `crates/doc/src/units.rs:7` |
| Colour | Document mode RGB or CMYK; process and spot inks with tints; ICC profiles; Separations Preview | `crates/doc/src/units.rs:495`; `inks.rs:1,18`; `profiles.rs:13`; `panels/separations.rs` |
| Appearance | `Appearance` of fill and stroke rows, each with effects; object effects; `Effect { id, params, visible }` | `crates/doc/src/appearance.rs:20,94,261`; `appearance/layers.rs:7` |
| Live effects | Geometry effects (`apply_geometry`), raster effects painted by the renderer on RGBA8 at the document's raster-effect resolution, colour adjustments; seeded and deterministic | `crates/effects/src/lib.rs:1-33`; `geometry.rs:135,543`; `raster.rs:22,271`; `crates/doc/src/lib.rs:260` |
| Renderer | `vello_cpu` on the CPU with selectable thread counts; premultiplied RGBA8 out; frame-stamped caches; stacked-layer cache keys | `crates/render/src/lib.rs:1-4`; `renderer.rs:149,161,377,423,560`; `stacked.rs:52,184`; `threads.rs:5,31` |
| Libraries | Window › Libraries (local libraries of colours, gradients, patterns, styles and graphics, `.vclibrary` import and export) and per-library panels for swatch, graphic style, symbol and brush libraries | `crates/ui-egui/src/panels/libraries.rs:1-11`; `panels/library_panel.rs:1-15` |
| Preflight | Window › Production Preflight: findings that follow the active document and revision | `crates/ui-egui/src/panels/preflight.rs:1`; `crates/engine/src/cmd/preflight.rs:1` |
| Fonts | Find Font, installed and bundled fonts, rescan | `crates/engine/src/cmd/fonts.rs:1` |
| Undo | `Session::edit(label, f)` restores document and selection on error; interactions defer the push; `HistoryEntry` holds the selection | `crates/engine/src/session/edit.rs:28,176,232`; `history.rs:11,206` |
| Native format | Document version 3; container written in a version range and refusing newer files | `crates/doc/src/limits.rs:20`; `crates/format/src/lib.rs:140,144,184` |
| Legacy plugins | `crates/plugins` 17,462 lines: Wasm ABI 1 on `wasmi` and `runtime: "js"` filters; kinds Filter, Effect, Exporter, Importer, Generator, Panel; observers, overlays, storage, safe mode | `crates/plugins/src/manifest.rs:230-250,749`; `runtime.rs:18`; `js.rs:39` |
| Legacy plugin glue | `cmd/plugin.rs` 2,665, `cmd/plugin_call.rs` 1,170, `cmd/plugin_generated.rs` 275, `plugin_events.rs` 1,077; UI `plugin_panel.rs`, `plugin_overlays.rs`, `plugin_runs.rs` | `crates/engine/src`, `crates/ui-egui/src` |
| Scripting | `script.run` for `.js`, `.mjs`, `.jsx` on `crates/js` (63,918 lines); `script.check` for reference-app scripts; startup scripts; script palettes | `crates/engine/src/cmd/scripts.rs:18,21`; `crates/engine/src/script/mod.rs:91`; `crates/ui-egui/src/script_palettes.rs` |

Two facts shape this chapter. Geometry is absolute f64 cubic anchors in document points with no node transform, so
the vector boundary is cheap and exact. And every pixel VectorCraft draws comes from a CPU renderer that works in
premultiplied RGBA8, so raster plugin stages need a conversion at the boundary and never get a GPU device by default.

## 2. The offer

The offer is the truth (D27); this section is its only statement in this chapter. Each row is offered at the named
level or not at all (D95). VectorCraft publishes `offers/vectorcraft.desktop.json` and `offers/vectorcraft.web.json`
(D105); apply the last column and the [platform gates](../adapter.md#61-what-an-app-publishes) to each web row. Grades: S bounded projection, M adds an app hook,
L crosses editing, persistence or evaluation, XL changes scheduling or fidelity.

### Kinds hosted

| Kind | Slot, in user terms | Mirrors | Level | Grade and reason | Web |
|---|---|---|---|---|---|
| `vector.effect` | Effect menu › Plugin, as an object effect or on one fill or stroke row of the Appearance panel | `Appearance::effects_at` `appearance.rs:261`; `effects/src/geometry.rs:543` | L1 | L: row scope, reshape for text and symbols, stack keys | Same |
| `vector.generator` | Object › Generate: editable generated art that keeps its parameters | `GeneratedArt` `generated.rs:56`; `cmd/plugin_generated.rs` | L1 | M: fallback model already exists | Same |
| `raster.effect` | Effect menu › Plugin (painted): object or row effect rasterised at the document raster-effect resolution | `RasterFx` `effects/src/raster.rs:22`; `render/src/fx/raster.rs:56` | L1 | L: RGBA8 to float, reach outset, CMYK and spot layouts, PDF and SVG export | Same |
| `color.transform` | Edit › Edit Colors › Plugin, and a colour-adjustment effect, on `colour values with space tag` (D22); as a painted stage on pixels | `effects/src/adjust.rs:123`; `cmd/recolor.rs` | L1 | M: RGB, CMYK, gray and spot values | Same |
| `geometry.snap` | Snap candidates for every drawing and moving tool, asked per view region and document revision (X-107) | `PointSnap` `tools/src/guides/snap.rs:100,112` | L2 | M: region cache, merge with native targets | Same |
| `tool.pointer` | Toolbar tool with pen pose, hover, part hits, numeric entry and keyboard equivalents (D81) | `Tool` `tools/src/lib.rs:138`; `PointerEvent` `input.rs:38`; `PenPose` `:98`; `ToolContext` `context.rs:200`; `ui-egui/src/canvas/tool_adapter.rs:58,84` | L2 | L: rotated views, pressure, part ids, cancel | Same |
| `command` | Menus, context menus, command palette, user buttons with arguments (D98) | `menus/model.rs:410`; `context.rs:9`; `palette.rs:986` | L2 | M | Same |
| `job` | Long batches (variable data, cut layouts, exports per artboard) with progress, pause, Resume and cancel | `cmd/fileio/action_batch.rs:202`; `ui-egui/src/export_progress.rs` | L2 | M | Same |
| `hook.event` | Selection, layer, document changed, after open, after save | `plugin_events.rs:41,48` | L2 | M: replaces the observer queue | Same |
| `hook.check` | Before save, export and print | `cmd/preflight.rs` | L2 | S | Same |
| `hook.timer` | Timers with `background` | none | L2 | S | Same |
| `doc.checker` | Window › Production Preflight: whole-document checks on Recheck, and moment checks before export and print | `panels/preflight.rs:1`; `cmd/preflight.rs` | L2 | M | Same |
| `text.checker` | Spelling and wording checks on text objects | `cmd/spelling.rs` | L2 | S | Same |
| `asset.source` | A Sources section of Window › Libraries: local folders and packs; a picked item is copied into the document or a library (D95) | `panels/libraries.rs:1-11`; `panels/library_panel.rs` | L2 | M: paged thumbnails, drag to canvas | Same |
| `data.connector` | Variables panel data sets from a picked file or a saved location, with `Connector { schema, pull }` (D99, X-018) | `DataSet` `doc/src/variables.rs:90`; `cmd/variablecmds.rs` | L2 | M | Same |
| `io.importer` | File › Open and Place for new formats, chosen by manifest magic or by the user (X-015) | `cmd/fileio/importer.rs:60,75,124` | L2 | M: Place vs Open | Same |
| `io.exporter` | File › Export, Export for Screens, cutter and plotter files, as one publication (D76) | `cmd/fileio/export.rs:94,367,398`; `encode.rs:1053`; `screens.rs:761` | L2 | L: three preparation paths, multi-file | Same |
| `io.codec` | Image codecs for placed images | `crates/format` | L2 | S | Same |
| `io.preview` | `FilePreview` thumbnails in Place, in Libraries and in the OS thumbnail handler (D104) | `apps/vectorcraft-thumbnail-handler`; `ui-egui/src/thumb_worker.rs` | L2 | S | Place and Libraries only |
| `ui.panel` | Dock panel | `panel_docking.rs:130,493,1316,1334,1476`; `dock.rs:85` | L2 | M: replaces `plugin_panel.rs` | Same |
| `ui.inspector` | Properties and Appearance panel sections for the selection | `panels/properties.rs:55`; `panels/appearance.rs:106,458` | L2 | M: mixed selections keep `RowKey` | Same |
| `ui.param` | Custom editor for an effect or generator's parameters | effect dialogs | L2 | M | Same |
| `ui.page` | `dialog` slot (effect designers bound to a placement, D78), Preferences page, export options page | `prefs_dialog.rs:274`; `asset_export.rs:517` | L2 | M: bound page and host preview | Same |
| `ui.overlay` | Passive marks on the canvas: guides, findings, readouts. Editable points are tool or `interact@1` handles (X-103) | `canvas/plugin_overlays.rs` | L2 | M | Same |
| `ui.status` | Status bar item | `status_bar.rs:21` | L2 | S | Same |
| `element.object` | A plugin-owned object type (barcode, technical callout) with stored art as fallback | `generated.rs:56`; `node/extras.rs:114` | L3 | L | Same |
| `element.field` | Plugin attributes on any object, searchable, exported to SVG data attributes | `ObjectAttributes` `node/attributes.rs:8` | L3 | M | Same |
| `element.chart` | A chart object bound to a table, alongside the native graph tool; file links refresh on Refresh (D88) | `GraphSpec` `doc/src/graph.rs:438`; `cmd/graph.rs` | L3 | L | Same |
| `asset.palette`, `asset.gradient`, `asset.pattern` | Swatch, gradient and pattern libraries | `cmd/swatchlib.rs`, `gradpresets.rs`, `patternlib.rs` | L0 | S | Same |
| `asset.brush` | Brush libraries for the five native brush kinds | `BrushKind` `brush/src/lib.rs:50`; `cmd/brushlib.rs` | L0 | S | Same |
| `asset.template` | Symbol libraries, graphic style libraries, document templates (symbols are templates, D16) | `cmd/symbollib.rs`, `stylelib.rs`, `newdoc.rs` | L0 | S | Same |
| `asset.preset` | Effect, print and export presets: one payload with `PresetMode::{Merge, Replace}` (X-074) | `cmd/printpresets.rs` | L0 | S | Same |
| `asset.macro` | Action sets: typed steps, stops and conditions (D94) | `cmd/actionset.rs` | L0 | S | Same |
| `asset.dictionary` | Spelling dictionaries, hyphenation | `cmd/spelling.rs` | L0 | S | Same |
| `asset.font` | Fonts registered for the session through `cx.fonts()` (D91) | `cmd/fonts.rs` | L0 | S | Same |
| `asset.keymap`, `asset.theme`, `asset.workspace`, `asset.locale` | Shortcuts, theme, workspace, language | `cmd/shortcutset.rs`, `colortheme.rs` | L0 | S | Same |
| `asset.shader` | Becomes a painted `raster.effect` | as above | L1 | S once L1 exists | Same; a shader-only entry is unavailable without a device |

**Not hosted, confirmed against kinds.md.** `paint.brush`: VectorCraft brushes are vector strokes, not dabs; a
plugin vector brush is a `vector.effect` on a stroke row plus an `asset.brush`, and freehand capture is a
`tool.pointer`. `raster.generator`, `raster.transition`, `raster.blend`: placed images are not generated, there is no
timeline, and blend modes are the renderer's. `mesh.effect`, `material.node`, `asset.mesh`: 3D extrude and revolve
are native appearance effects (`crates/three-d`); packaging mock-ups are a `ui.panel` preview or a `transfer` to a 3D
Craft app. `motion.modifier`, `expr.function`, `table.function`, `audio.*`, `note.effect`, `asset.bank`: no such
content. `text.completion`, `cite.source`: no matching feature. `ui.lane`, `element.widget`: no timelines or
interactive documents. `ui.decorations`: the Layers panel keeps its own badges. `asset.lut`, `asset.model`,
`asset.snippet`: no matching feature.

The L1 `vector.effect` slot advertises `input::Source::PreEffect` on isolated objects and
appearance rows, including the visible crop of placed images. Bind scale, layout and the limits
in [§4](#geometry-boundary) per target. This input point needs no new extension or grant.

At L2 offer [direct selection and width](#direct-selection-and-width). At L3 propose desktop
send and receive for [static paths](../document-api.md#static-vector-transfer). Use absolute
document points for anchors and controls. Reject selected subpaths that inherit a compound's
appearance. Do not use native clipboard extraction for a whole-path request. VC092 needs motion
hierarchy and VC093 needs surface mapping beyond this offer. No browser endpoint is assumed.

### Extension offers

| Extension | On which kinds and slots | Level | Web |
|---|---|---|---|
| `geometry@1` | Withhold other objects' paths and glyph outlines until typed bindings exist. Core vector inputs remain separate | L1 | Same |
| `interact@1` | `vector.effect`, `vector.generator`, `raster.effect`: session-side handles on the canvas (D42, X-103) | L1 | Same |
| `reactor@1` | `hook.event` target withheld pending a typed draft callback | L2 | Same |
| `preview@1` | `command` with a bound page or question | L2 | Same |
| `batch@1` | `io.importer`, `io.exporter`, `command`, `job` | L2 | Same |

**Refused, against kinds.md.** `live@1` is not offered (X-064, check row 6). Production Preflight runs plugin
checks as `check(Whole)` on Recheck and `check(Moment { profile })` from `hook.check` before export and print; native
checks keep following the revision. Incremental plugin checks on every commit add a per-commit cost with no reference
row that needs them. `feedback@1` and `anim@1`: there is no time. `nest@1`: not a vector extension (check row 7).
`extent@1`: painted effects keep their grid (D12). `gpu-compute@1`, `inference@1`: the renderer runs on the CPU and
no qualified compute context exists for `craft-nn-1`; tracing stays the native `crates/trace`. `chain@1`: no export
filter slot. `prompts@1`: geometric questions are CAD hosts' (D45, D52); a VectorCraft plugin uses a tool.

**Added beyond kinds.md.** `asset.source` is offered at L2 although an older revision gave network as the reason not
to: a local source needs no network (D95). Nothing else is added.

## 3. Document API

### Families offered

| Family | Coverage | Reason |
|---|---|---|
| `vector` | Full, as [document-api.md §7.4](../document-api.md#74-vector) | Paths, compounds, groups and appearance are the document |
| `text` | Point, area and path text as stories with runs | Captions, callouts, translation round trips |
| `page` | Artboards as pages with physical boxes, bleed and order; print facts (inks, overprint, resolution, colour spaces) (D90); no flowing frames | Multi-artboard export, prepress checks |
| `cad` | Read only: dimensions as entities with measured values | Associative dimensions are native objects (`doc/src/dimension.rs:730`) |

Not offered: `image` (placed images are opaque nodes with read access to pixels through `media.read`), `table`
(variable data sets come through `data.connector`, not a table document), `motion`, `timeline`, `audio`, `graph`,
`scene`, `catalog`.

### Common model outline

Ids wrap `NodeId` (u64, `doc/src/node/ids.rs:6`) with the document instance and generation. A path handle carries a
**topology revision** that changes when anchors are added, removed or reordered, so a part reference from an old read
is refused instead of landing on the wrong segment (document-api.md §7.4).

| Node type | Key properties |
|---|---|
| `document` | units, scale ratio, colour mode, raster-effect resolution, profiles, inks, artboards |
| `artboard` | name, rectangle, bleed, order |
| `layer` | name, visible, locked, printable, colour |
| `group`, `clip-group` | children, clip, isolate, knockout, opacity, blend |
| `path` | geometry (contours in the `path segments` layout), fill rule, closed, live shape, guide |
| `compound` | children, fill rule |
| `text` | story, frame kind (point, area, path), styles |
| `image` | size, effective resolution, colour space, link or embed |
| `symbol-instance` | symbol, overrides, transform |
| `blend`, `envelope`, `mesh`, `repeat`, `placed-document`, `intertwine` | read as their source children plus generated output; edited through app commands |
| `appearance` | fill and stroke rows, paint with ink names and overprint flags (D93), stroke width and profile, effects with ids, parameters and visibility |
| `dimension`, `graph` | read only in the common model |

**Scale ratio (G-VEC-23).** The document has one drawing scale (for example 1:50) and a unit. A plugin reads lengths
in points and converts with `document.scale`; a layer has no scale of its own in this revision. Pasting between
documents with different ratios keeps the point geometry and leaves the ratio of the target. A per-layer ratio would
need a new property and an owner decision. Recommend document scale only until then.

### Bulk reads and list edits

A whole-document scan reads `query.project::<T>()` pages of plain values (`query.page.rows`, 4,096 rows or 1 MiB a
page) and holds no handles across pages; handle pages (`query.page()`, `query.page.handles`, 512) are leased (D57).
Use `tx.set_many` for one property on many nodes. A list costs one step against `draft.steps`
and its full size against `draft.bytes`. Mixed repairs require their own operations. Refuse
an oversized union before writing anything. The catalog operation `tx.items_patch` cannot
perform appearance edits.

### Typed edit operations plugins most need

| Operation | Maps to | Notes |
|---|---|---|
| `vector.path(parent, init)` | new `Path` node | Inherits the current default appearance when asked |
| `vector.replace(path, geometry)` | `Path.path` swap | Refused across a topology revision change |
| `vector.combine(paths, op, tolerance)` | `craft-pathops` | Sibling result, inputs kept |
| `vector.stroke(path, stroke)` | stroke row | Width profile knots by arc length |
| `set_paint(node, row, paint)` | appearance row | RGB, CMYK, gray, spot with ink name and tint, gradient, pattern; overprint flags |
| `add_effect(node, row, placement)` | `Appearance` effects | Plugin or built-in by id |
| `set_effect_params(node, row, placement, params)` | effect params | Resolve stable row and placement at the captured revision before using an internal index. Reject reordered rows |
| `group`, `ungroup`, `clip`, `reorder` | structural ops | z-order preserved within one transaction |
| `duplicate(id, place, CopyMode)` | copy with remapped ids (X-076) | Placement records are copied by the same rule as on paste |
| `replace_text(range, text)` | text story | Keeps run styles |
| `set_attributes(node, key, value)` | `ObjectAttributes` | Namespaced by entry |
| `tx.set_placement_data`, `tx.placement_blob` | placement record and blobs (D59) | Own package's placements only (D60) |
| `tx.select(domain, targets)` | selection | Check the target domain and restore selection on failed adoption |

A transaction stages edits on a copy-on-write document (`Shared<…>` nodes) and commits through `Session::edit` as
one undo entry with the plugin's label; on error the document and selection are restored (`session/edit.rs:28`). The
history entry gains the document revision so stale plans are refused. Paint, role and token links across entries are
typed document references (D98, document-api.md §7.4); private placement bags stay private.

### Direct selection and width

D137 binds [vector parts](../document-api.md#74-vector) to `crates/doc/src/selection.rs:10–30,56–62`.
A whole selected path has no anchor entry. Where segments are explicit, remove their movement-only
endpoints from the projection. Reject ambiguous mixtures instead of inferring independent anchor
intent. Continue a path only from a sole explicit open endpoint in a complete selection. A marquee
counts. Hover alone does not. Reject a changed epoch, reversed path, hidden part or locked owner.
Tool-local handle hits cannot be persisted as selected anchors.

Map a stroke row to `crates/doc/src/appearance/profile.rs:5–10,25–38`. Advertise native monotone
cubic Hermite interpolation independently per side between steps. Require increasing normalized
stations in [0, 1]. Encode a step as exactly two points in incoming then outgoing order. Reject
distinct stations the native editor would coalesce. Require positive length and base width,
finite nonnegative factors and the exact appearance owner. The native handlers in
`crates/engine/src/cmd/distortcmds.rs:216–232,389–404,488–524` can redirect or normalize input.
Never silently pick a compound, sort, clamp or skip a missing stroke. On trim reparameterize
the surviving arc and check the reconstructed curve against the declared tolerance, including
one-sided limits. On reversal exchange sides and step order. Refuse an unrepresentable profile.
Commit both paths, profiles and selection together, with a single inverse.

### Rendering on request

Under `media.read`, session code asks for the evaluated pixels of a node, group, artboard or region with
`cx.pixels(target, RenderSpec { region, scale, isolate, trim })` and gets a `RasterSource` (D79). The renderer's
region render (`renderer.rs:560,602`) serves it, isolated from the layers around the target when asked.
`cx.stats(target, StatSpec)` returns ink coverage per plate, histograms and extrema without pixels; a coverage check
never needs the pixels themselves. A host preview inside a plugin page needs no permission (D78).

### App commands

1,120 ids; the adapter enumerates the live registry. Each `CommandSpec` gains an `exposure` field; commands without a
`schema` are `refused` until they have one, since `Session::execute` checks parameters only against a schema
(`cmd.rs:143-160`).

| Class | Rule | Examples |
|---|---|---|
| `edit` | Journaled, schema present, acts on the document | `path.offsetPath`, `object.expand`, `object.pathfinder.unite` |
| `read` | Queries | `document.info`, `object.expand.info` |
| `state` | Selection, view, tool | `select.all`, `select.same.fillColor`, `view.zoomIn` |
| `refused` | Paths and file system, preferences, plugin and script management, `script.run`, printing to devices, quitting. Edit Original is the host's "Edit in" action, reached only through `cx.edit_in` (D92) | `document.save`, `document.open`, `script.run`, `dataset.import` |

The 20 most valuable for plugins, by the reference rows they unlock: `path.offsetPath`, `path.outlineStroke`,
`object.path.simplify`, `path.join`, `object.path.addAnchorPoints`, `object.pathfinder.unite`,
`object.pathfinder.divide`, `object.expand`, `effect.expandAppearance`, `object.flattenTransparency`, `object.group`,
`object.clippingMask.make`, `object.transform`, `symbol.place`, `symbol.replace`, `swatch.new`, `recolor.apply`,
`type.createOutlines`, `artboard.new`, `dataset.select`.

Opening a document runs no plugin code; the Opened event arrives at the first admitted demand of the session (D24,
X-011).

## 4. Compute integration

### Where Processor kinds attach

| Kind | Attach point | Input | Output |
|---|---|---|---|
| `vector.effect` | `apply_one` (`effects/src/geometry.rs:543`) in stack order, for an object or one row; `reshape.rs` for text, images, symbols and live objects through their outlines | `Paths` for the stack input, row paint with ink names, seed, tolerance and declared pre-effect grid | `PassThrough`, replaced geometry, painted pieces, or instanced pieces (one source path with a list of transforms) |
| `vector.generator` | `GeneratedArt::place` (`generated.rs:113`) | parameters, artboard, declared reads | children of the generated group |
| `raster.effect` | renderer painted-effect chain (`render/src/fx/raster.rs`) after the object is drawn into its own surface | object surface at the raster-effect resolution plus outset, in an accepted `Layout` | same-size surface |
| `color.transform` | `adjust.rs:123` over paint values; recolour command over swatches; painted stage on pixels | `colour values with space tag`, or a surface | the same, in the same space or refused |

### Geometry boundary

- **Layout.** `path segments` (D22): per contour a closed flag and a list of cubic anchors `{p, h_in, h_out, kind}` as
  f64 in document points, y down, absolute coordinates, with fill rule, contour order and the topology revision.
  Lines use coincident handles. Convert arcs only at an admitted tolerance and retain the source. Omit the view transform.
- **Precision.** f64 throughout; the host refuses NaN, infinities and coordinates beyond the document limits
  (`doc/src/limits.rs`). Each entry declares a tolerance in points; the host passes the document's working tolerance.
- **Units.** Parameters with a length type are stored in points and shown in the document's display unit
  (`units.rs:7`). An entry never sees display units.
- **Output limit.** Output is at most `vector.segments` (1,000,000 segments; an author declares up to 16,000,000).
  A four-segment dot at 100,000 transforms costs four source segments, 5,600,000 record bytes and
  400,000 segment visits. Require all three to fit. Two million transforms fail `vector.instances`
  (one 64 MiB span at 56 bytes each). Refuse the whole result. Show a diagnostic pass-through only
  for preview. Keep the old placement on failed Expand and follow the final output rule below.
- **Raster input.** Extend the path-only return of `apply_one` to carry the kit's validated pieces.
  Use the [shared source point](../document-api.md#74-vector) before any effects, even if the path
  is already offset by a preceding row. Render the bound row alone or the bound object alone at the
  named samples per point. A 2048 × 2048 RGBA32F plane fits exactly in `span.bytes` (64 MiB)
  before scratch. Refuse a wider grid at that height when no larger span is admitted. Never
  sample the pasted image outside its crop, an underlying object or a composite proof.
- **Determinism.** Every call gets the seed stored on the effect row; output depends only on inputs and seed, as for
  the built-in random effects (`effects/src/lib.rs:31-33`).
- **Instancing in the renderer.** The renderer draws an instanced piece once per transform from one prepared path;
  Expand Appearance writes native symbols and instances only if the target can preserve paint order,
  clips and inks and the transaction fits. Different sampled paints need separate sources. Verify
  expansion by rendering both and comparing their coverage and paint, including a reflected copy.

### Pixel boundary for painted effects

The renderer works in premultiplied RGBA8 in the document's colour-mode working space; the built-in painted effects
take `&mut [u8]` (`effects/src/raster.rs:271`). The adapter converts the object's surface to the entry's accepted
layout before the call and back after, with the conversion part of the cache identity (D93):

| Document | Layouts the host offers | Notes |
|---|---|---|
| RGB | `Layout::Rgba32f` (default), `Layout::Gray32f`, `Layout::Lab32f` | Converted through the working profile |
| CMYK | `Layout::Cmyka32f`, and `Layout::Rgba32f` through the document profile | Plates come from the separation path of `inks.rs` |
| Any, with spot inks on the object | `Layout::Spot(n)` planes beside the process layout | Ink names travel with the planes |

An entry that accepts none of the offered layouts is refused with the reason and an offer to convert (D93).
Resolution is the document's raster-effect setting (`Document::raster_effects_ppi`, `lib.rs:260`); length parameters
are in points and converted at that resolution, so a preview at 400 % and an export at 300 ppi agree. The output keeps
the input grid (D12).

### GPU and CPU

VectorCraft renders on the CPU. Graph and kernel compute paths run on the kit's CPU executors on the render threads
(`render/src/threads.rs`). Shader-path entries run on the kit compute host with a wgpu device borrowed from eframe when
one exists; with none (web worker, headless CLI) they use the entry's declared graph path, and an entry with only a
shader path is shown as unavailable in VectorCraft. Readback is one per painted object per frame. Plugin memory is
declared and counted against the app pool (D62); on web against `memory.pool.web` (1 GiB).

### Caches and keys

| Cache | Today | Change |
|---|---|---|
| Geometry effect results | Evaluated per draw; reshape caches outlines | Key by geometry, row, parameters, seed, package digest, tolerance and the complete D124 raster stamp. Relinking an image of equal size invalidates the result |
| Renderer node caches | Frame stamps evict unused entries (`renderer.rs:377,423`) | Plugin effect output is one more entry; a package change bumps a provider generation that clears them |
| Stacked layers | `stack_keys` and clipping fingerprints (`stacked.rs:52,184,295`) | Keys include each plugin effect's identity and its accepted layout |
| Generated art | Stored children plus `art_hash` (`generated.rs:185`) | Unchanged; regeneration is explicit |
| Snap candidates | Targets gathered once per gesture (`snap.rs:127`) | Plugin candidates cached per provider, view region and document revision |

### Export and every other output path

Every path that evaluates appearance calls the same effect functions: screen render (`renderer.rs:149,161`), region
and thumbnail renders (`:560,602`), SVG and PDF writers (`cmd/fileio/svg.rs:207`, `crates/pdf`), DXF (`crates/cad`),
cut and plot outputs (`crates/cut`), Export for Screens (`screens.rs:761`), print, and the OS thumbnail handler.
A plugin effect that cannot run follows [persistence.md §4](../persistence.md#4-fallbacks-by-kind): the saved
materialised geometry is used only when it matches the request, with a warning the user acknowledges and a receipt
that names the substitution; otherwise the export blocks with the entry's name. An effect the user hid is an authored
bypass and does not block. On screen a missing effect passes geometry through with a badge
(`effects/src/lib.rs:24-26`).

An export is one publication (D76). Require [guarded recovery](../permissions.md#output) for sets in an
existing folder. Export for Screens can declare `Publish::PerItem` for independent artboards. Keep each
artboard's files together and return a `Receipt` per file in either mode (check X8).

## 5. UI integration

| Slot | Site | Behaviour |
|---|---|---|
| Effect menu and Appearance rows | `menus/model.rs:410`; `panels/appearance.rs:106,458` | Plugin effects listed by category; rows show name, visibility, missing badge |
| Effect parameters | effect dialogs; `ui.param` | Generated form with live preview through the interaction path (`session/edit.rs:232,738`), so cancel restores paint |
| Effect designer | `dialog` slot, opened from the Appearance row | The row's Edit button opens the entry's `ui.page` with `cx.open_page(page, Bind::Placement(id))` (D78); the page shows `ui.preview(&Preview { source: PreviewSource::Placement(..), overrides, region, scale })`, the canvas shows the same pending state, OK commits once. A command opens its page as its last act (D102) |
| Panels | `panel_docking.rs:130,1316`; `dock.rs:85` | Kit panels replace `plugin_panel.rs`; unknown panels keep their place as placeholders |
| Libraries sources | `panels/libraries.rs` | Local `asset.source` results as a Sources section; drag to canvas places a copy; thumbnails through `FilePreview` |
| Tools | `toolbar.rs:41,177`; `canvas/tool_adapter.rs:58,84` | Pointer lease per canvas, pen pose, host-owned capture and coalescing, numeric entry, keyboard equivalents |
| Tool hover and parts | `canvas/tool_adapter.rs`; `doc/src/hit.rs`; `tools/src/direct.rs:69` | `PointerEvent::Hover` arrives without a button between presses, coalesced to the frame, and never opens a transaction. Hits carry `Hit { part }` with `Part::{Anchor, HandleIn, HandleOut, Segment(t)}` from one host part hit-test shared by native and plugin tools. `PointerEvent::Tick` at `tool.ticks` (60 Hz) while the pointer rests. Hover state clears on leave, focus loss, tool switch and revocation |
| Handles | `canvas/plugin_overlays.rs` replaced | Editable points are tool handles or `interact@1` handles in document space, drawn by the host; `ui.overlay` draws only passive marks with host tooltips (X-043, X-103) |
| Snap | `tools/src/guides/snap.rs:100,127,176` | The host asks each provider for `candidates(query)` when the view region or the document revision changes, never per pointer move (X-107); at most `snap.items` (4,096) per query; the host merges them with native targets and hit-tests every sample itself. Contact that depends on the moving gesture (collisions between the dragged path and others) stays in the tool |
| Preflight | `panels/preflight.rs`; `cmd/preflight.rs` | Plugin findings in the native findings list, with staged fixes; Apply All is one reviewed undo step |
| Pages, status | `prefs_dialog.rs:274`; `status_bar.rs:21` | `ui.page`, `ui.status` |
| Script palettes | `ui-egui/src/script_palettes.rs` | Stay for user scripts; plugin panels never use them |

The canvas and the Layers panel are not replaceable. Web uses the same UI with plugin calls on the kit's worker
lanes, replacing `plugin_workers.rs` and `plugin_runs.rs`.

## 6. Persistence

| Place | Today | Change |
|---|---|---|
| Effect rows | `Effect { id: "plugin.<id>", params, visible }` | `Effect` gains `placement: Option<PluginPlacement>` (package id, entry, version, digest, schema revision, seed, state, fallback policy); `id` becomes `ext` for plugin rows |
| Generated art | `GeneratedArt { plugin, name, params, art hash, state }` (`generated.rs:43,56`) | Same structure with a placement record; the stored children are the fallback |
| Plugin objects and fields | none per node; document-level `pluginData` in `Document::unknown` (`plugin_data.rs:15`) | `element.object` record in `NodeExtras` beside `generated` (`node/extras.rs:11,114`); fields in `ObjectAttributes` |
| Placement data and blobs | `pluginData` map, 64 KiB params, 16 MiB art caps (`plugin_data.rs:30,33`) | Use the shared record codec with `placement.records` and `data.document`. D59 reserves painted coverage for native mask nodes |
| Source stamps | none | Placement data of an effect on a placed image carries the image's source stamp; relinking marks it stale (D61) |
| Native format | Document version 3; container refuses newer | Document version 4; old app refuses with its existing error (`format/src/lib.rs:140`); saving down to 3 drops plugin placements after a warning |
| Renditions | none | Materialised geometry and painted pixels per plugin effect, written at save; used only by the rule of section 4 |
| SVG, PDF, EPS | Effects baked on export | Same; SVG writes plugin attributes as `data-` attributes when asked; PDF keeps ink names and overprint |
| Plugin store | none | `Scope::User` in the app profile and `Scope::Library` beside the local libraries (D65) |

Legacy records open as missing: a `plugin.<id>` effect row is read, shown with a "legacy plugin, not available"
badge, its geometry passes through, and it is kept on save until the user removes or replaces it. Legacy generated
art keeps its children. Nothing from the old system runs. Top-level unknown keys keep surviving through `extra`
(`lib.rs:332`); nested preservation inside effect rows is unverified, so work package 3 in section 9 round-trips one.

## 7. Required changes

### 7.1 Once in craft-libs

| # | Change | Files | Size | Unlocks | Proving test |
|---|---|---|---|---|---|
| C1 | `craft-geom` conversion between `PathData` and the `path segments` layout, with validation and the topology revision | `L/crates/geom/src/path.rs` | S | Every vector kind in every app | Property test: round trip is exact for random contours, closed and open |
| C2 | Shared plugin record codec | `L/crates/format` | M (shared) | Effect rows, generated art | Property test: unknown fields survive |
| C3 | Dynamic panel keys and placeholders in docking | `L/crates/ui-panels` | M (shared) | `ui.panel` | Relaunch without the provider keeps the place |

### 7.2 In VectorCraft

| # | Change | Files and modules | Size | Unlocks | Proving test |
|---|---|---|---|---|---|
| V1 | Adapter crate `vectorcraft-plugin-adapter`; offers `offers/vectorcraft.desktop.json` and `offers/vectorcraft.web.json` | `crates/plugin-adapter` (new) | M | Everything | Conformance suite; offer snapshot per target |
| V2 | Plugins window and install from file; assets routed to swatch, brush, symbol, style, preset, action, dictionary and font importers; `.craftlicence` import (D68); saved locations (D64) | `cmd/swatchlib.rs`, `brushlib.rs`, `symbollib.rs`, `stylelib.rs`, `actionset.rs`, `spelling.rs`, `fonts.rs`, menus | M | L0 | A code-free package of swatches, brushes, symbols, a font and an action set installs, appears in each library, uninstalls; documents keep the copied values |
| V3 | `vector.effect` in `apply_one` and `reshape`, row scope, `vector.segments`, instanced pieces, seed, pass-through on missing | `crates/effects/src/{geometry,reshape,params}.rs`, `crates/render` | M | Live vector effects | Same effect on object, fill row and stroke row gives the documented differences; compare a bounded dot pattern with Expand, then refuse 2,000,000 transforms without truncation |
| V4 | Painted `raster.effect` in the renderer chain with layout negotiation (RGBA, CMYKA, spot planes), outset declared by the plan | `crates/render/src/fx/*`, `crates/effects/src/raster.rs`, `crates/doc/src/inks.rs` | L | Painted effects | Glow at 72 and 300 ppi agrees after scaling; a CMYK document hands `Cmyka32f`; an entry that accepts only RGBA in a spot document is refused with an offer to convert |
| V5 | Cache identity: plugin effects in `stack_keys`, provider generation clears renderer caches | `crates/render/src/{renderer,stacked}.rs` | S | Correct redraws | Package update redraws; same-digest reinstall does not |
| V6 | `vector.generator` on `GeneratedArt` with placement records | `crates/doc/src/generated.rs`, `cmd/plugin_generated.rs` | M | Generated art | Edit parameters regenerates; missing entry keeps the art and refuses regenerate |
| V7 | `color.transform` on `colour values with space tag` and the recolour command | `crates/effects/src/adjust.rs`, `cmd/recolor.rs` | S | Colour plugins | CMYK, gray and spot values come back in their space or are refused |
| V8 | Common model, `vector`, `text`, `page`, `cad` read; topology revision on paths; typed ops; list edits; projection reads; history revision; `cx.pixels` and `cx.stats` over region renders | adapter `doc/`, `crates/engine/src/session/edit.rs`, `history.rs`, `crates/render/src/renderer.rs:560,602` | L | Panels, commands, tools, exporters | A stale part reference is refused; a failing op leaves document, selection and undo unchanged; a 3,000-row `tx.set_many` is one undo step |
| V9 | `exposure` on every `CommandSpec`; schema required for `edit`; plugin commands in CLI and MCP | `crates/engine/src/cmd.rs:143,304,438` | M | `command` | Same refusal from UI, CLI and MCP |
| V10 | `tool.pointer` with hover, ticks, part hits and app-state topics; `geometry.snap` per view region and revision | `crates/tools/src/{lib,input,context}.rs`, `crates/doc/src/hit.rs`, `guides/snap.rs`, `canvas/tool_adapter.rs` | L | Precision tools | Rotated view: anchors land in document space; hover between clicks draws a rubber band with no transaction; pointer motion over a cached region makes no provider call; cancel restores |
| V11 | Panels, inspectors, bound pages, host preview, passive overlays, handles, status through the kit; Libraries sources; remove the legacy panel renderer | `panel_docking.rs`, `panels/{appearance,properties,libraries}.rs`, `canvas/plugin_overlays.rs`, `dialogs.rs` | L | All View kinds | Mixed selection keeps rows; a designer page's OK commits one undo step; handles follow zoom and rotation |
| V12 | Hooks and Jobs on the kit (units, checkpoints, Resume); reject required `reactor@1` before activation, preflight `doc.checker` and `hook.check` | `plugin_events.rs` (replaced), `cmd/preflight.rs`, `panels/preflight.rs`, `cmd/fileio/action_batch.rs` | M | Observers, preflight, batches | A save veto blocks save from menu, shortcut, CLI and autosave; a paused batch resumes at its cursor |
| V13 | Importer and exporter registry through the kit with staged writes, one publication, receipts and warnings | `cmd/fileio/{importer,export,encode,screens,svg}.rs` | L | File formats | Cancel before publication leaves the folder unchanged. Refuse an import with one undeclared object in full |
| V14 | `element.object`, `element.field`, `element.chart` with stored-art fallback; chart file links refresh on Refresh (D88) | `crates/doc/src/node/{extras,attributes}.rs`, `cmd/graph.rs`, renderer, exporters | L | Plugin objects | Missing provider draws stored art; export uses it only by the rendition rule |
| V15 | Format version 4, placement records and blobs, legacy records read as missing | `crates/doc/src/{limits,appearance/layers,generated,plugin_data}.rs`, `crates/format` | M | Persistence | v3 file with `plugin.<id>` rows opens, saves, and keeps the rows; v4 file is refused by an old build |
| V16 | **Remove the legacy plugin system**: `crates/plugins` (Wasm ABI 1 on `wasmi`, `runtime: "js"` filters, loader, registry, safe mode), `cmd/plugin.rs`, `cmd/plugin_call.rs`, `plugin_events.rs`, `ui-egui` `plugin_panel.rs`, `plugin_overlays.rs`, `plugin_runs.rs`, `apps/vectorcraft-plugin-worker`, `apps/vectorcraft-web/src/plugin_workers.rs`, the `vectorcraft_plugins` calls in `crates/effects/src/params.rs:41,129,151,334,384,395`, and `docs/plugins.md` | listed | XL removal (about 24,000 lines) | One plugin system | No crate depends on `vectorcraft-plugins`; legacy fixtures open as missing |
| V17 | Port the example plugins to kit packages before V16 lands | `examples/` | M | Capability parity | Each old example has a kit package with the same output on its fixture |

**Scripting stays.** `script.run` (`.js`, `.mjs`, `.jsx`), `crates/js`, `crates/engine/src/script` and script
palettes are the app's user automation, not a plugin system: a user runs their own script with the app's command
surface. They are kept; script programs wait for O4 (D94). What moves to the kit is every packaged, installed
extension: `runtime: "js"` filter packages go with V16, and startup scripts that act as installed observers become
`hook.event` entries in a package.

Estimate: adapter about 2,400 lines against `adapter.lines` (2,500); app edits about 7,500 lines; removal about 24,000
lines.

### 7.3 Where the revision 2 seams land

[adapter.md §3.1](../adapter.md#31-helpers) lists the seams revision 2 adds. Seams VectorCraft does not need: inference
(D66), motion and expressions (D70, D71), render queue (D72), `catalog` (D73), temporal reads and simulation (D82,
D83), nesting (D84), audio (D85, D86), widgets and shows (D87), tables (D89) and D80 raw, selection and mask inputs. The D111 source point is offered.

| Seam | Level | VectorCraft module or type | Work |
|---|---|---|---|
| Paged reads and list edits (D57) | L2 | adapter `doc/` over the node tree; `Session::edit` | Projection encoding of nodes and appearance rows; `tx.set_many` lowered to one staged edit |
| Job units (D58, D106) | L2 | `cmd/fileio/action_batch.rs:202`; `ui-egui/src/export_progress.rs` | Units commit into one undo group per run; cursor saved per run; Resume in the progress view |
| Placement data, blobs and stamps (D59–D61) | L1 | `Effect.placement`, `GeneratedArt`, `NodeExtras`; managed store in the v4 container | Per-document accounting; image source stamp from `links.rs`; relink marks stale |
| Memory (D62) | L1 | `render/src/threads.rs` executors; web workers | Declared memory counted against the app pool |
| Picked files and saved locations (D63, D64) | L2 | `cmd/fileio/importer.rs`, `cmd/variablecmds.rs`, export destinations | Pickers return broker handles; data sets and export presets store location names |
| Scoped store (D65) | L2 | app profile for `Scope::User`; library folder for `Scope::Library` | Mount sizes, prompts and Clear in the Plugins window |
| Licences (D68) | L0 | Plugins window of V2 | `.craftlicence` import and display |
| Plans and publication (D75, D76) | L2 | `cmd/fileio/{export,screens}.rs`; `crates/cut` | `FamilyPlan::Placement(vector::Placement)` previewed and committed for cut layouts; receipts per file |
| Large pixels (D77) | L2 | painted-effect surfaces | Use tile writers for raster results. Withhold mask painting until the host binds a native target per texture, scoped edits and a coverage input |
| Bound pages and host preview (D78, D102) | L2 | Appearance row Edit (`panels/appearance.rs:458`); canvas | Pair page and canvas state; render `PreviewSource::{Placement, Entry}` through the region renderer |
| Evaluated pixels and statistics (D79) | L2 | `renderer.rs:560,602`; separation path in `inks.rs` | Isolated region renders at a scale; ink coverage and histograms as `cx.stats` |
| Tools (D81) | L2 | `crates/tools/src/input.rs` (`PointerEvent::Move` becomes `Hover` when no button is down); `doc/src/hit.rs` gains part hits from `direct.rs` | One part hit-test for native and plugin tools; ticks from the frame clock |
| Data links (D88) | L3 | `cmd/graph.rs`, `doc/src/variables.rs` | Chart and data-set file links refresh on Refresh or through a saved location; none through transfer (check X9) |
| Fonts (D91) | L2 | `cmd/fonts.rs` | `cx.fonts()` over installed, bundled and package fonts: matching, metrics, glyph outlines |
| External edit (D92) | L2 | `ui-egui/src/original_editor.rs` | Edit Original is the host action; a plugin names a file type and a mode |
| Colour layouts (D93) | L1 | `crates/doc/src/inks.rs`, `effects/src/raster.rs` | Layout negotiation and refusal; ink names on element paint |
| Macros (D94) | L0 | `cmd/actionset.rs` | Typed stops and conditions |
| Small operations (D98) | L2 | `menus/model.rs` user buttons; `newdoc.rs` | Button bound to a command with arguments; new-document destination for exporters and generators |
| `FilePreview` (D104) | L2 | `thumb_worker.rs`, `apps/vectorcraft-thumbnail-handler` | One trait for Place, Libraries and the OS handler |
| Offers (D95, D105) | L1 | adapter | Desktop and web offer files from the typed builder |

## 8. Coverage

### 8.1 Reference plugins

Compute: V vector effect in the guest, G graph, K kernel, H host geometry through app commands. API: common, vector
(family), text, page, cmd (app commands). Level identifies the first proposed binding for the listed slice. For the full tasks see the
[100 workflow checks](../needs/checks/vector-workflows.md). Session selection and geometry reads
also require scoped `document.read`. Checker fixes need `document.propose`.

| Ref | Reference | Kinds | Compute | API | Permissions | Level |
|---|---|---|---|---|---|---|
| VC097 | Compose repeat swatches | `command` and preview | V | native swatch write missing | `document.edit` | L2 partial |
| VC043 | Technical symbol packs | `asset.template` (symbols) | none | none | none | L0 |
| VC005 | Phantasm colour and halftone | `vector.effect`, `color.transform` | V | none | none | L1 |
| VC098 | Vector halftone | `vector.effect` with D111 input and painted pieces | V | none | none | L1 within budgets |
| VC009 | Stipple dots | `vector.effect` with D111 input and instances | V | none | none | L1 partial |
| VC022 | Live offset | `vector.effect` | V | none | none | L1 |
| VC034 | Trail and tiling effects | `vector.effect` | V | none | none | L1 |
| VC096 | Scatter path copies | `vector.generator` | V | native symbol references missing | none | L1 partial |
| VC057 | Dynamic barcodes | `vector.generator` | V | none | none | L1 |
| VC080 | EAN-13 maker | `vector.generator` | V | none | none | L1 |
| VC044 | Repeat pattern builder | `vector.generator`, `ui.panel` | V | vector | `document.edit` | L2 |
| VC001 | Contour snapping and rotation | `tool.pointer`, `geometry.snap` | V | vector | `document.edit` | L2 |
| VC002 | Pressure sketching with trim | `tool.pointer` | V + H | vector | `document.edit` | L2 |
| VC003 | Pen with handle constraints | `tool.pointer` with hover and part hits | V | vector | `document.edit` | L2 |
| VC008 | Push reshape | `tool.pointer` | V | vector | `document.edit` | L2 |
| VC010 | Drag effect controls | `interact@1` on the effect | none | common | none | L1 |
| VC011 | Tangent and arc construction | `tool.pointer`, `geometry.snap` | V | vector | `document.edit` | L2 |
| VC014 | Anchor slide and live corners | `tool.pointer` with `Part::Anchor`, `ui.inspector` | V | vector | `document.edit` | L2 |
| VC015 | Width brushing | `tool.pointer` | V | vector (stroke profile) | `document.edit` | L2 |
| VC012 | Paint one texture mask | `tool.pointer`, `raster.effect` | G | missing native target per texture | require scoped document edits and separately authorize external texture reads | Partial · whole-texture opacity only |
| VC013 | Path repair | `command`, `doc.checker` | V + H | vector, cmd | `document.edit` | L2 |
| VC017 | Ink coverage check | `doc.checker` | `cx.stats` per plate | common, page | `document.read`, `media.read` | L2 |
| VC018 | Find and replace art | `ui.panel` | none | common, cmd `symbol.replace` | `document.edit` | L2 |
| VC026 | Swipe cut | `tool.pointer` | V | vector | `document.edit` | L2 |
| VC031 | Text round trip | `command`, `ui.panel` | none | text | `files`, `document.edit` | L2 |
| VC035 | Grid guides | `ui.panel` | none | page, common | `document.edit` | L2 |
| VC041 | DXF exchange | `io.importer`, `io.exporter` | K | vector, page | `files` | L2 |
| VC061 | Production PDF import | `io.importer` | K | vector, text | `files` | L2 |
| VC062 | Packaging preflight | `doc.checker`, `hook.check` | K | common, page print facts | `document.read`, `document.propose` | L2 |
| VC065 | White underprint | `command` | V + H | vector, cmd `object.pathfinder.unite`, `path.offsetPath` | `document.edit` | L2 |
| VC070 | Trapping | `command`, `job` | V + H | vector | `document.edit` | L2 |
| VC066 | Variable data versions | `data.connector`, `job` | none | common, cmd `dataset.select` | `files`, `document.edit` | L2 |
| VC081 | Cut layout with registration | `io.exporter`, `job`, `FamilyPlan::Placement` | K | vector, page | `files` | L2 |
| VC087 | HP-GL plotter output | `io.exporter` | K | vector | `files` | L2 |
| VC088 | GIS map making | `io.importer`, `element.field`, `ui.panel` | K | vector, common | `files`, `document.edit` | L3 |
| VC039 | Associative dimensions | `element.object`, `tool.pointer` | V | vector, cad | `document.edit` | L3 |
| VC091 | Data-driven charts | `element.chart`, `data.connector` | V | common | `files` for local data, host-owned binding | L3 with loss for insertion and guest mark edits |
| VC072 | Carton preview | `ui.panel` with a host preview | G | vector, page | `document.read` | L2 with loss: no fold in 3D |
| VC093 | Surface mock-up handoff | reviewed transfer | none | page | `transfer`, `files` | L3 partial, receiver preview unproved |

VC099 (optimised SVG export) is removed from the reference list: the check found it built in.

### 8.2 The checked rows

The counts below cover the 18 Illustrator rows (T01–T18) of [needs/vector-fig.md](../needs/vector-fig.md) §3 as
retested in [needs/checks/vector-fig.md](../needs/checks/vector-fig.md) §4. The Figma rows (T19–T35) are counted in
[figcraft.md](figcraft.md). The earlier table that counted all 100 inventory rows buildable or partial is withdrawn:
the [inventory review](../needs/checks/vector-workflows.md) identifies tests and outstanding calls for those rows separately.

| | Buildable | With a stated loss | Blocked |
|---|---:|---:|---:|
| After the check | 2 | 13 | 3 |
| After revision 2 | 7 | 8 | 3 |
| Pass 10 | 5 | 10 | 3 |
| Pass 20 | 4 | 11 | 3 |

| T | Product | Check → revision 2 → latest review where changed | Current route | Loss that remains |
|---|---|---|---|---|
| T01 | VectorScribe | L → L | D137 explicit anchor and segment picks | No durable multi-handle selection between tools |
| T02 | DynamicSketch | B → B | D137 fit and trim two captured paths with width profiles in one draft | |
| T03 | Stipplism | L → L | D111 samples a placed photo and repeats a path | Grouped symbols and exact clipping to prior effects are outside this input |
| T04 | Phantasm | L → L | D93 ink names and D111 sampled colour | Distinct paints consume separate sources. No composited plate proof or backdrop read |
| T05 | ColliderScribe | L → B | Tool solves contact on the captured transformed contours, uses D81 hover between gestures and rechecks both contours on release | |
| T06 | Texturino | L → B → L | Texture and overall opacity on a painted path | D59 requires native painted masks. No per-texture brush target or mask input. Own data cannot confer either |
| T07 | InkScribe | L → B | D81 hover, D137 sole selected open endpoint | |
| T08 | VectorFirstAid | L → B → L | Known glyph outlines and scoped path repairs | No enumeration with Unicode candidates or verified editable point-text reconstruction |
| T09 | Autosaviour | X → X | | No in-place save for plugins; reminders only |
| T10 | CADtools | L → L | D81 part hits, scale ratio in section 3 | A dimension attached to a point does not survive an anchor inserted before it: topology changes refuse, not remap |
| T11 | DeskPack | L → L | D79 separation statistics, D93, D76 | Textured folding needs panel adjacency and a bound textured scene. Server jobs need network (D67) |
| T12 | SymmetryWorks | L → L | `vector.segments` instanced output | A motif with text or an image cannot stay linked through path copies |
| T13 | AxoTools | B → B | Project selected art and constrain lines to the chosen axes | |
| T14 | Fontself | L → L | D91 | A font drawn in the document is not usable by native type until the user installs the exported file |
| T15 | Pantone Connect | X → X | | Licensed live books need network (D67) |
| T16 | Batch exporter | L → B → L | D79 isolated raster and D76 receipts | No admitted isolated vector source for layered SVG or PDF output |
| T17 | Datylon | L → L | D88 file links and a bound chart rendition | No guest chart insertion or keyed mark editing under D182. Online refresh needs network |
| T18 | creold scripts | X → X | | User scripts wait for O4 (D94) |

Every verdict is on paper. No tool has been timed against the 8 ms update turn, and no instanced output has been
rendered.

### 8.3 Recommended inventory additions

From [needs/GAPS.md §6](../needs/GAPS.md#6-inventory-additions).

| Product | Why |
|---|---|
| Pantone Connect | Licensed colour books; Blocked until the network phase |
| A script collection | User scripts and O4 |
| A batch layer exporter | Isolated renders at each scale and receipts (D76, D79) |
| Hot Door Control | Alignment and layout tools with hover and part hits |
| An AI vectoriser | A model-based trace; not offered here (no `inference@1`), so a kernel Job with a stated loss |

Flags: VC051, VC090 and VC095–VC097 are doubtful; VC099 is built in.

## 9. First work packages

Ordered. Each closes with the proof named. EffectCraft's adapter comes first in the suite; VectorCraft reuses its
`raster.effect` driver, `ParamBridge`, `Guarded` sinks and publication journal, the bound-page and `Preview`
machinery, Job units, the conformance suite, and the `lumen-glow` package as its first painted fixture. The
`path segments` conversion (C1) is shared with FigCraft and EffectCraft shape paths.

| # | Package | Closing proof |
|---|---|---|
| 1 | V15 preservation and prior-reader tests before L0, then C1, V1, V2 | Old builds refuse v4. Preserve v3 legacy rows. Check path round trips, offers per target and code-free assets in each library |
| 2 | V4, V5 with `lumen-glow` as a painted effect | Use the port's EC bytes at 72 and 300 ppi and compare after scaling. Test `Cmyka32f` with a compatible entry. Refuse an RGBA-only entry without an approved conversion |
| 3 | V3 and the V15 live record tests for offset (VC022) and a stipple with instanced output | Missing provider passes through with a badge; a legacy `plugin.<id>` row in the same file is kept; an old build refuses v4 |
| 4 | V6, V14: barcode generator (VC057) | Parameters regenerate; stored art is the fallback; export blocks or substitutes by the rendition rule |
| 5 | V10: tangent arc tool (VC011) with a snap provider, and a pen with hover (T07) | No provider call while the pointer moves over a cached region; hover draws a preview with no transaction; one undo step per gesture |
| 6 | V8, V12: packaging preflight with white underprint (VC062, VC065) | Apply All over 3,000 objects is one undo step; a save veto holds across every save entry point |
| 7 | V13: batch layer exporter (T16) | Render at 1× and 2×. Cancel `Publish::PerItem` and retain completed artboards with both receipts. Fail the last move under `AllOrNone`. Restore owned targets and preserve any external replacement |
| 8 | V16, V17: remove the legacy system after the ports | No crate depends on `vectorcraft-plugins`; each ported example matches its old output on its fixture |

## 10. Risks and open questions

1. **Removal size.** Recommend one cutover release. Prove V17 parity in a separate
   candidate before V16. Repeat after removal. Hold the release on any missing port
   or residual registration. Never enable both loaders in the shipping build.
2. **`.jsx` and `script.run`.** Retain only user automation outside the plugin path.
   O4 proposes a later interpreter. It supplies no core replacement for a scripted
   extension. Keep unported extension behavior on the retirement ledger.
3. **Painted effect cost.** A float round trip per painted object per frame. Measure frame time on a 2,000-object
   document with 100 painted plugin effects against built-in glow; cache by content if over 10 %.
4. **Instanced output.** Halftone and stipple outputs reach millions of copies. Measure render time against copy
   count with one prepared path and qualify the per-target work limit before offering instancing.
5. **Snap candidates.** A provider is asked per view region and revision. Measure host hit-test time per sample with
   three providers at `snap.items` (4,096) each against the 8 ms update turn, and provider rebuilds per pan and zoom.
6. **CMYK and spot layouts.** Rendering spot planes for a painted effect needs the separation path inside the
   renderer. Measure its cost per object before V4 offers `Layout::Spot(n)` beyond fixtures.
7. **Nested unknown fields.** Effect-row preservation in an older app is unverified. Round-trip test before V15.
8. **Web.** The legacy system already runs on web workers. Measure that kit worker lanes keep effect previews
   interactive on web before V16 removes the old path there.
