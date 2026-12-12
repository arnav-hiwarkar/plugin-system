# CAD and fabrication plugin needs

12 December 2026 · Research for the design, not a plan of record · Part of `docs/system/needs/`, under [the spine](../00-spine.md)

## 1 Summary

- Nothing in the design is built.
- 30 teardowns cover 10 AutoCAD workflows, 11 SOLIDWORKS and Fusion workflows and nine cutting workflows.
- AutoCAD has 1 Buildable, 6 Buildable with a named loss and 3 Blocked.
- SOLIDWORKS and Fusion have 1 Buildable, 5 Buildable with a named loss and 5 Blocked.
- Cutting has 3 Buildable, 2 Buildable with a named loss and 4 Blocked.
- Across all three, 5 are Buildable, 13 are Buildable with a named loss and 12 are Blocked.
- The three inventories contain 300 rows. 17 rows are covered by the teardowns and 283 are classified in §4.
- D18 and D45 record typed answers. Conversational picking needs a combined input contract and replayable draft history.
- D16 names exact topology and D20 saves object renditions. Downstream consumers still need typed geometry and validity.
- D21 covers plan intake. A reviewed file and a physical machine action have distinct authorization and result states.

## 2 Inventory check

The inventories are workflow samples. The [CADCraft](../../redesign/apps/cadcraft.md),
[SolidCraft](../../redesign/apps/solidcraft.md) and [StencilCraft](../../redesign/apps/stencilcraft.md) source studies
mix native commands, paid add-ins, scripts, integrations, asset packs and companion products. I compared their TSV
names and advertised behavior with public catalogs, current help, independent examples and vendor release notices.
Catalog presence and certification support availability or integration. Public evidence did not establish a comparable
sales or active-install ranking across these channels. Selection favors widely documented workflows and distinct gaps.
Sources and dates are in §9. [[M1]](#m1) [[M2]](#m2) [[M3]](#m3) [[M4]](#m4)

### AutoCAD

- CC050, CC067, CC073 and CC074 already exercise command libraries. The Lee Mac site has a public catalog and
  continued evidence for its numbering workflow. Individual script availability and platform coverage vary.
  The Autodesk catalog and AutoCAD documentation are separate discovery channels. [[A01]](#a01) [[M1]](#m1)
- Add **JTB Batch Publish**, **2D Quantity Takeoff** and **AutoCAD CAD Standards / CHECKSTANDARDS**. CC031–035 and
  CC059 already exercise parts of these workflows. The additions isolate sheet groups, measured line and area
  summaries, and reusable standards rules with repair review. [[A03]](#a03) [[A04]](#a04) [[A05]](#a05)
- Add **nXtRender for AutoCAD** as a historical rendering reference with current compatibility unverified, and
  **PDFIMPORT** as a native converter row. CC007 is a raster cleanup/vectorization toolset, and CC017 converts plot
  files. PDF page conversion still has separate vector, text and scan outcomes. [[A09]](#a09) [[A11]](#a11)
- Keep CC007 and CC085 as separate proof classes. Autodesk documents conversion of raster lines and other shapes
  into editable drafting geometry. Hexagon's CADWorx product sheet adds specification-bound piping and
  generated isometric output. The first needs calibrated image/geometry projection. The second needs discipline
  object records, connected component identities and a checked plot projection. [[A12]](#a12)
- Expand CC089 with one **CADprofi User Blocks** child case for library registration, collisions and insertion.
  Its legacy standalone command moved into the Products library and symbol dialogs.
  Expand CC001 and CC036 with a wall and opening fixture covering both saved plot rendition and opaque proxy state.
  Add a separate source row for the native **Batch Standards Checker**. [[A02]](#a02) [[A05]](#a05) [[A07]](#a07)
- CC094 is valid for source study. Its scope should say that some Revu editions can create PDFs through the PDF
  printer while the dedicated CAD plugin is edition-dependent. It needs a support row distinct from generic plot.
  No removal of other CAD rows is supported by this sample. [[M5]](#m5)

### SOLIDWORKS and Fusion

- Add **SOLIDWORKS Simulation**, **Toolbox / Smart Fasteners**, **SOLIDWORKS PDM CAD add-in**, **Fusion Nest Study**,
  and **KeyShot Studio for Fusion**. Certified-partner listings and the Autodesk catalog support using the two
  platforms as separate samples. The existing sheet-metal, analysis and automation rows give comparison points.
  [[M2]](#m2) [[M3]](#m3) [[S02]](#s02) [[S03]](#s03) [[S04]](#s04) [[S06]](#s06) [[S07]](#s07)
- Do not add the legacy **KeyShot Studio SOLIDWORKS plug-in** as current. Luxion explicitly ended support and
  prescribes manual direct import and geometry update. Retain a historical row only if studying the discontinued
  link or manual replacement. Fusion has its own supported transfer instructions. [[S03]](#s03)
- SO021 labels FMGears. Its listed product scope is spur, internal and rack. The helical examples belong to
  SO022 and SO024, and the design's helical example is a separate fixture. SO100 needs an edition note.
  SOLIDWORKS documents CircuitWorks and CircuitWorks Lite separately. [[S10]](#s10) [[M6]](#m6)
- SO049/060 represent ERP-facing integrations. The core PDM add-in is a separate missing row with vault locking
  and parent-child version rules. SO003, SO009 and SO083 cover boards, flat DXF and cut lengths, leaving the linked
  true-shape sheet-metal study underrepresented. [[S06]](#s06) [[S07]](#s07)
- Add **SOLIDWORKS Costing** as a native reference for machine and labor templates, sheet-metal operations and
  weldment costing. A BOM export alone does not pin the fabrication method or rate assumptions. Pair the
  report with a checked manufacturing recipe, frozen template revision and explicit manually priced items.
  The native Costing task pane and weldment evaluation are documented. [[S13]](#s13)

### Cutting, plotting and laser

- Add **Boxes.py**, **Silhouette Studio Rhinestone**, **LightBurn Kerf Offset**, **LightBurn Save GCode**, and
  **LightBurn Vendor Bundles**. ST023/068/069, ST036, ST070, and ST088 are close neighbors. Split design outline,
  applied cut compensation, export, and device onboarding into separate cases. [[T02]](#t02) [[T04]](#t04)
  [[T05]](#t05) [[T06]](#t06) [[T07]](#t07)
- ST086 and ST089 still have current LightBurn manual pages. Update their sources. Keep ST097 as a workflow row.
  Cricut's current help calls out compatible machines, calibration, and matching print settings on later PDF print.
  Consumer coverage illustrates use, with no comparable sales figure for a workflow. [[T01]](#t01) [[T03]](#t03)
  [[T08]](#t08) [[M4]](#m4)
- ST009 needs a current exception for four-point marks on newer models. Silhouette documents a Studio handoff
  where Connect lacks the required mark pattern. Legacy single-device LightBurn profile examples stay useful for
  import tests alongside bundles. No other obsolete row is confirmed in this sample. [[T07]](#t07) [[T09]](#t09)

## 3 Teardowns

Each verdict describes the documented workflow in the proposed target offer. **Buildable** means the required
capability has a design contract. **Buildable with a named loss** means a coherent shorter workflow remains.
**Blocked** means a defining result cannot be delivered under the design. A proposed app binding needs adapter
qualification under [spine §13](../00-spine.md#13-adapter-levels). L0–L3 refer to that progression.
Document API usage names common, family and app-command boundaries separately under
[document API §1](../document-api.md#1-one-document-three-ways-to-work).

**Compute.** Graph means host operations, Shader means validated host GPU passes, and Kernel means guarded Wasm
compute. For a long `job`, Kernel below means guest CPU work in its job instance. Native requires a qualified
helper and affords only the same brokered operations. Product CPU and GPU descriptions distinguish observed behavior
from the proposed port. “No account observed” means the cited workflow docs do not establish a dependency.
The lead decisions take precedence. D45 adds text and number to core questions and angle to `prompts@1`.
The worked readings H38 and H39 predate those amendments and D20's Element contract. Requirements Part 5's
B11 and B14 are relevant to output receipts and reusable analysis artifacts across the two fabrication apps.
Host-supplied import inputs and chosen export sinks carry their own authority. A separate `files` grant is needed
for any additional inputs or destinations. See [compute §§3–9](../compute.md#3-the-plan),
[kinds §§2.6–2.12](../kinds.md#26-providers) and [permissions §2](../permissions.md#2-permission-reference).

### A01. Lee Mac Incremental Numbering Suite · CC050

#### Anatomy

Run NumInc, configure the string and formatting, then place repeated numbers or replace existing annotation.
Content Builder supports separate increment and reset frequencies for components. During placement, the user can
change offset or rotation, pause increments, select a curve or enter replacement mode. Replacement can ask which
attribute tag to update. The v4.2 page documents separate dynamic and standard modes with different snap behavior.
The broader collection shows why distinct command schemas matter. [[A01]](#a01)

#### Needs

Read style, units, formatting and nested text or attribute identities, plus candidate curve geometry. Write ordinary
text, leaders, attributes and border geometry. The dialog edits options. The command line, hover preview and repeated
picks carry draft counter state. Work per pick is small CPU geometry and text measurement. After removal ordinary
annotations still display. The public workflow uses the local script and drawing. Setting storage is unverified.

#### Build sheet

- L2 `command` with `prompts@1` and `preview@1`, `ui.page` in `dialog`, and an `asset.preset` for formatting.
- Grant selection `document.read` and `document.edit` for insertion and named attribute edits. Ask uses the host's
  input authority. Replay gets typed answers via `asset.macro`. Use CAD and text families plus scoped attribute edit.
- Use Graph host snaps or curve measurement and Kernel counter logic. Commit one batch of native annotations.
  Persist accepted labels and preset data. A macro that names the missing command is unavailable.
- See [kinds §2.7](../kinds.md#27-command), [CADCraft §§3–4](../apps/cadcraft.md#3-document-api),
  [document API §§5, 12](../document-api.md#12-headless-operation), [UI §5](../ui.md#5-viewport-integration),
  [D18 and D45](../decisions.md).

#### Verdict

**Buildable with a named loss.** A staged sequence of separate questions works. Inline key or picked point at the
same step, undo-last during repeat and snap-aware hover need G-CAD-06. The fixture must cover a stale nested pick,
Enter to finish, Escape to discard, and replay in a different view with the same drawing frame.

### A02. CADprofi User Blocks · CC089, child workflow

#### Anatomy

Open a symbol dialog, use Define new to register a reusable drawing symbol, choose its category and insert it
from the library. The guide distinguishes picked elements and imported DWG blocks from a chosen source folder.
It documents per-user-data folders and an insertion point. The catalogue browser is separate from the drawing
command. CADprofi documents a network licence option. This teardown covers the custom library. [[A02]](#a02)

#### Needs

Read current selection, block geometry, attributes and local library index. Render reusable thumbnails. Store
definitions, category and metadata, then write an insertion with correct units and name collision policy.
The insert already in a drawing needs its native definition even when the library goes away. CPU search and
thumbnail rendering fit bounded batches. Central provisioning, updates and catalogue size lack measured evidence.

#### Build sheet

- L0 `asset.template` for distributed symbol definitions. L2 `asset.source`, `ui.panel` dock and an insert
  `command` with `prompts@1`. Use `io.preview` solely for file thumbnails.
- `files` limited to chosen library root, `document.read` for source and define/insert `document.edit`.
  Use common resources and CAD block commands. Graph for host thumbnail or insertion transform, Kernel for the index.
- Bind a symbol to content digest and units before insertion. Save native definitions and their instances.
  Keep the catalog outside the drawing. Keep activation and shared library credentials host-side.
- See [kinds §§2.6–2.7, 2.13](../kinds.md#26-providers),
  [CADCraft §3](../apps/cadcraft.md#3-document-api), [permissions §§2, 6, 9](../permissions.md#6-files-and-private-data).

#### Verdict

**Buildable with a named loss.** Local library and insertion survive. Managed team catalog and vendor network licence
need G-CAD-04 and dependency updating needs G-CAD-09. Test two block revisions with the same visible name and two
units systems before offering Replace Definition.

### A03. JTB Batch Publish · new row

#### Anatomy

Start with an existing sheet set or project navigation set. Choose sheets or subsets, configure output and run publish.
JTB documents PDF, DWF and raster output and use with AutoCAD verticals. This is a document-set operation across
the drawings carrying those layouts. The user's selectors and destination decisions belong to a batch UI. [[A03]](#a03)

#### Needs

Read sheet identity and order, referenced drawings, layouts, page setup, plot style and printable graphics. Produce
files and per-sheet status. Keep reusable output selections and per-run manifest. The CPU cost follows sheet render
and output encoding. Existing files remain when the add-on goes away. Vendor entitlement, maximum set size and
in-run restart behavior are unverified.

#### Build sheet

- L2 `job` and `io.exporter` with `batch@1`, export `ui.page` and a dock `ui.panel` for receipt review.
- `files` for expressly chosen linked drawings and additional plot resources. Export sink is host-supplied.
  Pin common revisions and CAD layouts through the app's publish command. Use Graph host plotting and Kernel planning.
- Give the writer resolved sheet lists. Record excluded sheets and failed sheets separately. Keep the selected
  destination in trusted UI. Save the plot options as `asset.preset`. Materialize output independent of the package.
- See [kinds §§2.6, 2.10](../kinds.md#26-providers), [CADCraft §4](../apps/cadcraft.md#4-compute-integration),
  [document API §§11–12](../document-api.md#11-a-second-document-and-another-app), [persistence §6](../persistence.md#6-export-and-final-output).

#### Verdict

**Buildable with a named loss.** An explicitly picked set with one staged writer run is plausible. External sheet
set resolution and inherited plot resources need G-CAD-09. Native DWF and reviewed sheet-plan support need
G-CAD-01. A cancelled final sheet must leave a complete earlier published set intact.

### A04. 2D Quantity Takeoff · new row

#### Anatomy

Choose Quick mode or open the docked Advanced palette, pick the measurement scope and set layer filters.
The utility returns counts, lengths and areas grouped by layer. The vendor listing shows a modeless results grid,
reports and scaling controls for annotations. It lists AutoCAD and Civil 3D as hosts. [[A04]](#a04)

#### Needs

Read eligible curves, closed boundaries, layers, transforms, current units and selected scope. Compute scalar
measurements and grouping, report results, optionally insert annotations or a table. Keep settings separate from
the measured drawing revision. Use CPU reductions, paged input and table rows. Exported reports and ordinary
annotations remain available after removal. Account and simultaneous-job limits are unverified.

#### Build sheet

- L2 `command`, `job`, `ui.panel`, `io.exporter` and `asset.preset` work on a single drawing through their core.
- `document.read` for the selected extent, types, transforms and layer keys. Separate `document.edit` for table
  insertion. Query CAD measurements and pass typed rows through the table family. Host export dialog owns the sink.
- Graph for area and length. Kernel for grouping and unit formatting. Store the source revision with values and
  materialize table and label geometry. Show a stale result after an edit and refresh by request.
- See [CADCraft §3](../apps/cadcraft.md#3-document-api), [document API §7.6](../document-api.md#76-table),
  [kinds §§2.6, 2.10](../kinds.md#26-providers), [UI §3.4](../ui.md#34-collections-and-the-paging-contract).

#### Verdict

**Buildable.** This covers local measurement and reporting. Acceptance needs nested scaled instances, mixed units,
empty selection, open boundaries, and a locked destination. A quantity with unresolved geometry must carry a finding.

### A05. AutoCAD CAD Standards and Batch Standards Checker · new rows, native references

#### Anatomy

Associate one or more DWS standards files, run CHECKSTANDARDS on the active drawing, review deviations and select
a replacement or ignore a case. Autodesk documents named layers, text styles, linetypes, dimension styles and
multileader styles. The batch variant checks drawings outside the interactive repair flow. [[A05]](#a05)

#### Needs

Read stable table identities, property values, references to style names and attached standards in priority order.
Present a findings list and controlled remedies. A replacement may affect every user of a style. Keep the baseline
association and review status separate from repaired native values. CPU work is table comparison and reference
traversal. Local DWS and DWG inputs suffice for the documented check. Host tool availability controls repair.

#### Build sheet

- L2 `doc.checker` with `batch@1`, `ui.decorations` for layer badges, dock `ui.panel`, and `asset.preset`
  for known local standards. The host applies each structural fix as one reviewed transaction.
- Use `document.read` over named CAD tables, `document.propose` for fixes and `files` for separately picked baselines.
  Use the CAD family and typed commands for audited layer and style edits. Kernel compares values in units and
  Graph applies host edits.
- Persist the baseline digest and materialized fixes. Old findings need recheck after substitution. Keep unchanged
  native style assignments if the checker is absent. DWS support belongs to import compatibility.
- See [document API §§6, 7.11](../document-api.md#6-propose-a-fix), [kinds §2.6](../kinds.md#26-providers),
  [CADCraft §§2–3](../apps/cadcraft.md#2-kinds-hosted-and-slots), [permissions §2](../permissions.md#2-permission-reference).

#### Verdict

**Buildable with a named loss.** Named presets and explicit batch checks work. Existing DWS association and complete
style dependency reassignment need G-CAD-09 and G-CAD-02. Test two standards with conflicting names, a dependent
locked entity, and an ignored issue whose baseline changed.

### A06. Carlson Survey field-to-finish · CC093

#### Anatomy

Import field observations, adjust a traverse where needed, choose the field-code definitions and draw the surveyed
points and linework. The vendor describes a raw-data editor with traverse adjustment and point-code processing.
Its manual shows code-controlled symbols, layers, labels and notes. The workflow has a file stage and a review
stage before native drawing edits. [[A06]](#a06)

#### Needs

Read coordinate points, raw observations, code tables, units and axes, optional notes and point links. Derive linework
and labels. Report closure and unmatched codes. Preserve survey source IDs and options so a corrected field file
can be audited. CPU coordinate and geometry work is a job for large files. Existing materialized points and paths can
remain viewable without the app. Full instrument exchange and entitlement are unverified.

#### Build sheet

- L2 `io.importer`, `job`, `command` with `prompts@1`, `ui.panel` dock, `asset.template` symbols and
  `doc.checker` for invalid inputs. Pick raw data and any separate local coordinate or code resources.
- Read scoped CAD projection and explicitly covered location fields where applicable. Stage verified roles and
  `document.edit` under the survey import target. Kernel parses/adjusts, Graph stages native drawing operations.
- Common snapshot plus CAD, table and app geodata services. Save native lines, points, labels and source digest.
  Make ambiguous coordinates a refusal. Treat a visible but stale adjustment as a previous run.
- See [CADCraft §§3–4](../apps/cadcraft.md#3-document-api), [document API §§2, 5](../document-api.md#2-the-common-node-model),
  [kinds §§2.6, 2.10](../kinds.md#26-providers), [permissions §2](../permissions.md#2-permission-reference).

#### Verdict

**Buildable with a named loss.** One declared coordinate frame and picked local files suffice for a field-to-finish
slice. Chained datum transforms, linked raw/point/code revisions and retained survey correction state need
G-CAD-08 and G-CAD-09. Later instrument communication would require device authority and a qualified driver.

### A07. AutoCAD Architecture walls and object enablers · CC001, CC036

#### Anatomy

Insert a styled wall, use wall-specific grips to change location, shape or dimensions, and evaluate wall geometry
with openings and neighboring objects. Autodesk distinguishes the toolset, an object enabler, and proxy objects
when the object application is missing. Proxy actions vary by object. A plausible picture is only one part of the
wall's meaning. [[A07]](#a07)

#### Needs

Read wall style, object and opening IDs, neighboring joins and active representation. Write wall data, transitions
and anchor edits. Draw display and plot forms, publish extents, and offer named handles and snaps to the host.
The computational pressure is regeneration after an edit or plot and large inventories of unchanged objects.
Native project rules and styles are saved. Simple output can survive as proxy graphics. Vendor join algorithms
and the complete action matrix per proxy type are unverified.

#### Build sheet

- L3 `element.object` uses `entity@1` and optionally `view3d@1`. Use `command`, `ui.inspector` and
  `tool.pointer` with `view3d@1` for editing and `geometry.snap` with `view3d@1` for live candidates as needed.
- Render consumes supplied references without grants. A command needs `document.read` and scoped
  `document.edit`. Use the CAD family and app transactions for joins. Kernel computes an inert display list.
  Graph builds checked native representation. Keep state with the fallback, not in worker globals.
- Save both plot and view forms with geometry revision, dependencies, bounds and anchor qualification. Without the
  package allow host move, copy or delete only as approved for the record. A semantic grip requires live handling.
- See [kinds §2.12 and §3.2](../kinds.md#212-elements), [CADCraft §§4, 6](../apps/cadcraft.md#4-compute-integration),
  [persistence §§4, 6](../persistence.md#4-fallbacks-by-kind), [document API §7.11](../document-api.md#711-cad).

#### Verdict

**Blocked.** A standalone wall-shaped object works. Coordinated join, opening and associative snap validity
needs G-CAD-07. G-CAD-02 limits typed discipline geometry changes. Remove the package, mirror a containing insert
and edit a neighbor. The host must report which saved display and plot forms are current and which snaps still apply.

### A08. Leica CloudWorx for AutoCAD · CC090

#### Anatomy

Open registered scan data, navigate by slices and clipping, use fitting tools to derive features from visible
points and create CAD linework. Leica describes QuickSlice and automated 2D linework from point clouds. Its
data sheet names Leica point-cloud sources and temporary slicing. The fitted line is a drawing deliverable,
while the scan remains a related source. [[A08]](#a08)

#### Needs

Read spatially indexed scan points, origin, registration, relevant attributes, source identities and crop.
Need responsive level-of-detail navigation and bounded candidate picks, plus CPU fitting and reviewed native
linework. Persist source reference, clip state and fitting provenance. Missing connection or plug-in should leave
accepted linework and an explicit missing scan. Do not proxy a fitting pick with a rendered pixel.
Actual working-set and endpoint/activation behavior were unverified.

#### Build sheet

- L2 `io.importer` and `job`, a dock `ui.panel`, `tool.pointer` and `geometry.snap` with `view3d@1`.
  L3 `element.object` with `entity@1` represents the scan anchor.
- `files` for picked scan or folder, scoped `document.read` and location fields as required, explicit
  `document.edit` for extracted lines. Native is conditional for vendor format libraries. Remote scan or licence
  services would need separately qualified authority. Kernel fits local neighborhoods. Shader displays samples.
- CAD and scene scopes support view state and linework. They do not imply a point-cloud pager. Save accepted
  linework with the captured scan digest. A thumbnail is a document aid, with no derived dimensions.
- See [document API §§7.9, 7.11](../document-api.md#79-scene), [kinds §§2.6, 2.12](../kinds.md#26-providers),
  [CADCraft §4](../apps/cadcraft.md#4-compute-integration), [permissions §§6, 9](../permissions.md#6-files-and-private-data).

#### Verdict

**Blocked.** G-CAD-08 owns spatial paging and the fit-to-source contract. G-CAD-04 applies to connected sources.
Prove a bounded, picked fixture with independently checked clipping, fit residual and stale-source behavior first.

### A09. nXtRender for AutoCAD · new historical rendering row

#### Anatomy

Set up an AutoCAD model view, apply materials and lights, start photorealistic rendering through nXtRender and
save the rendered image. Render Plus documentation covers setup and lighting. An Autodesk catalog entry exists.
I could not establish whether this is still sold and supported on current AutoCAD. [[A09]](#a09)

#### Needs

Read coherent scene geometry, material assignments, texture files, active camera and lighting. Write a final raster
and preserve scene settings. Renderer preview and final output have distinct budgets. A progressive CPU or GPU
renderer is a plausible port architecture. Current nXtRender hardware paths and scale are unverified.
The editable drawing and saved image should remain when the add-on is missing.

#### Build sheet

- L2 `io.exporter` consumes a D21 scene snapshot. Use `ui.panel` and an export `ui.page` for options,
  `job` for a bounded private render, and `asset.preset` for output settings.
- Use `document.read` beyond the supplied snapshot only when needed, and `files` for picked external assets.
  Scene plus app commands must materialize lights and camera. Use Kernel for a small offline reference image.
  Use Native only after qualification for a production renderer. The CADCraft offer closes the raster generator.
- Keep generated images independently readable, with explicit revision and quality. A missing renderer makes the
  saved export settings unavailable for rerender.
- See [kinds §§2.6, 2.10](../kinds.md#26-providers), [compute §§5, 8](../compute.md#5-plugin-shaders),
  [CADCraft §2](../apps/cadcraft.md#2-kinds-hosted-and-slots), [persistence §6](../persistence.md#6-export-and-final-output).

#### Verdict

**Blocked.** CADCraft needs a coherent render-scene export and preview offer (G-CAD-10). Graphics previews and a
scene exported by hand do not give the integrated renderer replayable materials, cameras and light state.

### A10. Design Master Electrical · CC088

#### Anatomy

Place equipment and circuit devices in a drawing, assign devices to panels and circuits, calculate loads and
produce panel schedules. The vendor's guide documents schedule blocks and configurable attributes. Its 9.0
release notes describe load calculation updates and schedule footers that follow the selected method.
Separate vendor docs mention object enablers. [[A10]](#a10)

#### Needs

Read designed wire connectivity, device types, assigned loads, phases, equipment and code-rule edition. Write
drafting symbols, circuit links and calculations in schedules. The schedule UI offers options and block formatting.
CPU graph and arithmetic work need traceable inputs and rule versions. Existing drawings need a materialized
schedule or opaque objects when the add-in is missing. Vendor licensing workflow and exact object storage
layout are unverified.

#### Build sheet

- L2 `command`, `asset.template`, `job`, `doc.checker` and `ui.panel`. Optional L3 `element.field`
  and `element.object` with `entity@1`. Use Graph for application-owned connections and Kernel for calculation
  and schedule draft. Review computed values in a native table.
- Use `document.read` for the allowed circuit and connected equipment scopes, `document.propose` for corrections
  and `document.edit` only when committing the accepted schedule. Use CAD, graph and table. Keep rule data offline.
- Preserve cited rule version, assumed inputs, circuit identity and the accepted native report. Label prior
  schedules stale after a circuit or rule change. Keep visible labels and opaque elements on missing add-in.
- See [document API §§5, 7.6, 7.8](../document-api.md#76-table),
  [CADCraft §§3–4](../apps/cadcraft.md#3-document-api), [kinds §§2.10–2.12](../kinds.md#210-job).

#### Verdict

**Buildable with a named loss.** One explicit circuit snapshot and native report can be reviewed. Automatic
connectivity-dependent regeneration and complete discipline object behavior need G-CAD-02 and G-CAD-07.
A report requires a versioned calculation fixture and source trace before it can be used for design decisions.

### S01. SolidCAM for SOLIDWORKS · SO038

#### Anatomy

Set up the CAM part, stock, coordinate system and operation, choose geometry and tool data, calculate a path,
inspect the simulation, then post the reviewed operation for the target control. SolidCAM documents integration
inside SOLIDWORKS and distinguishes toolpath preparation, verification and posting.
A change at the CAD model can put a previously prepared operation out of date. [[S01]](#s01)

#### Needs

Read exact faces and edges, target definition and occurrence, setup frame, stock, fixtures, tools and process
parameters. Write operations, progress, toolpaths, simulation output and posted files. A plan can take long
enough to require cancellation and its own worker lane. Keep setup provenance, post revision and operation
references with each accepted output. Existing CAM settings and posted files need distinct fallback policies.
Vendor performance, seat checkout and supported current controllers were not independently verified.

#### Build sheet

- L2 `job` for calculation, `ui.panel` for the process tree, `ui.overlay` with `view3d@1` and an export
  `ui.page`. Optional L3 `element.object` with `entity@1` for an owned setup marker, separate from the plan.
- `document.read` scoped to selected exact geometry and setup. `document.edit` for owned operation records if
  offered. D21 `io.exporter` receives the reviewed operations. The host keeps destination and profile authority.
- Graph prepares geometry facts, Kernel computes a bounded strategy, Native is conditional for a vendor engine.
  Move long runs off the UI. Save operation identity, tool, stock, setup, source and result digests. On input
  change retain last trace for inspection with a stale label and withhold a fresh production file.
- See [SolidCraft §§3–4](../apps/solidcraft.md#3-document-api), [kinds §§2.6, 2.10](../kinds.md#26-providers),
  [engine §§10–11](../engine.md#10-budgets-and-stopping), [persistence §6](../persistence.md#6-export-and-final-output).

#### Verdict

**Blocked.** An operation list needs versioned tool and setup projections (G-CAD-02), durable cancellable result
handling (G-CAD-05) and an inspectable host-writer plan (G-CAD-01). A posted file is separate from machine dispatch.
Direct control, if proposed later, would require G-CAD-03.

### S02. SOLIDWORKS Simulation · new row

#### Anatomy

Create a study, assign materials, define fixtures and loads, mesh the model, run the solver and review plots.
The 2026 help distinguishes draft from high-quality solid elements and documents mixed quality in linear
static, frequency and buckling studies. It identifies tier-dependent multicore meshing and solver choices in
buckling. This teardown covers local study, solve and review. [[S02]](#s02)

#### Needs

Read body or surface topology, occurrence transforms, selected boundary faces, material data, loads, constraints,
mesh configuration and units. Write a meshed study, results, convergence status and mapped display fields. Store
mesh and results alongside source revision and settings, as analysis artifacts. Need CPU meshing and sparse
linear algebra, potentially multicore. A shader can display results. After removal retain last analysis and
its provenance with stale marking. The network-licence option is documented. [[S12]](#s12)

#### Build sheet

- L2 `job`, `command` with `prompts@1` for geometry, `ui.panel`, and `ui.overlay` with `view3d@1`.
  Use the host Viewer3d or overlay for field display and a report `io.exporter`.
- `document.read` for selected configuration and topology. Use `document.edit` only for the offered study
  record. Exact boundary conditions need the CAD family plus typed study commands. Use Graph for checked geometry,
  Kernel for a small local reference solver and qualified Native for vendor multicore compute.
- Keep convergence, element mapping, solver build, tolerances and units with accepted results. A stale field
  opens as the previous result. Never promote it to current when a loaded face disappeared.
- See [SolidCraft §4](../apps/solidcraft.md#4-compute-integration), [kinds §2.10](../kinds.md#210-job),
  [compute §§7–9](../compute.md#7-cpu-kernels-and-simulation), [permissions §§2, 9](../permissions.md#2-permission-reference).

#### Verdict

**Blocked.** G-CAD-02 and G-CAD-05 cover the missing analysis input and result contract. G-CAD-04 blocks
floating-seat parity. A reference cantilever can prove mesh correspondence and cancellation, including a face
split during solve. Solver product performance and validity need separate vendor evidence.

### S03. KeyShot Studio for Fusion · new row

#### Anatomy

Use the Fusion toolbar command to open or update the model in KeyShot Studio. Luxion documents transfer of
assembly structure and part colors, geometry and transform updates, and manual BIP export. The general
LiveLinking guide describes port selection and retention of materials, lights and cameras on update, with
hierarchy changes able to disrupt mapping. Luxion discontinued the equivalent SOLIDWORKS add-in. [[S03]](#s03)

#### Needs

Read assembly hierarchy, occurrence IDs, geometry, colors and transforms. Write a matching rendering scene.
Retain material assignments and rendering edits in the receiver across source revisions. Keep an explicit
refresh action, toolbar item and error feedback. Tessellation and transfer consume CPU and memory. Rendering
takes place in the companion app. Saved renders and receiver scenes remain useful when the bridge is absent.
KeyShot Studio is a separate installed product.

#### Build sheet

- L2 `io.exporter` using D21 scene input, a `command` in the toolbar and an export `ui.page`.
  The local part scopes `document.read` to named scene fields beyond the slot, and `files` to picked textures.
- Use scene family plus app configuration and tessellation. Graph resolves a coherent scene. Kernel packages
  an applicable neutral scene. Keep digest, occurrence identity, transform, scale and resource provenance.
  Do not assume BIP writing without an agreed vendor encoder.
- For a future connector, use `local-service` with authenticated, fixed semantics and independently review each
  send. Default `transfer` has a fixed portable payload table and no external peer contract.
- See [kinds §2.6](../kinds.md#26-providers), [document API §§7.9, 11](../document-api.md#79-scene),
  [SolidCraft §4](../apps/solidcraft.md#4-compute-integration), [permissions §9](../permissions.md#9-network-local-services-and-devices).

#### Verdict

**Buildable with a named loss.** A neutral file handoff keeps the manual render workflow. Launch, local live update
and assignment continuity need G-CAD-04 and G-CAD-10. A receiver test needs two occurrences of one definition
with different appearances and independent updates across a rename or occurrence replacement.

### S04. SOLIDWORKS Toolbox and Smart Fasteners · new row

#### Anatomy

Configure permitted hardware families and defaults. Add Smart Fasteners to a hole or pattern. The add-in can
derive a fastener pattern from the hole pattern and use either configurations of a part or copied parts. The user
edits the hardware stack in a property panel. Local and managed catalogue deployment affect reuse. [[S04]](#s04)

#### Needs

Read selected holes, size and pattern, assembly parent and instance context, hardware tables and configuration.
Write configured part instances, placements, mates and BOM attributes. A small host solve updates placements.
Keep the library identity and effective configuration. A portable assembly needs the part data or an explicit
external reference. Removal leaves the ordinary geometry readable while smart selection and replacement depend
on the add-in. Network and edition details for specific deployments are unverified.

#### Build sheet

- L0 `asset.template` for standard parts. L1 `cad.feature` for exact parameterized recipes when useful, with no
  extension required. L2 `asset.source`, `command` with `prompts@1`, `ui.inspector` and a dock `ui.panel`.
- `document.read` scoped to holes and assembly occurrence, and `document.edit` for the reviewed stack. `files`
  for a chosen catalog. Graph runs exact feature and mate operations. Kernel ranks catalog candidates.
- CAD and scene for named cylindrical faces and occurrence frames, table for BOM. Save the actual host-native
  stack, catalog digest and references where possible. Show a missing configuration instead of using a default.
- See [kinds §§2.3, 2.6](../kinds.md#23-vector-mesh-cad-material-and-paint-processors),
  [SolidCraft §§3–4](../apps/solidcraft.md#3-document-api), [persistence §4](../persistence.md#4-fallbacks-by-kind).

#### Verdict

**Buildable with a named loss.** Explicit local insertion in a chosen hole works. Robust associative recognition and
coherent multi-occurrence replace need G-CAD-02 and shared revisioned content needs G-CAD-09. Reject a new seating
face whose name split, even when one child is geometrically closest.

### S05. DriveWorks Pro · SO051

#### Anatomy

Capture changeable model, assembly and drawing parameters. Define rules and a specification form. Enter order
requirements and run generation. DriveWorks describes output parts, assemblies, drawings and BOMs and an audit
trail of generated values. Deployment can include orchestration outside the CAD document. [[S05]](#s05)

#### Needs

Read template identity, parameters and expressions, dependency graph, order inputs and drawing mappings.
Write new configured files, drawings, reports and logs. The authoring UI combines rule and form editing. Users
operate a configurator. Batch rebuild is CPU work, with explicit retry and reporting boundaries. Preserve the
rule version, evaluated inputs, output manifest and each dependency's chosen revision. Generated native files
remain available after removal. Server licensing and execution topology vary by deployment.

#### Build sheet

- L2 `ui.page` in `workspace`, `ui.panel`, `command`, `job` with `batch@1`, `io.exporter` with
  `batch@1` and `asset.template`. Generated forms drive typed local options.
- `files` for templates and chosen output groups, `document.read` for scoped parameter capture, and
  `document.edit` for a separately reviewed destination. CAD plus graph, table and page families. Graph
  rebuilds exact variants. Kernel evaluates a local deterministic rule model.
- Save a per-output plan, input snapshot, audit receipts and generated native artifacts. D26 separates a
  document edit from file publication. Remote order intake and unattended service routes have no core authority.
- See [SolidCraft §§3–4](../apps/solidcraft.md#3-document-api), [document API §§11–12](../document-api.md#11-a-second-document-and-another-app),
  [kinds §2.10](../kinds.md#210-job), [UI §6.1](../ui.md#61-slot-types).

#### Verdict

**Buildable with a named loss.** A user-started local single-template configurator works. A joined multi-file
model tree, durable cross-artifact orchestration and network deployments need G-CAD-09, G-CAD-05 and G-CAD-04.
After a failed drawing output the batch must report which output set exists and whether a safe retry is possible.

### S06. SOLIDWORKS PDM CAD add-in · new row

#### Anatomy

Use the in-CAD tree to inspect vault status and references, check out a file before editing, check it in with
associated changes or get a different version. SOLIDWORKS documents caching the latest referenced files during
checkout, and the tree updating when other users change vault files. Admin policy affects references. [[S06]](#s06)

#### Needs

Read current assembly references, remote file and version identities, vault roles, lock owner and local cache
status. Write checkout tickets, versions and workflow state. UI has a vault tree and host prompts. Network and
disk I/O matter more than local compute. Save enough version provenance to reopen coherently. Cached files may
still exist without an active connection. A local cache alone cannot assert a remote lock is held.

#### Build sheet

- L2 `ui.panel`, `ui.decorations`, `data.connector`, `command`, `job` with `batch@1` and a report
  `io.exporter`. Local alternative uses a picked manifest and a read-only version comparison.
- `document.read` over named revisions and dependency fields. Vault operations would require a qualified
  `network` or `local-service` connector depending on the deployment. `files` provides chosen local bytes.
  None of those local bytes carries a valid checkout ticket.
- Common model plus CAD occurrence identities and a separate vault host service. Kernel compares local digests.
  Save immutable manifest and stale status. Live check-in/out and remote retries need their own receipts.
- See [permissions §§2, 9](../permissions.md#9-network-local-services-and-devices),
  [document API §11](../document-api.md#11-a-second-document-and-another-app),
  [persistence §13](../persistence.md#13-autosave-recovery-collaboration-and-web).

#### Verdict

**Blocked.** G-CAD-04 and G-CAD-09. A read-only offline version report is a first step. Check-in requires a live
coherent lock/version contract, including unknown outcomes on a network break and dependencies at different versions.

### S07. Fusion Nest Study · new row

#### Anatomy

Create a Nest Study from manufacturable shapes, define materials and packaging, set job quantities and global
parameters and generate the layout. Automatic management can create, change or delete nests on source change.
Choose DXF for layout exchange or enable a manufacturing model to prepare downstream toolpaths. The nest
appears under Manufacture with stock and part instances. [[S07]](#s07)

#### Needs

Read flat shapes, quantities, stock, grain, thickness, margins and allowed rotations or mirrors. Write placements,
stock use, unplaced parts and a downstream manufacturing representation. CPU optimization should run independently
of the host UI, with a preview of accepted geometry. Keep material, result and source identity. Absent the tool,
an exported layout remains readable while an associative nest can become stale. Subscription tier and exact
optimizer limits need recheck per offer.

#### Build sheet

- L2 `job` with `batch@1` for per-stock computation, `ui.panel`, `ui.overlay` and `io.exporter` with
  `batch@1` for multiple reviewed sheets. Host supplies export page and file picker.
- `document.read` over named stock and flat profiles and `document.edit` for a separate commit. CAD and vector
  families carry exact flat boundaries and bends. Kernel searches. Graph validates clearance, holes and alignment.
- Record provenance for every instance and stock sheet. Revalidate grain, tolerances and source revisions before
  export. Preserve accepted baked geometry without rerunning the search.
- See [SolidCraft §4](../apps/solidcraft.md#4-compute-integration),
  [StencilCraft §4](../apps/stencilcraft.md#4-evaluation-integration), [kinds §§2.6, 2.10](../kinds.md#26-providers).

#### Verdict

**Buildable with a named loss.** A local outcome represented as reviewed native outlines and a yield report works.
Associative flat-pattern revisions and shared nest-to-writer interchange need G-CAD-02 and G-CAD-01. A changed
bend or flipped grain invalidates even a collision-free result.

### S08. CETOL 6σ for SOLIDWORKS · SO077

#### Anatomy

Build an analysis of assembly relationships, tolerances and design measurements. Run a 3D variation analysis.
Review output against target criteria, inspect sensitivity and contributions, then change tolerances or model
geometry and rerun. Sigmetrix documents integrated CAD data and model-based sensitivity visualization. [[S08]](#s08)

#### Needs

Read exact geometry, configurations, datum and feature relationships, dimensions and tolerance definitions, and
assumptions about assembly behavior. Write a study, contributors, result distributions and source-linked reports.
This is a numerical CPU job with uncertainty and failure cases, plus a visual inspection UI. Fit is not proved
by a picture. Persist inputs, assumptions and results, along with their geometry and solver identity. Removal
keeps the CAD model and reports readable. Exact license behavior and numerical algorithm are unverified.

#### Build sheet

- L2 `command` with `prompts@1`, `job`, dock `ui.panel`, `ui.overlay` with `view3d@1`, plus
  `doc.checker` for ambiguous or missing references and `io.exporter` for a result report.
- `document.read` scoped to assembly, PMI and exact geometry. `document.propose` for reviewable changes.
  CAD and scene for occurrence-based links, table for contributors. Graph computes well-defined geometry facts.
  Kernel handles small numerical cases. Native is conditional for a vendor engine.
- Save accepted study parameters and results with units, mappings, solver version and captured tolerances.
  Refuse a fresh report after a datum is lost or replaced and retain the previous labeled report.
- See [SolidCraft §§3–4](../apps/solidcraft.md#3-document-api),
  [document API §§6, 7.11](../document-api.md#6-propose-a-fix), [kinds §2.10](../kinds.md#210-job).

#### Verdict

**Blocked.** G-CAD-02 requires a typed occurrence, datum and tolerance projection. G-CAD-05 requires a coherent
job artifact with validity and reproducibility. A dimension chain report is a useful proof of units and
provenance and covers a smaller class than this assembly solver.

### S09. Datakit CrossCad/Plg CATIA V5 to SOLIDWORKS · SO043

#### Anatomy

Choose a CATIA source, pick standard, advanced or licensed feature import, set entity filters and optional
sewing tolerance, locate missing files and review the import report. Datakit documents handling of wireframe,
surfaces, visibility and bodies. Feature import has explicit failure routes including B-rep fallback or skipping
some failed features with a logged result. This row covers the named importer. [[S09]](#s09)

#### Needs

Read CATPart or assembly data, references, analytical surfaces, features, transforms, visibility and unit/tolerance
context. Write assembly structure, precise curves and surfaces, healed bodies and available feature history.
A large import stages geometry and reports unsupported content before publication. Memory and CPU vary by
source. A licensed vendor translator can be a conditional Native path. The materialized result stays usable
without the importer, but re-import needs the source and service.

#### Build sheet

- L2 `io.importer`, optionally `batch@1`, import `ui.page`, and `job` for a staged audit. CAD and scene
  operations must carry exact geometry and distinct assembly occurrences. Import source is given by the slot.
- A separate `files` grant for missing linked parts. A qualified `native` helper could decode with vendor
  permission, passing typed neutral exact data to host validation. Kernel can handle a small neutral subset.
- Save native bodies and references and a per-part loss report. Explicitly classify analytic, healed, feature,
  mesh and skipped output. Preserve authored input on failure and refuse stale or undeclared dependencies.
- See [kinds §2.6](../kinds.md#26-providers), [SolidCraft §4](../apps/solidcraft.md#4-compute-integration),
  [document API §§7.11, 11](../document-api.md#711-cad), [permissions §§2, 6](../permissions.md#6-files-and-private-data).

#### Verdict

**Blocked.** G-CAD-02 leaves exact external B-rep import without a public checked message format, and G-CAD-09
leaves dependency policy open. G-CAD-04 applies if an authorized vendor SDK or entitlement needs a broker.
An admitted tessellation path must label lost exact geometry and feature history.

### S10. FMGears for Fusion · SO021

#### Anatomy

Choose spur, internal or rack gear and enter pitch or module, pressure angle, tooth count, root fillet and
thickness. The catalog lists bore for spur, outer diameter for internal and height for rack. The add-in produces
gear geometry in the modeled design. The source does not establish live custom feature behavior across rebuilds.
[[S10]](#s10)

#### Needs

Read typed dimensions, unit convention, gear type and placement plane. Write sketch curves and native solid
geometry. Use prompt or form, with a fast preview. CPU builds a finite tooth profile and host operations
produce a solid. Save values and resulting geometry, with stable topology for downstream references where the
host features support it. The Marketplace documentation provides an adjacent standalone route and identifies
STEP as typical for that route. Specific account and saved add-in state are unverified.

#### Build sheet

- L1 `cad.feature` with no extension for an associative option and L2 `command` with `prompts@1` for
  insertion in the feature tree. Use generated parameters or a `ui.page` in `dialog`.
- `document.read` and `document.edit` only for command-side insertion. The feature takes the supplied topology
  and no ambient grants. Kernel computes a bounded curve profile, then Graph uses native sketch, extrude,
  pattern and boolean operations. Use CAD level for the tree and a named plane.
- Keep authored units and labels, persistent input names and exact last-good body. Use native Bake or show
  stale geometry on missing code. Block a dependent recompute if the lookup resolves split or lost.
- See [kinds §2.3](../kinds.md#23-vector-mesh-cad-material-and-paint-processors),
  [SolidCraft §§3–4](../apps/solidcraft.md#3-document-api), [persistence §4](../persistence.md#4-fallbacks-by-kind).

#### Verdict

**Buildable.** Model the documented gear cases with the offered exact primitives. Validate rack, internal gear
and phased patterned names, input-domain failures and dependent topology after a tooth-count edit. The specific
operation library and tolerance must be qualified by the adapter before advertising the feature slot.

### S11. Autodesk 3D Printing Essentials for Fusion · SO020

#### Anatomy

Create an additive setup over model bodies, select templates for orientation, arrangement or supports, and
review the manufacturing model and analysis. Autodesk documents mesh checks, multiple additive technologies,
setup generation and a Windows-only Netfabb connection. Its help describes an option to create extra setups
when pieces do not all fit and to generate a summary. [[S11]](#s11)

#### Needs

Read solid or tessellated parts, build area, supports, stock configuration, template and material/manufacturing
scope. Write transformed components, support or preview mesh, warnings and reports. Analysis includes local
mesh queries and CPU search. Large results need separate lifetimes. Store accepted setup and provenance rather
than relying on a transient preview. Existing geometry or neutral export remains when the add-in is absent.
Some source components depend on cloud templates, a Manufacturing Extension tier or installed Netfabb.

#### Build sheet

- L1 `mesh.effect` for bounded derived mesh. L2 `job`, dock `ui.panel`, `ui.overlay` with `view3d@1`,
  `doc.checker`, `io.exporter` and `asset.preset`. View and review parts, supports and findings as separate roles.
- `document.read` scoped to named bodies and mesh snapshots, `document.propose` for repairs,
  `document.edit` for reviewed placement. Graph provides tessellation, Kernel checks parts and arranges them,
  Shader displays derived fields. Use CAD and scene plus typed setup commands.
- Save native transforms, baked mesh outputs and a report with support identity and input revision. Use a picked
  neutral export via the host. The external Netfabb handoff and template retrieval are separate operations.
- See [kinds §§2.3, 2.10](../kinds.md#23-vector-mesh-cad-material-and-paint-processors),
  [SolidCraft §§3–4](../apps/solidcraft.md#3-document-api), [permissions §9](../permissions.md#9-network-local-services-and-devices).

#### Verdict

**Buildable with a named loss.** Offline mesh checks, local arrangement and neutral support artifacts work.
Cloud templates and direct Netfabb need G-CAD-04. Full setup and manufacturing output require G-CAD-01,
G-CAD-02 and G-CAD-05. Any later direct printer communication additionally needs G-CAD-03.

### T01. LightBurn True Nest · ST086

#### Anatomy

Choose shapes and an axis-aligned container rectangle, set padding and edge clearance, specify allowed
orientations and decide whether inner objects move with their surrounding shape. Run nesting and review
placement and un-nested objects. LightBurn 2.2 lists True Nest as a local feature for the Pro edition.
The preparation tool uses actual shape outlines. [[T01]](#t01)

#### Needs

Read contours, grouping and sheet boundary in one physical frame, plus part clearance and rotation choices.
Write transforms and a result preview. The search consumes CPU and should stop as soon as the user cancels.
Keep the source identities, allowed transformations and result. Accepted placement can live as host paths.
Release the pending search without altering those paths. Editions and time settings vary by manual version.

#### Build sheet

- L2 `job`, `ui.panel`, `ui.overlay`, `command` with `preview@1` and `io.exporter` if a plan leaves
  the editor. Use vector/page family scopes plus app stock, roles and placement operations.
- `document.read` for parts and virtual sheet, `document.edit` for committed transforms. Kernel searches.
  Graph or host geometry checks containment, edge separation and role. The host owns mm and mirror semantics.
- Save accepted native paths and the source digest. An old preview expires when a part or material input changes.
  Use per-job progress with no machine handles. Keep leftover parts as typed or visible explicit results.
- See [StencilCraft §§3–4](../apps/stencilcraft.md#3-document-api), [kinds §2.10](../kinds.md#210-job),
  [document API §§5, 7.4](../document-api.md#74-vector), [UI §5](../ui.md#5-viewport-integration).

#### Verdict

**Buildable with a named loss.** Reviewed native transforms work. Live best-candidate replacement and a checked
shared plan consumed by a host writer need G-CAD-05 and G-CAD-01. Test an L-shaped part, a legal hole nest,
a mirrored part and a part too large for the sheet.

### T02. Boxes.py Inkscape extension · new row

#### Anatomy

Choose a generator, enter measurements, thickness, joint settings and burn correction, then generate polygons
for the chosen box. The manual gives a burn test and describes optional drawing output formats. The project
also documents an Inkscape extension route. This case tests interlocking joints from material dimensions.
[[T02]](#t02)

#### Needs

Read typed size and units, stock thickness, joint options, intended fit and derived face relationships. Write
editable planar parts with hole and edge roles. CPU geometry is bounded by feature count. A generator form
and before/after preview suffice. Outputs can be ordinary SVG or native paths. No service is needed for the
local input path. After removal the materialized geometry survives, with generation options optional.

#### Build sheet

- L1 `vector.generator` for a supplied parameter profile, L2 `command` with `preview@1` for insert,
  and `asset.preset`. Use a generated form or `ui.page` in `dialog`.
- Pure generator has no permission. Insertion needs scoped `document.edit`. Vector family and StencilCraft
  app role assignments distinguish cut, score and decoration. Kernel computes joints and Graph checks final paths.
- Bake native parts and retain parameters and provenance for repeat use. Never require physical transport
  for generation. A staged SVG, if desired, belongs to a separate host export.
- See [kinds §§2.3, 2.7](../kinds.md#23-vector-mesh-cad-material-and-paint-processors),
  [StencilCraft §§3–4](../apps/stencilcraft.md#3-document-api), [compute §8](../compute.md#8-other-processor-domains).

#### Verdict

**Buildable.** Test asymmetric tabs, mixed units, kerf sign, thin webs and cases where inner dimensions permit
too few tabs. A user preview should distinguish finger joints in design geometry from optional cut-holding tabs.

### T03. LightBurn Trace Image · ST089

#### Anatomy

Select a raster, open Trace Image, adjust brightness range and optimization controls, inspect the vector overlay
and accept. The documented Optimize option reduces nodes. Accepted vectors may be ungrouped and edited
as ordinary paths. Image quality affects trace fidelity. [[T03]](#t03)

#### Needs

Read the picked raster region, physical placement and intensity settings plus any calibration.
Write approximate vector contours with explicit role. Need an overlay at the same transform as the source.
Use a downsampled input for a small preview, then bind the final trace to the full captured crop. CPU work includes
classification, connection and fitting. Retain source digest and options with baked paths.

#### Build sheet

- L2 `job`, `command` with `preview@1`, `ui.page` in `dialog` and an optional `ui.overlay`.
  Use image and vector families with app placement roles.
- `media.read` for the bounded source crop and `document.read` for its placement. `document.edit` for
  accepting the native paths. Graph for any host prefilter, Kernel for traced boundaries and simplification.
- Keep accepted contours independent of the package. Separate processing revision from the viewport crop state.
  Cancel the old job when settings change and compare the final digest before inserting.
- See [StencilCraft §4](../apps/stencilcraft.md#4-evaluation-integration),
  [document API §§7.3–7.4](../document-api.md#73-image), [kinds §§2.7, 2.10](../kinds.md#27-command).

#### Verdict

**Buildable.** Test disconnected ink, nested holes, diagonal contacts, curves at the segment cap, and a source
moved or removed while tracing. The review must expose lost fine detail where the tolerances change the result.

### T04. Silhouette Studio Rhinestone · new row, adjacent to ST073

#### Anatomy

Open the Rhinestone tool on selected shape or outlined text, choose edge or fill treatment, stone size and
spacing, inspect the dot pattern and commit or release it for editing. Silhouette's guide describes converting
selected graphics into rhinestone patterns and editing the resulting shapes. A maker walkthrough shows template
use. This teardown covers generation of the template, ahead of sending it to a machine. [[T04]](#t04)

#### Needs

Read design outline, holes, interior region, diameter and pitch. Write editable vector circles with explicit
group or template role. Keep source shape and settings separately if regeneration is offered. CPU sampling
and collision checks can be bounded. A dock or dialog with a live count supports review. Accepted curves
remain when the feature or edition is absent. Exact entitlement availability by current edition is unverified.

#### Build sheet

- L1 `vector.generator`, L2 `command` with `preview@1` and dock `ui.panel` or `ui.page` in `dialog`.
  The vector family supplies paths or pre-outlined text. Use the app command to assign cut-template roles.
- Parameter-driven generation uses supplied inputs. `document.read` scopes path input and `document.edit` covers
  insertion. Kernel samples and places circles. Graph or host geometry checks overlaps and spacing.
- Save native circle geometry and optional typed generator parameters. Group the result and enforce a count
  cap before rendering. Use mark review for crowded corners. Use an independently reviewed export if desired.
- See [kinds §§2.3, 2.7](../kinds.md#23-vector-mesh-cad-material-and-paint-processors),
  [StencilCraft §3](../apps/stencilcraft.md#3-document-api), [UI §2](../ui.md#2-parameters).

#### Verdict

**Buildable.** Validate curved outlines, holes, narrow strokes and low clearance for two stone diameters. When
circle generation hits the cap, report it before insertion. Print or cut dispatch remains a separate host path.

### T05. LightBurn Kerf Offset · new row, related to ST088

#### Anatomy

Choose a cut layer, set kerf compensation and inspect the derived toolpath in Preview. LightBurn documents
this separately from Offset Shapes, which creates editable geometry. Kerf changes the effective path and
depends on a closed contour. The original design shape remains useful for editing. [[T05]](#t05)

#### Needs

Read closed contours, nesting/winding, per-layer offset, scalar units and physical cutting role. Write a
derived contour revision with explicit orientation and collapsed-feature diagnostics. Need corner/join
policy and application order relative to tabs and output. Compute offset and topology validation on CPU.
Retain the user setting and last compared result. Full send and material calibration are distinct workflows.

#### Build sheet

- L1 `vector.effect` for a geometric offset variant. L2 `command` with `preview@1` and `ui.param` for
  a reviewed per-layer alternative, plus `io.exporter` over a checked neutral plan.
- `document.read` for layer and contour roles. `document.edit` for setting accepted design or preparation
  values. Use the vector family and app preparation commands. Graph uses host offset where offered. Kernel computes
  a bounded variant. Keep design contour and derived kerf contour distinct.
- Save input fingerprint and setting, and mark derived output stale after changes to path, tolerance or role.
  The saved materialization can be shown with its status when the extension is absent.
- See [StencilCraft §§3–4](../apps/stencilcraft.md#3-document-api),
  [kinds §§2.3, 2.6](../kinds.md#23-vector-mesh-cad-material-and-paint-processors), [persistence §4](../persistence.md#4-fallbacks-by-kind).

#### Verdict

**Buildable with a named loss.** Checked design offsets and preview work. Authoritative operation-order integration
needs the typed output in G-CAD-01. Test the same part as an outer contour and inside a hole. Report collapse of a
narrow slot after compensation. Physical calibration and machine control require G-CAD-03 if added to the scope.

### T06. LightBurn Save GCode · new row

#### Anatomy

Prepare a reviewed cut job, preview the operation order, and use the file menu's save option for the selected
controller. LightBurn documents Save GCode for GRBL, Smoothieware or Marlin, and different file forms for several
other controller families. File export can be used without starting a device session. [[T06]](#t06)

#### Needs

Read complete reviewed geometry, role/order, target dialect and profile, coordinate frame and units. Write a
file with provenance and a completion outcome. Provide preview and export UI. CPU encoding should be bounded
and should reject unsupported semantics before publication. Keep selected export settings separately. An
existing file remains accessible when the exporter is missing. No live device is required for the file-only step.

#### Build sheet

- L2 `io.exporter` with export `ui.page`, `job` for path review and `doc.checker` for operations outside
  the profile. D21 typed plan travels to an approved host writer with the user's staged destination.
- `document.read` only if extra projection is needed. Use vector/page and prepared operation app data. The
  host owns the target profile and validates the output semantics against it.
- Use Kernel for normalization and Graph for host preview. Save review receipt and source/dialect versions.
  A missing exporter blocks refresh. A neutral vector and operation manifest can remain a local handoff.
- See [kinds §2.6](../kinds.md#26-providers), [StencilCraft §§3–4](../apps/stencilcraft.md#3-document-api),
  [persistence §6](../persistence.md#6-export-and-final-output).

#### Verdict

**Blocked.** G-CAD-01 is a file correctness gap. StencilCraft's target offer keeps device-specific generation
host-side and defines no approved writer for this profile. G-CAD-03 applies to direct sending only. A safe first
proof exports and parses a neutral reviewed artifact and observes zero device operations.

### T07. LightBurn Devices and Vendor Bundles · new row

#### Anatomy

Import a vendor bundle or device profile, choose the active configuration and relevant material library,
and use that device to prepare and send a job. LightBurn documents profile import from several bundle formats,
device creation and controller requirements. Vendor bundles can include profiles, material libraries and macros.
The manual distinguishes DSP and Galvo licensing from other device classes. [[T07]](#t07)

#### Needs

Read the selected bundle and existing trusted device configuration. Write profiles to an approved store,
material presets, and live control state through a device route. Device selection, valid status, connection
and send feedback are UI requirements. File parsing is CPU work. The device session needs a separate owner.
Persist only approved inert parameters or host-owned settings. Removal should make foreign bundle controls
unavailable while previously materialized design geometry remains independent.

#### Build sheet

- L0 `asset.preset` for inert material or geometric metadata. L2 `io.importer` for a picked bundle,
  `doc.checker` and trusted import `ui.page` for compatibility review. Macro-like input stays inert unless
  every operation is separately typed and admissible.
- `files` for separately picked content. Kernel parses fields and checks bounds. Virtual preview can use a
  neutral sheet. Live list, connect, status and send require a qualified host integration and `devices`.
- Scope the saved material library independently of any endpoint or transport. A preset import cannot select a
  current device, activate a macro or add authority. Headless work uses the same restriction.
- See [permissions §§2, 9](../permissions.md#9-network-local-services-and-devices), [kinds §3.2](../kinds.md#32-additions-and-the-extension-list),
  [StencilCraft §§3, 5](../apps/stencilcraft.md#3-document-api), [UI §10](../ui.md#10-consent-sheets-and-trusted-ui).

#### Verdict

**Blocked.** G-CAD-03 covers device selection, status and machine operations. The first safe step is a bundle
inspector that imports only inert material values and presents a virtual stock cross-check. There is no initial
laser or plotter class in the future generic device offer.

### T08. Cricut Design Space Print Then Cut · ST097

#### Anatomy

Upload or author art, Flatten as needed to generate the printed layer and its outer cut shape, choose a
compatible material and sheet, and print from the host flow. Load the actual print. The Cricut scans marks and
cuts the registered contour. Cricut documents a matching paper size, portrait orientation and 100% scaling for
later PDF printing, plus a separate calibration workflow. [[T08]](#t08)

#### Needs

Read artwork, cut boundary and roles, sheet fit, printed mark set, material, compatible device and calibration
state. Write matched print and contour artifacts from one sheet result and dispatch a corresponding cut.
CPU rasterizes the sheet and transforms geometry. A trusted UI guides print, load, scan and recovery. Save
page, transform and mark identity. Existing printed art can survive without Design Space, while actual
registered cutting depends on the matching device workflow.

#### Build sheet

- L2 `command`, `job`, `ui.panel`, `ui.overlay`, `doc.checker` and `io.exporter` with export page.
  Use vector, page, image and app objects covering linked art and contour roles.
- `document.read` for chosen artwork and `media.read` for raster input where needed. Graph renders and
  transforms. Kernel validates correspondence and fit. D21 host writer owns the atomic paired file group.
- Save one immutable sheet digest, mark identities, page frame, contour revision and verified print settings.
  Physical homing, sensor reads, calibration and dispatch need `devices` plus a model-specific host connector.
- See [StencilCraft §§4–7](../apps/stencilcraft.md#4-evaluation-integration),
  [kinds §2.6](../kinds.md#26-providers), [permissions §9](../permissions.md#9-network-local-services-and-devices).

#### Verdict

**Blocked.** G-CAD-01 owns matched digital output. G-CAD-03 blocks sensor registration, calibration and device
handoff. First prove a paired virtual sheet and neutral export with test marks and a rejection for resize, mirror
or mismatched versions. Cricut registration compatibility requires separate vendor evidence.

### T09. Silhouette Connect · ST009

#### Anatomy

Prepare artwork in a supported editor, add supported registration marks for a print-and-cut project, and send
to the Silhouette cutter. Silhouette documents the editor, machine pairing expectations and an exception for
four-point registration on newer listed models. In that case export and continue in Silhouette Studio.
[[T09]](#t09)

#### Needs

Read selected paths, transforms, clipping, mark pattern, stock and target device capabilities. Write a
coherent contour and artwork handoff or invoke trusted machine handling. UI spans the original editor and
Silhouette controls. CPU flattens art and geometry. The output needs shape identity, transform and mark
provenance. Without the add-on, native artwork remains, and manual file handoff goes through target software.
Exact protocol and current entitlement tiers were unverified.

#### Build sheet

- L2 `command`, `ui.panel`, `io.exporter`, `doc.checker` and `ui.overlay`. Common and vector/page
  families capture art, contour, scale and visibility. Kernel encodes neutral exchange and Graph draws the proof.
- Use scoped `document.read` for selection and the host export sink. `transfer` could support a compatible
  typed Craft recipient. It does not establish an external Silhouette endpoint. `devices` for an admitted
  host-controlled live device route, with any local companion service qualified separately.
- Save baked native geometry and matched proof artifacts. On unsupported marks the first safe behavior is a
  neutral artifact and an explicit target-side Studio handoff for a user-controlled import and re-review.
- See [StencilCraft §§3–5](../apps/stencilcraft.md#3-document-api),
  [document API §11](../document-api.md#11-a-second-document-and-another-app),
  [permissions §§2, 9](../permissions.md#9-network-local-services-and-devices).

#### Verdict

**Blocked.** G-CAD-03 blocks direct connect and send, G-CAD-01 covers matched output, and G-CAD-04 covers any
companion bridge. Validate the chosen mark pattern independently of the design. Do not infer four-point
support from a matching path file.

## 4 The rest of the inventory

Classify the sampled workflow in each TSV, which can be narrower than the whole product. A result for virtual
preparation carries no claim about the reference product's physical output. Ranges are inclusive and inherit the
prefix for their table. Teardowns above cover CC001, CC036, CC050, CC088–090 and CC093, plus SO020–021, SO038,
SO043, SO051 and SO077, plus ST009, ST086, ST089 and ST097. Counts in the tables exclude those 17 rows.

[CADCraft inventory](../../redesign/apps/cadcraft.tsv), [SolidCraft inventory](../../redesign/apps/solidcraft.tsv),
[StencilCraft inventory](../../redesign/apps/stencilcraft.tsv).

### CADCraft · 93 remaining

| Class | CC row IDs | Kinds and extensions | Verdict | G-CAD |
|---|---|---|---|---|
| Civil and discipline suites, assemblies of drafting objects | 002–006, 008, 075–077, 079–081, 085–087 | `command` + `prompts@1`, `element.object` + `entity@1`, `job` | With loss. Materialized symbols and sampled analysis, linked discipline behavior unresolved | 02, 06, 07, 08 |
| Raster alignment, cleanup and marked underlays | 007, 041 | `io.importer`, `raster.effect`, `job`, `ui.overlay` | With loss. Raster and checked trace, foreign markup and text identity | 02, 09 |
| Bounded drafting utilities, layers and attribute tools | 009, 011–016, 024–026, 051, 056–058, 062, 065, 067, 073–074, 095 | `command` + `prompts@1`, `preview@1`, `job` + `batch@1` | With loss. Local typed actions, without the full interactive collections and dynamic layer policy | 02, 06 |
| Hatch, linetype and pattern data | 010, 020, 040, 099 | `asset.pattern`, `command`, `vector.generator` | Buildable for static checked definitions and stamps | — |
| Plot-file reconstruction | 017 | `io.importer`, `job` | With loss. Recovered linework, source CAD semantics are absent from plot output | 02, 09 |
| Text masking | 018 | `command`, `asset.preset` | Buildable for native mask or wipeout geometry, one checked edit | — |
| Live text, field, grip and dependency tools | 019, 023, 052–055, 098 | `element.field`, `element.object` + `entity@1`, `hook.event` + `reactor@1` | With loss. Initial annotation or frozen rendition, full dependencies and proxy use unresolved | 06, 07, 09 |
| Viewports, dimension styles, sheet sets and plots | 021–022, 031, 033–035, 094 | `command`, `asset.preset`, `io.exporter` and `job` + `batch@1` | With loss. Same-drawing plots and styles, inherited set-wide resources and proprietary handoff | 01, 04, 09 |
| Script hosting, repeatable automation and batch editing | 027–030, 045, 061, 063–064, 066, 096–097 | `asset.macro`, `command` + `batch@1`, `job` + `batch@1`, `scripts@1` where admitted | With loss. Typed replay and bounded batch, without arbitrary scripts or multi-document transaction | 05, 06, 09 |
| Data extraction, count, quantity and attribute reports | 032, 042, 059–060 | `job`, `command`, `io.exporter`, `ui.panel` | Buildable for local published row and measurement fields | — |
| Dynamic blocks, constraints and pattern-aware insertion | 037–038, 043 | `command` + `prompts@1`, `element.object` + `entity@1`, `asset.template` | With loss. Parameters and ordinary insert, dynamic constraint and identity coverage | 02, 06, 07 |
| Geospatial transforms, map and survey aids | 039, 070–072, 082–084 | `io.importer`, `data.connector`, `job`, `command` | With loss. Picked local data in declared frame, online imagery and complete datum assets | 04, 08, 09 |
| Drawing compare and reference audit | 044, 049 | `doc.checker`, `job` + `batch@1`, `ui.panel` | With loss. Explicit local comparisons and audited repair of chosen references | 09 |
| Cloud automation, cache and vault connectors | 046–048 | `data.connector`, `job`, `ui.panel` | Blocked for live services | 04, 09 |
| Local office data or detail libraries | 068–069, 078 | `asset.source`, `io.importer`, `data.connector`, `command` | With loss. Import chosen snapshots, linked refresh and external library management | 04, 09 |
| Point-cloud fit and drafting | 091–092 | `io.importer`, `geometry.snap` and `tool.pointer` + `view3d@1`, `job` | Blocked for interactive out-of-core scan | 08 |
| Foreign workflow migration | 100 | `io.importer`, `command`, `asset.macro`, `job` | With loss. Portable geometry and rebuilt typed steps, foreign runtime unavailable | 02, 06, 09 |

### SolidCraft · 94 remaining

| Class | SO row IDs | Kinds and extensions | Verdict | G-CAD |
|---|---|---|---|---|
| Scoped parameters, generated geometry and native features | 001–002, 007–008, 016–019, 022–026 | `command` + `prompts@1`, `cad.feature`, `vector.generator` | With loss. Offered native subset, project-wide dependencies, non-offered modeling operations and subentity query | 02 |
| Flat-pattern nesting, bend output and cutting stock | 003, 009, 015, 074, 083–084 | `job`, `io.exporter` + `batch@1`, `ui.panel` | With loss. Portable reviewed outlines, exact flat-to-bend maps and verified posts | 01, 02 |
| BOMs, grouped properties, costing inputs and balloons | 004–005, 045–046, 078–079, 092, 097–098 | `job`, `command`, `data.connector`, `element.field`, `io.exporter` | With loss. Local snapshot rolls, refresh and definitions/configurations need precise scopes | 02, 04, 09 |
| Discipline design, fabrication and sheet-metal features | 006, 047–048, 054–058, 062–064, 072, 075–076 | `cad.feature`, `job`, `element.object` + `entity@1`, `command` + `prompts@1` | With loss. Narrow native recipes and baked forms, rules, weldment relationships and exact history | 02, 05, 07 |
| Model translators, slice output and feature recognition | 010–012, 014, 042, 044, 080, 093, 099–100 | `io.importer`, `io.exporter` and `job` + `batch@1`, `cad.feature` for explicitly modeled operations | With loss. Neutral supported exact or mesh data, foreign feature history and references | 01, 02, 09 |
| CAM engines, posts and external fabrication | 013, 028–037, 073 | `job`, `io.exporter` + `batch@1`, `ui.overlay` + `view3d@1` | Blocked for full operation and post parity, neutral reviewed report can be independent | 01, 02, 04, 05 |
| BOM, ERP, vault and project connectors | 027, 049, 060–061, 065–066, 081–082 | `data.connector`, `job`, `ui.panel`, `ui.decorations` | With loss. Local picked report and metadata, required external sync or mutations blocked | 04, 09 |
| Part catalog inserts | 039–041 | `asset.template`, `asset.source`, `command` + `prompts@1` | Buildable for local stock parts with chosen native insertion | — |
| Flattening, reverse engineering and scans | 050, 068–071 | `job`, `mesh.effect`, `io.importer`, `tool.pointer` + `view3d@1` | With loss. Bounded mesh inspection and planar proposals, precise feature recognition and large scans | 02, 05, 08 |
| Configurator and structural analysis | 052–053 | `job`, `ui.page`, `command`, `io.exporter` | With loss. Local rules and materialized artifacts, full study data or enterprise orchestration | 02, 04, 05, 09 |
| Optical rendering | 059 | `job`, `io.exporter`, `ui.page` | Blocked for optical scene, trace and analysis parity | 02, 05, 10 |
| Inspection/annotation and drawing utilities | 067, 085–091, 095–096 | `doc.checker`, `command` + `batch@1`, `ui.panel`, `element.field` | With loss. Ordinary native markup, stable exact feature/PMI links and wider settings | 02, 09 |
| Recorded batch actions | 094 | `job` + `batch@1`, `command` | Buildable for explicitly picked bounded units and per-item receipts | — |

### StencilCraft · 96 remaining

| Class | ST row IDs | Kinds and extensions | Verdict | G-CAD |
|---|---|---|---|---|
| Picked editor artwork, grouped operations and companion handoff | 001–002, 007, 022, 048–052, 059–061, 063, 071, 074–081 | `io.importer`, `io.exporter` + `batch@1`, `ui.panel`, `command` | With loss. Neutral virtual preparation, vendor containers and live dispatch blocked where present | 01, 03, 04, 09 |
| Print-contour pairing, marks, RIP and recipes | 003–005, 008, 010, 047, 054–056, 062, 072–073, 098 | `job` + `batch@1`, `doc.checker`, `io.exporter`, `ui.overlay` | With loss. Digital proof, incomplete shared writer and target integration | 01, 03, 09 |
| Fold and seam proofs | 006, 015–017, 057, 085 | `job`, `doc.checker`, `ui.panel`, `ui.overlay` | With loss. Bounded static proof rather than full fold simulation and live faces | 02, 10 |
| Preflight, labels, limited imposition and proof transforms | 011–014, 018, 020, 026–027 | `doc.checker`, `job`, `command`, `vector.effect` | Buildable for scoped digital geometry, deterministic labels and findings | — |
| Patterns, local generators, tabbed faces and masks | 019, 023–024, 032, 036–038, 042, 068–069, 084 | `asset.pattern`, `vector.generator`, `vector.effect`, `raster.effect`, `command` | Buildable for materialized geometric or print-only results | — |
| Precision paths, local raster and design transactions | 025, 028–029, 031, 033–035, 039–041, 043, 053, 082–083, 088, 090, 092–096, 100 | `command` + `preview@1`, `tool.pointer`, `vector.effect`, `job`, `doc.checker` | Buildable for scoped digital preparation and source comparison | — |
| Precise exchange | 021 | `io.importer`, `io.exporter`, `doc.checker` | With loss. Editable supported geometry, unsupported DXF units/attributes reported | 02, 09 |
| Nesting and role-aware shared edges | 030, 044–046, 058, 064–067, 099 | `job`, `command`, `io.exporter`, `ui.overlay` | With loss. Checked placements. Registered placement result, hosted solver and common-edge identity remain gaps. | 01, 04, 05 |
| Cut-role proof, tab intervals and sequence | 070, 087, 091 | `tool.pointer`, `job`, `ui.overlay`, `io.exporter` | With loss. Abstract preview, accepted device writer plan needed for identical downstream order | 01, 03 |

## 5 Capability matrix

Chapter references are normative for the build sheets. A proposed app seam with no data or lifecycle contract is
marked with a gap. Needs are grouped at the boundary that validates them.

| Need | Teardowns | Design contract or missing boundary |
|---|---|---|
| Menu, command line, aliases and headless invocation | A01, A02, A05, A06, A10, S04, S10, T05 | Kinds §2.7, document API §§8–9, 12, CADCraft §§4–5 |
| Recorded node, choice, text, number, point, distance and angle answers | A01, A02, A06, S02, S04, S08, S10 | D18 and D45, kinds §2.7, document API §12, SDK §5.10 pending alignment |
| Typed keywords mixed with picks, repeat/draft undo, staleness and cached cursor feedback | A01, A06, S04 | G-CAD-06 |
| Scoped snapshots, nested identities, selection and atomic native edits | A01, A02, A04, A05, A10, S04, S10, T01–T05 | Document API §§2–6, 9, permissions §§2, 4 |
| Local exact curves, drawing transforms, units and measurements | A01, A02, A04, A06, S10, T02, T05 | CADCraft §§3–4, document API §§2, 7.4, 7.11, SolidCraft §4 |
| Rebuild named exact features, resolve split/merged/lost/missing/stale | S04, S10 | D16, kinds §2.3, SolidCraft §4, persistence §4 |
| Full B-rep, occurrence-scoped PMI/constraints, named tool/fixture/study/status data | S01, S02, S04, S05, S07–S09, S11, A05, A07, A10 | G-CAD-02 |
| Block catalog, digest, thumbnail, typed preset and materialized insert | A02, A06, S04, T02, T07 | Kinds §§2.6, 2.13, permissions §§2, 6, document API §10 |
| Block instance, catalog updates and coherent linked dependencies | A02, A03, A05–A06, S04–S06, S09 | G-CAD-09 |
| Paginated reports, status, badges and actionable diagnostics | A03–A06, A10, S02, S05–S08, S11, T01, T07–T09 | Kinds §§2.6, 2.8, UI §§3.4, 6.1, document API §§6, 7.6 |
| Text/leader/attribute placement and associative field fallback | A01, A04, A06, A10 | CADCraft §§3–4, kinds §§2.7, 2.12 |
| Object render, hit regions, grips, anchors and device-precision plot list | A07, A10, S01 | D20, kinds §§2.12, 3.2, persistence §4 |
| Cached snap/plot coverage, missing geometry and cross-object joins | A07, A10, A08 | G-CAD-07, G-CAD-08 for scanned points |
| Calibrated raster crop, trace and editable path output | A08, T03, T08 | Document API §§7.3–7.4, StencilCraft §4, A08 requires G-CAD-08 |
| Point-cloud paging, precision, clipping, indexed fits and CRS resources | A06, A08 | G-CAD-08 |
| Data-only geometry generation, offsets, holes and bounded tolerances | A04, S10, T01–T05 | Compute §8, kinds §2.3, StencilCraft §§3–4 |
| Cancellable worker, progress, per-item receipts, background pressure | A03, A06, S01–S02, S05, S07–S09, S11, T01, T03 | Kinds §2.10, engine §§10–11, G-CAD-05 for durable intermediate results |
| Stable optical or rendering scene snapshot and revisioned delta | A09, S03 | D21 scene input, G-CAD-10 for LOD, materials, remaps and the CADCraft offer |
| Bounded input, picker, output staging and saved delivery policy | A02–A03, A05–A06, A08–A09, S03, S05, S09, S11, T06–T09 | Permissions §§2, 4, 6, 8, persistence §6, document API §§11–12 |
| D21 typed reviewed sheets, CAM operations, paired registration and neutral cut plan | A03, S01, S07, S11, T01, T05–T06, T08–T09 | Kinds §2.6 admits input and plan, G-CAD-01 defines executable family payload and final review |
| Network login, vendor entitlement, floating licence, vault and local peer | A02, A08, S02–S03, S05–S06, S09, S11, T09 | Permissions §9 explicitly unavailable at L0–L3, G-CAD-04 |
| Hardware profiles, calibration, live device control and send receipt | T07–T09 | Permissions §§2, 9, StencilCraft §§3–5, G-CAD-03 |
| Saved source/result identity, offline open and native Bake | A01–A10, S01–S11, T01–T09 | D24–D26, persistence §§2, 4–6, 8, G-CAD-07 for CAD proxy authority |

## 6 Ranked gaps

Order weighs workflow impact, then breadth. Listed products are the affected teardown cases. A gap can block
one part of a “with loss” workflow whose offline subset remains usable. Owner calls include author-facing additions.

| Rank / ID | What breaks and which products it affects | Smallest change | Owner chapter | Size / decision |
|---|---|---|---|---|
| 1 / G-CAD-01 | JTB, SolidCAM, Fusion Nest, Printing Essentials, True Nest, Kerf, Save GCode, Cricut, Connect. The validator and writer can disagree about which instance, frame, mark set, operation or target profile was reviewed. | Define typed adapter plans and receipts within the D21 `io.exporter` contract for reviewed sheets, operations and planar preparation. Freeze source revisions, tolerances, setup, profile version, quantities, unit/role types and paired dependencies. Recheck them at writer entry and publication. Require a neutral receipt and fake writer before adding profile-specific output. | Kinds §2.6, persistence §6, the three app plans | Large / yes |
| 2 / G-CAD-02 | Standards, Architecture, Design Master, SolidCAM, Simulation, Toolbox, DriveWorks, Fusion Nest, CETOL, Datakit, Printing Essentials. An app-plan field list alone cannot prove which face, drawing style, assembly definition, import body or process setup entered a result. | Version CAD family queries and operations by domain and scope. Define exact unit-tagged CAD payloads and checked import lanes, native edit ops, occurrence/named subentity access, structured PMI, setup and study schemas. Admit independently validated CAD family offerings before adding general feature kinds. | Document API §7.11, SolidCraft §§3–4, CADCraft §§3–4 | Large / yes |
| 3 / G-CAD-03 | LightBurn Devices and Vendor Bundles, Cricut Print Then Cut and Silhouette Connect. Live commissioning, optical registration, device state and dispatch cannot be authorized. Save GCode file export has its own gap. | Keep plugin output at inert virtual material data and neutral proofs. Post-core, require an owner-approved, per-class trusted host connector with reviewed bound profile, target identity and calibration. The host owns stop, partial/unknown outcomes and reconciliation. Gate before enumeration or queued output. | Permissions §9, StencilCraft §§3–5 | Large / yes |
| 4 / G-CAD-04 | CADprofi, CloudWorx connected sources, Simulation floating seats, KeyShot, DriveWorks, PDM, Datakit if brokered licence/SDK integration is required, Printing Essentials, Connect. Loss of verified service, account or entitlement stops the required feature. | Offer picked offline inputs first. Qualify exact host service and account operations after core. Add a host-owned entitlement check with opaque seat state, bounded lifetime and no document payload where vendor cooperation allows. Qualify a separate fixed authenticated local peer operation for renderer refresh. Native qualification supplies no socket or entitlement. | Permissions §§2, 9 and native chapter | Large / yes |
| 5 / G-CAD-05 | SolidCAM, Simulation, DriveWorks, Fusion Nest, CETOL, Printing Essentials, True Nest. A job can report progress and commit once. A best-so-far candidate, large field or restartable solver stage needs a validity and lifetime contract. | Add a host-held immutable job artifact with typed candidate/completed status, digest, source pins, completeness, budget and revocation lifetime. Preview candidates through host tooling. Keep `batch@1` receipts distinct from solver checkpoints. Test stale cancellation and no reuse of failed or partial data. | Kinds §2.10, engine §§10–11, persistence §§6, 12 | Medium / yes |
| 6 / G-CAD-06 | Lee Mac, Carlson, Toolbox compound picking. A command cannot express a point-or-keyword continuation, nested subentity filtering, repeated draft undo or snap-accurate replay after a changed target. | Extend `prompts@1` with tagged admissible replies, versioned accepted-step trace, picked occurrence/subentity identity and explicit Finish, UndoLast and Cancel semantics. Keep live snapped hover host-owned. Retain invocation and revision guard through replay. | Kinds §2.7, SDK command section, tooling, CADCraft §4 | Medium / yes |
| 7 / G-CAD-07 | Architecture walls, Design Master and persistent measured CloudWorx anchors. A last-good picture can remain visible as a neighbor moves, while a former snap, hit or exact datum no longer resolves. | Extend `entity@1` fallback with per-purpose representation and coverage, dependency identities, typed host-validated measurement/snapping status and a supported action matrix. Revalidate inactive object snap targets after transform or dependency edits. Record guarded host join updates where supported. | Kinds §2.12, persistence §§4, 6, CADCraft §§4, 6 | Large / yes |
| 8 / G-CAD-08 | CloudWorx and Carlson. Raw byte ranges do not establish a coordinate system or spatial residency, and sampled draw data cannot establish a fitted feature. | Add a CAD or scene host reader for spatial pages with CRS/precision, level of detail, source identity and fit provenance. Cap pages and selections, require explicit offline transform resources and separate display LOD from measured evidence. | Document API §§7.9, 7.11, CADCraft §4, compute §§8–10 | Large / yes |
| 9 / G-CAD-09 | CADprofi, JTB, Standards, Carlson, Toolbox, DriveWorks, PDM and Datakit. Individually picked streams lack a shared map of linked revisions, lock identities and publication outcomes. | Register an approved immutable dependency manifest with explicit missing and stale nodes, pinned roles and root-relative identities. Use existing broker grants and guarded per-destination publication. Add typed reconciliation receipts for partial output, with no expanded adjacent-file authority. | Document API §§10–12, permissions §6, persistence §13 | Large / yes |
| 10 / G-CAD-10 | nXtRender and KeyShot. A bare scene capture leaves render slots, texture and occurrence identity, camera parity and update mapping open. | Qualify a D21 scene export offer for CADCraft and SolidCraft. Give it stable occurrence and resource identities, revisioned snapshot/delta, material mapping report and an approved preview path. Specify export-visible texture and camera defaults. | Kinds §2.6, compute §8, document API §7.9, CADCraft §2, SolidCraft §4 | Medium / yes |

The ranking covers nine affected teardowns for G-CAD-01, eleven for G-CAD-02, three for G-CAD-03, nine for
G-CAD-04, seven for G-CAD-05, three each for G-CAD-06 and G-CAD-07, two for G-CAD-08, eight for G-CAD-09
and two for G-CAD-10. Counts overlap and include failures of full workflows with usable local subsets.

The current engine defaults for a job unit are 256 MiB, 30 seconds of work and 60 seconds elapsed. The
Larger offline profile can double work and elapsed. A long solver needs independently admitted bounded work
and artifact publication under that policy. A command's work clock and its parked user wait are separate.
Multi-pick budgets need conformance fixtures for both call count and expiry. See [engine §§9–11](../engine.md#9-host-calls-from-session-code).

### Correctness findings for device authority

`devices` is unavailable at all core levels. `device.script` is reserved. The future generic proposal starts
with MIDI and control surfaces. A fabrication adapter still needs an approved hardware class and host integration.
The device gate must return Unavailable before discovery, enumeration, status, connection or queued output for
LightBurn Devices/Vendor Bundles, Cricut Print Then Cut and Silhouette Connect. The same rule applies to the
physical routes in ST001–005, ST007, ST022, ST048–052, ST054–055, ST060–062, ST070–081 where the underlying
product actually offers physical integration. §4 rates the sampled digital workflows. The neutral-file proofs
must exercise GUI, CLI, job, importer and exporter paths and assert zero driver calls. A G-code file request
uses the writer contract. Sending it requires device authority. See [permissions §9](../permissions.md#9-network-local-services-and-devices)
and [StencilCraft §3](../apps/stencilcraft.md#3-document-api).

### Design contradictions and stale cross-references

- **Interactive extension.** Kinds §§2.7 and 3.2 and [SDK §5.10](../sdk.md#510-session-entries-and-command)
  still show four question types. D45 adds core text and number and an angle under `prompts@1`. Kinds
  requires compile-time extension admission, while the shown SDK `ask<Q: Question>` signature has no bound.
  A negative author test should fail before a package can offer undeclared geometric picks.
- **D21 migration.** [CADCraft §4](../apps/cadcraft.md#4-compute-integration) describes output as staged bytes and
  [its change requests](../apps/cadcraft.md#spine-change-requests) still ask for the resolved display-list input.
  Kinds §2.6 now includes resolved display lists and typed host-writer plans. The app offer should name exactly
  which one each publish slot accepts.
- **D20 fallback.** Kinds §3.2 maps cached grips and snaps through nested insert transforms. Persistence §4 saves
  display and measurement data and gives no validity rule for saved interaction or associative snap coverage.
  CADCraft §4 asks for cache-based snapping and transparent proxy output. Fix G-CAD-07 before a proxy can drive a pick.
- **D16 and output.** Kinds §1.8 normally asks for two hosts. D46 sets SolidCraft first and CADCraft as the
  planned second host. CADCraft §2 closes `cad.feature` in version 1. The single active offer is intentional
  until a second adapter qualifies. Kinds' closing fallback request for `cad.feature` and `ui.decorations`
  is stale. Persistence §4 now includes both rows.
- **Offer boundaries.** Kinds §3.2 lists StencilCraft under `entity@1`, but StencilCraft §2 omits every
  Element kind. Use the app offer for StencilCraft verdicts. Kinds §2.6 defines `io.preview` for bounded thumbnail
  bytes. Several [StencilCraft §8](../apps/stencilcraft.md#8-reference-plugins) proofs use it as a full live
  registration or fold viewer. Use a host UI widget or overlay with checked snapshot data for that surface.
- **Historical study.** Requirements Part 4 treats D18 and D20's core shape as absent in H38/H39. Decisions D18,
  D20 and kinds §§2.7, 2.12 now cover the core. The remaining gaps are G-CAD-06, G-CAD-07 and G-CAD-08.

## 7 Author experience

| Vendor-scale port | Straightforward | Awkward | Refusal point for a credible release |
|---|---|---|---|
| SolidCAM | Typed setup form, frozen geometry references, isolated CPU lane, visual result | Adapting owned tool and operation graphs to reviewed host plans, carrying a verified post across host model changes | The vendor needs exact setup and profile delivery, immutable operation identity, complete output review and a supported entitlement path |
| AutoCAD Architecture | Native palette, style parameters, static plots and ordinary moves | Separating custom wall data from host-owned joins, opening graph, view cache and proxies, precision snaps through transformed blocks | The vendor needs recovery of current snap semantics and a compatibility test for edits to dependent geometry with code absent |
| CloudWorx | Picked local input UI, reviewed fit result, viewport overlay | Linking fast scan residency, registration and trustable precision to a fitting request, large real captures and vendor formats | The vendor needs an out-of-core scan contract and an authorized format/entitlement route before promising a useful viewport |
| DriveWorks Pro | Rules authoring shell, scalar inputs, private rebuild, local audit | Rewriting order orchestration as typed staged units across versioned dependencies, atomic claims and expected output naming | The vendor needs a recoverable dependency graph, deterministic variant output and a qualified enterprise service path |
| Cricut Print Then Cut | Linked art, neutral virtual sheets, role and scale preview | Joining the physical calibration, model-specific marks and printed artifact identity with trusted dispatch | The vendor needs optical and hardware qualification with device outcome handling before a visible Send action |

Costs are relative architectural effort. A duration or price estimate would require vendor code and test access.

## 8 What we should build first to prove this ecosystem

1. **Incremental labels with mixed picks.** Start with the core D18 loop, then use G-CAD-06 to cover a keyword
   or pick at one step, recorded snap references, undo-last and cancellation. Replay in a different camera,
   then change an underlying pick and require refusal. Verify one commit and one undo.
2. **Styled wall with an opening and saved proxy.** Save model and paper renditions. Open with the plugin
   absent. Test a mirrored block, plot coverage, stale dependency and unsafe snap refusal. Reinstall and
   compare reference mapping. This tests D20 and G-CAD-07.
3. **Parameter-driven exact gear.** Use an authored plane and real units, update the pattern, and require
   stable names for unchanged output. Exercise split, merge and loss, last-good exact fallback and a blocked
   dependent rebuild. Count occurrences separately. This tests D16 and the adapter subset of G-CAD-02.
4. **One local analysis and CAM review fixture.** Use bounded synthetic geometry and a fake writer.
   Cancel one run and invalidate another by changing a named face. Pin the completed artifact and require a
   new review when stock or profile changes. Assert zero driver calls. This tests G-CAD-05 and G-CAD-01.
5. **Irregular nest plus paired virtual print/cut.** Reuse the same validated mm placements, recheck explicit
   unplaced parts, and generate an image and reviewed neutral contour artifact from one sheet revision.
   Fail the second output and reject a 100%-scale mismatch before publication. This tests the cross-app
   planning seam and the no-device boundary.

## 9 Sources

Public material read on **12 December 2026**. IDs match the teardown evidence and inventory findings.

| ID | Source | Date read |
|---|---|---|
| <a id="m1"></a>M1 | [Autodesk AutoCAD App Store overview](https://www.autodesk.com/blogs/autocad/autodesk-app-store-exploring-features-benefits-autocad/), [Lee Mac program catalog](https://lee-mac.com/programs.html) | 12 December 2026 |
| <a id="m2"></a>M2 | [SOLIDWORKS certified partner brochure](https://www.solidworks.com/sites/default/filesd10/26docs01/SOLIDWORKS-Certified-Partner-Brochure-updated.pdf) | 12 December 2026 |
| <a id="m3"></a>M3 | [Autodesk Marketplace FMGears](https://marketplace.autodesk.com/apps/c82ceb2d-8595-4c74-b0a8-f2d22c83364e), [Fusion additive add-in catalog documentation](https://apps.autodesk.com/FUSION/en/Detail/HelpDoc?appId=1864820821708132049&appLang=en&os=Mac) | 12 December 2026 |
| <a id="m4"></a>M4 | [Tom's Guide Cricut Joy Xtra review](https://www.tomsguide.com/home/cricut-joy-xtra-review), [Tom's Hardware laser software coverage](https://www.tomshardware.com/maker-stem/laser-cutting-and-engraving-from-a-software-perspective-master-your-hardware-and-optimize-your-creative-output-with-some-software-know-how) | 12 December 2026 |
| <a id="m5"></a>M5 | [Bluebeam DWG-to-PDF help and edition distinctions](https://support.bluebeam.com/revu/how-to/convert-dwg-files-to-pdfs.html) | 12 December 2026 |
| <a id="m6"></a>M6 | [SOLIDWORKS CircuitWorks overview](https://help.solidworks.com/2025/english/SolidWorks/circuitworks/c_CircuitWorks_overview.htm?id=10a7d074e56849738abdd5d6d94bcab4) | 12 December 2026 |
| <a id="a01"></a>A01 | [Lee Mac Incremental Numbering Suite v4.2](https://www.lee-mac.com/numinc.html) | 12 December 2026 |
| <a id="a02"></a>A02 | [CADprofi defining user blocks](https://cadprofi.com/online-help/en/sys_tn_pro.htm), [CADprofi network license](https://www.cadprofi.com/file_dow/pdf/network_en.pdf#page=1) | 12 December 2026 |
| <a id="a03"></a>A03 | [JTB Batch Publish](https://jtbworld.com/jtb-sheet-set-publish), [JTB product list](https://jtbworld.com/software) | 12 December 2026 |
| <a id="a04"></a>A04 | [2D Quantity Takeoff listing](https://marketplace.autodesk.com/apps/fd69728a-5471-4be4-8f5a-ce3d8d696eb7) | 12 December 2026 |
| <a id="a05"></a>A05 | [Autodesk defining standards](https://help.autodesk.com/cloudhelp/2025/ENG/AutoCAD-Core/files/GUID-288AF353-1AAF-4365-A6AC-79BB373D3151.htm), [checking violations](https://help.autodesk.com/cloudhelp/2024/ENU/AutoCAD-Core/files/GUID-F8B47FBB-1276-4D74-BA89-0440CB4E4866.htm), [Batch Standards Checker](https://help.autodesk.com/cloudhelp/2023/ENG/AutoCAD-Core/files/GUID-01286436-1B18-4E0A-8E94-B809A2418B22.htm) | 12 December 2026 |
| <a id="a06"></a>A06 | [Carlson Survey](https://www.carlson-us.com/product/carlson-survey/), [Field to Finish manual](https://update.carlsonsw.com/manuals/Carlson_2007/online/source/Survey/Survey/Field_to_Finish/Field_to_Finish.htm) | 12 December 2026 |
| <a id="a07"></a>A07 | [Autodesk proxy objects](https://help.autodesk.com/view/ACD/2026/ENU/?caas=caas%2Fdocumentation%2FCIV3D%2F2014%2FENU%2FfilesACD%2FGUID-6515268E-3D71-4CBC-8D3C-2059CFAA4E38-htm.html), [wall grips](https://help.autodesk.com/cloudhelp/2024/ENU/AutoCAD-Architecture/files/GUID-07A14579-2FB5-41E1-B646-E19EEFBB2F4D.htm) | 12 December 2026 |
| <a id="a08"></a>A08 | [Leica CloudWorx for AutoCAD](https://leica-geosystems.com/en-us/products/laser-scanners/software/leica-cloudworx/leica-cloudworx-autocad), [CloudWorx datasheet](https://leica-geosystems.com/-/media/files/leicageosystems/products/datasheets/leica_cloudworx_for_autocad_ds.ashx?la=en#page=1) | 12 December 2026 |
| <a id="a09"></a>A09 | [Autodesk nXtRender listing](https://marketplace.autodesk.com/apps/c674dc29-c56f-4a5c-92a4-24019e11322b), [Render Plus nXtRender guide](https://www.renderplus.com/manuals/Rendering%20with%20AutoCAD%20using%20nXtRender%20-%20Albert%20Hart.pdf#page=12) | 12 December 2026 |
| <a id="a10"></a>A10 | [DM Electrical help](https://www.designmaster.biz/help/electrical/), [release history](https://www.designmaster.biz/electrical/release), [schedule customization](https://www.designmaster.biz/help/electrical/knowledgebase/drafting/customizing-panel-schedules/), [object enabler downloads](https://www.designmaster.biz/support/downloads) | 12 December 2026 |
| <a id="a11"></a>A11 | [Autodesk PDF import and fidelity](https://help.autodesk.com/cloudhelp/2027/ENU/AutoCAD-LT/files/GUID-1202CC8A-364F-4E93-8E86-6F476CD83C72.htm) | 12 December 2026 |
| <a id="a12"></a>A12 | [Autodesk Raster Design vectorizing geometry](https://help.autodesk.com/cloudhelp/2026/ENU/AutoCAD-RasterDesign/files/GUID-C324644D-CB2B-4F31-8817-A3EFE8763FEC.htm), [Hexagon CADWorx product sheet](https://bynder.hexagon.com/m/5857ad705462c5c2/original/Hexagon_PPM_CADWorx_Plant_Product_Sheet_US_2018.pdf#page=1) | 12 December 2026 |
| <a id="s01"></a>S01 | [SolidCAM SOLIDWORKS integration](https://us.solidcam.com/cad-integration/solidworks/), [SolidCAM FAQ](https://help.solidcam.com/topics/support/solidcam-faqs.htm) | 12 December 2026 |
| <a id="s02"></a>S02 | [SOLIDWORKS Simulation meshing](https://help.solidworks.com/2026/English/SolidWorks/cworks/c_meshing_options.htm?id=1020b2e31467432c922680cec077446e), [buckling solver options](https://help.solidworks.com/2026/English/SolidWorks/cworks/IDC_HELP_PREBUCK_OPTIONS.htm?id=afa93867c4b34de699bf3a48f8bc5d23) | 12 December 2026 |
| <a id="s03"></a>S03 | [KeyShot Fusion integration](https://manuals.keyshot.com/plugins/Fusion.htm), [LiveLinking protocol behavior](https://manual.keyshot.com/manual/models-tab/keyshot-plugins/livelinking/), [SOLIDWORKS plugin discontinuation](https://support.keyshot.com/en/knowledge-base/keyshot-studio-solidworks-plug-in-support-discontinued) | 12 December 2026 |
| <a id="s04"></a>S04 | [SOLIDWORKS Smart Fasteners](https://help.solidworks.com/2023/english/Solidworks/sldworks/c_Smart_Fasteners_Overview.htm), [Toolbox settings](https://help.solidworks.com/2024/english/SolidWorks/toolbox/t_toolbox_configuring.htm?id=33.1.0.3) | 12 December 2026 |
| <a id="s05"></a>S05 | [DriveWorks capture, rules and generation](https://www.driveworks.co.uk/solutions/design-automation/) | 12 December 2026 |
| <a id="s06"></a>S06 | [PDM toolbar](https://help.solidworks.com/2024/English/EnterprisePDM/FileExplorer/r_EPDM_Add_in_Toolbar.htm?id=bce856c5574f4562a29085e5270a77fb), [PDM add-in options](https://help.solidworks.com/2024/english/EnterprisePDM/FileExplorer/SOLIDWORKS_Add-in_Options.htm?id=6466de5f9e114a8c955900e724cec12c), [reference dialog](https://help.solidworks.com/2026/English/EnterprisePDM/admin/IDD_PAGE_LOCK_FILES.htm) | 12 December 2026 |
| <a id="s07"></a>S07 | [Fusion nest-study creation](https://help.autodesk.com/cloudhelp/ENU/Fusion-CAM/files/NST-CREATE-STUDY.htm), [Autodesk University nesting behavior](https://static.au-uw2-prd.autodesk.com/Class_Presentation_MFG502595_MFG502595-Fusion_360_-Presentation_.pdf#page=31) | 12 December 2026 |
| <a id="s08"></a>S08 | [Sigmetrix CETOL 6σ](https://www.sigmetrix.com/software/CETOL) | 12 December 2026 |
| <a id="s09"></a>S09 | [Datakit CATIA V5 to SOLIDWORKS importer options](https://www.datakit.com/crosscad/plg/docs/CatiaV5_3dToSw/options.html) | 12 December 2026 |
| <a id="s10"></a>S10 | [FMGears catalog entry](https://marketplace.autodesk.com/apps/c82ceb2d-8595-4c74-b0a8-f2d22c83364e), [Forest Moon FMGears](https://www.forestmoon.com/software/FMGears/) | 12 December 2026 |
| <a id="s11"></a>S11 | [3D Printing Essentials Autodesk documentation](https://apps.autodesk.com/FUSION/en/Detail/HelpDoc?appId=1864820821708132049&appLang=en&os=Mac), [detailed usage](https://up1.autodesk.com/prd/2027/NETFE/E7D172E6-7B87-57CF-BDA3-21E82CE6930B/help.html) | 12 December 2026 |
| <a id="s12"></a>S12 | [SOLIDWORKS Simulation licence selection](https://help.solidworks.com/2026/english/SolidWorks/install_guide/t_select_simulation_license.htm?id=36.0.6.1.10) | 12 December 2026 |
| <a id="s13"></a>S13 | [SOLIDWORKS sheet-metal Costing templates](https://help.solidworks.com/2026/english/SolidWorks/Sldworks/c_costing_template_editor_sheet_metal.htm), [weldment evaluation](https://help.solidworks.com/2026/english/SolidWorks/sldworks/t_costing_weldment.htm?id=10.8.0), [Costing task pane](https://help.solidworks.com/2026/english/SolidWorks/sldworks/r_costing_task_pane.htm?id=10.9) | 12 December 2026 |
| <a id="t01"></a>T01 | [LightBurn True Nest](https://docs.lightburnsoftware.com/latest/Reference/Nesting/TrueNest/) | 12 December 2026 |
| <a id="t02"></a>T02 | [Boxes.py user manual](https://florianfesti.github.io/boxes/html/usermanual.html), [extension and output overview](https://boxes-audreyfeldroy.readthedocs.io/en/latest/README.html) | 12 December 2026 |
| <a id="t03"></a>T03 | [LightBurn Trace Image](https://docs.lightburnsoftware.com/latest/Reference/TraceImage/) | 12 December 2026 |
| <a id="t04"></a>T04 | [Silhouette Studio rhinestone guide](https://www.silhouette101.com/wp-content/uploads/2019/03/ebook-mastering-silhouette-studio.pdf#page=116), [maker tutorial](https://www.unoriginalmom.com/rhinestone-design-tutorial-silhouette-designer-edition/) | 12 December 2026 |
| <a id="t05"></a>T05 | [LightBurn kerf compensation](https://docs.lightburnsoftware.com/latest/Guides/Test-KerfOffset/), [Offset Shapes](https://docs.lightburnsoftware.com/latest/Reference/OffsetShapes/), [Add Tabs](https://docs.lightburnsoftware.com/latest/Reference//AddTabs/) | 12 December 2026 |
| <a id="t06"></a>T06 | [LightBurn file menu and controller-specific save choices](https://docs.lightburnsoftware.com/2.2/Reference/UI/FileMenu/), [LightBurn Preview](https://docs.lightburnsoftware.com/latest/Reference/Preview/) | 12 December 2026 |
| <a id="t07"></a>T07 | [LightBurn Devices](https://docs.lightburnsoftware.com/latest//Reference/Devices/), [Vendor Bundles](https://docs.lightburnsoftware.com/latest/Reference/Hidden/VendorBundles/), [Material Library](https://docs.lightburnsoftware.com/latest/Reference/MaterialLibrary/) | 12 December 2026 |
| <a id="t08"></a>T08 | [Cricut Print Then Cut](https://help.cricut.com/hc/en-us/articles/360009387274-How-to-Print-Then-Cut-in-Design-Space), [Cricut calibration](https://help.cricut.com/hc/en-us/articles/360009424974-Calibrating-your-machine-for-Print-Then-Cut?psafe_param=1) | 12 December 2026 |
| <a id="t09"></a>T09 | [Silhouette Connect overview and compatibility](https://silhouetteamerica.freshdesk.com/support/solutions/articles/35000206201) | 12 December 2026 |

## 10 Unverified

- No comparable sales, current active-install figures or total product ordering across the three ecosystems.
  Download listings, release evidence, partner status and community usage establish different things.
- No app or product run. App seam names, native format versions, precise editor registries, licensing tiers
  and offered binding support require app-specific qualification. Research and build-sheet verdicts do not assert
  implementation, runtime timings, exact numerical results, connector compatibility or vendor cooperation.
- Vendor storage and internals remain open for Lee Mac preferences, CADprofi catalog scale and management updates,
  JTB restart behavior and maximum sheets, Takeoff limits, Carlson instrument coverage, Architecture proxy edit
  flags by class, CloudWorx typical size and activation, nXtRender availability and hardware paths, and
  Design Master object schema and entitlement. Historical Carlson and Silhouette manuals establish described workflows.
- Solver and interchange unknowns include SolidCAM model limits, controllers and licence behavior, Simulation
  benchmarks and matrix fidelity, DriveWorks deployment licence behavior, Fusion Nest limits, CETOL algorithms
  and licensing, Datakit helper compatibility, FMGears regeneration and Toolbox catalog rules by edition.
- Fabrication unknowns include nesting algorithms and scale, the current Silhouette rhinestone edition matrix,
  Silhouette Connect transport and entitlements, Cricut proprietary registration and calibration mapping, and
  equivalence of real device output. No claim that virtual marks, previews or neutral files work on a particular cutter.
