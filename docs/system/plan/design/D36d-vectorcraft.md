# D36d · Portability probe: VectorCraft

> **Integrator note (Fable, 15 December 2026).** Task SUP-V (Sol 6.2 High, Archbox), written 07:34 UTC. Independent
> probe of the shared contract against VectorCraft `c1f389a794fb`, with FigCraft and EffectCraft path models compared.
> Checked on receipt: no private paths, line lengths, links. The probe did not see the common-foundation draft (D35),
> by design. **Delivered, not accepted.** Findings are tracked in the [register](LIMITS.md); dispatch is in the
> [queue](QUEUE.md).

15 December 2026 · task SUP-V · VectorCraft pin c1f389a794fb ·
independent probe, not reviewed; source reading and arithmetic only.

The comparison pins matched: FigCraft 8d48f538bf07, EffectCraft 212e73e0a0af, PhotoCraft f488dbacd4bb.
Design citations refer to plugins-home commit 946c1c9. Dates, pins, versions and line numbers are identifiers.
Numeric measurements below are arithmetic or labeled estimates. Source observations cover native and legacy behavior.
The kit remains a design.

## The editor at the pin

- The native document holds ordered layers, artboards, units, symbols, color mode and raster-effect PPI.
  Nodes carry an ID, visibility, locks, opacity, blend and shared appearance. Layers and groups carry child nodes
  and clipping. Each artboard has its own ID and rectangle plus print/export settings. Artboards frame a common
  canvas and do not own an independent tree. Path has a fill rule and optional live shape, while Compound owns
  children plus a shared rule. Live rectangle, ellipse and polygon state can regenerate the editable path.
  plugins-vectorcraft/crates/doc/src/lib.rs:189, plugins-vectorcraft/crates/doc/src/node.rs:63,
  plugins-vectorcraft/crates/doc/src/node/kind.rs:32, plugins-vectorcraft/crates/doc/src/artboard.rs:4,
  plugins-vectorcraft/crates/doc/src/node/live_shape.rs:7.
- VectorCraft pins craft-geom at d23a0791497bb. Its PathData holds ordered SubPath contours. Adjacent anchors
  delimit a cubic and the closed flag adds the closing edge. Points and both handles are absolute binary64
  coordinates in document points, y down. Straight segments use collapsed handles. Native transforms move
  geometry and paint together. Symbol instances are an explicit affine exception to the general node layout.
  plugins-vectorcraft/Cargo.toml:60, plugins-craft-libs/crates/geom/src/path.rs:34, :335, :360, :371, :686
  (dependency source at d23a0791497bb), plugins-vectorcraft/crates/doc/src/units.rs:7,
  plugins-vectorcraft/crates/doc/src/node/kind.rs:59, plugins-vectorcraft/crates/doc/src/pattern.rs:427.
- Node IDs identify path objects. In-place coordinate moves preserve the ID and indices. Selection stores
  anchor and segment parts as contour/index pairs under that ID. Insertion splits and shifts indices, reversal
  reorders them, and booleans can split, fuse or erase edges. A destructive Pathfinder constructs fresh path,
  compound and child IDs and replaces operands. Live compound shapes keep operand nodes and combine their
  evaluated leaves with member modes. Their computed boundary can change topology while the group ID survives.
  A topology epoch can reject stale edits. Persistent correspondence across arbitrary booleans has no native
  representation. Undo can restore the old document and selection exactly.
  plugins-vectorcraft/crates/doc/src/document.rs:287, plugins-vectorcraft/crates/doc/src/selection.rs:12,
  plugins-vectorcraft/crates/tools/src/direct.rs:678, plugins-craft-libs/crates/geom/src/path.rs:412, :602
  (dependency pin), plugins-vectorcraft/crates/engine/src/cmd/pathops.rs:524, :1111, :1360,
  plugins-vectorcraft/crates/doc/src/compound_shape.rs:13, plugins-vectorcraft/crates/effects/src/group.rs:416.
- Symbols name definition art. Instances store a symbol key and affine; dynamic overrides select definition parts
  by child path and override paint and compositing fields. Native part addresses are distinct from placement IDs.
  Text keeps content and styled runs with point, area or on-path layout. On-path text owns its baseline geometry,
  and layout shapes glyphs along it. Create Outlines is a deliberate conversion. Appearance has ordered fill and
  stroke rows, width/profile, paints and local effects, plus object effects. Paint supports gradients and pattern
  references; gradients retain stops and mapping; pattern definitions own tile art.
  plugins-vectorcraft/crates/doc/src/records.rs:189, plugins-vectorcraft/crates/doc/src/symbol_overrides.rs:20,
  plugins-vectorcraft/crates/doc/src/text.rs:58, plugins-vectorcraft/crates/doc/src/text/runs.rs:90,
  plugins-vectorcraft/crates/text/src/layout/on_path.rs:1, plugins-vectorcraft/crates/engine/src/cmd/typecmd.rs:700,
  plugins-vectorcraft/crates/doc/src/appearance.rs:23, :97, :264,
  plugins-vectorcraft/crates/doc/src/appearance/layers.rs:7, :37, :64,
  plugins-vectorcraft/crates/color/src/lib.rs:399, plugins-vectorcraft/crates/color/src/gradient.rs:430,
  plugins-vectorcraft/crates/doc/src/pattern.rs:188.
- Authored node geometry and appearance rows survive evaluation. Geometry effects transform transient paths,
  carry gradient mapping and check output against a geometry budget. Native group effects and reshaping can
  evaluate container members, type or symbols. Native Rasterize can stage a path into an image with placement
  maps. Painted stages draw a surface at document raster-effect PPI and retain a view-dependent presentation.
  Legacy Wasm live effects already enter the geometry walk and can return painted pieces and overlays.
  The old path-only branch can pass input through when the guest result is missing. Generated art stores native
  children with a recipe/hash for regeneration. These are native and legacy capabilities.
  plugins-vectorcraft/crates/effects/src/geometry.rs:384, :504, :543, :573,
  plugins-vectorcraft/crates/effects/src/group.rs:603, plugins-vectorcraft/crates/effects/src/reshape.rs:239,
  plugins-vectorcraft/crates/render/src/fx/renderer.rs:379, :424, :480,
  plugins-vectorcraft/crates/render/src/fx/raster.rs:60, :351,
  plugins-vectorcraft/crates/plugins/src/effect.rs:406, :423,
  plugins-vectorcraft/crates/doc/src/generated.rs:56, :185.
- End-to-end canvas: the UI render worker takes a document/view snapshot and runs inside the legacy deferral
  scope. Its canvas job selects whole-frame/patch rendering. Renderer builds the view transform, traverses
  visible nodes and stacks, dispatches live objects and appearance, and submits paths to the Vello CPU context.
  The resulting display words go back to canvas. Rasterization has a device transform, regular fills submit
  Bézier paths, and gradient meshes explicitly subdivide into quads with a view-dependent level. Stroke outlines,
  raster effects, retained frames and stacks have separate caches. Renderer observes legacy registry/deferred
  changes, and mesh and stacked work also depend on geometry/style and presentation inputs.
  plugins-vectorcraft/crates/ui-egui/src/render_worker.rs:65,
  plugins-vectorcraft/crates/ui-egui/src/canvas/raster.rs:361,
  plugins-vectorcraft/crates/render/src/renderer.rs:197, :249, :1069,
  plugins-vectorcraft/crates/render/src/renderer/nodes.rs:351, :654, :665,
  plugins-vectorcraft/crates/render/src/renderer/paint.rs:71, :195,
  plugins-vectorcraft/crates/render/src/live.rs:142, :564, :652,
  plugins-vectorcraft/crates/render/src/stroke.rs:1, plugins-vectorcraft/crates/render/src/stacked.rs:52.
- Edits run through Session::edit and restore document and selection on failure. Interaction begin/commit/cancel
  holds the original document/selection and defers the history entry. History stores authored state, so a
  later live render or local registry toggle has a different lifetime. SavePlan/SaveJob capture a document,
  choose encoder and complete save against session state. Native format uses a versioned carrier with a
  newer-file refusal. Recovery separately snapshots eligible dirty documents, writes atomic copies with
  separately managed image data and reopens through the native decoder. Save/recovery need explicit rules
  for placement blobs, frozen art, old readers and unknown payloads.
  plugins-vectorcraft/crates/engine/src/session/edit.rs:160, :177, :899, :1143, :1308,
  plugins-vectorcraft/crates/engine/src/history.rs:11,
  plugins-vectorcraft/crates/engine/src/cmd/fileio/save.rs:951, :1066, :1212, :1305,
  plugins-vectorcraft/crates/format/src/lib.rs:140, :388, :401,
  plugins-vectorcraft/crates/engine/src/cmd/recovery.rs:492, :1044, :1147, :1280, :1529.
- Open/Place use detection and distinct placement paths. Open routes SVG/SVGZ to the SVG importer, PDF to
  page/content import or an editable attachment, and raster to image decode and native image nodes. The
  common export dispatch chooses per-format writers. SVG writes vector markup and supported filters,
  materializes unsupported pixel stages, and can carry an editable attachment. PDF uses its own structural
  emitter and flattening preparation, with raster-effect loss warnings in the emitter. Raster exports render
  artboards at a chosen scale and encode pixels. Export for Screens and print have separate call sites.
  plugins-vectorcraft/crates/engine/src/cmd/fileio/load.rs:493, :534, :555, :717, :1752,
  plugins-vectorcraft/crates/engine/src/cmd/fileio/importer.rs:209,
  plugins-vectorcraft/crates/engine/src/cmd/fileio/encode.rs:1197, :1232, :1255, :1296,
  plugins-vectorcraft/crates/engine/src/cmd/fileio/svg.rs:207, :222,
  plugins-vectorcraft/crates/svg/src/export/nodes.rs:941,
  plugins-vectorcraft/crates/engine/src/cmd/fileio/pdf.rs:525,
  plugins-vectorcraft/crates/engine/src/cmd/rasterfx.rs:1185,
  plugins-vectorcraft/crates/pdf/src/export/paint.rs:270,
  plugins-vectorcraft/crates/engine/src/cmd/fileio/screens.rs:1372, plugins-vectorcraft/crates/ui-egui/src/print.rs:619.
- CommandSpec handles IDs, UI metadata, schemas, validation, dispatch and journal behavior. MCP lists and invokes
  engine commands and sends native tool events. CLI can serve MCP on stdio. Script automation has scoped local
  file access, JS source/files, script checks, startup scripts and palettes. Separately, installed legacy
  packages support filter, effect, importer, exporter, generator and panel manifest kinds, Wasm via wasmi,
  JS for filters, observers, overlays, storage, guarded host calls and safe mode. Desktop worker and page-worker
  machinery exist. These entry points do not demonstrate a new package, contract tool or shared runner.
  plugins-vectorcraft/crates/engine/src/cmd.rs:148, :357, plugins-vectorcraft/crates/mcp/src/tools/dispatch.rs:58,
  plugins-vectorcraft/apps/vectorcraft-cli/src/main.rs:421, plugins-vectorcraft/crates/engine/src/cmd/scripts.rs:31,
  :139, :471,
  plugins-vectorcraft/crates/ui-egui/src/script_palettes.rs:1,
  plugins-vectorcraft/crates/plugins/src/manifest.rs:230, :1022,
  plugins-vectorcraft/crates/plugins/src/runtime.rs:1, plugins-vectorcraft/crates/plugins/src/js.rs:39,
  plugins-vectorcraft/crates/plugins/src/registry.rs:116, :220,
  plugins-vectorcraft/crates/engine/src/plugin_events.rs:41, plugins-vectorcraft/apps/vectorcraft-web/src/web.rs:552.

## Earlier host chapter audit

Line bands below refer to docs/system/apps/vectorcraft.md at 946c1c9. **T** still true, **C** changed or corrected,
**NF** not found as a current source capability. NF on a proposal credits its native seam only. Market comparisons
and product counts have no source test in this brief.

| Lines | Verdict at the pins |
|---|---|
| 12–22 | T vector editor and legacy Wasm/JS. C source/dependency pins. NF suite superlative, full parity. |
| 28–32 | T crate/app list, worker size (arithmetic 37 lines), versions, web workers. C dependency revisions. |
| 33 | T CommandSpec. C declaration at plugins-vectorcraft/crates/engine/src/cmd.rs:148. NF exact command tally. |
| 34–36 | T model, node kinds, cubic data. C dependency pin and instance-affine exception. |
| 37–40 | T body and tool hits, point snap, units, color/inks/profiles. NF common provider cache. |
| 41–43 | T appearance, effects, seed, CPU rendering. C include legacy pieces and deferral/cache behavior. |
| 44–46 | T libraries, preflight, fonts. Native files cited below. |
| 47–48 | T rollback/grouping and native version identifier v3. C edit/save anchors moved. |
| 49–51 | T kinds, runtimes, scripting. C arithmetic plugin.rs 2,687 lines and plugin_call.rs 1,173 lines. |
| 53–55 | T point/cubic and CPU art. C exact conversion for subset only. NF qualified borrowed GPU. |
| 59–85 | NF kit vector/raster/color, tool/snap, command/job, events/checks/timers, source/connectors/IO offers. |
| 86–104 | NF kit previews, UI/element/asset slots including shaders. T native and legacy attach points only. |
| 106–124 | T still host, vector brushes, native 3D. NF named offer/refusal, stage stamp, transfer/part binding. |
| 128–145 | NF extension/offer decisions, incremental checks, snap/input grants and local source binding. |
| 151–186 | T native document and dimension scale. NF doc-wide ratio API, topology handles and family offers. |
| 188–218 | T commands, session, appearance. NF paging, typed/placement edits, stable rows and grant-aware recheck. |
| 222–246 | T native parts, widths, region/ink renders. NF shared selection/width/pixel/stat/preview contracts. |
| 250–268 | T registry and legacy reviewed calls. C first legacy view can run/defer effects. NF kit exposure. |
| 274–306 | T stack/generated seams. C legacy painted output exists. NF kit layout/read/caps/instancing/seed. |
| 310–331 | T RGBA8 canvas, doc PPI. NF common float/process/spot negotiation, GPU and pool. |
| 335–341 | T render, generated art and snapping. C legacy caching/invalidation exists. NF complete key/relink proof. |
| 345–356 | C writer paths diverge and can omit effects. NF common fallback, final badges and receipts. |
| 362–376 | T native UI/scripting/panels/web seams. C no-button Move exists. NF common picks, snaps, ticks and UI. |
| 382–395 | T legacy rows, pluginData, stored children, top-level unknowns. C legacy store and export loss. |
| 382–395 | NF carrier migration, inert legacy cutover, managed renditions and nested byte preservation. |
| 401–427 | NF C1–C3 and V1–V17 delivered. C include legacy painted/deferral seams in migration. |
| 429–435 | T user scripting. NF proposed cutover, policies and sizes as delivered results. |
| 440–465 | NF all named revision seams and offer/platform decisions as kit capabilities. |
| 469–570 | NF each workflow grade and tally as a working capability. T built-in SVG optimization is native. |
| 574–608 | NF all ordered work and risk closures. T the code shows the named risk areas remain relevant. |

Native review anchors for the chapter's ancillary seams: local libraries and preflight at
plugins-vectorcraft/crates/ui-egui/src/panels/libraries.rs:1,
plugins-vectorcraft/crates/engine/src/cmd/preflight.rs:1,
fonts at plugins-vectorcraft/crates/engine/src/cmd/fonts.rs:1, scale and inks at
plugins-vectorcraft/crates/doc/src/lib.rs:189 and plugins-vectorcraft/crates/doc/src/inks.rs:1,
dimension scale is in plugins-vectorcraft/crates/doc/src/dimension.rs:202; legacy app-level data at
plugins-vectorcraft/crates/doc/src/plugin_data.rs:15, UI dock and passive overlay at
plugins-vectorcraft/crates/ui-egui/src/panel_docking.rs:130,
plugins-vectorcraft/crates/ui-egui/src/canvas/plugin_overlays.rs:1.

## Contract classification

Classifies fit of each listed seam, including any prerequisite profile generalization. A = shared as is,
P = shared through a profile, D = adapter work, N = native change, Ø = not applicable, X = cannot host.
Arithmetic tally: A 4, P 7, D 6, N 6, Ø 1, X 2 (26 seams). A rows describe reusable design invariants.
D estimates cover binding glue; patch totals also include projection and integration work.

- **Lifecycle and cancellation [A].** D04:31 "Recheck grant generation, occurrence still present with the same pin" and
  "Then hand over once".
- **Undo boundary [A].** D04:51 "A published change is one host transaction and one undo step."
- **Immutable queued jobs [A].** D04:39–41 "Editing the live document does not cancel an export the user deliberately
  queued."
- **Permission identity [A].** D19:232 "Content identity conveys no authority." D04:37–38 "cache lookup, cache
  insertion, device submission and publication."
- **Package availability [D].** Estimate 180 lines. Bind local install, exact pins, scoped reads and entry grants.
- **Entry kinds [D].** Estimate 230 lines. Bind vector/generator/raster, commands, views, tools, jobs and IO.
- **Structurals and read stages [P].** D04:27 resolves "which picture, from which decode". Profile adds static geometry,
  prefix/crop and typed dependencies.
- **Format and units [P].** D04:25 requires region/scale/layout. Profile defines contours and paint/order/units
  independent of the output grid.
- **Static basis [P].** D04:25–27 fixes effect time. Profile resolves a captured static revision without a clock.
- **Temporal frames, transitions and motion modifier [Ø].** Static revision only. Withhold SDK §5.7's animated units.
- **Geometry result and stack [N].** Add typed geometry and ordered painted output to a common driver and VectorCraft's
  appearance interpreter.
- **Raster stage input/output [P].** D04:25, :30 sees consumer tiles. Profile separates effect PPI from export DPI.
- **Native placement identity [N].** Add stable row/placement IDs, occurrence paths, topology epoch and high-water.
- **Persistence, autosave, recovery [N].** Add carrier floor, opaque records, managed renditions and closure walker to
  primary, recovery and native-copy writers.
- **Saved dependency form [P].** D19:149 requires source range and time map. Profile stamps a typed static input and
  owner, crop, closure and stage.
- **Canvas, thumbnails and fast paths [N].** Carry evaluation and authority through live view, patches, display reuse,
  regions, previews and isolated thumbs.
- **Structural writers and print [N].** Guard structural and print inputs. Refuse unsupported slots before writing.
- **Raster sinks and imports [D].** Estimate 300 lines. Bind file handles, renderer, staged output and import drafts.
- **Views and panel session [D].** Estimate 280 lines. Bind controls, docking, inspector and review UI.
- **Path tools and snapping [N].** Expose checked native part picks, host keyboard actions and draft/edit handoff with
  target epoch and stage.
- **Jobs, status, progress and adoption [D].** Estimate 210 lines. Bind per-unit cancellation, snapshot/choice and
progress to session.
- **Runtime placement [D].** Estimate 190 lines. Bind a qualified worker per target. Desktop has an empty entitlement
plist;
  qualify D04's signed runner for desktop and a separate worker for web.
  plugins-vectorcraft/packaging/macos/entitlements.plist:7.
- **Geometry resource admission [P].** D04:28–30 counts sample identity, devices and tiles. Profile caps vertices,
  output segments and topology work.
- **Receipt coverage [P].** D04:30, :62 and D19:277–281 speak of tile/final coverage. Profile keys ordered semantic
  output and any pixel islands.
- **Network connectors or remote execution [X].** Policy. Local execution and no guest network.
- **Shader-only execution on CPU/CLI [X].** Resource mismatch. Native Vello gives no guest device lease.

D13a:16–40 and :66–84 make the read dependency plane-like even for `Current` and `Still`. Keep declare/resolve/lease,
replace the assumed clock/grid/support with tagged artifact dependencies. D19:122–152 lets a slot constrain its
bindings but its raster premise, typed source stamps and rendition coverage leave a vector result under-specified.
D15:119 and :168 use pixels and MarkId. SDK §5.4 and kinds §2.3 sketch path buffers; SDK §7.3 bounds atomic drafts.
Wire them into D04/D19 and give picks native part identity. LIMITS L-027 and L-034 expose both gaps.

### Consumer and writer dispositions

- **Driver**, canvas normal/zoom/rotated, patch and kept surface, outline for evaluated geometry, selection/layer
  thumbnails, paint/statistics proof and post-stage picks. Each gets a typed demand. Label source-only edit handles
  and raw placed-image/file previews as **source scope**. Mark pending display only. An evaluated bounds, boolean,
  hit or derived edit must wait or fail on unresolved geometry; a stale canvas may remain marked.
  plugins-vectorcraft/crates/ui-egui/src/canvas/raster.rs:361, :1047, :1190,
  plugins-vectorcraft/crates/ui-egui/src/panels/layers/thumbs.rs:1,
  plugins-vectorcraft/crates/render/src/renderer.rs:719, :740, :990,
  plugins-vectorcraft/crates/doc/src/hit.rs:661, :675.
- **Driver** for a qualified artboard/native preview, and **frozen** for a validated embedded historical thumbnail.
  Any OS thumbnail invocation without exact package authority may use that stamped historical artifact or **refuse**
  live output. Distinguish that from draft view. The thumbnail handler calls CLI and Quick Look can load embedded
  art. Native saves, templates, recovery, copy and editable attachments are structural preservation even when the
  accompanying preview is unavailable. Copy duplicate IDs once and retain opaque closure or refuse the subset.
  plugins-vectorcraft/apps/vectorcraft-thumbnail-handler/src/lib.rs:190,
  plugins-vectorcraft/crates/quicklook/src/lib.rs:112,
  plugins-vectorcraft/crates/quicklook/src/lib.rs:175, plugins-vectorcraft/crates/engine/src/cmd/fileio/save.rs:1100,
  plugins-vectorcraft/crates/engine/src/cmd/fileio/svg.rs:199,
  plugins-vectorcraft/crates/engine/src/cmd/fileio/pdf.rs:525.
- **Driver** for SVG/SVGZ, PDF/AI including editable attachments and legacy AI, EPS/PS and print preview,
  print PDF/PostScript, separated/direct submissions and declared raster outputs. Raster routes cover PNG/PNG8,
  JPEG and image-map sidecars, WebP, GIF, TIFF, BMP, TGA, PSD and Office export. Flat pixel acceptance does not
  establish layered PSD recomposition. Selection, Screen/artboard/asset and action-batch export need their own
  capture obligations at entry. At native carriage and textual source-only export, attest native closure or source
  scope. Text export that claims evaluated glyphs needs a driver.
  plugins-vectorcraft/crates/engine/src/cmd/fileio/encode.rs:1232, :1255, :1288,
  plugins-vectorcraft/crates/engine/src/cmd/fileio/export.rs:94, :367, :398,
  plugins-vectorcraft/crates/engine/src/cmd/fileio/screens.rs:1372,
  plugins-vectorcraft/crates/engine/src/cmd/fileio/action_batch.rs:202,
  plugins-vectorcraft/crates/engine/src/cmd/fileio/eps.rs:344, plugins-vectorcraft/crates/engine/src/cmd/print.rs:228,
  plugins-vectorcraft/crates/ui-egui/src/print.rs:619, plugins-vectorcraft/apps/vectorcraft/src/printing.rs:427.
- **Refuse** affected unqualified DXF/DWG, HPGL, EMF/WMF/PICT, CMX, cut/plot, web/clipboard, and external exporter
  paths until there is an explicit source or evaluated projection for each. An evaluated route may reject a raster
  island that its destination cannot represent. Existing CAD/plot omissions are evidence for refusal, not fallback.
  Enforce every format in the writable registry and tool-specific writer inventory, with unknown routes refused.
  plugins-vectorcraft/crates/cad/src/scene.rs:824, plugins-vectorcraft/crates/cad/src/hpgl/write.rs:644,
  plugins-vectorcraft/crates/engine/src/cmd/fileio/encode.rs:1081, :1114, :1242,
  plugins-vectorcraft/crates/engine/src/cmd/webexport.rs:1.
- Receipt extends adapter.md:1368–1400 from plane consumption to accepted object/row/instance/stage coverage.
  Derive a lease through the actual vector/raster conversion and record what the real encoder accepted, including
  piece order, clip, fill rule, units, paint/color intent and any substitution or grid. Validate independent
  decoded output separately. Print receipt stops at spooler acceptance. AllOrNone guards the file set and sidecars;
  per-item Screen publication guards each artboard plus its sidecars. No bare encoder success gains delivery credit.

## Geometry result and admission

Use SDK Paths/PathsMut as the first wire projection. Seal a host result
`KeepInput | Replace(Contours, PaintBinding) | Painted(OrderedPieces, Instances)`. A piece has its own fill rule,
curves and finite transform plus validated paint refs or values. Piece IDs name output-local sources. Include
a topology relation of unchanged tokens or new parts; a claimed mapping requires validation before any edit.
A deliberate Expand makes native editable art. During live evaluation the source paths and params stay editable,
and generated contours are derived, with no persistent guest node handles.

Limits include input/output contour and segment counts, bytes, finite/ranged coordinates, bounded lengths/extent,
ordered paint/instance limits, closed/open validity and stable piece/region identities. Charge unique storage,
expanded visits, native intersection/flatten work, scratch, worker/process copies and downstream paint, separately
from fuel/time. Charge crossings even when they emit no edge. Refuse overruns atomically.

**Offset fixture (arithmetic on proposed estimates).** Assume 10,000 anchors on one closed contour, hence 10,000
input segments. Estimate an admitted budget of four emitted cubic segments per input on this fixture, including
joins and subdivision, so cap this result at 40,000. That is a budget, not a growth bound for arbitrary offsets.
With three XY binary64 pairs, a kind byte and padding, estimate 56 bytes per anchor in this illustrative packed
layout. Arithmetic gives 560,000 B input and 2,240,000 B output, or 2,800,000 B / about 2.67 MiB before headers.
An illustrative staged copy ledger is host source + runner copy + guest input + guest output + runner response +
host sealed output = 3 × 2,800,000 B = 8,400,000 B (about 8.01 MiB). Estimate an additional 8 MiB bounded
scratch reservation, so reserve about 16.01 MiB plus known headers, paint and downstream buffers. Recalculate
if the schedule changes. Naive pair checks alone could reach 10,000 × 9,999 / 2 = 49,995,000 pairs. Set an
independent candidate-work ceiling (estimate 2 million for the fixture); reject crossings or refinement above
the ceiling. Use a bounded narrow phase and count candidate pairs and processed segments. Validate before publishing.
The profile should admit the offset of the intended drawing only after it proves the bound at its required tolerance.

For composition, native and guest geometry stages consume the same ordered vector prefix and emit a new prefix.
At a raster stage seal that prefix, isolate the appropriate row/object, preserve its placement and clip, sample at
declared document PPI with a halo, and replace that branch by a placed image. Carry unaffected sibling vectors.
Later geometry stages can still act on sibling vector operands, and affine/image-aware stages can map the image
without inventing contours. An offset of a raster-only operand is a type error at bind/plan; a trace is a separate
explicit native conversion. SVG and PDF serialize expanded geometry and preserve native vector paint when representable.
Use a format-native filter only after equivalence is proved. Otherwise embed the raster island with its grid,
compositing and extent, or refuse the route. Preserve live binding only in a verified native editing attachment.

Save source plus exact placement pin, params, seed, stable owner and ordered stage, references and semantic profile.
Store accepted styled geometry and, when necessary, the isolated raster rendition with its local mapping, color,
coverage, quality and transitive input stamp as managed native data. Preserve opaque records without running guests
on save, autosave or recovery. With code missing, retain editable source and show an identified matching frozen
appearance. If revalidation cannot reproduce the dependency closure, label it unavailable or stale and block affected
delivery. The artist can explicitly adopt the stored native geometry as a bake in one undo step. D19:277–282 already
requires independent verification and bars passing a dynamic graph through on a stored hash alone.

## Path tools: tangent handle and offset preview

- **Declared, host evaluated.** Register button/capture policy, cursor, accessible labels, handle and snap
  roles, units and keyboard actions (focus traversal, arrows/numeric entry, Enter/Escape).
  Capture editable source occurrence, revision, topology epoch, selected part and the initial transform.
  Draw/snaps stay host-owned: project pixels for the hit radius, map results back to document space,
  sort candidate ties deterministically, and use an index for the visible revision/region. Hit returns typed
  source part plus screen/document positions and optional segment parameter, distinct from a passive MarkId.
  Cache provider candidates by projected region, revision and grant; bind the cache to the gesture's base.
  Native seams: plugins-vectorcraft/crates/tools/src/input.rs:25, :38,
  plugins-vectorcraft/crates/tools/src/direct.rs:678, plugins-vectorcraft/crates/tools/src/guides/snap.rs:100, :225,
  plugins-vectorcraft/crates/ui-egui/src/canvas/tool_adapter.rs:75, :101.
- **Guest events only for custom semantics.** Use hover and ordered begin/update/commit/cancel. Only one in-flight
  request per gesture; coalesce `Latest` to presentation and discard superseded replies. For `All`, pass ordered
  bounded chunks with sequence and previous accepted draft, retaining history in the host. A gap or overflow
  cancels. Draw host handle/guide echo and the accepted pending preview without blocking for the guest. Limit
  capability scope to captured topology and a typed edit proposal. D15:188–203 already sketches batching but
  leaves native hit IDs and keyboard actions out. SDK §5.13 specifies parts/keys, requiring reconciliation.
- **Arithmetic, illustrative rates and sizes.** Estimate 240 pointer samples/s and 60 display refreshes/s.
  Direct calls would require 240 round trips/s and finish within 1000/240 ≈ 4.17 ms a sample before queue
  growth. Estimate 64 B/sample gives 15,360 B/s raw, excluding envelope/response and copies. Host updates at
  60 Hz have 1000/60 ≈ 16.67 ms/frame. Declared drag costs zero guest calls; budget (estimate) at most 1 ms
  host hit/snap plus echo per sample. A Latest guest can see 60 turns/s; All averages four inputs/turn
  at that refresh, still 240 samples/s but about 60 launches/s if work keeps up.
  Estimate 1 ms round trip plus 2 ms guest work per batch → 60 × 3 ms = 180 ms/s on that lane,
  excluding host render and scheduling. D15's pending echo remains necessary. Sending the fixture's estimated
  560,000 B geometry on each raw event gives 134,400,000 B/s; keep one input lease and send part/delta updates.
  A scan of 4,096 candidates at each raw sample would do 983,040 tests/s (arithmetic); index once and bound
  candidate visits. These are throughput budgets, with latency and error to qualify at the real UI.
- **Pointer-up or Enter.** Seal the final draft against the captured base, grant, placement, part epoch and
  event sequence. Apply native geometry, placement data and selection together through the session interaction
  and publish one undo step. Escape, revocation, tool switch or a conflicting edit cancels and restores the
  base. Key motion and numeric fields feed the same draft and commit. Undo/redo restore authored bytes without
  guest execution. If a guest proposal is required for the final release, keep "Applying" and its deadline;
  the final action never adopts an earlier draft silently.

## One unchanged entry, three path models

Choose a signed local Offset Contour package with one deterministic unary effect entry, length/tolerance parameters,
same Wasm bytes, manifest, digest, semantics version, limits, seed rule, parameter schema and declared meanings.
Host adapters bind it to an isolated simple contour prefix in canonical y-down local coordinates with a declared
unit map, fill rule and tolerance. The profile accepts cubic/line contours and source paint, with no arbitrary
network-region edit, animation read, tool, stroke-outline rewrite or proprietary host command. Identical package
is a portability target. An ineligible slot is refused at bind without changing the package or using a lossy map.

- **VectorCraft.** Document-point absolute cubic handles, contours and closed flags. One path or compound fill rule,
  appearance owns fill/stroke and keeps row order. General transforms bake into path coordinates. An intersecting
  Compound can include multiple editable child paths with one appearance. See the native model above.
- **EffectCraft.** ShapePath is a keyed closed/open contour with binary64 vertices and relative in/out tangent deltas.
  Shape rendering adds the deltas, collects paths into a shape-group-local path arena, and applies group transforms and
  paints. Fill items independently choose nonzero/even-odd; stroke and trim/offset are ordered operators. Group
  transforms and composition pixel space require an explicit unit/metric map.
- **FigCraft.** Node-local binary64 vertices connect by indexed edges with relative tangents. Regions reference edge
  loops and can assign different rules, paint and paint spaces. Vertices support cap/join and the network builds
  separate stroke runs. World mapping comes through ancestor transforms. A shared edge with independently painted faces
  cannot round-trip through a list with one fill rule and paint owner.

EffectCraft evidence: plugins-effectcraft/crates/keyframe/src/value.rs:8, plugins-effectcraft/crates/path/src/lib.rs:26,
plugins-effectcraft/crates/render/src/shapes.rs:127, :259, :322, :325, :378, :401, :447,
plugins-effectcraft/crates/engine/src/interchange/vector.rs:110.
FigCraft evidence: plugins-figcraft/crates/doc/src/node.rs:155, plugins-figcraft/crates/doc/src/vector.rs:38, :66,
:94, :105, :208, :220, :406, plugins-figcraft/crates/doc/src/lib.rs:895,
plugins-figcraft/crates/engine/src/canvas/vectoredit/ops.rs:1.

The first wire mismatch is absolute controls in VectorCraft versus relative deltas in EffectCraft and FigCraft.
Project controls with a checked finite error bound in the declared space. The first semantic failure beyond the common
subset is FigCraft's shared edge and per-region winding/paint, and EffectCraft's rule comes from a downstream paint
item rather than the bare path. Refuse ambiguous paint/compound input. Nonuniform group scaling also changes the
meaning of an isotropic offset unless the contract names the space where the length applies. A dynamic EC path
can be evaluated by the host at its sample and passed as a static contour. That host responsibility does not make
a VectorCraft file temporal. PhotoCraft is context: its vector layer has ordered subpath boolean operations and
editable stroke data natively. Its read-only vector offer in the checked brief yields no live write slot.
plugins-photocraft/crates/doc/src/vector.rs:54, :79, :118, :247, :363.

A simple still-compatible color tint raster entry from the primary hosts would take the isolated object or
appearance row after the declared vector prefix, on a grid with an explicit PPI, clip, halo, color and alpha.
It would leave a raster island while source geometry stays editable. The first failure under r2 is capture/resolve:
the stack input is path/paint and has no admitted raster lease or working-layout policy for that slot. A
native RGBA8 buffer can only feed a float-linear RGB entry through a qualified conversion with alpha and color
mapping at the same grid. An RGB proof cannot silently substitute for CMYK/spot plate content.
plugins-vectorcraft/crates/render/src/fx/renderer.rs:480, plugins-vectorcraft/crates/render/src/fx/raster.rs:60,
plugins-vectorcraft/crates/effects/src/raster.rs:271, plugins-vectorcraft/crates/doc/src/inks.rs:1.

## Combined-feature failures

These are discriminating design fixtures on pinned call paths. Native-only and legacy pairs may already work in
narrow cases. Each failure exercises a combination the shared contract would mis-admit or fail to preserve.

- **Live offset + boolean above it.** Offset alone can draw; native boolean alone can combine paths. Destructive
  Pathfinder reads source `node_path` or a different prepared leaf. A displayed guest prefix silently bypassed at this
  seam changes the area. Legacy live compound already visits some shaped output; verify the settled prefix against both
  routes. Require explicit source vs evaluated operation or refuse.
- **Symbol + per-instance guest param.** A definition effect and transformed instances work alone. An override routed by
  definition NodeId mutates both instances; including a transform alone in the cache still aliases instances with equal
  transforms and different overrides. Bind override to occurrence and definition placement; test nested duplicate and
  undo.
- **Raster in vector stack + SVG.** Native vector markup and a painted effect each can render. SVG may emit a filter for
  supported native effects or flatten pixel stages; a guest surface bypassed here drops the effect, and flattening the
  whole object loses unaffected vector branches. Carry the exact raster island and output order, or refuse.
- **Zoom tessellation + geometry cache.** Mesh/curve rendering changes with output scale; pure geometry can be cached.
  Reusing the screen mesh at a higher zoom under the same geometry key produces stale coverage. Split point-space result
  identity from scale/quality-dependent tessellation and pixels; qualify both routes.
- **Text outlines + path effect.** Outline conversion and an effect on paths work alone. Shaping creates new glyph
  nodes, images and symbol instances. Rebinding by old text ID or independently to each new glyph changes effect scope
  or double applies. Bake the exact shaped prefix once, or create an equivalent group-owned placement with remapped refs
  and typed mixed operands.
- **Tool draft + plug-in state change across undo.** A native drag commits once and a registry toggle changes evaluation
  independently. A late guest commit after disable/revoke, parameter edit or undo can reapply stale geometry or restore
  a dead binding. Seal on current grant and captured target, discard late replies, and restore authored data through
  native history.
- **Gradient/pattern + reflected instanced geometry.** Native paints and instances each draw. Flattening instance
  transforms into contours while leaving paint anchors in the old basis changes gradients and tile phase. Require
  checked paint mapping, handedness and ordered paths through Expand or refuse editable export.

Evidence: plugins-vectorcraft/crates/engine/src/cmd/pathops.rs:318, :524, :1111,
plugins-vectorcraft/crates/effects/src/group.rs:153, :416, plugins-vectorcraft/crates/doc/src/symbol_overrides.rs:20,
plugins-vectorcraft/crates/engine/src/cmd/fileio/svg.rs:222, plugins-vectorcraft/crates/render/src/live.rs:564, :652,
plugins-vectorcraft/crates/engine/src/cmd/typecmd.rs:671, :690, :720,
plugins-vectorcraft/crates/engine/src/session/edit.rs:999, :1143,
plugins-vectorcraft/crates/doc/src/appearance.rs:407, plugins-vectorcraft/crates/doc/src/pattern.rs:427.

## Shared boundary and patch outline

Keep topology ownership, Boolean/repair tolerances and topology reconciliation in the native geometry engine.
Host semantics choose which paths participate and what stable parts mean. Keep shape constructors, symbol
override policy, stroke width/brush behavior and text shaping/fonts in the editor's model/layout stack because
their authored semantics differ across editors. Keep snapping heuristics, hit ranking, gesture UI and key maps in
native tools, near the view and selection. Keep tessellation, paint/ink/color conversions, raster islands and
format lowering in the renderer/writers where fidelity and destination rules live. The shared ABI can carry
typed immutable values and coverage without importing those implementations.

Demand before freeze:

- Generalize D04 capture/resolve/admit/check to typed artifacts and demands, including static dependencies,
  semantic geometry coverage and per-kind work accounting. Negotiate a narrow contour profile.
- Generalize D19 ownership, stamps and qualified fallback for static and nested occurrences, with a typed
  writer handoff that proves what was delivered through representation changes. Extend the consumer census.
- Reconcile D15 and SDK tool semantics: host-evaluated hit/handle/snap/key declarations and sequence-bounded
  event drafts, with one checked atomic commit of document and placement values.

Ordered patches and failing checks. Estimates are adapter/native lines, including native checks and excluding core work.
Start with simple contours and a flat-raster route. Qualify each additional route before enabling it.

- **Carrier and identity (estimate 260 / 950).** doc/src/appearance/layers.rs, node/extras.rs, generated.rs,
  document.rs, limits.rs; format; engine fileio/save.rs and recovery.rs under cmd. Add tagged records, stable owner
  allocation and managed closure. Check: Unknown payload round-trips save/recovery byte for byte; old reader refuses
  editable resave; reorder/duplicate/undo and subset never bind wrong row.
- **Local package and entry projection (estimate 440 / 420).** New crates/plugin-adapter, engine cmd.rs and
  cmd/plugin_call.rs, manifest/legacy store boundary. Check: Same-version different digest is missing; denied/expired
  grants cannot publish; source-only command cannot get a writer; desktop/web offers reflect qualified modes.
- **Evaluator, caches and view (estimate 450 / 1,400).** effects/geometry.rs, group.rs, reshape.rs; render/renderer, fx,
  live.rs, stacked.rs; ui-egui/canvas/raster.rs. Add typed stages and split semantic and view keys. Check: Offset
  cap/invalid values refuse in full; initial or cached display cannot masquerade as current; zoom, symbol override and
  boolean prefix fixtures.
- **Writers, native preservation and raster conversion (estimate 380 / 1,550).** engine cmd/fileio/encode.rs, svg.rs,
  pdf.rs, screens.rs and cmd/rasterfx.rs; svg/pdf emitters, print and thumbnail routes. Check: Same accepted shape at
  unequal view scales, grid-specific island and separate vector siblings; missing pin blocks; canceled last sidecar
  leaves previous set.
- **Native path tools and session UI (estimate 450 / 1,200).** tools/input.rs, direct.rs, guides/snap.rs, doc/hit.rs,
  ui-egui/canvas/tool_adapter.rs and appearance/docking, engine/session/edit.rs. Check: Rotated and keyboard drag share
  one undo; split/reverse invalidates stale part ACK; revoke mid-drag and late pointer-up leave zero edit.
- **Jobs, qualification and legacy transition (estimate 300 / 680).** cmd/plugin_generated.rs,
  cmd/fileio/action_batch.rs, plugin_events.rs, plugin workers and adapters. Gate legacy cutover after fixtures. Check:
  Only admitted choice can publish; legacy records retain art and recipe when provider is absent; every enabled writer
  fails a bypass-injection check.

Arithmetic totals from estimates: 2,280 adapter lines and 6,200 native lines, or 8,480 added/changed lines
for this staged slice. Legacy removal and full offer expansions are separate and unestimated. Patch checkpoints
remain design checks. No build, run, guest invocation, browser or benchmark was used.
