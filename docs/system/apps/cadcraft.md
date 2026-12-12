# CADCraft · interactive drafting and plotted output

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

This target offer extends the first adapter slice. Advertise each binding only after its host tests pass.
Generate `offers/cadcraft.json` per target. Use the [kind contracts](../kinds.md).
Each native counterpart cites the old study or its follow-up. S is local work and XL crosses several pipelines.
Where the study has no app source line, the study line is the audit anchor. No registration is assumed.

| Kind | Slot | Native counterpart (from study, not verified) | Level | Work and reason |
|---|---|---|---|---|
| `asset.pattern` | Hatch and linetype chooser | CAD 110–119, D/entity.rs:85 | L0 | M · validate spacing |
| `asset.preset` | Dimension, layer and plot styles | CAD 82, D/plotstyle.rs | L0 | M · units and overrides |
| `asset.palette` | Layer color choices | CAD 82, D/plotstyle.rs | L0 | S · map indexed colors |
| `asset.snippet` | Insert symbol or title block | CAD 87–94, E/cmd/blocks | L0 | M · remap table names |
| `asset.template` | New drawing or sheet | CAD 82, D/plotter.rs | L0 | M · paper and insertion units |
| `asset.macro` | Recorded actions | CAD 328–336, E/cmd.rs:79 | L0 | M · typed replay |
| `asset.keymap` | Command aliases and chords | CAD 72, E/cmd.rs:234 | L0 | S · collision policy |
| `asset.workspace` | Saved palette layout | Geometry 17, U/docking.rs | L0 | M · preserve floats |
| `asset.theme` | Palette appearance | CAD 339–345, theme tokens | L0 | S · contrast |
| `asset.locale` | Localized prompt labels | CAD 74, E/prompt.rs:354 | L0 | S · stable keywords |
| `asset.dictionary` | Annotation vocabulary | CAD 94, text commands | L0 | M · style exclusions |
| `vector.generator` | Parametric hatch or symbol | CAD 75, D/entity.rs:85 | L1 | L · exact curves |
| `vector.effect` | Boundary offset or trim | CAD 112–117, cadcraft_geom | L1 | L · geometric tolerance |
| `expr.function` | Dimension or field expression | CAD 80, E/units.rs | L1 | L · typed quantities |
| `raster.effect` | Scanned underlay cleanup | CAD 402–409, image case | L1 | L · calibrated pixels |
| `geometry.snap` | Object snap choices | CAD 81, E/snap.rs and E/assoc.rs:186 | L2 | L · local index and ties |
| `doc.checker` | Standards and audit findings | CAD 413–422, E/session/interactive.rs:642 | L2 | M · reviewable fixes |
| `text.checker` | Annotation suggestions | CAD 94, txt2mtxt | L2 | M · preserve runs |
| `asset.source` | Block and detail library | CAD 119, D/entity.rs:85 | L2 | M · scoped files |
| `data.connector` | Local quantity or GIS source | CAD 78, D/entity/xdata.rs | L2 | L · units and field schema |
| `io.importer` | Import GIS, plot or markup | CAD 82, I/plotter.rs | L2 | L · bounded conversion |
| `io.exporter` | Plot writer and quantity file | CAD 82, E/cmd/file.rs:34 | L2 | L · sheet representation |
| `io.codec` | Raster underlay formats | CAD 82, I/plotter.rs | L2 | M · calibrated image |
| `io.preview` | Block or sheet thumbnail | CAD 76, D/entity/proxy.rs | L2 | M · inert graphics |
| `command` | Command line, Draft and Tool Sets | CAD 72, E/cmd.rs:79 | L2 | L · multi-step prompts |
| `ui.panel` | Docked survey or block table | Geometry 17, U/docking.rs | L2 | M · persistent identity |
| `ui.inspector` | Selection detail palette | Geometry 17, palettes::properties_section | L2 | M · mixed selections |
| `ui.param` | Dimension expression control | CAD 80, E/units.rs | L2 | M · unit parser |
| `ui.page` | Plot options or preferences | CAD 82, D/plotter.rs | L2 | M · preserve trusted output |
| `ui.decorations` | Layer standards badges | Geometry 17, palettes::properties_section | L2 | M · batched rows |
| `ui.status` | Coordinates and closure error | CAD 74, E/prompt.rs:354 | L2 | S · current frame |
| `ui.overlay` | Rubber band and snap marks | Geometry 23, U/canvas.rs | L2 | L · clipping and accuracy |
| `tool.pointer` | Pick, grip and drag | CAD 74, E/prompt.rs:354 | L2 | L · cancel capture |
| `job` | Batch plot, analysis and tracing | CAD 82, E/cmd/file.rs:34 | L2 | L · detached sessions |
| `hook.event` | Command completion and selection | CAD 104, E/session/interactive.rs:642 | L2 | M · ordered changes |
| `hook.timer` | Refresh local schedules | CAD 82, E/cmd/file.rs:34 | L2 | M · cancel stale work |
| `hook.check` | Pre-save or pre-plot check | CAD 82, E/cmd/file.rs:34 | L2 | M · bounded decision |
| `element.object` | Editable equipment or custom entity | CAD 75, D/entity.rs:85 | L3 | XL · regeneration and proxy |
| `element.field` | Live count or area label | CAD 75, D/entity.rs:85 | L3 | L · dependency updates |
| `element.chart` | Quantity diagram in paper space | CAD 91, E/cmd/blocks/extract.rs | L3 | L · plotted fallback |

Closed kinds are `cad.feature`, `raster.generator`, `raster.transition`, `raster.blend`, `color.transform`, `mesh.effect`, `material.node`, `paint.brush`, `motion.modifier`, `table.function`, `audio.effect`, `audio.instrument`, `note.effect`, `text.completion`, `cite.source`, `ui.lane`, `element.widget`, `asset.lut`, `asset.gradient`, `asset.brush`, `asset.shader`, `asset.model`.
No timeline, paint engine, audio, spreadsheet evaluator, bibliography, general widget surface or material graph is offered.
Keep exact solid feature plans in SolidCraft. Use the drawing's primitive and annotation model. Keep screen-only displays in palettes.
Asset macros can be stored at L0. Playback requires the level and grants of every step.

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

- `cad` pages a spatial query with type, layer, extent and visibility predicates.
- Fetch exact geometry, intersections, closest points, offsets, projection, enclosed area and boundary loops.
- Stage insert, transform, erase, explode, trim, layer move, dimension, constrain and parameter changes.
- `vector` exposes planar paths with units, curve direction and winding. Require an explicit projection for 3D input.
- `text` reads annotation runs and applies reviewed replacements preserving style and non-text fields.
- `table` exposes schedules and typed cells. A spreadsheet formula engine is outside this offer.
- `image` reads a bounded calibrated underlay region. Writing traced curves uses `cad`.
- `scene` reads indexed context geometry for sections and spatial jobs. Exact drafting geometry remains in `cad`.
- `graph` exposes declared connectivity, terminals and flow direction for discipline objects.
- Use app commands for page setups, viewport state, drawing extraction and batch journals.

### First 20 command bindings

The approximate count above is **from study, not verified**.
The following names are proposals. Verify each against the live command registry.
Collect concrete IDs, parameter variants, aliases and all entry points before generating SDK signatures.
Classify as Query, Edit or Job. Attach file effects and caller restrictions separately.
Retain block edit, root, enabled, space and lock checks for every lowered operation.
Keep approval, application loading, eval, session replacement, history and physical printing host-only.
Deny unknown commands and variants. Require a deterministic parameter form for automation.

| # | Proposed binding | Exposure and purpose |
|---|---|---|
| 1 | `entities.inBounds` | Query paged handles in one space |
| 2 | `layers.list` | Query locks, styles and plot state |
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
No synchronous guest call on a pointer move. Keep the current question and legal answers in the host.

| Step in a numbering command | Host action | Entry response |
|---|---|---|
| Start | Freeze drawing, space, UCS, selection and revision | Request text or attribute target with filter |
| Pick | Resolve nested entity and writable state | Request start number and optional prefix |
| Input | Validate integer and string length | Request baseline point or Along Curve |
| Point | Resolve snap and defer unresolved intersections | Request direction or selected curve |
| Direction | Format live distance or angle and draw rubber band | Return ordered placement preview |
| Repeat | Record accepted points, undo last draft point on request | Return next number and preview transform |
| Enter | Revalidate each target and final scope | Return typed text and attribute edits |
| Escape | Cancel pending picks, jobs, preview and capture | No publication, even on late reply |

The host parses distances, angles, relative points, keywords and defaults.
Require the reply to match the command invocation, current prompt and input revision.
Return a validation message and keep the same question for recoverable input errors.
Reject unexpected extra answers, invalid handles or replay that ends with a question still open.
Support transparent queries during a native command only when they preserve the active draft.
Never nest an editing command in another command's prompt.
For headless replay record typed accepted answers, resolved units, target references and schema version.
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
Request indexed geometry when the region changes. Cache candidate point, type, owner, subentity and source revision.
For persistent objects add checked snap points to the same native index as primitive endpoints.
Score candidates locally in screen space by aperture, enabled modes, distance and stable tie break.
Honor active viewport, visibility and native cycling. The kit ranks the host-approved candidates on each move without guest calls.
Resolve deferred tangent and intersection picks only when the next point fixes their meaning.
Recheck the exact primitive and frame at acceptance. Discard stale, off-plane or out-of-aperture results.
When a provider stalls, native snaps remain available. A requested missing snap stays visibly unresolved.

### Processor and Element attachment

- Attach `vector.generator` at the evaluated symbol or hatch output before primitive decomposition.
- Attach `vector.effect` to the selected curve or boundary recipe before inserting the result.
- Preserve exact lines, arcs, bulges and knots. Use sampled vertices only for a tolerance-tagged display representation.
- Attach `expr.function` to typed measurement expressions. Bind all dependencies before evaluation.
- Attach `raster.effect` to an underlay plane before thresholding, tracing or display.
- An import `job` deskews a linear grayscale image, labels connected strokes and fits f64 curves.
- Keep pixel-to-world calibration, residuals and source pixels for review. Insert accepted geometry in one transaction.
- Prefer a `graph` for host offset, intersection, projection and image cleanup.
- Use a `kernel` for custom curve functions, geometry classification and deterministic reductions.
- Use a `shader` for raster cleanup or bounded preview. Never infer an exact snap from a shaded pixel.
- A `native` path is conditional on helper qualification. Out-of-core scans need a separate residency proof.

A custom entity is `element.object`. One host variant stores a placement and validated fallback.
Resolve style, parameters, linked entities and view representation before running its pure part.
Return plain geometry, grips, optional snap points, bounds and an explicit explode representation.
Validate finite values, XData limits, reference ownership, vertex budgets and absence of recursive graphics.
Cache by pin, parameters, source revisions, scale, view direction, style, tolerance and font identity.
Use the cache for hit tests, selection, extents, plotting and display. No guest calls per visible object per frame.
For scale-dependent symbols keep distinct model, paper and section representations.
An edit to a grip submits a typed parameter change. Never give guest code an entity-store pointer.

### Constraints and regeneration

Build a dependency graph from declared references and identify affected components on the private draft.
Apply geometric constraints through the host solver. Report conflicting dimensions and residuals.
A fixed input cannot move outside the grant. Reject a solution that changes any unauthorized dependent.
Evaluate associative fields after geometry and use host font metrics for text bounds.
Order affected elements topologically. Reject cycles outside an explicitly solved native component.
Commit geometry, grips, indexes, links and dimensions together. Undo restores a snapshot without guest calls.
A failed required regeneration rejects the edit. Preserve prior graphics with a diagnostic for a missing provider.
Use `hook.event` for post-commit notices. Give observers no synchronous write path into the triggering command.
Handle object locks as native state checked by every writer. A failed hook cannot remove a lock.
For a layer director use an approved action-to-layer mapping at command start with a scoped restore on cancel.

### Plotting, exchange and batch

1. Freeze selected sheets, source revisions, paper size, printable bounds, styles, units and viewport transforms.
2. Check required objects, fonts, linked drawings, image resources and plotted representation coverage.
3. Resolve per-object style, lineweight, visibility and clipping in the host. Make a job-only copy for stamps.
4. Build a sheet display list with f64 millimetres, paths, glyph runs, images, clipping and optional layer IDs.
5. Cache by drawing and dependency digests, sheet, viewport, style table, stamp inputs, quality and font set.
6. Feed the same resolved list to preview and vector writers. Raster output also pins DPI and pixel bounds.
7. `io.exporter` returns staged bytes and page metadata. The host checks format, sheet count and destination.
8. Reserve all normalized names before rendering. Publish a verified group or report precisely which sheets succeeded.
9. Route printer selection, driver configuration and spooling exclusively through native UI.
10. For batch work open one detached session per approved file. Freeze source digests and recheck before replacement.
11. Keep per-file backups and record success, skip, timeout, conflict or failure. A canceled file has no partial edit.
12. Use the same checks through CLI, MCP and control. An unattended job cannot resolve a new grant prompt.

| Delivery route | Required evidence |
|---|---|
| PDF, SVG, PNG and custom writers | Match page bounds, clipping, lineweights, text metrics and permitted layers |
| Plot Preview, sheet publish and physical print | Same sheet revision, with user-controlled physical submission |
| Native save, autosave and recovery | Opaque payload, graphics and owner keys preserved without activation |
| DXF, DWG and external block exchange where supported | Prove lossless carrier or require explicit conversion to plain geometry |
| Quantity CSV, schedules, GIS and plot import | Include drawing identity, units, coordinate frame and source mapping |
| Clipboard, block library and cross-app transfer | Remap references, strip grants and keep incompatible objects inert |

## 5. UI integration

Use the [shared UI](../ui.md). Keep the command line, status readout, selection and plot confirmation native.
Show the owning package beside a qualified action. Never replace a built-in by claiming its alias.
Offer actions in Draft, Tool Sets, selection context, search and documented keyboard scopes.
Display one active prompt with selectable keywords, default value, coordinate mode and cancel hint.
Represent Dynamic Input through the same state as the command line. Keyboard and pointer answers must agree.
Capture keyboard focus in text entry. Escape unwinds the innermost question before ending a transparent query.

Add a survey palette with virtual rows, bearing fields, closure diagram and row-to-entity selection.
Clip retained display lists to the current viewport. Keep pan, zoom and native marker highlighting local.
Represent a 3D pick as a ray plus ranked hits. Require a selected workplane before planar construction.
When paper windows overlap, show the candidate windows and resolve an explicit target before inverse projection.
Offer grip dragging with numeric alternatives. Keep the last valid preview while a newer answer is pending.
Cancel grips when the owning tab, coordinate system, object generation or lock changes.

At L3 append checks and quantities to Properties and layer summaries to a layer palette.
Permit user-selected replacement of the inner Properties body only.
Keep the outer scroll area, context menu, title, focus return and Restore built-in outside the guest.
Use the kit graph widget for a discipline connectivity panel if needed. No general node editor slot.
Keep file dialogs, plugins, approvals, history and paper destination controls protected.

## 6. Persistence

Use [shared placement frames](../persistence.md). Current format facts are **from study, not verified**.
The earlier study reports preservation of some foreign metadata and read-only proxy graphics.
It does not establish a lossless plugin carrier or the behavior of an old native writer.

1. Inventory native file headers, version negotiation, backups, recovered files, library fragments and all writer dispatches.
2. Reserve the next required native version. If old readers ignore newer versions, require a new outer signature.
3. Store one framed placement on the owning custom entity, field, chart or live processor result.
4. Put drawing-wide connectivity, styles and typed references in an owned drawing collection keyed by durable identities.
5. Keep view-specific fallback primitives and verified coverage alongside each representation.
6. Keep external classes, dictionaries and foreign reactors opaque. Never reuse reserved XData names for plugin frames.
7. Preserve unknown bytes and associated resources on unrelated changes. Missing objects remain selectable and visibly read-only.
8. Permit movement without the provider only if the complete representation supports a host-owned outer transform.
9. Copy with fresh owner IDs only when all external references can be remapped. Otherwise offer an exploded copy.
10. Reopening performs no guest calls. Re-evaluate on an admitted user action. Upgrading runs a pure conversion on a copy.
11. A stale representation cannot authorize final plots. Stop or request an explicit bake with listed losses.
12. Test previous-reader refusal, Save As, recovery, external references, clipboard, block insertion and undo before enabling live writes.

## 7. Required changes

Use S under 200 lines, M under 800, L under 2,500 and XL above 2,500.
App module names are **from study, not verified** or proposed additions.
Keep the coordinator in `crates/plugin-adapter`. Budget the native geometry, storage and UI changes separately.

### Changes to make once in craft-libs

1. **M · format, doc and document-bundle.** Frame opaque data and associated assets.
   Verify byte preservation for a future record and refusal before repair on an unknown outer format.
2. **M · ui-contract, menu and keymap.** Retain aliases, enabled actions and input origin by generation.
   Try a user alias collision and a synthetic approval through a floated palette.
3. **L · behavior, ui-panels and ui-canvas.** Add restorable foreign keys, clipped projections and numeric gesture controls.
   Restore a missing Properties body and verify keyboard focus and native scrolling.
4. **M · parameter and ID support.** Carry f64 quantities, units and copy remaps without display rounding.
   Round-trip a distant point and two documents with equal local handles.
5. **M · atomic.** Stage a sheet group, backups and per-file results.
   Cancel a ten-drawing batch halfway and compare every untouched file.

### Changes in this app

The kit owns discovery, install, consent, command registration helpers, session calls, views, budgets and cancellation.
Avoid the duplicated dispatch and policy tables in the [EffectCraft audit](../research/effectcraft-audit.md).

1. **S · workspace manifests, lock and registry inventory.** Establish exact pins, wgpu, file versions and command counts.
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
9. **XL · D/entity.rs, entity/proxy.rs, foreign.rs and native format modules.** Add permanent placement ownership and fallback geometry.
   Reopen without code, edit another layer and verify unchanged foreign dictionaries and new frames.
10. **XL · solver, dimensions, associations and E/session/execute.rs.** Regenerate declared dependencies on drafts.
    Move a curve and undo its linked text together. Reject circular and overconstrained edits.
11. **L · E/lisp, E/cmd.rs, startup, MCP and control.** Retire installed script loading, startup discovery and plugin command registration.
    Port supported numbering, attributes, query and replay workflows to Rust entries and typed action journals.
    Keep explicit user scripts only as a host action without plugin registration, management, evaluation by entries or inherited grants.
    Test a startup file, nested evaluation request and typed replacement macro. Only the approved macro can contribute actions.
12. **L · U/docking.rs, palettes.rs, menus.rs and Properties.** Mount survey, block and layer tools with native restore.
    Disable a floated replacement mid-grip and verify selection and focus recovery.
13. **L · E/session/interactive.rs, table and layer modules.** Publish change sets and native layer policy.
    Verify a temporary assignment restores on cancel and undo never triggers a fresh write.
14. **XL · E/cmd/file.rs, D/plotter.rs and I/plotter.rs.** Replace the single writer seam with resolved lists and staged sinks.
    Compare PDF, SVG and PNG crop marks, then trap a writer and verify no output.
15. **L · CLI, E/cmd/exchange.rs and reference manager.** Schedule detached sheet and file operations.
    Corrupt one source and change another during staging. Report both while preserving other successes.
16. **XL · image, GIS and discipline modules.** Add calibrated underlays, feature records, connectors and schedules.
    Trace an asymmetric scan and reject a wrong frame or dangling fitting before insertion.
17. **XL · scan storage, view and pick index.** Page point data with bounded memory and selection lifetimes.
    Move across cache boundaries and reject an evicted point. Withhold full scan support until this passes.

## 8. Reference plugins

[Inventory](../../redesign/apps/cadcraft.tsv) and [document work packages](../../redesign/pair/documents.md).
Reference descriptions are **from study, not verified**. The mapping and estimates below are proposals.
Grades assume the changes in section 7. Each measures the inventoried workflow recreated in Rust.
“Session” means ordinary session work. “Data” means inert content. Graph, shader, kernel and native identify compute paths.
An em dash in the API column means the host supplies all inputs. “Common” uses the common model. Named families and app commands add domain access.
R means `document.read`, E `document.edit`, P `document.propose`, M `media.read`, F `files`, B `background`, N `native` and T `transfer`.
Limit each grant to the stated target. Grant letters describe the entries doing that work. Pure Processors have no document grant.
A file destination belongs to the invoking export action. A Provider returns bytes or proposals and cannot publish by itself.

CC073 doubles as a standards checker. Add layer names, dimension-style mismatches and out-of-tolerance geometry to its findings.
A correction always carries the original drawing revision. A stale suggestion requires another check.

| Case and workflow | Kinds | Work by part | Document API | Grants | Earliest result |
|---|---|---|---|---|---|
| CC001 Architecture | `element.object`, `job` | Graph sections, session layout | cad + scene | R E | L3 |
| CC002 Mechanical | `asset.snippet`, `element.object`, `command` | Data parts, graph holes, session BOM | cad + table | R E | L3 |
| CC003 Electrical | `element.object`, `job` | Kernel connectivity, session reports | graph + cad | R E F | P project-wide atomicity |
| CC004 MEP | `element.object`, `tool.pointer` | Graph route, session grips | cad + graph | R E | L3 |
| CC005 Map 3D | `io.importer`, `data.connector` | Kernel transform, session mapping | cad | R E F | L2 |
| CC006 Plant 3D | `element.object`, `job` | Graph routing, session sheets | cad + scene | R E F | P project database |
| CC007 Raster Design | `raster.effect`, `job`, `command` | Graph cleanup, kernel trace, session insert | image + cad | R M E F | L2 |
| CC009 Express Tools | `command` | Session prompts | app commands | R E | L2 |
| CC010 SUPERHATCH | `command`, `vector.generator` | Session boundary, graph tile | cad + vector | R E | L2 |
| CC012 TCOUNT | `command` | Session UCS sort | text + cad | R E | L2 |
| CC013 BURST | `command` | Session explode | app commands | R E | L2 |
| CC014 ATTOUT and ATTIN | `io.exporter`, `command` | Session attribute exchange | cad + table | R E F | L2 |
| CC019 ARCTEXT | `element.object`, `tool.pointer` | Graph glyphs, session grips | cad + text | R E | L3 |
| CC022 DIMEX and DIMIM | `command`, `io.exporter` | Session style mapping | app commands | R E F | L2 |
| CC027 Action Recorder | `command`, `asset.macro` | Session capture, data replay | app commands | R E | L2 |
| CC028 VBA module | `command` | Session subset only | app commands | R E | B unrestricted runtime |
| CC030 Core Console | `job` | Session batch | app commands | R E F | L2 |
| CC031 Sheet Set Manager | `ui.panel`, `element.field`, `job` | Session sheets, graph fields | cad + app commands | R E F | L3 |
| CC032 Data Extraction | `job`, `io.exporter` | Session query and report | cad + table | R E F | L2 |
| CC035 Plot and publish | `job`, `io.exporter` | Graph sheets, session staging | app commands | R F | L2 |
| CC037 Dynamic blocks | `element.object`, `tool.pointer` | Graph actions, session grips | cad | R E | L3 |
| CC038 Block constraints | `command` | Session native solve | cad | R E | L2 |
| CC042 Count | `ui.panel`, `element.field` | Session region, kernel count | cad + table | R E | L3 |
| CC048 Vault | `ui.panel`, `hook.event` | Session reference audit | common | R B | P remote checkout |
| CC050 Incremental Numbering | `command`, `tool.pointer` | Session prompt sequence | cad + text | R E | L2 |
| CC051 Batch Attribute Editor | `job` | Session per drawing | cad | R E F | L2 |
| CC053 Areas to Field | `element.field`, `expr.function` | Graph area, kernel sum | cad | R E | L3 |
| CC054 Associative Textbox | `element.object` | Graph bounds and frame | cad + text | R E | L3 |
| CC056 Object Lock | `command` | Session set native lock | app commands | R E | L2 |
| CC059 Block Counter | `command` | Session schedule | cad + table | R E | L2 |
| CC062 Layer Director | `command`, `asset.preset` | Session scoped rule, data mapping | app commands | R E | L2 |
| CC067 ToolPac | `command`, `ui.panel`, `job` | Session utilities and batch | app commands | R E F | L2 |
| CC073 GeoTools | `doc.checker`, `job` | Kernel topology, session proposals | cad + vector | R P F | L2 |
| CC075 Rebar quantities | `element.object`, `command` | Graph callout, session schedule | cad + table | R E | L3 |
| CC080 AutoTURN | `element.object`, `tool.pointer` | Kernel sweep, session preview | cad | R E | L3 |
| CC081 ParkCAD | `element.object`, `job` | Kernel layout, graph boundaries | cad + table | R E | L3 |
| CC090 CloudWorx | `element.object`, `geometry.snap`, `job` | Kernel slice, session candidates | scene + cad | R F | P streaming residency |
| CC093 Survey | `command`, `ui.panel` | Session traverse, graph closure | cad | R E F | L2 |
| CC094 Layered PDF | `io.exporter`, `job` | Graph lists, kernel encoding | app commands | R F | L2 |
| CC095 RadicalPurge | `doc.checker`, `command` | Session usage and approved purge | cad + app commands | R P E | L2 |

### Coverage of all 100 cases

Each case appears once at the first level that covers its workflow. Numbers are the suffixes of the inventory IDs.
The cumulative column includes earlier levels. P means a useful subset. B means the central operation is blocked.

| Result | New cases | Cumulative full | Inventory numbers |
|---|---:|---:|---|
| L0 | 3 | 3 | 33, 40, 99 |
| L1 | 0 | 3 | — |
| L2 | 56 | 59 | 5, 7, 9–17, 20–22, 24–27, 29–30, 32, 34–35, 38–39, 41, 43–45, 49–51, 56–62, 64–65, 67, 69–74, 78, 82, 93–98 |
| L3 | 23 | 82 | 1–2, 4, 18–19, 31, 36–37, 42, 52–55, 68, 75–77, 80–81, 86–87, 89, 100 |
| P | 15 | — | 3, 6, 8, 23, 46–48, 63, 83–85, 88, 90–92 |
| B | 3 | — | 28, 66, 79 |

No case is complete with only a new pure Processor beyond the three data packs.
Treat CC029 and related batch tools as typed replay. Treat CC035 as file publication plus trusted host printing.
CC003, 006, 008, 085 and 088 need a project database, coordinated changes or exact production geometry beyond the drawing.
CC023 supports explicit field refresh. Opening a drawing cannot trigger a guest file read.
CC046–048, 083 and 084 get local manifests and exchange only. Remote services stay disabled.
CC063 can log admitted actions. It cannot inspect private interpreter calls.
CC090–092 can work on bounded subsets. Full scan streaming and any native helper require separate qualification.
CC028 requires unrestricted runtime access, CC066 startup injection and CC079 bundling a different host.
None is an operation the offer can grant.

## 9. First five plugins to prove

1. **Hatch library, CC099.** Install data without code. Keep existing hatches intact when the library is removed.
2. **Numbering suite, CC050.** Prove typed prompts, cancellation, command replay, layer checks and one undo.
3. **Survey traverse, CC093.** Test snaps and f64 closure in a rotated view near 10 million drawing units.
4. **Arc text, CC019.** Move a parent, regenerate the label, undo and reopen without the package.
5. **Layered publisher, CC094.** Compare viewport crops and text dimensions, then fail the last page and inspect staging.

## 10. Risks and open questions

1. **Version drift.** Inspect manifests, lock, targets, current command registry and all layout writers before fixing IDs.
2. **Old writers.** Try a future placement through native, recovery, template and exchange routes. Require lossless retention or refusal.
3. **Precision.** Compare world and paper closure at several view origins against the host kernel tolerance.
4. **Latency.** Compare p95 input-to-present with native line drafting on a 200,000-entity fixture and count guest calls per frame.
5. **Associativity.** Test a circular link, a locked dependent and an ambiguous endpoint. Verify no history on rejection.
6. **Script cutover.** Inventory installed scripts, startup discovery and macro playback. Replace every supported workflow before retirement.
7. **Plot fidelity.** Compare glyph metrics, lineweights and clipping across preview, SVG, raster and PDF.
8. **Scan residency.** Plot memory against traversed regions. Reject a snap after eviction or a stale transform.

## Spine change requests

- Specify deferred intersection picks and coordinate-frame capture in recorded `command` answers.
- Specify how `entity@1` remaps `element.object` grips, named snap points and plotted graphics during block insertion.
- Add a resolved sheet display-list input to `io.exporter` and an explicit paper-space decoration slot.
