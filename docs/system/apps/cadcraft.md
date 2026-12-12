# CADCraft · interactive drafting and plotted output

**Revision 2 · 12 December 2026.**
Applies [D18, D20–D21, D45, D56–D65, D67–D70, D74–D81, D94–D95 and D97–D105](../decisions.md).

Design only. Nothing in this proposal is built yet.
Start with a command that asks for a baseline, places numbered labels and undoes them together.
Use that same prompt, transaction and plotting path for survey, civil and discipline suites.

## 1. Snapshot

The study compares CADCraft’s drawing and plotting tools with AutoCAD.
**Every current-host fact is from study, not verified.**
There is no local app checkout. Each source location below refers to the cited study.
The [CADCraft study](../../redesign/apps/cadcraft.md) covers `47d9d01f98f5`.
The [later geometry study](../../redesign/pair/adapters-geometry.md) reports `3a0d1da22ca2`.
Do not combine those snapshots into a claim about the current build.
E, D, U and I below stand for `crates/{engine,doc,ui-egui,io}/src` respectively.

| Area | From study, not verified | Study location |
|---|---|---|
| Crates | Geometry, doc, engine, IO, fonts, ui-egui, MCP and CLI. A `cadcraft-web` Wasm build is reported. | [CAD study](../../redesign/apps/cadcraft.md#3-what-cadcraft-has-today-preserve-it), lines 72–96 |
| Pins | craft-ui, craft-behavior and craft-theme 0.1.0 at craft-libs `85856141f162`, egui 0.37.0 `c81dc5608eb5`. wgpu revision unknown. | [Geometry study](../../redesign/pair/adapters-geometry.md), lines 15–19 |
| Commands | About 477 `CommandSpec::new` rows. Static aliases and flags for interactive, undoable and transparent operations. | CAD study 72, `E/cmd.rs:79,234` |
| Drawing | Chunked `EntityStore`, `Entity { handle, common, kind }`, closed `EntityKind` with 31 variants including Unknown. | CAD study 75–79, `D/entity.rs:13,85`, `D/store.rs:29` |
| Storage | Foreign dictionaries, classes, XData and proxy graphics are reported. Native container, extension, writer version and unknown-field policy remain unidentified. | CAD study 75–79, `D/foreign.rs`, `D/entity/proxy.rs` |
| Undo | Guarded execution restores a drawing snapshot and selection on panic. Finite checks and undo groups exist. | CAD study 73, `E/session/execute.rs:11`, `E/finite.rs:22`, `E/doc_state.rs:5` |
| Evaluation | Interactive prompt and preview, command execution, post-command work and cached primitive use in snap and display. | CAD study 73–75, 81, 102–106, `E/prompt.rs:354`, `E/assoc.rs:186` |
| Plot | One `PlotHook` and PDF, PNG and SVG paths. Plot styles and JSON plotter configurations are reported. | CAD study 82, `E/cmd/file.rs:34`, `I/plotter.rs` |
| Automation | APPLOAD, startup files, LISP entity operations, MCP execute and control. The study reports no plugin loader. | CAD study 68, 83–85, `E/lisp.rs:816`, `E/file_access/commands.rs:514` |
| UI | LiveDock routes Properties through a native palette and scrolling container. | Geometry study 17, `U/docking.rs`, `U/palettes.rs` |

All following design choices are proposals. Confirm the format and live registry before claiming a binding.
Use [adapter levels](../00-spine.md), [host wiring](../adapter.md) and [engine execution](../engine.md).

## 2. Kinds hosted and slots

The tables define the desktop offer in `offers/cadcraft.desktop.json`. The CLI uses the desktop adapter
and the same permission checks. Headless calls need recorded answers. Only listed kinds and extensions bind.
The initial `offers/cadcraft.web.json` contains only the L0 rows. It runs no plugin code.
The core refuses network, local-service and device brokers. The Plugins window verifies `.craftlicence`
offline at L0. Running entries read `cx.entitlement()`. No document can activate an entry.
The [kind contracts](../kinds.md) apply at the levels below. The module names come from the studies in §1.
Work grades describe the size of the native changes, from local (S) to several subsystems (XL).

| Kind | Slot | Native counterpart (from study, not verified) | Level | Work and reason |
|---|---|---|---|---|
| `asset.pattern@1.0` | Hatch and linetype chooser | CAD 110–119, D/entity.rs:85 | L0 | M · validate spacing |
| `asset.preset@1.0` | Dimension, layer and plot styles | CAD 82, D/plotstyle.rs | L0 | M · units and overrides |
| `asset.palette@1.0` | Layer color choices | CAD 82, D/plotstyle.rs | L0 | S · map indexed colors |
| `asset.snippet@1.0` | Insert symbol or title block | CAD 87–94, E/cmd/blocks | L0 | M · remap table names |
| `asset.template@1.0` | New drawing or sheet | CAD 82, D/plotter.rs | L0 | M · paper and insertion units |
| `asset.macro@1.0` | Recorded actions | CAD 328–336, E/cmd.rs:79 | L0 | M · typed replay |
| `asset.keymap@1.0` | Command aliases and chords | CAD 72, E/cmd.rs:234 | L0 | S · collision policy |
| `asset.workspace@1.0` | Saved palette layout | Geometry 17, U/docking.rs | L0 | M · preserve floats |
| `asset.theme@1.0` | Palette appearance | CAD 339–345, theme tokens | L0 | S · contrast |
| `asset.locale@1.0` | Localized prompt labels | CAD 74, E/prompt.rs:354 | L0 | S · stable keywords |
| `asset.dictionary@1.0` | Annotation vocabulary | CAD 94, text commands | L0 | M · style exclusions |
| `vector.generator@1.0` | Parametric hatch or symbol | CAD 75, D/entity.rs:85 | L1 | L · cubic outlines |
| `vector.effect@1.0` | Planar boundary appearance | CAD 112–117, cadcraft_geom | L1 | L · geometric tolerance |
| `expr.function@1.0` | Dimension or field expression | CAD 80, E/units.rs | L1 | L · typed quantities |
| `raster.effect@1.0` | Scanned underlay cleanup | CAD 402–409, image case | L1 | L · calibrated pixels |
| `geometry.snap@1.0` | Object snap choices | CAD 81, E/snap.rs and E/assoc.rs:186 | L2 | L · local index and ties |
| `doc.checker@1.0` | Standards and audit findings | CAD 413–422, E/session/interactive.rs:642 | L2 | M · reviewable fixes |
| `text.checker@1.0` | Annotation suggestions | CAD 94, txt2mtxt | L2 | M · preserve runs |
| `asset.source@1.0` | Block and detail library | CAD 119, D/entity.rs:85 | L2 | M · scoped files |
| `data.connector@1.0` | Local quantity or GIS source | CAD 78, D/entity/xdata.rs | L2 | L · units and field schema |
| `io.importer@1.0` | Import GIS, plot or markup | CAD 82, I/plotter.rs | L2 | L · bounded conversion |
| `io.exporter@1.0` | Sheet imposition, quantity file and scene render | CAD 82, E/cmd/file.rs:34 | L2 | L · sheet representation |
| `io.codec@1.0` | Raster underlay formats | CAD 82, I/plotter.rs | L2 | M · calibrated image |
| `io.preview@1.0` | Block or sheet thumbnail | CAD 76, D/entity/proxy.rs | L2 | M · inert graphics |
| `command@1.0` | Command line, Draft and Tool Sets | CAD 72, E/cmd.rs:79 | L2 | L · multi-step prompts |
| `ui.panel@1.0` | Docked survey or block table | Geometry 17, U/docking.rs | L2 | M · persistent identity |
| `ui.inspector@1.0` | Selection detail palette | Geometry 17, palettes::properties_section | L2 | M · mixed selections |
| `ui.param@1.0` | Dimension expression control | CAD 80, E/units.rs | L2 | M · unit parser |
| `ui.page@1.0` | `dialog`, `workspace`, import, export, preferences and welcome | CAD 82, D/plotter.rs | L2 | M · preserve trusted output |
| `ui.decorations@1.0` | Layer standards badges | Geometry 17, palettes::properties_section | L2 | M · batched rows |
| `ui.status@1.0` | Coordinates and closure error | CAD 74, E/prompt.rs:354 | L2 | S · current frame |
| `ui.overlay@1.0` | Passive model and paper-space guides | Geometry 23, U/canvas.rs | L2 | L · clipping and accuracy |
| `tool.pointer@1.0` | Pick, grip and drag | CAD 74, E/prompt.rs:354 | L2 | L · cancel capture |
| `job@1.0` | Batch plot, analysis and tracing | CAD 82, E/cmd/file.rs:34 | L2 | L · detached sessions |
| `hook.event@1.0` | Command completion and selection | CAD 104, E/session/interactive.rs:642 | L2 | M · ordered changes |
| `hook.timer@1.0` | Refresh local schedules | CAD 82, E/cmd/file.rs:34 | L2 | M · cancel stale work |
| `hook.check@1.0` | Pre-save or pre-plot check | CAD 82, E/cmd/file.rs:34 | L2 | M · bounded decision |
| `element.object@1.0` | Equipment, custom entity or paper-space decoration | CAD 75, D/entity.rs:85 | L3 | XL · regeneration and proxy |
| `element.field@1.0` | Live count or area label | CAD 75, D/entity.rs:85 | L3 | L · dependency updates |
| `element.chart@1.0` | Quantity diagram in paper space | CAD 91, E/cmd/blocks/extract.rs | L3 | L · plotted fallback |

### Extension offers

| Extension | Kind | Level | Scope |
|---|---|---|---|
| `preview@1.0` | `command@1.0` | L2 | Pending questions and bound pages |
| `prompts@1.0` | `command@1.0` | L2 | Point, distance and angle with keywords and recorded snap references |
| `batch@1.0` | `command@1.0`, `job@1.0`, `io.importer@1.0`, `io.exporter@1.0` | L2 | Reviewed item list, recorded answers and per-item receipts |
| `workspace@1.0` | `command@1.0`, `job@1.0`, `doc.checker@1.0`, `text.checker@1.0` | L2 | Read-only drawings, standards and sheet sets |
| `view3d@1.0` | `geometry.snap@1.0`, `tool.pointer@1.0`, `ui.overlay@1.0` | L2 | Host rays, picks and projected marks |
| `view3d@1.0` | `element.object@1.0` | L3 | Model-space grips |
| `entity@1.0` | `element.object@1.0` | L3 | Named grips and snaps, generations, saved representations and native explode |

CADCraft has no solid feature slot. Only SolidCraft hosts `cad.feature` in version 1 (D100).
CADCraft declines `reactor@1`. Its native solver owns changes inside the triggering transaction.
Decline `scripts@1` in the core (D94). L0 stores typed macros. Replay needs every step's level and grants.

## 3. Document API

Follow [common model, families and app commands](../document-api.md).
A drawing-local numerical handle is source data. Issue a scoped plugin handle separately.

| Common node | Public properties |
|---|---|
| Drawing | Persistent identity, revision, units, tolerance, geodata and active space |
| Space | Model, layout or block definition, extents and frame |
| Layout | Paper bounds, setup, style table, viewport references and sheet attributes |
| Viewport | Model-to-paper mapping, clipping boundary, rotation, scale and frozen layers |
| Layer | Name, visibility, lock, plot state, color and linetype |
| Style | Text, dimension, line or plot settings with explicit inherited values |
| Block definition | Base point, insertion units, owned entities and parameter declarations |
| Insert | Definition reference, affine transform, attributes and action overrides |
| Entity | Owner, type, layer, bounds, local frame, graphics revision and links |
| Curve | Exact line, arc, bulge, spline or polyline data with parameter domain |
| Dimension | Witness references, measured value, style, override and status |
| Constraint | References, kind, value, solver component and residual |
| Reference | External resource digest, transform, stale status and replacement policy |
| Field or table | Typed value, formatting, source keys, row IDs and refresh state |

A drawing owns spaces and definition tables. An entity belongs to one space.
Layer, style and definition references are edges. Do not repeat the same entity as owned by each table.
Qualify nested picks by insertion path, space, drawing, subentity name and topology generation.
Keep source IDs for diagnostic mapping. A copied entity receives fresh IDs and remapped links.

### Typed families

Use [CAD §7.11](../document-api.md#711-cad) at L2. Scope each call to the drawing, revision, space,
insertion path, frame, units and tolerance. Shared definitions need explicit scope over their affected uses.

- `doc.cad()?` supplies `entities`, `geometry`, `resolve`, `intersections`, `closest`, `offset`, `project`,
  `measure`, `constraints` and `parameters`. Page by extent, type, layer and visibility. Area needs a plane and
  a closed loop. A spatial query returns the owner and generation of each match.
- Preserve line endpoints, signed arcs including bulges, conics and rational splines in `curves64`.
  Carry f64 domains, orientation, intervals and units. Use exact parameters for picks and offsets.
  The drawing offer excludes solid sections, face tessellation, assemblies and manufacturing setups.
- At L2 declare `cad::Manufacturing` for read-only `manufacturing(scope)` (D113).
  Bind the drawing root and the complete insertion path. Retain datum order, typed bounds, units
  and unresolved target reasons. Preserve unknown records in native saves. A copied block with
  the same face label cannot satisfy the original link. Refuse `set_manufacturing`,
  `import_body` and writes through generic annotation properties even with edit consent.
- `tx.cad()?` supplies `insert`, `transform`, `erase`, `explode`, `trim`, `move_to_layer`, `dimension`,
  `constrain` and `set_parameters`. Validate reflected winding, locks, links, witnesses and affected uses.
  Offset and projection are reads. To make a copy, insert their validated results in the draft.
- `vector` supplies planar paths after explicit projection. `text` handles styled annotation runs.
  Use `table` for schedules and `graph` for declared terminals and connections.
  `image` supplies calibrated underlay crops. `scene` supplies instances, meshes, camera, lights and materials.
  Use `page` for resolved sheets and imposition. Layouts and style tables are common nodes.
- `workspace@1` reads the user-approved set at pinned revisions. Keep missing and stale links visible.
  There is one write destination per command. A set-wide read grants no edits, adjacent files or vault locks.
  Apply reviewed fixes in the chosen drawing only. Batch checks use a Job, with no batch extension on a checker.

### First 20 command bindings

The approximate count above is **from study, not verified**.
These labels identify native routes to audit. For an operation covered by §7.11 expose only the family
operation. Reserve generated app commands for the remaining drawing-specific work.
Collect concrete IDs, parameter variants, aliases and all entry points before generating SDK signatures.
Classify as Query, Edit or Job. Attach file effects and caller restrictions separately.
Retain block edit, root, enabled, space and lock checks for every lowered operation.
Keep approval, application loading, eval, session replacement, history and physical printing host-only.
Deny unknown commands and variants. Require a deterministic parameter form for automation.

| # | Proposed binding | Exposure and purpose |
|---|---|---|
| 1 | `entities.inBounds` | Query paged handles in one space |
| 2 | `layers.list` | Query locks, plot state, styles and references on drawing tables |
| 3 | `blocks.references` | Query effective names and nesting |
| 4 | `attributes.read` | Query tags and values |
| 5 | `curves.measure` | Query exact length and area |
| 6 | `curves.offset` | Edit bounded offsets with gap policy |
| 7 | `entities.project` | Edit projected copy with exclusions |
| 8 | `entities.transform` | Edit with frame and determinant checks |
| 9 | `blocks.insert` | Edit with insertion units and attributes |
| 10 | `blocks.explode` | Edit preserving attribute values |
| 11 | `attributes.update` | Edit by tag and insert identity |
| 12 | `layers.apply` | Edit audited layer properties |
| 13 | `text.combine` | Edit retaining style and order |
| 14 | `dimensions.create` | Edit linked witness points |
| 15 | `constraints.add` | Edit and solve affected component |
| 16 | `viewports.align` | Edit center and paper scale |
| 17 | `tables.extract` | Job for a scoped schedule |
| 18 | `references.relink` | Edit with picked resource |
| 19 | `drawing.compare` | Job returning a read-only difference |
| 20 | `sheets.publish` | Job for selected sheets and approved files |

## 4. Compute integration

Use [compute](../compute.md) for pure operations and the session for interactive steps.
The app owns geometric predicates, object validity, constraint solving and the committed drawing.

### Interactive commands

Register a qualified command and optional aliases. Preserve built-ins and user aliases on collisions.
Use one command entry and a host prompt sequence for both menus and command-line invocation.
Ask outside the transaction. The host handles choice, node, text and number in core. Under `prompts@1`,
each point, distance or angle may also accept keywords within `prompt.keywords` (8 options).
The host runs the pick, keeps snap-aware hover local and records the chosen keyword or geometric answer.
Keep pending labels as command values. Only the final accepted list reaches the edit transaction.

| Step in a numbering command | Host action | Entry response |
|---|---|---|
| Start | Freeze drawing, space, UCS, selection and revision | Request text or attribute target with filter |
| Pick | Resolve nested entity and writable state | Request start number and optional prefix |
| Input | Validate integer and string length | Ask for a point with Along Curve, Rotate, Pause and Finish options |
| Point | Resolve snap and defer unresolved intersections | Request direction or selected curve |
| Direction | Format live distance or angle and draw rubber band | Return ordered placement preview |
| Repeat | Record the point or selected option at the same step | Update the pending sequence and preview, then ask again |
| Enter | Select the default Finish keyword and revalidate the final scope | Return typed text and attribute edits |
| Escape | Cancel pending picks, jobs, preview and capture | No publication, even on late reply |

The host parses distances, angles, relative points, keywords and defaults.
Require the reply to match the command invocation, current prompt and input revision.
Return a validation message and keep the same question for recoverable input errors.
Reject unexpected extra answers, invalid handles or replay that ends with a question still open.
Support transparent queries during a native command only when they preserve the active draft.
Never nest an editing command in another command's prompt.
Record schema, units, coordinate frame, snap kind and stable references to both intersection sources.
Re-resolve before replay. Fail with `StaleAnswer` for a lost target or `AnswerMissing` for an absent answer.
Do not replay screen coordinates after a view change.

### Precision, coordinates and snaps

| Space | Representation | Conversion rule |
|---|---|---|
| World | f64 coordinates and basis | Canonical geometry for comparison and solving |
| User coordinate system | Orthonormal basis, origin, unit context | Transform typed relative input through this frame once |
| Object coordinates | Extrusion normal, local plane, elevation | Resolve bulges and arc orientation before world transform |
| Block coordinates | Ordered insertion path and unit conversion | Compose transforms in order. Reflect winding under a negative determinant |
| Paper space | f64 millimetres and sheet origin | Apply viewport crop, scale and rotation per layout |
| Screen | Logical points and device scale | Subtract view origin in f64 before GPU conversion |

Use host parsing and formatting from the `E/units.rs` seam. Keep display precision out of solver decisions.
A one-inch block inserted at scale two in a millimetre drawing must measure 50.8 mm.
Refuse an unspecified conversion for unitless imports. Keep angles in radians until formatting.
For GIS specify coordinate system, axis order, vertical datum and transform revision.
Require offline transform resources. Refuse a missing datum shift instead of guessing.
Represent lengths, areas and angles as distinct quantities. Carry tolerance with each query.
Reject NaN, infinity, singular matrices and out-of-range page lengths at the boundary and after regeneration.
Return no solution, degenerate or ambiguous results explicitly.

`geometry.snap` is a Provider. It submits candidates for a bounded visible region.
Request indexed geometry when the region or revision changes. Cache candidate point, type, owner, subentity and
source revision.
For persistent objects add checked snap points to the same native index as primitive endpoints.
Score candidates locally in screen space by aperture, enabled modes, distance and stable tie break.
Honor active viewport, visibility and native cycling. The host ranks cached candidates locally on each move.
Resolve deferred tangent and intersection picks only when the next point fixes their meaning.
Recheck the exact primitive and frame at acceptance. Discard stale, off-plane or out-of-aperture results.
When a provider stalls, native snaps remain available. A requested missing snap stays visibly unresolved.

### Processor and Element attachment

- Attach `vector.generator` at the evaluated symbol or hatch output before primitive decomposition.
- Attach `vector.effect` to the selected curve or boundary recipe before inserting the result.
- The vector slots use f64 cubic `Paths`. An empty input feeds a generator. An exact original stays in `curves64`.
  Require explicit tolerance for conversion. Never promote the preview to exact geometry.
- Attach `expr.function` to typed measurement expressions. Bind all dependencies before evaluation.
- Attach `raster.effect` to an underlay plane before thresholding, tracing or display.
- An import `job` deskews a linear grayscale image, labels connected strokes and fits f64 curves.
- Keep pixel-to-world calibration, residuals and source pixels for review. Insert accepted geometry in one transaction.
- Use the CAD reads for offset, intersection and projection. Use a `Graph` for image cleanup.
- Use a kernel for custom curve functions, geometry classification and deterministic reductions.
- Use a shader for raster cleanup or bounded preview. Never infer an exact snap from a shaded pixel.
- For point clouds the Job reads the picked scan by `FileRef::read(range)` under `file.read` (4 MiB per read).
  The plugin pages its own spatial index, caches display detail and fits against original points in the
  registered frame. A missing page invalidates a pick. On `FileError::Changed` discard derived candidates and
  require a new source. Keep the fitted line and its source identity when the scan becomes unavailable.

A custom entity is `element.object`. One host variant stores a placement and validated fallback.
Resolve style, parameters, linked entities and view representation before running its pure part.
Return plain geometry, grips, optional snap points, bounds and an explicit explode representation.
Validate finite values, XData limits, reference ownership, vertex budgets and absence of recursive graphics.
Cache by pin, parameters, source revisions, scale, view direction, style, tolerance and font identity.
Use the cache for hit tests, selection, extents, plotting and display. No guest calls per visible object per frame.
Request one display list per `Target::{Screen, Print, Plot}`. Save coverage by view, scale, target and dependency.
The L3 paper-space decoration slot places an `element.object` on a layout. Clip its stamp to the printable
bounds after viewport projection. A passive paper-space guide never enters the plot.
An edit to a grip submits a typed parameter change. Never give guest code an entity-store pointer.

### Constraints and regeneration

A saved snap or join records owner id, generation, subentity name, exact parameter, frame and insertion path.
On insert, map grips, snaps and plot geometry through units and instance transform, including reflections.
After an edit, require an unchanged generation or one explicit successor with mapped parameter and valid
incidence. Keep unresolved links dangling for repair. Recheck both sources of an intersection. An absent entry
allows only host-resolvable exact references. A stale display list supplies no snap.

Build a dependency graph from declared references and identify affected components on the private draft.
Apply geometric constraints through the host solver. Report conflicting dimensions and residuals.
A fixed input cannot move outside the grant. Reject a solution that changes any unauthorized dependent.
Evaluate associative fields after geometry and use host font metrics for text bounds.
Order affected elements topologically. Reject cycles outside an explicitly solved native component.
Commit geometry, grips, indexes, links and dimensions together. Undo restores a snapshot without guest calls.
A failed required regeneration rejects the edit. Preserve prior graphics with a diagnostic for a missing provider.
Use one `hook.event` entry per event after commit. Deliver Opened on the first admitted demand only.
Native regeneration owns the undo group. Reject reciprocal guest joins that require a joint solve.
Handle object locks as native state checked by every writer. A failed hook cannot remove a lock.
For layer assignment, apply a native preset to the command draft. Discard the change on cancel.

### Plotting, exchange and batch

1. Freeze selected sheets, source revisions, paper size, printable bounds, styles, units and viewport transforms.
2. Check required objects, fonts, linked drawings, image resources and plotted representation coverage.
3. Resolve per-object style, lineweight, visibility and clipping in the host. Make a job-only copy for stamps.
4. Build a sheet display list with f64 millimetres, paths, glyph runs, images, clipping and optional layer IDs.
5. Cache by drawing and dependency digests, sheet, viewport, style table, stamp inputs, quality and font set.
6. Feed the same resolved list to preview and vector writers. Raster output also pins DPI and pixel bounds.
7. For sheet publishing, give the exporter resolved page lists. It returns `FamilyPlan::Imposition` with
   ordered sheets, sides, blanks, boxes, clip, transforms, bleed, marks and output profile. The host validates
   coverage, printable bounds and revisions. Bind preview and native PDF output to the same plan digest.
8. Reserve normalized names before writing. Native SVG and PNG consume the same lists. A quantity exporter
   streams a report from a drawing projection. A scene exporter streams an image from an immutable
   [scene snapshot](../document-api.md#79-scene) with instance transforms, mesh tolerance, camera, lights,
   material bindings and texture digests. Pick extra textures explicitly. A digest carries no file access.
9. For one sheet set use one `Publication` with `Publish::AllOrNone`. Stage on the destination volume.
   A single file or new directory lands atomically. For an existing directory roll back failed moves and
   restore reviewed overwrites. Only an exporter declaring `Publish::PerItem` keeps independent successes.
10. Review count, estimated bytes and destinations. Recheck dependencies and authority before publication.
    Keep a `Receipt` per file, separate from sheet review and the document commit. Undo affects only the
    document. Keep printer selection and spooling in native UI. No guest reaches a plotter.
11. Use the same checks through CLI, MCP and control. An unattended run cannot answer a new grant prompt.

| Delivery route | Required evidence |
|---|---|
| PDF, SVG, PNG and custom writers | Match page bounds, clipping, lineweights, text metrics and permitted layers |
| Plot Preview, sheet publish and physical print | Same sheet revision, with user-controlled physical submission |
| Native save, autosave and recovery | Opaque payload, graphics and owner keys preserved without activation |
| DXF, DWG and external block exchange where supported | Prove lossless carrier or require explicit conversion to plain geometry |
| Quantity CSV, schedules, GIS and plot import | Include drawing identity, units, coordinate frame and source mapping |
| Plain text clipboard, block library and Vector transfer | Restrict clipboard to user gestures. Remap library references. Transfer flattened paths with explicit losses, approved at both ends and consumed once |

## 5. UI integration

Use the [shared UI](../ui.md). Keep the command line, status readout, selection and plot confirmation native.
Show the owning package beside a qualified action. Never replace a built-in by claiming its alias.
Offer actions in Draft, Tool Sets, selection context, search and documented keyboard scopes.
Display one active prompt with selectable keywords, default value, coordinate mode and cancel hint.
Represent Dynamic Input through the same state as the command line. Keyboard and pointer answers must agree.
Capture keyboard focus in text entry. Escape unwinds the innermost question before ending a transparent query.

At L2 the command opens a review page as its last action with `cx.open_page(page, Bind::Draft(draft.id()))`.
It returns immediately. The host holds one pending edit for the page and canvas. OK commits once.
Cancel, a changed base or lost authority discards the preview. Use `Bind::Placement(id)` for existing content.
Show `PreviewSource::Plan` through `ui.preview(..)` for a sheet set. The page receives no pixels.
Only `tool.pointer` edits handles. `ui.overlay` draws passive marks and tooltips.

A panel preview lasts until commit, cancel or document change. Use the host `Viewer3d` to inspect
a scene's geometry and lighting. The rendering Job publishes a bounded reduced image through an authorized store record.
The panel rechecks source access and revision before calling `cx.images().put(key, data)` and `ui.image(handle)`.
The exporter streams the full image from the same scene revision.

Add a survey palette with virtual rows, bearing fields, closure diagram and row-to-entity selection.
Clip retained display lists to the current viewport. Keep pan, zoom and native marker highlighting local.
Represent a 3D pick as a ray plus ranked hits. Require a selected workplane before planar construction.
When paper windows overlap, show the candidate windows and resolve an explicit target before inverse projection.
Offer grip dragging with numeric alternatives. Keep the last valid preview while a newer answer is pending.
Cancel grips when the owning tab, coordinate system, object generation or lock changes.

At L3 append checks and quantities to Properties and layer summaries to a layer palette.
Permit user-selected replacement of the inner Properties body only.
Keep the outer scroll area, context menu, title, focus return and Restore built-in outside the guest.
Draw connectivity in a clipped panel canvas. There is no general node editor slot.
Keep file dialogs, plugins, approvals, history and paper destination controls protected.

## 6. Persistence

Use [shared placement frames](../persistence.md). Current format facts are **from study, not verified**.
The earlier study reports preservation of some foreign metadata and read-only proxy graphics.
It does not establish a lossless plugin carrier or the behavior of an old native writer.

1. Inventory native file headers, version negotiation, backups, recovered files, library fragments and all
   writer dispatches.
2. Reserve the next required native version. If old readers ignore newer versions, require a new outer signature.
3. Store one framed placement on the owning custom entity, field, chart or live processor result.
4. Key drawing-wide connectivity, styles and typed references by durable identity.
5. Save coverage, fallback geometry, measured size, ascent, descent, baseline and accessible text.
6. Keep external classes, dictionaries and foreign reactors opaque. Never reuse reserved XData names for plugin frames.
7. Preserve unknown bytes and associated resources on unrelated changes. Missing objects remain selectable and
   visibly read-only.
8. Permit movement without the provider only if the complete representation supports a host-owned outer transform.
9. Copy with fresh owner IDs only when all external references can be remapped. Otherwise offer an exploded copy.
10. Reopening performs no guest calls. Re-evaluate on an admitted user action. Upgrading runs a pure
    conversion on a copy.
11. A stale representation cannot authorize final plots. Stop or request an explicit bake with listed losses.
12. Test previous-reader refusal, Save As, recovery, external references, clipboard, block insertion and undo
    before enabling live writes.

## 7. Required changes

Apply [the adapter budget](../limits.md) `adapter.lines` (2,500 handwritten non-test lines) to `crates/plugin-adapter`.
App module names are **from study, not verified** or proposed additions.
Keep the coordinator in `crates/plugin-adapter`. Budget the native geometry, storage and UI changes separately.

### Adapter responsibilities by level

Map [the shared ports](../adapter.md#31-helpers) in `crates/plugin-adapter`. Keep domain work in CADCraft.

| Level | App module or type | Work behind the port |
|---|---|---|
| L0 | Startup, `U/docking.rs`, `E/file_access/commands.rs` | Mount Plugins with offline licence import. Register assets, aliases and typed macros. |
| L1 | `D/entity.rs`, `D/store.rs`, `E/units.rs`, `cadcraft_geom` | Map placement frames, blobs and stamps to drawing owners. Bind expressions, path slots and calibrated underlay pixels. Include the source transform and units in the input key. |
| L1 | `E/cmd/file.rs`, `I/plotter.rs`, `U/canvas.rs` and CLI | Supply the headless runner. Route display, thumbnails, print, plot, export and derived graphics through the driver and guarded sinks. |
| L2 | `EntityStore`, `E/plugin_draft.rs` (proposed), `E/session/execute.rs` | Page by space and insertion path. Lower §3 CAD operations, expression edits, lists and approved fixes on scratch. Join Job commits through `E/doc_state.rs`. |
| L2 | `E/prompt.rs`, `E/snap.rs`, `U/canvas.rs`, `U/palettes.rs` | Answer host picks and keywords. Mount pending pages, preview sheets and resolve hover and hit parts in the captured view. |
| L2 | Image and underlay modules (proposed), `U/canvas.rs` | Resolve `cx.pixels` and `cx.stats` for pinned crops under `media.read`. Lend tiled `RasterSource` inputs to tracing. Keep rendered previews separate. |
| L2 | `E/file_access/commands.rs`, `U/docking.rs`, drawing and reference manager | Bind pickers, location controls, block browser, store scope and Clear. Mark location fields for separate read and edit consent. |
| L2 | `D/plotter.rs`, `I/plotter.rs`, `E/cmd/file.rs` | Map resolved lists to `FamilyWriter<page::Imposition>`, preview sheets, publish files and show receipts. Freeze the scene for render export. |
| L3 | `D/entity/proxy.rs`, `E/assoc.rs`, `D/store.rs`, `U/docking.rs` | Anchor custom entities and decorations, remap generation-qualified snaps and restore Properties. Accept and offer reviewed Vector transfers. |

At L2 page `EntityStore` by space, insertion path and stable entity order at a pinned revision.
Use `query.project::<T>()` for plain quantities and `query.page()` for editable targets. Release unpinned
handles on the next page. Check every member of `tx.set_many` or `tx.rows_write` before staging a list
as one step. For fields use `ExpressionPlan { source, bindings, enabled }`. Keep the baked value with
a diagnostic when an expression function goes missing.

Before L0 the native reader and writer must preserve unknown frames. For formats without a lossless
carrier, use the [portable bundle](../persistence.md) with a sidecar bound to source digest and owners.
At L1 `PlacementHost` maps saved inputs. At L2 use `tx.set_placement_data` for typed values and
`tx.placement_blob(placement, name)` with `write_page` and `finish` for larger results. Restrict
`common::OwnData` to this package and installation. Editing other content needs `document.edit`.
Store named scan anchors with their registration and source stamp. Keep blob references through copy,
undo and recovery. Check `cx.data_state()` before fitting. A stale scan cannot supply a new measured point.

For checks, grant `document.read` on the approved tables and `document.propose` for alternatives.
Only the host can apply the reviewed union. Recheck anchors, affected users of each style and locks.
Reject the whole fix if a final dependent is locked.

The block browser pages picked roots with `FolderRef::list(page)`. Resolve a saved `Location` through
`cx.location(name)` only after the user starts a run. Keep just the name in plot recipes. Use
`cx.store(Scope::Project)` for a kept `.index()` of scan pages and an evictable `.cache()` of previews.
One `files` grant covers only the approved roots. A slot supplies its own input or sink. Run user-started
imports and exports in the Job lane and file thumbnails in the Provider lane.

A Job owns its instance. Stage each unit and its restart position under `job.cursor` (1 MiB).
At `cx.checkpoint(&cursor)` commit the unit and cursor together. Keep one undo group
per run and destination. A failed unit advances neither. Checkpointed runs have no cumulative time or call cap.
After interruption require explicit Resume, fresh grants and handles and `cx.cursor::<T>()`.
On cancel discard the open unit. For `JobEnd::Partial(result)` offer the last checkpoint or undo the group.
A partial survey cannot authorize a final plot. CADCraft offers no inference service.

### Changes to make once in craft-libs

1. **M · format, doc and document-bundle.** Frame opaque data and associated assets.
   Verify byte preservation for a future record and refusal before repair on an unknown outer format.
2. **M · ui-contract, menu and keymap.** Retain aliases, enabled actions and input origin by generation.
   Try a user alias collision and a synthetic approval through a floated palette.
3. **L · behavior, ui-panels and ui-canvas.** Add restorable foreign keys, clipped projections and numeric
   gesture controls.
   Restore a missing Properties body and verify keyboard focus and native scrolling.
4. **M · parameter and ID support.** Carry f64 quantities, units and copy remaps without display rounding.
   Round-trip a distant point and two documents with equal local handles.
5. **M · atomic.** Expose same-volume moves and backup restoration to the kit.
   Cancel a ten-drawing batch halfway and compare every untouched file.

### Changes in this app

The kit owns discovery, install, consent, command registration helpers, session calls, views, budgets and cancellation.
Avoid the duplicated dispatch and policy tables in the [EffectCraft audit](../research/effectcraft-audit.md).

1. **S · workspace manifests, lock and registry inventory.** Establish exact pins, wgpu, file versions and
   command counts.
   Compare desktop, CLI and browser reports against an initialized registry in each build.
2. **M · plugin-adapter, app startup, CLI and web.** Attach the shared manager and publish target-specific offers.
   Open a document with a missing entry and observe zero guest calls on load.
3. **M · D/plotstyle.rs, plotter.rs and symbol tables.** Register inert blocks, hatch patterns and styles.
   Remove the package after insertion and verify ordinary hatches retain their definitions.
4. **L · E/cmd.rs and file_access/commands.rs.** Add owned bindings, exact argument policies and alias conflict checks.
   Invoke a denied file operation through menu, macro, MCP and control with identical refusal.
5. **L · E/prompt.rs, session/interactive.rs and U/canvas.rs.** Bridge typed multi-step commands and deferred picks.
   Cancel during an outstanding answer and replay the accepted sequence headlessly.
6. **L · E/session/execute.rs, finite.rs and new plugin_draft.rs.** Adopt a checked drawing and selection atomically.
   Inject a non-finite final vertex and a locked last entity. Compare history and spatial index.
7. **L · E/units.rs, cadcraft_geom and D/store.rs.** Expose scoped exact geometry and coordinate queries.
   Compare remote-origin survey closure and mirrored block insertion against host calculations.
8. **L · E/snap.rs, assoc.rs and U/canvas.rs.** Integrate indexed candidates, ranking and grip previews.
   Evict a referenced object during a pending pick and reject the stale result.
9. **XL · D/entity.rs, entity/proxy.rs, foreign.rs and native format modules.** Add permanent placement ownership
   and fallback geometry.
   Reopen without code, edit another layer and verify unchanged foreign dictionaries and new frames.
10. **XL · solver, dimensions, associations and E/session/execute.rs.** Regenerate declared dependencies on drafts.
    Move a curve and undo its linked text together. Reject circular and overconstrained edits.
11. **L · E/lisp, E/cmd.rs, startup, MCP and control.** Retire installed script loading, startup discovery and
    plugin command registration.
    Port supported numbering, attributes, query and replay workflows to Rust entries and typed action journals.
    Deny script activation, evaluation by entries and inherited grants.
    Test a startup file, nested evaluation request and typed replacement macro. Only the approved macro can
    contribute actions.
12. **L · U/docking.rs, palettes.rs, menus.rs and Properties.** Mount survey, block and layer tools with native restore.
    Disable a floated replacement mid-grip and verify selection and focus recovery.
13. **L · E/session/interactive.rs, table and layer modules.** Publish change sets and native layer policy.
    Verify a temporary assignment restores on cancel and undo never triggers a fresh write.
14. **XL · E/cmd/file.rs, D/plotter.rs and I/plotter.rs.** Replace the single writer seam with resolved lists
    and staged sinks.
    Compare PDF, SVG and PNG crop marks, then trap a writer and verify no output.
15. **L · CLI, E/cmd/exchange.rs and reference manager.** Schedule detached sheet and file operations.
    Change a source during staging. Preserve earlier successes only for an explicit per-item publication.
16. **XL · image, GIS and discipline modules.** Add calibrated underlays, feature records, connectors and schedules.
    Trace an asymmetric scan and reject a wrong frame or dangling fitting before insertion.
17. **XL · scan anchor, view and pick index.** Bind plugin-paged subsets to scoped picks and drawing revisions.
    Move across cache boundaries and reject an evicted point. Compare fits against the source points.

## 8. Reference plugins

Count the [study](../needs/cad-fab.md#3-teardowns) rows after the
[independent check](../needs/checks/cad-fab.md#4-verdicts-retested).
The [shared decisions](../decisions.md) and the offer in §2 determine these design ratings. The older
inventory samples cover narrower tasks and do not contribute to the totals.

**10 checked rows · 2 buildable, 8 with a stated loss, 0 blocked.** The check started at 1, 8 and 1.
D81 moves A01 to buildable. D63 moves A08 to a local workflow with losses. Pass 20 restores the
lighting setup requirement for A09. D98 covers a prepared scene.

| Row | Revision 2 | Contract or remaining loss |
|---|---|---|
| A01 Incremental Numbering | Buildable | D18, D45 and D81 let the same question take a point or keyword. Record Finish, frame and snap references for replay. The host keeps hover local. |
| A02 CADprofi User Blocks | With loss | D64–D65 support a picked library and kept index. D67 excludes managed team updates and floating licences. |
| A03 JTB Batch Publish | With loss | Read linked layouts through the read-only workspace. D75–D76 cover reviewed PDF sheets. No dedicated DWF writer or automatic inherited resource lookup. Physical plotter control waits under D69. |
| A04 2D Quantity Takeoff | Buildable | D57 and D74 cover grouped lengths and closed areas from exact curves, paged rows, scaled inserts and a local report. |
| A05 CAD Standards and Batch Standards Checker | With loss | D30 and D57 support reviewed layer and style fixes. A picked baseline cannot establish native DWS association or every dependent substitution. |
| A06 Carlson Survey | With loss | D63 and D81 cover field files and prompted points. No chained datum service or coordinated raw, point and code updates. Instrument communication waits under D69. |
| A07 Architecture walls | With loss | D20 and D74 cover grips, openings and generation checks. Reciprocal trimming lacks a joint solver. D181 withholds guest reactors. A later notification cannot repair an anchored door inside the wall edit. Invalidate failed sections and refuse stale snaps. |
| A08 CloudWorx | With loss | D63 range reads and D74 anchors allow plugin-paged local slices and fitting. No host scan engine, assured vendor decoder or remote scan service (D67). |
| A09 nXtRender, historical | With loss | D21, D58 and D98 allow rendering a prepared scene and exporting the image. The scene read supplies lights, but the edit surface cannot create a lamp or persist an intensity change. Withhold linked textures without separate authority. |
| A10 Design Master Electrical | With loss | D74 and native tables support a versioned circuit report. No complete discipline solver or automatic project-wide regeneration. |

The [100 drafting checks](../needs/checks/fabrication-workflows.md#cadcraft) distinguish
individual inventory tasks from these ten assessments. For A04 read both occurrences of a scaled
block, transform each into drawing units before summing and reject an open area boundary.
For A01 change an intersection after recording a point and require a stale answer on replay.

### Recommended inventory additions

| Add or correct | Scope |
|---|---|
| JTB Batch Publish | Sheet order, naming and rollback across selected drawings |
| 2D Quantity Takeoff | Nested scaled measurements and a docked table |
| CAD Standards | Layers, dimension styles, linetypes and text styles. First associated baseline wins. |
| Batch Standards Checker | Separate local run with an override and XML report |
| PDFIMPORT | Distinguish vector, text and scan conversion |
| nXtRender | Historical render example. Current availability unverified. |
| CADprofi User Blocks | CC089 child case for machine-wide library collisions and units |
| CC094 | Distinguish an edition-specific CAD integration from printing to PDF |

Additional fixtures from the [inventory](../../redesign/apps/cadcraft.tsv) include CC028 and CC066.
Reject unrestricted script execution and startup injection (D94). CC046–048 can compare local manifests
only. A macro can replay reviewed typed steps but cannot create grants or drive a plotter.

## 9. First five plugins to prove

1. **Hatch library, CC099.** Install data without code. Keep existing hatches intact when the library is removed.
2. **Numbering suite, CC050.** Prove typed prompts, cancellation, command replay, layer checks and one undo.
3. **Survey traverse, CC093.** Test snaps and f64 closure in a rotated view near 10 million drawing units.
4. **Arc text, CC019.** Move a parent, regenerate the label, undo and reopen without the package.
5. **Layered publisher, CC094.** Compare viewport crops and text dimensions, then fail the last page and
   inspect staging.

## 10. Risks and open questions

1. **Version drift.** Inspect manifests, lock, targets, current command registry and all layout writers
   before fixing IDs.
2. **Old writers.** Try a future placement through native, recovery, template and exchange routes. Require
   lossless retention or refusal.
3. **Precision.** Compare world and paper closure at several view origins against the host kernel tolerance.
4. **Latency.** Compare p95 input-to-present with native line drafting on a 200,000-entity fixture and count
   guest calls per frame.
5. **Associativity.** Test a circular link, a locked dependent and an ambiguous endpoint. Verify no
   history on rejection.
6. **Script cutover.** Inventory installed scripts, startup discovery and macro playback. Replace every supported
   workflow before retirement.
7. **Plot fidelity.** Compare glyph metrics, lineweights and clipping across preview, SVG, raster and PDF.
8. **Scan residency.** Plot memory against traversed regions. Reject a snap after eviction or a stale transform.

## 11. First adapter work packages

EffectCraft goes first in the suite. Reuse its kit registration, permission gate, headless runner,
guarded output checks, placement recovery fixtures and host UI binding tests.
Prove drawing precision and sheet output here.

1. **Format and L0.** Inventory headers and all readers first. Preserve unknown records on unrelated save and
   recovery. Require old-reader refusal before placement writes. Install and remove CC099 without changing
   an inserted hatch. Compare desktop and web offers.
2. **Driver and L1.** Bind a hatch generator and expression. Compare the same drawing through preview,
   headless validation, thumbnails, SVG, PDF and print. Inject a missing dependency and stop final output.
3. **Command and L2.** Run CC050 with point, Rotate, Along Curve and Finish. Replay in another view.
   Delete a snap owner and require `StaleAnswer`. Cancel mid-pick and lock the final layer. Neither case
   changes history. Undo the accepted labels once. Check CC093 closure in a rotated, distant frame.
4. **Jobs and publication at L2.** Run CC094 on pinned sheets. Interrupt, reopen without a call, then resume.
   Change a referenced drawing before publication and fail the final move separately. Check receipts,
   rollback and zero plotter calls. Replace a scan during a range read and reject the pending fit.
5. **Entities and L3.** Rebuild CC019 and a wall opening inside a mirrored insert. Remove the provider,
   edit a neighbor and verify a stale snap cannot drive a dimension. Compare saved plot coverage and undo.
   Revoke a Properties replacement mid-drag and restore the native body and focus.
