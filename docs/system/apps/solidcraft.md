# SolidCraft · parametric features and assemblies

Design only. Nothing in this proposal is built yet.
The first geometry proof is an editable gear. A user changes the pitch, rebuilds a dependent assembly,
undoes once and can still inspect the part without the package.

## 1. Snapshot

The study compares SolidCraft’s parametric modeler with Fusion and SOLIDWORKS.
**Every current-host fact here is from study, not verified.** No local repository is available.
S denotes the [SolidCraft study](../../redesign/apps/solidcraft.md) at `3c7e5fd00a85`.
G denotes the later [geometry study](../../redesign/pair/adapters-geometry.md) at `0e0826f7b78c`.
Numbers after S and G are study lines. E, D and U stand for `crates/{engine,doc,ui-egui}/src`.

| Area | From study, not verified | Evidence |
|---|---|---|
| UI | Local solidcraft-ui-egui, solidcraft-ui-kit and solidcraft-panel-layout 0.62.0. Vendored egui 0.37.0. No locked Craft UI binding reported. No established craft-libs pin or wgpu version in the studies. | G33, Cargo.toml and Cargo.lock |
| Targets | Desktop component route on supported architectures, CLI and a browser app. Browser component parity unproved. | S25,48, `apps/solidcraft-cli/src/plugin.rs` |
| Runtime | Local craft-plugin and craft-plugin-wasm. WIT worlds for commands, import, export, dialogs, panels and screens. Wasmtime 48.0.11 in the earlier lock. | S17,25,48, `crates/craft-plugin/wit/plugin.wit` |
| Commands | Inspection, install and execution routes and JSON command forwarding. Total registry count unknown. | S18, `E/cmd/plugin.rs`, `E/plugin.rs` |
| Document | Features, assemblies, drawings, occurrence paths, configurations and persistent face and edge names. | S20, `D/document.rs`, `assembly.rs`, `drawing.rs`, `persistent_name.rs`, `project.rs` |
| Format | `D/plugin_data.rs` has Files and Meta. Actual container, schema, old-reader behavior and general opaque retention unknown. | S22, G39 |
| Evaluation | `Session::compute_commands`, scratch validation, current-result checks and snapshot adoption. Compare new and changed feature failures. | S18–19, G39, `E/lib.rs` |
| Undo | Later study identifies `ComputedCommands::coalesce_undo` and `Session::accept_commands(prepared)`. `accept_computed` takes a session. | G39 |
| Delivery | Import, export and conversion routes. Exporter access to requested plugin data is reported incomplete. | S21, `E/plugin/import.rs`, `E/plugin/export.rs` |

The rest is proposed. Verify both revisions before reusing any symbol.
Use [adapter](../adapter.md), [engine](../engine.md) and the [spine](../00-spine.md) as the binding contract.

## 2. Kinds hosted and slots

This target offer extends the first adapter slice. Advertise each binding only after its host tests pass.
Generate `offers/solidcraft.json` separately for desktop, CLI and web.
The [kind contracts](../kinds.md) govern entries. Grades range from local S to cross-pipeline XL.
The study cites modules and symbols without app source line numbers. The table uses study anchors.

| Kind | Slot | Native counterpart (from study, not verified) | Level | Work and reason |
|---|---|---|---|---|
| `asset.model` | Catalog part chooser | S20 D/assembly.rs | L0 | M · part units |
| `asset.template` | New component or sheet | S20 D/document.rs | L0 | M · remap dependencies |
| `asset.preset` | Feature or print defaults | S23 U/plugin_menu.rs | L0 | S · dimensions |
| `asset.snippet` | Sketch profile insert | S20 D/document.rs | L0 | M · references |
| `asset.palette` | Material swatches | S23 U/plugin_screens.rs | L0 | S · color spaces |
| `asset.theme` | Appearance | S23 U/app_plugins.rs | L0 | M · UI binding |
| `asset.workspace` | Panel layouts | G33 panel_runtime/production.rs | L0 | L · local dock |
| `asset.keymap` | Ribbon shortcuts | S23 U/plugin_menu.rs | L0 | S · conflicts |
| `asset.locale` | Translated tools | S23 EntryDialog | L0 | S · scope labels |
| `asset.dictionary` | Drawing glossary | S20 D/drawing.rs | L0 | M · annotation runs |
| `cad.feature` | Feature tree generator | S19–20 Session::compute_commands, D/document.rs | L1 | XL · persistent topology |
| `mesh.effect` | Feature tree mesh modifier | S20 D/document.rs | L1 | XL · exactness boundary |
| `vector.generator` | Sketch profile and outline | S20 D/document.rs | L1 | L · analytic curves |
| `vector.effect` | Sketch profile and outline | S20 D/document.rs | L1 | L · analytic curves |
| `expr.function` | Parameter expression | S19 Session::execute | L1 | L · unit inference |
| `geometry.snap` | Sketch and axis candidates | G41 view_pick.rs | L2 | L · occurrence resolution |
| `doc.checker` | Design or drawing diagnostics | S18 accept_plugin_session | L2 | M · stale findings |
| `text.checker` | Drawing note checks | S20 D/drawing.rs | L2 | M · retain fields |
| `asset.source` | Fastener catalog | S21 import_file | L2 | M · offline sources |
| `data.connector` | Local BOM mapping | G33 bom_panel | L2 | M · typed quantities |
| `io.importer` | File translators and post processing | S21 import_file and export_file | L2 | L · exact shape streams |
| `io.exporter` | File translators and post processing | S21 import_file and export_file | L2 | L · exact shape streams |
| `io.codec` | Exchange encoders | S21 convert | L2 | L · fidelity |
| `io.preview` | Catalog preview | S23 preview_commands | L2 | M · bounded mesh |
| `command` | Modeling ribbon and search | S18 E/cmd/plugin.rs | L2 | M · typed context |
| `ui.panel` | Assembly and design panes | G33 panel_runtime/production.rs | L2 | L · framework port |
| `ui.inspector` | Feature properties | S23 EntryDialog | L2 | M · picks |
| `ui.param` | Profile editor | S23 preview_commands | L2 | M · dimension draft |
| `ui.page` | Exchange options | S21 export_file | L2 | M · protected Apply |
| `ui.decorations` | Feature warnings | S19–20 D/document.rs | L2 | M · batch visible IDs |
| `ui.status` | Rebuild progress | S23 poll | L2 | S · latest state |
| `ui.overlay` | Pitch and stress overlays | G41 view_pick.rs | L2 | L · section clipping |
| `tool.pointer` | Axis and face picking | G41 view_pick.rs | L2 | L · stale selection |
| `job` | Simulation, nesting and CAM | S19 compute_commands | L2 | XL · geometry lifetime |
| `hook.event` | Design and link changes | S22 design_notifications | L2 | M · coalescing |
| `hook.check` | Before artifact export | S21 export_file | L2 | M · diagnostic timing |
| `element.object` | Live design object or setup | S20 D/document.rs | L3 | XL · rebuild and identity |
| `element.field` | Associative balloon | S20 D/drawing.rs | L3 | L · projected references |
| `element.chart` | Drawing study plot | S20 D/drawing.rs | L3 | M · fallback vectors |

Closed kinds are `raster.effect`, `raster.generator`, `raster.transition`, `raster.blend`, `color.transform`, `material.node`, `paint.brush`, `motion.modifier`, `table.function`, `audio.effect`, `audio.instrument`, `note.effect`, `text.completion`, `cite.source`, `ui.lane`, `hook.timer`, `element.widget`, `asset.lut`, `asset.gradient`, `asset.brush`, `asset.pattern`, `asset.shader`, `asset.macro`.
Keep painting, general compositing, audio, time, spreadsheets, text completion and arbitrary screens outside the offer.
Use local command bindings for automation. Keep manufacturing and analysis jobs explicitly invoked.

## 3. Document API

Use the [three API levels](../document-api.md). Keep geometry authority with the host kernel.

| Common node | Properties or links |
|---|---|
| Design | Revision, unit system, active configuration, linked sources and edit scope |
| Part definition | Part number, parameters, feature order and bodies |
| Parameter | Dimension, expression, evaluated f64 quantity, limits and dependency IDs |
| Sketch | Plane, exact segments, construction flags and constraints |
| Feature | Stable ID, type, input references, output names, suppression and rebuild diagnostics |
| Body | Solid or surface, tolerance, named faces and edges, evaluation revision |
| Assembly occurrence | Definition, path, active configuration, transform, visibility and suppression |
| Mate | Referenced frames, relation, limits, residual and solve status |
| Sheet body | Thickness, grain, bends, allowance and flat-pattern correspondence |
| Drawing | Sheets, views, annotations, projected-edge links and BOM rows |
| Setup or study | Source revision, coordinate frame, material, inputs, result reference and stale state |

Use `cad` for exact geometry, persistent picks, sketches, features, dimensions and constraints.
Use `scene` for occurrence transforms, meshes, camera, lights and material bindings.
Use `graph` for parameter dependencies, connection ports and job ordering.
Use `vector` for oriented flat outlines, `table` for BOM rows and `text` for annotation spans.
Issue handles for one design revision and configuration. Page large selections by occurrence.
Stage typed parameter changes, profile creation, native extrude or sweep, mate, suppression and drawing operations.
Validate units, scope, ownership, expression cycles and each provisional result reference.

### First 20 command bindings

The command total is unknown **from study, not verified**. These are proposed binding names.
Inventory the initialized registry per build. Classify each argument variant as Query, Edit or Job.
Generate SDK signatures from audited descriptors. Declare external file effects separately.
Keep raw forwarding, install, grant changes, arbitrary scripts, hardware and journal control host-only.

| # | Proposed binding | Exposure and use |
|---|---|---|
| 1 | `parameters.list` | Query typed values and dependencies |
| 2 | `parameters.apply` | Edit one checked vector |
| 3 | `topology.resolve` | Query named face or edge |
| 4 | `geometry.section` | Query exact planar loops |
| 5 | `sketch.insert` | Edit constrained profile |
| 6 | `feature.extrude` | Edit solid with extent limits |
| 7 | `feature.sweep` | Edit along named path |
| 8 | `feature.boolean` | Edit explicit tool and target |
| 9 | `features.suppress` | Edit configuration scope |
| 10 | `features.rebuild` | Job on private design |
| 11 | `assembly.occurrences` | Query hierarchy and effective state |
| 12 | `assembly.insert` | Edit selected parent only |
| 13 | `mates.add` | Edit with solution check |
| 14 | `properties.patch` | Edit scoped metadata |
| 15 | `sheet.flatPattern` | Query exact profile and bends |
| 16 | `drawing.project` | Edit associative view |
| 17 | `drawing.annotate` | Edit linked note or balloon |
| 18 | `bom.rows` | Query configured rollup |
| 19 | `setup.snapshot` | Query stock and coordinate frames |
| 20 | `exchange.publish` | Job to approved destination |

## 4. Compute integration

Use [compute](../compute.md). Distinguish a mesh modifier from an exact parametric feature.

| Boundary | Representation | Rule |
|---|---|---|
| Parameters | f64 quantities normalized to millimetres and radians | Preserve authored units and expressions |
| Sketch | Exact segments, knots, constraints and plane | Preserve winding and tolerance |
| Solid | Host-owned boundary representation and persistent names | Use scoped handles and typed operations |
| Mesh | Indexed vertices, normals, UV and triangle provenance | State chord error and frame. Never promote silently to exact geometry |
| Assembly | Occurrence path, configuration, transform and link digest | Keep repeated parts distinct |
| Simulation | Indexed analysis mesh, material, loads, units and result fields | Preserve solver settings, convergence and source correspondence |
| Drawing | Sheet millimetres, projected curves, scale and view ID | Resolve edge ambiguity on the host |

### Feature tree and rebuild

At L1 `mesh.effect` takes mesh buffers after host tessellation. Use it for derived surfaces or preview.
`vector.generator` and `vector.effect` produce sketch outlines. `expr.function` evaluates typed parameter expressions.
None of these returns a kernel pointer or an exact solid by writing triangles.
At L1 `cad.feature` takes named topology and emits a `graph` of exact host operations with named results.
At L2 a `command` collects picks and creates an editable native sketch and feature sequence.
The Processor placement owns generating parameters and persistent inputs. At L3 `element.object` may link several placements.

1. Capture the insertion point, rollback position, configuration, owning definition and linked revisions.
2. Resolve the selected axis, end face and profile plane. Reject a suppressed source or stale pick.
3. Validate gear kind, tooth count, module, pressure angle, thickness, helix and dimensional consistency.
4. Build a bounded tooth profile using a `kernel` or host `graph` operations. Validate closure and self-intersections.
5. Use the host sketch, pattern and sweep or extrusion commands to construct editable geometry.
6. For a change, update owned features in place when identities still match. Preserve downstream links.
7. Expand dirty dependencies in feature order. Evaluate sketches, exact features, mates and drawing references on scratch.
8. Compare failing feature IDs and diagnostics to the initial snapshot. Reject new or changed failures.
9. Check `ComputedCommands::is_current`, selection stamp, scope, link digests, grants and cancellation before adoption.
10. Coalesce undo and use `Session::accept_commands(prepared)` on the owner thread. Publish notifications after adoption.
11. A pure selection result creates no design history. A canceled preview never writes the journal.
12. Preserve native recipes on reopen. For guest-dependent recomputation show stale status and require admitted regeneration.

Keep worker results private until validated. A job may optimize a recipe but cannot publish native geometry directly.
Key exact results by input shape, upstream feature IDs, parameters, tolerances, kernel version, pin and configuration.
Key tessellation separately by chord and angular error. Include occurrence transforms in world-space results.
Use a `shader` for stress display, shaded preview or clearance heatmaps. It cannot certify a fit.
Use a `native` helper only after platform isolation and separate approval for expensive solvers or translators.

### Persistent names and assembly edits

Save definition, occurrence path, configuration, owning FeatureId, FaceName or EdgeName and topology revision.
Resolve through `resolve_placed` for a picked occurrence and `resolve_at` for definition-local work.
Present missing, ambiguous and stale as different failures. Never choose the closest face after a split.
For a hole insert, derive a local axis and seating face from exact geometry, then transform into assembly space.
Stage the complete fastener stack, mates and item properties together. Reject incompatible units or overconstraint.
Changing a definition affects all instances. Require an explicit scope choice before modifying shared geometry.
Compute BOM quantities per occurrence path before grouping by definition, configuration and part number.
Distinguish hidden, suppressed, excluded and promoted items. Two promoted groups of three must yield six items.
Edit a grouped property only after resolving every member. A locked final member rejects the whole patch.

### Jobs and export

- **Nesting.** Resolve flat profiles and bend records. Convert to stock coordinates with grain, clearance and rotation constraints.
  Check exact containment and collisions after a kernel search. Report yield, reusable offcuts and explicitly unplaced parts.
- **Simulation.** Pin geometry, mesh settings, loads, material units, constraints and solver revision.
  Execute bounded graph or kernel work, report residuals and mark unconverged results incomplete.
  Map fields to the source geometry and discard late results after configuration, link or topology changes.
- **CAM.** A `job` takes an approved setup, stock, fixture and selected geometry revision.
  Return reviewable operation records, a simulation overlay and staleness diagnostics. Keep machine execution unavailable.
  A post processor is an `io.exporter` over reviewed operations and an explicit target profile.
  Refuse mismatched units, unknown operations and changed setups. Stage a local artifact for independent review.
- **Rendering bridge.** Resolve a scene snapshot with explicit transforms, mesh precision, cameras and texture digests.
  Hand off a file group. No foreign application launch, live socket or ambient texture lookup.

| Route | Output gate |
|---|---|
| Exact exchange, PMI and repair | Report unsupported topology, units and annotation loss before STEP, QIF or translator output |
| Mesh and scene | Pin tessellation and setup frame for OBJ or renderer packages |
| Sheet metal and sections | Check bend direction, thickness, layer semantics and closed paths for DXF, SVG and slice streams |
| Drawings and print | Validate projected references, sheet scale, fonts and margins. Printing remains host-controlled |
| BOM, inspection and PDM | Bind CSV, report and local manifest to revision and configuration |
| Manufacturing | Verify planned operation set and reviewer-selected post profile before file publication |
| Batch, CLI, control and conversion | Same preflight for every configuration, child and sidecar, including `E/plugin/export.rs` replacement |

Stage all artifacts independently of design undo. Publish one file or a new directory by atomic replacement.
For existing directories report exact partial outcomes and keep failed destinations intact.
Validate normalized filenames, reserved targets, missing dependencies and permissions before publishing.
A preview tessellation cannot satisfy an exact file request.

## 5. UI integration

Use [UI](../ui.md). Qualify one Craft UI and egui graph before enabling panels.
Mount a themed body in the production BOM slot with native title, footer, selection and Apply.
At L2 add a separate BOM inspector. At L3 append audit columns or let the user replace the table body.
Keep the built-in body and keyboard focus recoverable after disable, stale patches or a worker crash.
Place generator actions in the modeling ribbon and search. Show ownership and a stale badge in the feature tree.
Use a generated dimension inspector, explicit unit editor, pick filters and an exact rebuild status.
Draw a 2D section in sketch coordinates and dimensioned outlines in sheet coordinates.
Map a 3D camera ray through occurrence transforms. Refine picks against exact faces with section clipping.
Index `geometry.snap` candidates per sketch plane and occurrence. The kit ranks them locally on pointer moves.
Host the pitch circle and axis gizmo locally. Queue only the newest scratch preview.
Use a bounded node view for parameter dependencies. Do not permit arbitrary feature tree reordering.
Keep machine controls, file confirmation, native selection capture and grant dialogs outside plugin bodies.

## 6. Persistence

Current file details are **from study, not verified**. Files and Meta are candidate carriers.
Use [placement frames](../persistence.md) and require a versioned native envelope before any live writes.
Store a placement on its owning feature, setup or drawing element. Put references to owned children in the same snapshot.
Store exact persistent names, typed parameter values, source revisions, configuration and fallback references.
Keep an ordinary native feature sequence for editable output. A display mesh is a display-only fallback.
Verify byte preservation through undo, save, archive copy, linked design, template, autosave and recovery.
Preserve unknown records and retired metadata inertly. Do not execute old components or import old grants.
Keep existing documents readable. Prove old binaries refuse the new layout before enabling saves.
If current headers are permissive, change the required outer signature and test repair and backup routes.
Missing providers leave inspectable results. Block exact export when required regeneration is unresolved.
Offer explicit conversion to a native result with loss review. One undo restores the full placement.

## 7. Required changes

S under 200 lines, M under 800, L under 2,500 and XL above 2,500.
Module anchors are **from study, not verified** or proposed additions.

### Changes to make once in craft-libs

1. **L · ui-panels, behavior and ui-contract.** Share body switching and projection focus.
   Prove keyboard navigation, restore and resize inside a retained native footer.
2. **M · format and doc.** Preserve opaque frames and verified fallback references.
   Round-trip a newer frame through recovery and reject an unsupported outer version.
3. **M · parameter, identity and command registration.** Carry f64 units, durable keys and operation exposure.
   Reject a length supplied as an angle and a stale occurrence after copy.
4. **M · atomic and document-bundle.** Stage configuration groups and dependency manifests.
   Fail the last writer and verify original files and journal remain intact.

### Changes in this app

Keep activation, calls, grant checks, scheduling and rendering of views in the kit.
The [EffectCraft audit](../research/effectcraft-audit.md) motivates a separate count for native domain work.

1. **M · manifests, lock, CLI and web entry points.** Inventory registry, format, old plugin routes and dependency pins.
   Record live per-target IDs, worker limits and screen behavior before removing the old path.
2. **L · U/panel_runtime/production.rs, bom_panel.rs and UI kit.** Qualify a Craft UI pin with vendored egui.
   Mount, float and restore a BOM body. Withhold the binding if duplicate toolkit types remain.
3. **L · crates/plugin-adapter, E/cmd/plugin.rs and startup.** Replace intake, install, inspection and grants with the kit.
   Exercise a changed digest and a denied action through GUI, control and CLI.
4. **XL · crates/craft-plugin, craft-plugin-wasm, U/app_plugins.rs, plugin_menu.rs and plugin_screens.rs.** Retire WIT worlds and parallel activation.
   Port forms, panels, notifications, progress and bounded screen drawing. Remove direct viewport image injection.
   Compare each behavior before cutover. Hold unsupported shader screens for a shared contract. No legacy execution bridge.
5. **M · E/plugin.rs and new E/plugin_design.rs.** Replace JSON forwarding with classified typed operations.
   Reject an out-of-scope component in the final step and verify no partial change.
6. **L · D/project.rs, persistent_name.rs and U/view_pick.rs.** Resolve exact picks and stable references.
   Split a face and require a fresh pick. Verify a second occurrence retains its independent transform.
7. **XL · D/document.rs, feature evaluator and E/lib.rs.** Bind `cad.feature` plans, rebuild and one-step acceptance.
   Change gear pitch and verify downstream geometry. Reject a changed failure before journaling.
8. **L · D/assembly.rs, U/bom_panel.rs and E/plugin/events.rs.** Stage grouped metadata, mates and selection.
   Count promoted children, fail a locked patch and undo two approved changes once.
9. **L · D/plugin_data.rs, native readers and writers.** Persist pins and child links atomically.
   Remove the provider and compare exact geometry and opaque data after another save.
10. **XL · sheet evaluator, drawing.rs and profile services.** Supply flat-pattern correspondence and associative views.
    Compare mirrored bend direction, layout clearance and balloon references after reorder.
11. **L · E/plugin/import.rs, export.rs and CLI.** Replace component translator dispatch with bounded streams.
    Refuse missing required metadata, exact-to-mesh substitution and a late destination conflict.
12. **XL · analysis, setup and job modules.** Add revisioned simulation, CAM review and post processing.
    Reject stale stock, unconverged fields, changed profiles and any direct device request.
13. **L · U/viewport.rs, ribbon and drawing views.** Host overlays, section-aware tools and trusted Apply.
    Cancel a rebuild mid-drag. Verify the late mesh is invisible and native focus restored.
14. **L · dependency and configuration modules.** Add variant staging, clone remapping and PDM manifests.
    Reject a reference cycle or filename collision and compare the entire source project.

## 8. Reference plugins

[Inventory](../../redesign/apps/solidcraft.tsv) · [geometry work packages](../../redesign/pair/documents.md)
Reference descriptions are **from study, not verified**. Estimates cover the indicated local workflow.
Grades assume the changes in section 7. Each measures the inventoried workflow recreated in Rust.
“Session” means ordinary session work. “Data” means inert content. Graph, shader, kernel and native identify compute paths.
An em dash in the API column means the host supplies all inputs. “Common” uses the common model. Named families and app commands add domain access.
R means `document.read`, E `document.edit`, P `document.propose`, M `media.read`, F `files`, B `background`, N `native` and T `transfer`.
Limit each grant to the stated target. Grant letters describe the entries doing that work. Pure Processors have no document grant.
A file destination belongs to the invoking export action. A Provider returns bytes or proposals and cannot publish by itself.

| Case and workflow | Kinds | Work by part | Document API | Grants | Earliest result |
|---|---|---|---|---|---|
| SO001 Parameter I/O | `command`, `io.exporter` | Session CSV and expressions | app commands | R E F | L2 |
| SO002 Nifty Dogbone | `command`, `tool.pointer` | Session picks, graph relief | cad | R E | L2 |
| SO003 MapBoards Pro | `job`, `io.exporter` | Kernel nest, graph profiles | cad + scene | R F | L2 |
| SO004 Bommer | `ui.panel`, `command`, `io.exporter` | Session patches and report | table + scene | R E F | L2 |
| SO005 SimpleBOM | `io.exporter` | Session rollup | scene | R F | L2 |
| SO006 JoinerCAD | `element.object`, `command` | Graph skeleton, session joints | cad + scene | R E | L3 |
| SO009 Sheet Metal DXF | `job`, `io.exporter` | Graph flats, kernel encoding | cad | R F | L2 |
| SO012 Export Model From Setup | `io.exporter` | Graph mesh, session frame | scene | R F | L2 |
| SO017 2D Voronoi | `vector.generator` | Kernel cells, graph clipping | — | none | L1 |
| SO018 3D Voronoi | `command`, `job` | Kernel cells, graph solids | cad | R E | L2 |
| SO021 FMGears | `command`, `cad.feature` | Session picks, graph profile and extrusion | cad | R E | L2 |
| SO022 Multi helical gear | `element.object`, `cad.feature`, `command` | Graph sweeps, session mates | cad + scene | R E | L3 |
| SO024 Helical Gear | `command`, `cad.feature` | Session picks, graph sweep | cad | R E | L2 |
| SO027 OpenBOM | `io.exporter` | Session item mapping | table | R F | L2 |
| SO028 CAM Assist | `job`, `ui.panel` | Kernel recognition, session review | app commands | R | L2 |
| SO030 CAMplete handoff | `job`, `io.exporter` | Session setup, kernel post | app commands | R F | L2 |
| SO031 CAMWorks | `job` | Kernel face matching, graph setup | cad | R | L2 |
| SO032 BobCAM | `job`, `io.exporter` | Kernel plan, session sheets | app commands | R F | L2 |
| SO036 hyperMILL | `element.object`, `job` | Graph setup, session drift report | cad | R E | L3 |
| SO038 SolidCAM | `element.object`, `job`, `io.exporter` | Kernel plans, session post | app commands | R E F | L3 |
| SO039 CadParts | `asset.source`, `command` | Session match and insert | cad + scene | F R E | L2 |
| SO040 123GO Light | `command`, `tool.pointer` | Session hole picks, graph mates | cad | R E | L2 |
| SO041 SolidParts | `asset.model`, `command` | Data catalog, session placement | cad | F R E | L2 |
| SO042 FormatWorks | `io.exporter` | Kernel encoding, session PMI | cad | R F | P exact PMI translation |
| SO043 CrossCad | `io.importer` | Kernel decode, session hierarchy | scene | F R | B qualified translator |
| SO046 ATR CustomTools | `job` | Session local diff | app commands | R E F | L2 |
| SO048 Power Surfacing | `mesh.effect`, `tool.pointer` | Shader preview, kernel cage | scene + cad | R E | P exact promotion |
| SO051 DriveWorks Pro | `ui.panel`, `job` | Session rules, graph rebuild | app commands | R E F | L2 |
| SO055 Logopress DieDesign | `element.object`, `job` | Graph stations, shader preview | cad + scene | R E F | L3 |
| SO056 3DQuickPress | `element.object`, `job` | Graph unfolding, session links | cad | R E F | L3 |
| SO059 APEX | `job`, `ui.overlay` | Graph rays, shader illumination | scene | R | L2 |
| SO060 CADLink for PDM | `data.connector`, `ui.panel` | Session snapshot reconciliation | table | F | L2 |
| SO061 myPDMtools | `job` | Session rule dry run | — | F | L2 |
| SO070 Geomagic | `job`, `command` | Kernel fit, session insertion | cad + scene | F R E | L2 |
| SO072 3DQuickForm | `job` | Kernel solve, shader strain | cad | R | P material calibration |
| SO074 Logopress Flatten | `job`, `ui.overlay` | Kernel strain, shader overlay | cad | R E | P forming validation |
| SO077 CETOL | `job` | Kernel tolerance sampling | cad + graph | R | L2 |
| SO079 SmartBom | `ui.panel`, `io.exporter` | Session grouped quantities | table + scene | R F | L2 |
| SO092 SmartBalloons | `element.field` | Graph projected references | cad + table | R E | L3 |
| SO099 FeatureWorks | `job`, `command` | Kernel recognition, graph rebuild | cad | R E | L2 |

### Coverage of all 100 cases

Each case appears once at the first level that covers its workflow. Numbers are the suffixes of the inventory IDs.
The cumulative column includes earlier levels. P means a useful subset. B means the central operation is blocked.

| Result | New cases | Cumulative full | Inventory numbers |
|---|---:|---:|---|
| L0 | 1 | 1 | 88 |
| L1 | 1 | 2 | 17 |
| L2 | 81 | 83 | 1–5, 7–16, 18–21, 23–35, 37, 39–41, 44–46, 49, 51–54, 57–62, 65–71, 73, 75, 77–87, 89–91, 93–100 |
| L3 | 11 | 94 | 6, 22, 36, 38, 47, 55–56, 63–64, 76, 92 |
| P | 5 | — | 42, 48, 50, 72, 74 |
| B | 1 | — | 43 |
SO088 counts a data preset with native print confirmation. SO017 uses a user-inserted sketch generator.
SO027, 046, 049, 060–061 and 065–066 count the inventory's offline exchange only. No live vault access.
For SO036 and SO038, E applies only to saving the setup. Keep source geometry read-only.
SO030 and SO038 exercise post processing through approved file handoff. SO059 exercises optical rendering.
For a scene bridge also run SO012 with appearance data. This adds no extra inventory row.
SO042 needs fidelity tests for exact manufacturing annotations. SO048 needs certified surface continuity.
SO050, 072 and 074 require validated forming models. SO043 lacks a qualified source translator.

## 9. First five plugins to prove

1. **SimpleBOM, SO005.** Roll up two configurations with repeated and promoted occurrences and re-read CSV.
2. **Parameter exchange, SO001.** Reject duplicate and cyclic rows. Undo a mixed-unit update once.
3. **Spur gear, SO021.** Rebuild an editable profile. Measure tooth count and pitch radius after reopen.
4. **Fastener stack, SO040.** Resolve two hole axes in repeated occurrences. Refuse ambiguous faces without partial mates.
5. **Flat-pattern nest, SO003 and SO009.** Compare exact clearance and grain before canceling a staged DXF batch.

## 10. Risks and open questions

1. **UI divergence.** Compile and interact with one selected toolkit graph on desktop and browser before publishing UI slots.
2. **Identity loss.** Split, merge and suppress faces. Require zero silent reassignment across configuration changes.
3. **Kernel cost.** Measure p95 preview latency, exact rebuild time and scratch memory separately from guest time.
4. **Format uncertainty.** Identify every native and recovery writer and prove previous-reader refusal.
5. **Legacy parity.** Inventory screens, custom shader behavior and CLI flows. Compare equivalent gestures before retirement.
6. **Translation quality.** Compare imported analytic surfaces, units, occurrence counts and datum associations with known fixtures.
7. **Study quality.** Compare solver residuals and mesh refinement against independent analytic cases before promoting a result.

## Spine change requests

- Specify how a `cad.feature` plan reports split, merged or lost output names to dependent features.
- Specify a typed reviewed-operation input to `io.exporter` for CAM posts and a scene snapshot for rendering bridges.
