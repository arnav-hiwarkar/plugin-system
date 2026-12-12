# SolidCraft · parametric features and assemblies

**Revision 2 · 12 December 2026.**
Applies [D16, D21, D51, D56–D70, D74–D78, D81, D83, D86, D95 and D98–D105](../decisions.md).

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

The tables define the desktop offer in `offers/solidcraft.desktop.json`. The CLI uses the desktop adapter
and the same permission checks. Headless calls need recorded answers. Only listed kinds and extensions bind.
The initial `offers/solidcraft.web.json` contains only the L0 rows. It runs no plugin code.
The core refuses network, local-service and device brokers. The Plugins window verifies `.craftlicence`
offline at L0. Running entries read `cx.entitlement()`. No document can activate an entry.
The [kind contracts](../kinds.md) apply at the levels below. The module names come from the studies in §1.
Work grades describe the size of the native changes, from local (S) to several subsystems (XL).

| Kind | Slot | Native counterpart (from study, not verified) | Level | Work and reason |
|---|---|---|---|---|
| `asset.mesh@1.0` | Reference mesh chooser | S20 D/assembly.rs | L0 | M · frame and units |
| `asset.model@1.0` | Recognition weights | Proposed Plugins window | L0 | M · validate model profile |
| `asset.template@1.0` | New component or sheet | S20 D/document.rs | L0 | M · remap dependencies |
| `asset.preset@1.0` | Feature or print defaults | S23 U/plugin_menu.rs | L0 | S · dimensions |
| `asset.snippet@1.0` | Sketch profile insert | S20 D/document.rs | L0 | M · references |
| `asset.palette@1.0` | Material swatches | S23 U/plugin_screens.rs | L0 | S · color spaces |
| `asset.theme@1.0` | Appearance | S23 U/app_plugins.rs | L0 | M · UI binding |
| `asset.workspace@1.0` | Panel layouts | G33 panel_runtime/production.rs | L0 | L · local dock |
| `asset.keymap@1.0` | Ribbon shortcuts | S23 U/plugin_menu.rs | L0 | S · conflicts |
| `asset.locale@1.0` | Translated tools | S23 EntryDialog | L0 | S · scope labels |
| `asset.dictionary@1.0` | Drawing glossary | S20 D/drawing.rs | L0 | M · annotation runs |
| `cad.feature@1.0` | Feature tree generator | S19–20 Session::compute_commands, D/document.rs | L1 | XL · persistent topology |
| `mesh.effect@1.0` | Feature tree mesh modifier | S20 D/document.rs | L1 | XL · exactness boundary |
| `vector.generator@1.0` | Generated sketch outline | S20 D/document.rs | L1 | L · cubic contours |
| `vector.effect@1.0` | Sketch outline appearance | S20 D/document.rs | L1 | L · cubic contours |
| `expr.function@1.0` | Parameter expression | S19 Session::execute | L1 | L · unit inference |
| `geometry.snap@1.0` | Sketch and axis candidates | G41 view_pick.rs | L2 | L · occurrence resolution |
| `doc.checker@1.0` | Design or drawing diagnostics | S18 accept_plugin_session | L2 | M · stale findings |
| `text.checker@1.0` | Drawing note checks | S20 D/drawing.rs | L2 | M · retain fields |
| `asset.source@1.0` | Fastener catalog | S21 import_file | L2 | M · offline sources |
| `data.connector@1.0` | Local BOM mapping | G33 bom_panel | L2 | M · typed quantities |
| `io.importer@1.0` | Neutral curves and checked boundary bodies | S21 import_file | L2 | XL · validate whole shells before adoption |
| `io.exporter@1.0` | Exchange, scene, BOM, nesting, CAM plan and post | S21 export_file | L2 | L · reviewed plans and files |
| `io.codec@1.0` | Drawing image streams | S21 convert | L2 | L · fidelity |
| `io.preview@1.0` | Part file thumbnail | S23 preview_commands | L2 | M · bounded mesh |
| `command@1.0` | Modeling ribbon and search | S18 E/cmd/plugin.rs | L2 | M · typed context |
| `ui.panel@1.0` | Assembly and design panes | G33 panel_runtime/production.rs | L2 | L · framework port |
| `ui.inspector@1.0` | Feature properties | S23 EntryDialog | L2 | M · picks |
| `ui.param@1.0` | Profile editor | S23 preview_commands | L2 | M · dimension draft |
| `ui.page@1.0` | `dialog`, `workspace`, import, export, preferences and welcome | S21 export_file | L2 | M · protected Apply |
| `ui.decorations@1.0` | Feature warnings | S19–20 D/document.rs | L2 | M · batch visible IDs |
| `ui.status@1.0` | Rebuild progress | S23 poll | L2 | S · latest state |
| `ui.overlay@1.0` | Pitch and stress overlays | G41 view_pick.rs | L2 | L · section clipping |
| `tool.pointer@1.0` | Axis and face picking | G41 view_pick.rs | L2 | L · stale selection |
| `job@1.0` | Simulation, nesting and CAM | S19 compute_commands | L2 | XL · geometry lifetime |
| `hook.event@1.0` | Design and link changes | S22 design_notifications | L2 | M · coalescing |
| `hook.check@1.0` | Before artifact export | S21 export_file | L2 | M · diagnostic timing |
| `element.object@1.0` | Live design object or setup | S20 D/document.rs | L3 | XL · rebuild and identity |
| `element.field@1.0` | Associative balloon | S20 D/drawing.rs | L3 | L · projected references |
| `element.chart@1.0` | Drawing study plot | S20 D/drawing.rs | L3 | M · fallback vectors |

### Extension offers

| Extension | Kind | Level | Scope |
|---|---|---|---|
| `preview@1.0` | `command@1.0` | L2 | Pending questions and bound pages |
| `prompts@1.0` | `command@1.0` | L2 | Point, distance and angle with keywords and recorded snap references |
| `batch@1.0` | `command@1.0`, `job@1.0`, `io.importer@1.0`, `io.exporter@1.0` | L2 | Reviewed item list, recorded answers and per-item receipts |
| `workspace@1.0` | `command@1.0`, `job@1.0`, `doc.checker@1.0`, `text.checker@1.0` | L2 | Read-only assembly references and configurations |
| `view3d@1.0` | `geometry.snap@1.0`, `tool.pointer@1.0`, `ui.overlay@1.0` | L2 | Host rays, picks and projected marks |
| `inference@1.0` | `job@1.0` | L2 | Local `craft-nn-1` feature recognition |
| `reactor@1.0` | `hook.event@1.0` | L2 | Ordered parameter rules inside a design edit |
| `view3d@1.0` | `element.object@1.0` | L3 | Setup markers |
| `entity@1.0` | `element.object@1.0` | L3 | Named grips and snaps, generations, saved representations and native explode |

SolidCraft alone hosts `cad.feature` in version 1 (D100). It has no extensions.
Keep script execution, runtime screen injection and machine control outside this offer.

## 3. Document API

Use the [three API levels](../document-api.md). Keep geometry authority with the host kernel.
The table describes host records. Expose shared operations through §7.11 and keep kernel handles private.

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
| Setup | Revision, stock, fixtures, frame, units and selected geometry |
| Manufacturing record | Scoped target and generation, datum frame or typed tolerance, references and revision |
| Study placement | Package-owned source names, material, load and solver settings, result references, convergence and stale state |

At L2 use [CAD §7.11](../document-api.md#711-cad) in one design revision, configuration, occurrence,
frame and unit system. State the modeling tolerance. A kernel tolerance says how close a result must be.
It cannot express a manufacturing datum scheme or dimensional tolerance stack.

- Read `entities`, `geometry`, `resolve`, `intersections`, `closest`, `offset`, `project`, `section`, `loops`
  and `measure`. Keep exact lines, arcs, conics and rational splines in `curves64`. Preserve f64 domains,
  knots, weights, oriented trim loops and edge links of trimmed spline faces. Derive meshes only through
  `tessellate(face, tolerance)`. Import requires the separate checked draft below.
- Page `constraints`, `parameters`, `features` and `occurrences`. Read `sketch`, `flat_pattern` with bend
  correspondence and `setup` with revisioned stock and fixtures. Keep configuration and instance paths distinct.
  Keep study settings on the package placement. For D113 page `manufacturing(scope)`, resolve
  every datum and tolerance target and stage a complete `set_manufacturing(scope, changes)` batch.
  The offer must enumerate supported characteristic, zone and modifier combinations. Refuse any
  unsupported combination required by a study. Never infer a distribution from a dimension limit.
- Stage `dimension`, `constrain`, `set_parameters`, `profile`, `extrude`, `sweep`, `boolean`, `suppress`,
  `insert_occurrence`, `mate`, `project_view` and `annotate` on `tx.cad()?`. Validate units, locks, ownership,
  expression cycles, indirect effects and provisional names on the draft.
- Use `scene` for occurrences, mesh, camera, lights and materials. Use `graph` for dependencies, `vector` for
  flat outlines, `table` for BOM rows and `text` for annotation spans. A read-only `workspace@1` selection
  pins approved linked part revisions. Recheck every link before adoption. No multi-file edits or vault locks.

### First 20 command bindings

The command total is unknown. These proposed names identify native routes for audit. Map a shared operation
to its family once. Expose an app command only for work outside that family.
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

At L1 `mesh.effect` takes a tessellated mesh. `vector.generator` and `vector.effect` make cubic sketch
outlines. Keep the analytic source separate. `expr.function` evaluates typed parameter expressions.
Use the
[SDK's single trait](../sdk.md#54-vectoreffect-vectorgenerator-mesheffect-cadfeature),
`Feature::plan` with `PlanCx`, `Picks` and `ModelPlan`. The host supplies facts for resolved named inputs.
The feature plans exact operations with named results. A sketch calculation may supply `curves64`.
The host kernel alone constructs solids. The feature slot uses sketch, extrude, revolve, sweep, loft,
boolean, fillet, chamfer, shell, pattern and split from
[kinds §2.3](../kinds.md#23-vector-mesh-cad-material-and-paint-processors).

At L2 a command collects host picks before opening a transaction. Insert the feature with persistent input
names and typed parameter values. A separate native recipe can create an ordinary profile and extrusion.
At L3 a design object may link several placements.

1. Capture the insertion point, rollback position, configuration, owning definition and linked revisions.
2. Resolve the selected axis, end face and profile plane. Reject a suppressed source or stale pick.
3. Check spur, internal and rack parameters, pitch units, tooth count and thickness. Keep helical fixtures
   separate from SO021.
4. Build a bounded tooth profile using a kernel or host operations. Validate closure and self-intersections.
5. Execute the named sketch, pattern and extrusion plan on scratch geometry.
6. For a change, update owned features in place when identities still match. Preserve downstream links.
7. Expand dirty dependencies in feature order. Evaluate sketches, exact features, mates and drawing
   references on scratch.
8. Compare failing feature IDs and diagnostics to the initial snapshot. Reject new or changed failures.
9. Check `ComputedCommands::is_current`, selection stamp, scope, link digests, grants and cancellation before adoption.
10. Coalesce undo and use `Session::accept_commands(prepared)` on the owner thread. Publish notifications
    after adoption.
11. A pure selection result creates no design history. A canceled preview never writes the journal.
12. Preserve native recipes on reopen. For guest-dependent recomputation show stale status and require
    admitted regeneration.

Keep worker results private until validated. A job may optimize a recipe but cannot publish native geometry directly.
Key exact results by input shape, upstream feature IDs, parameters, tolerances, kernel version, pin and configuration.
Key tessellation separately by chord and angular error. Include occurrence transforms in world-space results.
Use the host viewport for stress display. A heatmap cannot certify a fit.
A `hook.event` entry names one event. Parameter rules with `reactor@1` run in declared order inside the
triggering draft. Check their scope and dependencies. A loop or invalid change rejects the draft.
Merge valid changes into the same undo step. Ordinary design and link notifications follow adoption.

### Persistent names and assembly edits

Save definition, occurrence path, configuration, owning FeatureId, FaceName or EdgeName and topology revision.
Resolve through `resolve_placed` for a picked occurrence and `resolve_at` for definition-local work.
The host reports kept, split, merged or lost names to dependents. A split is ambiguous, a lost name is
missing and an old revision is stale. Validate each merged successor. Never choose by proximity.
For `entity@1`, save the owner id, generation, exact parameter, subentity, occurrence path, configuration
and frame for a snap or join. Recheck both sides of an intersection. A changed generation needs a unique
topology remap and a valid parameter, frame and incidence. Otherwise retain a dangling link for repair.
A stale mesh or missing object's picture never resolves a pick. Transform named grips, snaps and plot
geometry when inserting an occurrence.
For a hole insert, derive a local axis and seating face from exact geometry, then transform into assembly space.
Stage the complete fastener stack, mates and item properties together. Reject incompatible units or overconstraint.
Changing a definition affects all instances. Require an explicit scope choice before modifying shared geometry.
Compute BOM quantities per occurrence path before grouping by definition, configuration and part number.
Distinguish hidden, suppressed, excluded and promoted items. Two promoted groups of three must yield six items.
Edit a grouped property only after resolving every member. A locked final member rejects the whole patch.

### Manufacturing and import

At L2 use [the shared record and boundary contracts](../document-api.md#711-cad). In a tolerance
study read configured occurrences, mates, quantities and manufacturing records. Ask for the distribution,
correlations and assembly assumptions explicitly. With scoped read authority, a Job can perturb the
resolved frames in private and report sensitivity to a chosen measurement. Save assumptions, units,
record revisions and solver identity with the report. A change to a shared datum invalidates every
dependent result. Verify that a split face leaves the previous report visible and stale. An accepted
tolerance change needs a distinct reviewed edit and rebuild.

For a picked part, the importer calls `tx.cad()?.import_body(target, &boundary)?` once per body.
Validate the whole import in scratch within the Job draft budget. Reject a reversed face, an open seam,
an invalid trim or an unapproved linked file before any native insertion. Show source face keys in the
report. On acceptance save native geometry and the source-to-native name map. Undo removes the imported
set together. Reopening without the package must retain measurable bodies and annotations. Reimport
needs fresh source authority. An imported body has no implied feature history or live translator.

### Jobs and export

Scope `document.read` to the selected configuration and exact inputs. Inserting a study or setup needs
`document.edit`. A pure feature uses only its supplied facts. No file grant follows from a texture digest.

Run the solver as a checkpointed Job. Use Wasm with declared `memory_max` or a separately approved
64-bit native helper on a qualified desktop. Admit declared memory and workers against the machine pool.
[Helper limits](../limits.md#4-memory) start at `helper.memory` (512 MiB) and `helper.threads` (1 worker).
Reject work that cannot fit. Neither path grants network access, a licence server or device access.

Each run has its own instance. Keep solver checkpoints in the project index and the next iteration
in `job.cursor` (1 MiB). At `cx.checkpoint(&cursor)` commit each unit and cursor into one undo group.
Retain the previous index version until commit. A failed unit advances neither. There is no total time
or call cap while checkpointing. Resume requires the user, fresh grants and handles, `cx.cursor::<T>()`
and matching inputs. Opening never resumes work. Cancel drops the open unit. For `JobEnd::Partial(result)`
offer to keep the last checkpoint or undo the group. Label an incomplete solve. It cannot authorize a post.

- **Nesting.** Use `flat_pattern` and freeze grain, allowances, stock and bend identity. The Job finds
  placements. An exporter returns `FamilyPlan::Placement` with part and stock revisions, sheet units,
  tolerance, ordered copies, transforms and unplaced counts. Verify exact clearance, holes, margins, grain,
  rotations, mirrors and shared-edge owners. Preview and commit the same transforms. Invalidate on bend edits.
- **Simulation.** Pin geometry, mesh, material, loads, constraints, units and solver version. Save input
  settings, residuals and convergence with a source stamp. Page mesh correspondence and field values into
  named placement blobs. Reject a changed face, configuration or link. Keep the last field labeled stale.
- **CAM.** At L2 pin stock, fixtures, geometry and the approved setup. At L3 operation objects also persist
  the reviewed inputs. A calculation Job prepares candidates. The CAM exporter returns
  `FamilyPlan::Toolpath` with ordered operations, tool and source references, exact paths, typed rates,
  frame, units, tolerance, profile and simulation diagnostics. The host validates and previews it. Bind
  approval to the plan digest, setup revision and target profile. Only the post, a separate `io.exporter`,
  takes that reviewed `cad::Toolpath` and writes machine text to the staged sink. Reject unknown operations,
  incompatible units, changed stock, stale geometry or a changed profile before posting and publication.
- **Other files.** A scene exporter streams a package from a snapshot of occurrences, mesh precision,
  cameras, lights, material bindings and texture digests. Exchange and BOM writers stream files from scoped
  projections. Drawing writers receive resolved page lists. Additional textures need explicit file access.

| Route | Output gate |
|---|---|
| Exchange | Report unsupported topology, units and annotation loss. Refuse a request requiring absent manufacturing annotations |
| Mesh and scene | Pin tessellation and setup frame for OBJ or renderer packages |
| Sheet metal and sections | Check bend direction, thickness, layer semantics and closed paths for DXF, SVG and slice streams |
| Drawings and print | Validate projected references, sheet scale, fonts and margins. Printing remains host-controlled |
| BOM, inspection and PDM | Bind CSV, report and local manifest to revision and configuration |
| Manufacturing | Verify planned operation set and reviewer-selected post profile before file publication |
| Batch, CLI, control and conversion | Same preflight for every configuration, child and sidecar, including `E/plugin/export.rs` replacement |

Use one `Publication` per export. Stage on the destination volume. Commit any document change first.
A single file or new folder lands atomically. For an existing folder, `Publish::AllOrNone` restores backups
and removes placed files on failure. Only an explicit `Publish::PerItem` exporter retains partial success.
Keep a `Receipt` per file and reconcile it before retry. Undo affects the design alone.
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
Keep the pitch circle passive. A `tool.pointer` owns axis handles. Queue only the newest scratch preview.
Commands ask choice, node, text or number directly. Point, distance and angle take keyword options under
`prompts@1`. Record the frame and snap references. A lost target fails replay with `StaleAnswer`.
Open the form with `cx.open_page(page, Bind::Draft(draft.id()))` as the command's last action, then return.
The host keeps page and canvas on one pending edit. OK commits once. Cancel or stale inputs discard it.
Use `Bind::Placement(id)` for a feature. A panel preview expires on commit, cancel or document change.
Show `PreviewSource::Plan` through `ui.preview(..)` for nests and toolpaths. The plugin gets no pixels.
Use a bounded node view for parameter dependencies. Do not permit arbitrary feature tree reordering.
Keep machine controls, file confirmation, native selection capture and grant dialogs outside plugin bodies.
L3 transfers a flat pattern as a Vector value with winding, units, transforms, tolerance and stated losses.
Confirm both endpoints, consume once and remap on insertion. Use a host file handoff for larger data.

## 6. Persistence

Current file details are **from study, not verified**. Files and Meta are candidate carriers.
Use [placement frames](../persistence.md) and require a versioned native envelope before any live writes.
Store a placement on its owning feature, setup or drawing element. Put references to owned children in the
same snapshot.
Store exact persistent names, typed parameter values, source revisions, configuration and fallback references.
Save one list per requested `Target::{Screen, Print, Plot}` with measured bounds, ascent, descent, baseline
and accessible text. Use only current coverage for final drawings. Opening runs no code.
Keep an ordinary native feature sequence for editable output. A display mesh is a display-only fallback.
Verify byte preservation through undo, save, archive copy, linked design, template, autosave and recovery.
Preserve unknown records and retired metadata inertly. Do not execute old components or import old grants.
Keep existing documents readable. Prove old binaries refuse the new layout before enabling saves.
If current headers are permissive, change the required outer signature and test repair and backup routes.
Missing providers leave inspectable results. Block exact export when required regeneration is unresolved.
Offer explicit conversion to a native result with loss review. One undo restores the full placement.

## 7. Required changes

Apply [the adapter budget](../limits.md) `adapter.lines` (2,500 handwritten non-test lines) to `crates/plugin-adapter`.
Module anchors are **from study, not verified** or proposed additions.

### Adapter responsibilities by level

Map [the shared ports](../adapter.md#31-helpers) in `crates/plugin-adapter`. Keep domain work in SolidCraft.

| Level | App module or type | Work behind the port |
|---|---|---|
| L0 | `U/app_plugins.rs`, startup and `D/assembly.rs` | Mount Plugins with offline licence and model pack import. Route part templates, reference meshes and model weights separately. |
| L1 | `D/document.rs`, `D/persistent_name.rs`, `E/lib.rs`, `D/plugin_data.rs` | Bind feature plans, mesh and expression drivers. Attach records, blob digests and stamps to feature owners. Include configuration and topology in stamps. |
| L1 | CLI, `U/viewport.rs`, drawing and conversion routes | Supply the headless runner and route previews, tessellations, print, exchange and derived geometry through the same drivers and guarded sinks. |
| L2 | `D/project.rs`, `D/assembly.rs`, `E/plugin_design.rs` (proposed) | Page by occurrence and configuration. Map §3 reads, native edits, expression changes and grouped list writes. Run ordered rules on scratch. |
| L2 | `Session::compute_commands`, `ComputedCommands::coalesce_undo`, `D/plugin_data.rs` | Map each run to native undo. Recheck source stamps at unit commit and attach analysis pages to their owning placement. |
| L2 | `U/view_pick.rs`, `U/panel_runtime/production.rs`, `U/bom_panel.rs` | Supply host picks, keywords, hover, section hits, bound forms, plan previews and Job progress. |
| L2 | `E/plugin/import.rs`, `D/project.rs`, `U/app_plugins.rs` | Validate import tables against kernel topology. Round-trip manufacturing targets and generations. Bind location picks, part browser, project store ids, quotas and Clear. Supply the startup compute context for Job inference with CPU fallback. |
| L2 | `E/plugin/export.rs`, sheet and setup evaluators | Supply `FamilyWriter<vector::Placement>` and `FamilyWriter<cad::Toolpath>`. Bind review, post input, staged writers and receipts to the same revisions. |
| L3 | `D/drawing.rs`, `D/project.rs`, `U/bom_panel.rs` | Map object generations, plot renditions, measured labels, BOM replacement and approved Vector transfers of flat patterns. |

For BOMs, `query.project::<T>()` returns plain rows at one design and configuration revision.
Use `query.page()` for leased occurrence handles. Advancing releases unpinned handles. Validate every
component in a grouped `tx.set_many` or `tx.rows_write` before staging the list as one step. A changed
definition invalidates all affected uses.

Before L0 the native reader and writer must preserve unknown frames. For formats without a lossless
carrier, use the [portable bundle](../persistence.md) with a sidecar bound to source digest and owners.
At L1 `PlacementHost` maps saved inputs. At L2 use `tx.set_placement_data` for typed values and
`tx.placement_blob(placement, name)` with `write_page` and `finish` for larger results. Restrict
`common::OwnData` to this package and installation. Editing other content needs `document.edit`.
Store accepted analysis fields on the study placement. Preserve blob references through undo and recovery.
Compare source stamps before commit. Read `cx.data_state()` before displaying fields and use
`cx.blob(name)` with `read(range)` for the selected section. Stale or missing fields cannot authorize export.

The part browser pages a picked library with `FolderRef::list(page)`. For additional linked parts require
`files`. Use `FileRef::read(range)` and stop on `FileError::Changed`. Resolve a saved `Location` with
`cx.location(name)` after explicit start. Save only its name in a recipe. Put solver restart data in
`cx.store(Scope::Project)` via `.index()`. Use `.cache()` for replaceable preview meshes.
Run user-started imports and exports in the Job lane and file thumbnails in the Provider lane.
Review count and estimated size, check space and recheck authority before publication.

Use `inference@1` for local recognition hints only. Validate `craft-nn-1` weights at install. Recognized
geometry still needs explicit scope and a checked native rebuild. There is no raster editing slot.
Keep typed expressions in `ExpressionPlan { source, bindings, enabled }` and retain the last baked value
with a diagnostic when a function is missing.

### Changes to make once in craft-libs

1. **L · ui-panels, behavior and ui-contract.** Share body switching and projection focus.
   Prove keyboard navigation, restore and resize inside a retained native footer.
2. **M · format and doc.** Preserve opaque frames and verified fallback references.
   Round-trip a newer frame through recovery and reject an unsupported outer version.
3. **M · parameter, identity and command registration.** Carry f64 units, durable keys and operation exposure.
   Reject a length supplied as an angle and a stale occurrence after copy.
4. **M · atomic and document-bundle.** Supply guarded moves and generation checks to the kit.
   Fail the last writer and verify original files and journal remain intact.

### Changes in this app

Keep activation, calls, grant checks, scheduling and rendering of views in the kit.
The [EffectCraft audit](../research/effectcraft-audit.md) motivates a separate count for native domain work.

1. **M · manifests, lock, CLI and web entry points.** Inventory registry, format, old plugin routes and dependency pins.
   Record live per-target IDs, worker limits and screen behavior before removing the old path.
2. **L · U/panel_runtime/production.rs, bom_panel.rs and UI kit.** Qualify a Craft UI pin with vendored egui.
   Mount, float and restore a BOM body. Withhold the binding if duplicate toolkit types remain.
3. **L · crates/plugin-adapter, E/cmd/plugin.rs and startup.** Replace intake, install, inspection and
   grants with the kit.
   Exercise a changed digest and a denied action through GUI, control and CLI.
4. **XL · crates/craft-plugin, craft-plugin-wasm, U/app_plugins.rs, plugin_menu.rs and plugin_screens.rs.**
   Retire WIT worlds and parallel activation.
   Port forms, panels, notifications, progress and bounded screen drawing. Remove direct viewport image injection.
   Compare each behavior before cutover. Hold unsupported shader screens for a shared contract. No legacy
   execution bridge.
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

Count the [study](../needs/cad-fab.md#3-teardowns) rows after the
[independent check](../needs/checks/cad-fab.md#4-verdicts-retested).
The [shared decisions](../decisions.md) and the offer in §2 determine these design ratings. The older
inventory samples cover narrower tasks and do not contribute to the totals.

**11 checked rows · 1 buildable, 9 with loss, 1 blocked.** D113 and D125 move S08 and S09
to partial coverage. The [workflow review](../needs/checks/fabrication-workflows.md#solidcraft)
separates the supported design steps from external format and solver qualification.

| Row | Revision 2 | Contract or remaining loss |
|---|---|---|
| S01 SolidCAM | With loss | D58, D74 and D75 support checked local setup, calculation, review and post. No general tool library projection, proprietary strategy guarantee or network seat. Machine execution waits under D69. |
| S02 Simulation | With loss | D58–D61 and D86 allow checkpointed solves, paged fields and admitted workers. Loads and solver settings are package data. No common study interchange or floating seats (D67). |
| S03 KeyShot Studio for Fusion | With loss | D21 and D98 cover a neutral scene. No live companion connection or receiver-side assignment continuity (D67). |
| S04 Toolbox and Smart Fasteners | With loss | D74 covers named holes, mates and explicit occurrence edits. Linked catalog replacement and pattern recognition across all configurations remain incomplete. |
| S05 DriveWorks Pro | With loss | Local forms, a read-only workspace and D58/D76 support one template and reviewed outputs. No coordinated edits to a model tree or remote orchestration. |
| S06 PDM CAD add-in | Blocked | D67 refuses the service required for live checkout and lock ownership. A local manifest cannot issue a ticket. |
| S07 Fusion Nest Study | With loss | D74–D75 carry bend correspondence, stock and reviewed placements. Source edits invalidate a result. Automatic nest management and linked manufacturing model updates remain absent. |
| S08 CETOL | With loss | Scoped datum and tolerance inputs permit a bounded assembly sensitivity Job. General contact behavior, arbitrary annotation semantics and solver fidelity remain unproved. |
| S09 Datakit CrossCad | With loss | A decoder can submit an already closed static body. No qualified CATIA decoder, automatic sewing, linked assembly recovery or feature translation. Withhold the named file offer until decoding is proved. |
| S10 FMGears | Buildable | D74 and D100 support a finite spur, internal or rack profile. Bound any tooth approximation by the specified tolerance. An L2 command can stage a closed profile and extrusion even without a custom feature. |
| S11 3D Printing Essentials | With loss | Local mesh checks and arrangement survive. Cloud templates and live companion integration wait under D67. Direct printer control waits under D69. |

### Recommended inventory additions

| Add or correct | Scope |
|---|---|
| SOLIDWORKS Simulation | Mixed mesh quality, units, convergence and stale results |
| Toolbox and Smart Fasteners | Configured and copied stacks on a hole pattern |
| PDM CAD add-in | Check-out, lock ownership and linked versions |
| Fusion Nest Study | Manufacturing Extension, sheet quantities, grain and source changes |
| KeyShot Studio for Fusion | Manual transfer versus live update. Keep the discontinued SOLIDWORKS link historical. |
| SOLIDWORKS Costing | Freeze fabrication method and rate template. Report manual prices. |
| SO021 | FMGears covers spur, internal and rack. Use SO022 and SO024 for helical examples. |
| SO100 | Distinguish CircuitWorks and CircuitWorks Lite |

For [inventory](../../redesign/apps/solidcraft.tsv) fixtures SO027, SO049 and SO060 use a local
snapshot only. SO042 cannot promise exact annotation exchange. SO077 requires explicit variation inputs. SO043 still lacks an end-to-end assembly translator.

## 9. First five plugins to prove

1. **SimpleBOM, SO005.** Roll up two configurations with repeated and promoted occurrences and re-read CSV.
2. **Parameter exchange, SO001.** Reject duplicate and cyclic rows. Undo a mixed-unit update once.
3. **Spur gear, SO021.** Rebuild an editable profile. Measure tooth count and pitch radius after reopen.
4. **Fastener stack, SO040.** Resolve two hole axes in repeated occurrences. Refuse ambiguous faces without
   partial mates.
5. **Flat-pattern nest, SO003 and SO009.** Compare exact clearance and grain before canceling a staged DXF batch.

## 10. Risks and open questions

1. **UI divergence.** Compile and interact with one selected toolkit graph on desktop and browser before
   publishing UI slots.
2. **Identity loss.** Split, merge and suppress faces. Require zero silent reassignment across configuration changes.
3. **Kernel cost.** Measure p95 preview latency, exact rebuild time and scratch memory separately from guest time.
4. **Format uncertainty.** Identify every native and recovery writer and prove previous-reader refusal.
5. **Legacy parity.** Inventory screens, custom shader behavior and CLI flows. Compare equivalent gestures
   before retirement.
6. **Translation quality.** Compare imported analytic surfaces, units, occurrence counts and datum associations
   with known fixtures.
7. **Study quality.** Compare solver residuals and mesh refinement against independent analytic cases before
   promoting a result.

## 11. First adapter work packages

EffectCraft goes first in the suite. Reuse its kit registration, permission gate, headless runner,
guarded output checks, placement recovery fixtures and host UI binding tests.
Prove the vendored UI binding and exact kernel separately.

1. **Format and L0.** Inventory native and recovery readers, WIT screens and CLI routes. Require opaque
   round trips and old-reader refusal before writes. Mount the common Plugins window, load a template
   without running code and prove the old and new loaders cannot both activate it.
2. **Exact driver at L1.** Exercise a gear on a named plane in the headless runner and viewport.
   Change tooth count and compare pitch radius, downstream names and saved exact geometry. Reject a split
   face and a new rebuild failure. Verify a missing entry blocks dependent regeneration and exact export.
3. **BOM and edits at L2.** Compare SO005 CSV across repeated and promoted occurrences. For SO001 reject
   cyclic values and undo a grouped mixed-unit edit once. Trap a reactor and require zero adoption.
   Change a linked part during SO040 and reject the entire fastener stack.
4. **Analysis and output at L2.** Interrupt a cantilever solve. Resume with fresh handles, then split a
   loaded face and reject its field. Verify SO003 grain and clearance, then fail the final SO009 move.
   Compare backups. Run a synthetic toolpath through a fake post. Change stock after review and require
   refusal with zero device calls.
5. **Persistent operations at L3.** Reopen an assembly without the package. Preserve stale operation
   objects, exact results and references. Restore the native BOM after revoke. Transfer a flat outline
   to StencilCraft once and reject a repeated use.
