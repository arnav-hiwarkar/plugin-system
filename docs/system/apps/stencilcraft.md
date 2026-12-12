# StencilCraft

## 1. Snapshot

This chapter describes proposed plugin support. **All current-app facts and named source seams are from study, not
verified.** The earlier snapshot is `de655a65dd660892592082ffdfcb5bb07fab2b07`. The
[study](../../redesign/apps/stencilcraft.md), [paired seam study](../../redesign/pair/adapters-geometry.md#stencilcraft--contour-and-sheet-preparation)
and [inventory](../../redesign/apps/stencilcraft.tsv) cover design, nesting and print-and-cut preparation.
Many samples are adjacent tools or native features. Their sampled workflow is narrower than the product.

| Area | From study, not verified |
|---|---|
| Crates | `crates/doc` re-exports the shared StencilCraft document, `crates/engine` handles editable designs, and `crates/layout` derives sheets and production plans. `crates/import`, `kerf`, `tiling`, `mcp` and `machine` supply related services. Desktop is under `apps/stencilcraft`. |
| Pins | craft-libs provides craft-ui, craft-behavior, craft-theme and the document model at `351401b89f3a58c33535abc50f73f15c8c8181d6`. egui 0.37.0 is `14c39fed181756be6f357c284354e0ab55b64443`. Separate pins supply docpath/PDF at `92d392cff132eaf53e13afff77f38b5c11b73aa0` and nest at `d4f749b034fcdb1db79150a5f0bb99a924f4f996`. |
| Web and commands | The study identifies no browser build or command count. `Engine::run` takes built-in document and production operations. `crates/mcp/src/lib.rs::Session::dispatch` supplies headless actions. |
| Document and undo | Stable design IDs, millimetre geometry and operation roles. The engine translates through a transient VectorCraft session, then uses native revision/history and recovers from `crates/doc/src/recovery.rs::Recovery::snapshot`. The numeric native format version and unknown-field behavior are unverified. |
| Layout and output | `layout_mats` and `nest_on_page` propose placements. `print_sheets` and `registration_marks` compose proof sheets. `build_job` yields `CutJob` with separate machine mapping. The study names PDF and PNG proof output and a CLI route. |
| Runtime | The study found no Craft package loader. Reference scripts describe external workflows. Their source files confer no permission in StencilCraft. |

Use the [adapter](../adapter.md), [kinds](../kinds.md) and [engine](../engine.md) contracts. The
[EffectCraft audit](../research/effectcraft-audit.md) argues for one typed action path and a shared gate.
Reuse engine geometry and native sheet validation, and keep the kit in charge of calls, views and jobs.

## 2. Kinds hosted and slots

All names in the seam column are from study, not verified. Grades include required domain work. See
[spine §13](../00-spine.md#13-adapter-levels).

| Kind | Slot | Built-in seam | Level | Grade and reason |
|---|---|---|---|---|
| `asset.preset` | Preparation options | `engine/src/production.rs::ProductionCommand` | L0 | M · geometric units and validation |
| `asset.palette` | Artwork roles and swatches | `doc/src/lib.rs` | L0 | M · keep color independent of operation role |
| `asset.gradient` | Print artwork fill | `layout/src/print.rs::print_sheets` | L0 | S · display and proof only |
| `asset.pattern` | Technical proof fill | `layout/src/print.rs::print_sheets` | L0 | M · forbid promotion to contour |
| `asset.template` | Reusable design sheets | `doc/src/lib.rs` | L0 | M · role and ID remap |
| `asset.theme` | Editor appearance | `apps/stencilcraft/src/main.rs::WorkspaceContent` | L0 | S · theme tokens |
| `asset.workspace` | Design and Make layout | `apps/stencilcraft/src/main.rs::WorkspaceSpecs` | L0 | M · stable panel keys |
| `asset.keymap` | Editor shortcut sets | `apps/stencilcraft/src/main.rs::handle_menu_action` | L0 | M · restricted dispatch |
| `asset.snippet` | Place editable art | `import/src/lib.rs::import_bytes` | L0 | M · unit and origin check |
| `asset.macro` | Preparation recipes | `engine/src/lib.rs::Engine::run` | L0 | M · typed steps activate at L2 |
| `asset.model` | Offline image tracing resources | `import/src/lib.rs::import_bytes` | L0 | M · input and model budgets |
| `asset.locale` | Localized plugin views | `apps/stencilcraft/src/main.rs` | L0 | S · locale |
| `vector.effect` | Contour variant preview or print appearance | `engine/src/cut_tools.rs::bridge_islands` | L1 | L · topology and role preservation |
| `vector.generator` | Generated stencil or label geometry | `engine/src/document.rs::DocumentCommand` | L1 | L · unique path provenance |
| `raster.effect` | Print proof artwork effects | `layout/src/print.rs::sheet_to_png` | L1 | L · separate from contour and marks |
| `doc.checker` | Island, role and preflight findings | `engine/src/cut_tools.rs::island_count` | L2 | M · source anchors |
| `geometry.snap` | Contour and guide editing | `apps/stencilcraft/src/main.rs::canvas_body` | L2 | M · units and transforms |
| `asset.source` | Artwork and template picker | `import/src/lib.rs::import_file` | L2 | M · scoped decode |
| `data.connector` | Picked part counts and print labels | `layout/src/mats.rs::layout_mats` | L2 | M · keyed quantities |
| `io.importer` | Place art and exchange contours | `import/src/lib.rs::{import_file,import_bytes}` | L2 | L · geometry fidelity |
| `io.exporter` | Paired artwork and contour files | `layout/src/print.rs::{sheets_to_pdf,sheet_to_png}` | L2 | L · durable paired publication |
| `io.codec` | Encode proof or neutral geometry | `layout/src/print.rs::sheets_to_pdf` | L2 | M · bounded representation |
| `io.preview` | Virtual sheet and fold proof | `apps/stencilcraft/src/print_preview.rs::print_preview_dialog` | L2 | L · consistent evaluation frame |
| `command` | Design and Make preparation menu | `apps/stencilcraft/src/main.rs::run_command_result` | L2 | L · guarded document and plan changes |
| `ui.panel` | Sheet Review and Contour | `apps/stencilcraft/src/main.rs::WorkspaceContent::body` | L2 | M · persistent slot |
| `ui.inspector` | Object roles and contour summary | `apps/stencilcraft/src/object_menu.rs::contour_panel` | L2 | M · stable subpath IDs |
| `ui.param` | Units and preparation options | `engine/src/production.rs::ProductionCommand` | L2 | M · permitted ranges |
| `ui.page` | Make and proof export sections | `apps/stencilcraft/src/print_preview.rs` | L2 | M · retain final host controls |
| `ui.status` | Preparation issues and job progress | `apps/stencilcraft/src/main.rs::run_command_result` | L2 | S · host-owned status |
| `ui.overlay` | Bounds, winding, marks and draft sheets | `apps/stencilcraft/src/main.rs::canvas_body` | L2 | L · separate target spaces |
| `tool.pointer` | Contour construction and seam picks | `apps/stencilcraft/src/main.rs::canvas_body` | L2 | L · capture and revisioned drag |
| `job` | Nest, trace and proof preparation | `layout/src/mats.rs::nest_on_page` | L2 | L · independent geometric validation |
| `hook.event` | Committed design or sheet changes | `engine/src/lib.rs::Engine::run` | L2 | M · clean ordered invalidation |
| `hook.check` | Output preflight | `layout/src/print.rs::print_sheets` | L2 | M · required native check stays in force |

L3 offers a Contour body replacement and authorized CADCraft/SolidCraft transfer of planar preparation data.
Native contours and typed placement records cover this profile. Omit `element.object`,
`element.field`, `element.widget`, `element.chart` and `ui.lane`. Use baked native geometry and a virtual
sheet. Omit `hook.timer` because preparation starts with an explicit action. Omit text checking,
completion and citation kinds (including dictionary assets). Text outline conversion stays a native input.
Omit mesh/material/brush, develop, motion, expression, table calculation, audio/note, raster generation/blend/
transition, separate color-transform, LUT and shader assets. A fold preview can draw a bounded derived display
list and print proof can use native color without a separate 3D or multilayer authoring entry.

## 3. Document API

Offer **common model** plus `vector`, `image` and scoped `page` for sheet proofs. Use typed `table` snapshots
for quantities and label records. Use **app commands** for production-role semantics, tolerated gaps and sheet
constraints. See [document API](../document-api.md). Publish design, layer, shape, path and contour refs,
with affine transforms, real unit, fill winding, lock, role, source identity, visibility and bounds. Keep
print artwork, linked contour groups, folds, stock and sheets as distinct roles. A contour handle binds
shape identity and a path fingerprint. The host resolves its actual ordinal at commit.

Typed transactions create, transform and replace editable shapes, update role and grouping, toggle valid
contour inclusion, annotate folds and add approved placements. Preserve holes and open paths. Restore
native ID mappings along with history. Keep immutable virtual layout drafts outside active documents
until reviewed. The 20 exposure priorities below are operation labels. Registry measurement and spelling remain open.

| Class | First operations |
|---|---|
| Scoped query (1–6) | 1 selection and locks, 2 compound paths, 3 artwork crop, 4 contour roles, 5 stock and margins, 6 selected sheet/part counts |
| Transaction edit (7–14) | 7 create path, 8 replace path, 9 transform shape, 10 combine paths, 11 set role, 12 include/exclude contour, 13 attach linked art/contour, 14 set proof annotation |
| Query and plan (15–18) | 15 island check, 16 preview native bridge, 17 preview nesting, 18 derive tile/paired proof proposal |
| Brokered I/O (19–20) | 19 place selected bytes, 20 export checked proof/artifact |

Enumerate current `DocumentCommand` and `ProductionCommand` variants before publication. Classify their
descriptors as Query, Edit or Job, with only Normal descriptors entering the offer. Allow only typed
operations with resolved handles. Keep the hardware dispatcher, queue, profiles and
device-specific generation closed through UI, jobs, CLI and MCP. A grant to view or edit geometry carries
no device authority.

## 4. Evaluation integration

1. Freeze document revision, selection, input role, mm transforms, tolerance and path identities. Give a
   Processor typed path segments for shape generation/effects, or bounded premultiplied linear image crops
   with profile and scale for proof-only raster effects. Keep raw contours independent of decorated artwork.
2. For tracing, a cancellable job returns vector boundaries proposed from the exact picked crop. The host checks
   extents, finite controls and segment complexity. Trace results stay in the editable design until reviewed.
   Treat bridge geometry as a document edit. Derived excluded intervals keep path provenance.
3. For nesting, run the job over immutable parts, stock, allowable rotations, quantities and exclusions.
   Return transforms plus explicit unplaced counts. Validate with broad-phase bounds then precise contour checks.
   Shared edges retain both source identities. Hole nesting and mirroring require explicit eligibility.
   A changed part, tolerance, stock or allowance invalidates the whole proposal.
4. For marks and print, derive one immutable mm sheet result before the studied `build_job`.
   The host generates marks from that result and feeds the same transforms into the digital contour projection,
   preview and printing. Plugin output remains a device-neutral preparation plan.
5. Providers consume scoped geometry, picked art bytes or keyed table records and return findings, thumbnails,
   imported shapes or output bytes. Keep unresolved geometry and role conflicts visible.
   There is no Element evaluation lane in this offer. Static proof markup and generated contours are host content.

Cache plans by geometry fingerprint, relevant transforms, roles, material constraints, plugin digest, params,
tolerance and grant scope. Cache proof tiles also by profile, scale, sheet side and mark identity. A changed
or missing dependency invalidates preview eligibility. Final output checks current identity after a warm cache hit.
See [compute](../compute.md).

| Sink | Proposed boundary and proof |
|---|---|
| Native save/recovery | Versioned placement or preparation record and native contour/print fallback. Inspect record dependencies without executing entries. |
| Design, Make and print preview | Draw the same sheet coordinates and marks · compare mirror/rotation and linked contour groups. |
| PDF and PNG | Run `sheets_to_pdf` and `sheet_to_png` on the pinned proof sheet. Compare aspect, scale, profile and mark geometry. |
| CLI print-cut and headless preparation | Return neutral geometry or checked output receipts using the same mm snapshot and scope. |
| Foreign exchange and paired export | Stage printable art and contour artifact under one sheet identity. Report unsupported geometry. Withhold paired success if either fails. |
| Host send and driver path | Preserve native approval and verification. A package's bindings publish proof and preparation only. Treat vendor transport integration as a separate host decision. |

Recount actual native and indirect sinks on a local snapshot. Keep physical calibration and device mapping in
the trusted native path. Plugins operate on virtual sheets.

## 5. UI integration

Offer a Sheet Review pane in Design and Make with toggleable print art, marks, contours and unplaced parts.
Extend native Properties with a role/selection summary. At L3 allow a user-selected Contour body with a
keyboard list and winding overlay. Preserve Profiles, Send, final print and confirmation controls in host UI.
Map screen → design mm, or screen → sheet mm → part-local mm. Include transform and revision in every
gesture target. Draw fast ghosts and hover from host cache. Close capture on stale identity, panel close or
grant loss. Test same action via mouse, keyboard and assistive UI. See [UI](../ui.md).

## 6. Persistence

Add bounded records to the shared native document payload, with stable target IDs, versioned options,
source revision/digests, opaque plugin-owned settings and a native materialized plan or geometry fallback.
Keep the accepted topology and operation-role changes in the same native history entry. Any invalidated plan
opens stale until reviewed again. Save selection, preview and active grants through their existing host scopes
or keep them ephemeral. The study does not establish preservation of arbitrary unknown fields. Version-gate
before any old writer can lose records. Check recovery and older readers independently. Copies remap owners
and strip pending tasks. Collaboration support is unverified. A receiving host receives only approved
materialization until a shared merge protocol exists. See [persistence](../persistence.md).

## 7. Required changes to the app

Sizes S <200, M <800, L <2,500 and XL ≥2,500 handwritten lines. Existing module names are from study, not verified.

### Changes to make once in craft-libs

1. **L · `format`, `document-bundle`, shared StencilCraft document.** Add opaque record preservation and
   reader gate. Prove native/recovery round trip with unknown bytes and changed fallback owners.
2. **L · `ui-canvas`, `ui-panels`, `ui-contract`, `behavior`.** Add stable views, origin and cancellable
   pointer capture. Prove one activation and Contour recovery on removal.
3. **M · `docpath`, `frame`, `atomic`.** Share typed units, crop validation and staged artifact writes.
   Prove mm/point round trip, preserved winding and cancellation of paired publication.

### Changes in this app

1. **M · `crates/plugin-adapter`, app startup, manifest.** Wire L0 and one Plugins window. Verify current
   loader census and absorb eligible preparation recipes as typed `asset.macro`. Refuse arbitrary script execution.
2. **L · `crates/engine/src/{lib,document,production}.rs`, new `preparation.rs`, MCP.**
   Stage edits on a disposable document and publish one history operation with native ID mapping.
   Test stale contour ordinal, locked layer, foreign ID, trap and an injected closed hardware action.
3. **L · `crates/doc`, shared document dependency, recovery.** Persist validated records with baked
   native fallback. Reopen after uninstall and test undo, old reader refusal and stale-plan indication.
4. **L · `crates/engine/src/cut_tools.rs`, `crates/layout/src/mats.rs`, `crates/kerf`, `crates/tiling`.**
   Add processor/trace/nest inputs and independent geometric validation. Test quantities, holes, role-aware shared
   edges and mirrored parts. Reject false coincidence and stale plans.
5. **L · `crates/layout/src/{job,print}.rs`, print preview and CLI.** Extract neutral sheets before host mapping.
   Use one mark/frame result for preview, paired export and native handoff. Test changed source and one failed write
   with zero dispatch calls.
6. **L · `apps/stencilcraft/src/{main,object_menu,print_preview}.rs`.** Add Review/Contour UI, keyboard tools,
   bounded overlay and chosen body replacement. Test same contour count with order changed, cancellation mid-drag,
   focus restore and highlight parity after mirror.
7. **M · `crates/import`, headless and output routes.** Bind picked bytes and atomic output through the kit.
   Test SVG unit calibration versus geometry, truncated artifacts, out-of-scope crop and revocation after preview.

## 8. Reference plugins

Reference workflow evidence is from study, not verified here. R is `document.read`, P is `document.propose`,
E is `document.edit`, M is `media.read` and F is `files`. Scope to selected geometry, image crop and picked
output. A dash is no compute pass. All proposed preparation paths operate offline. A named connected service
needs `network`. A native driver also needs separate host authorization and a supported device path.

| Sample | Kinds | Compute by part | Document API | Rights and offline behavior | Result |
|---|---|---|---|---|---|
| ST001 Cutting Master 5 (Graphtec) | `ui.panel`, `doc.checker` | kernel contour inspection | family vector + app | R + P | L2 · Digital outlines and weed geometry |
| ST003 FineCut/Coat9 (Mimaki) | `command`, `io.exporter`, `doc.checker` | graph native proof · kernel checks | family vector/page + app | R + P + E + F | L2 · Paired artifacts with checked marks |
| ST004 GoSign Plug-in (Summa) | `command`, `ui.overlay` | graph marks | family page + app | R + E | L2 · Roll-layout mark preview |
| ST006 Zünd Design Center | `io.preview`, `doc.checker` | kernel fold projection · graph draw | family vector + app | R + P | L2 · Derived seam proof |
| ST007 CoCut (EUROSYSTEMS) | `io.exporter` | kernel exchange encode | family vector | R + F · neutral files offline | Partial · Vendor handoff bridge absent |
| ST008 eCut (CorelDRAW) | `command`, `tool.pointer` | graph contour offset | family vector | R + E | L2 · Editable offset and role assignment |
| ST010 DeskPack PowerLayout (Esko) | `command`, `job` | kernel imposition · graph proof | family vector/page | R + E | L2 · Sheet repeats keyed to source |
| ST011 DeskPack Packaging Preflight (Esko) | `doc.checker`, `ui.overlay` | kernel rules | common + family vector | R + P | L2 · Block required geometric omissions |
| ST013 DeskPack Dynamic VDP (Esko) | `data.connector`, `command`, `job` | graph label generation | family table/page | F + R + E | L2 · Local row-to-sheet merge |
| ST014 DeskPack PowerTrapper (Esko) | `command`, `doc.checker` | kernel trapping geometry | family vector | R + P + E | L2 · Print-only overlap with role check |
| ST016 Origami (Boxshot) | `io.preview`, `doc.checker` | kernel fold · graph draw | family vector | R + P | L2 · Face and seam orientation checks |
| ST019 CADpatterns (Hot Door) | `asset.pattern` | — | family vector | none beyond install | L0 · Print-only pattern pack |
| ST021 CAD-COMPO (Baby Universe) | `io.importer`, `io.exporter` | kernel parse/encode | family vector + app | F + R + E | L2 · Report lossy exchange and units |
| ST023 InkscapeLasertcutBox | `vector.generator`, `command` | kernel tabbed faces | family vector | E | L2 · Flat proof geometry |
| ST028 VectorFirstAid (Astute Graphics) | `command`, `doc.checker` | kernel topology · graph booleans | family vector | R + P + E | L2 · Repair without removing intentional counters |
| ST029 VectorScribe (Astute Graphics) | `tool.pointer`, `geometry.snap` | kernel corner math | family vector | R + E | L2 · Local editing with preview |
| ST036 Stipplism (Astute Graphics) | `vector.generator` | kernel point placement | — | none for pure inputs | L1 · Bounded proof motif |
| ST038 Phantasm (Astute Graphics) | `raster.effect` | graph halftone | — | none for supplied pixels | L1 · Print proof separate from contour |
| ST041 AG Offset (Astute Graphics Stylism) | `vector.effect` | graph offset | family vector | none for supplied geometry | L1 · Preview parallel contour variants |
| ST044 Deepnest | `job`, `command`, `ui.overlay` | kernel search · graph validation | family vector/page + app | R + E | L2 · Verified irregular placement and shared edges |
| ST045 SVGnest | `job`, `ui.panel` | kernel search | family vector/page | F + R | L2 · Compare local placements |
| ST046 Nest&Cut (Alma) | `job`, `ui.panel` | kernel local search | family vector/page | R · network for hosted nest · local nest offline | Partial · Service-specific search |
| ST047 PrimeCenter (Caldera) | `job`, `doc.checker`, `io.exporter` | kernel verification · graph draw | family vector/page + app | R + P + F | L2 · Staged batch with contours and marks |
| ST048 Zünd PreCut Center | `data.connector`, `job`, `io.exporter` | kernel local nest | family table/vector | F + R · neutral proof offline | Partial · Vendor job container and ingest |
| ST053 CutStudio (Roland DG) | `job`, `command` | kernel trace | family vector/image | R + M + E | L2 · Approve bounded editable trace |
| ST055 CalderaRIP | `io.exporter`, `job` | graph raster/contour encode | family page/vector + app | R + F · paired neutral files offline | Partial · RIP-specific profile workflow |
| ST056 i-cut Layout (Esko) | `io.exporter`, `job` | graph paired proof | family page/vector + app | R + F | L2 · Same mark set in both outputs |
| ST058 Fiery Prep-it | `job`, `command` | kernel search · graph validation | family vector/page | R + E | L2 · Editable repeat placements |
| ST065 SigmaNEST | `job`, `data.connector`, `command` | kernel nesting | family table/vector | R + F + E | L2 · Quantities validated per picked order |
| ST070 LightBurn | `ui.panel`, `io.preview` | graph proof display | family vector/page + app | R | L2 · Digital order and role review |
| ST074 CanvasWorkspace (Brother) | `io.importer`, `io.exporter` | kernel transform/codec | family vector | R + F · neutral art offline | Partial · Target-specific handoff fidelity |
| ST087 Add Tabs (LightBurn) | `tool.pointer`, `ui.overlay`, `command` | kernel interval mapping | family vector + app | R + E | L2 · Checked interval draft |
| ST089 Trace Image (LightBurn) | `job`, `command`, `ui.overlay` | kernel trace · graph comparison | family image/vector | R + M + E | L2 · Compare picked crop and resulting path |
| ST091 Optimization Settings (LightBurn) | `io.preview`, `job` | kernel abstract order | family vector/page + app | R | L2 · Compare offline plans |
| ST095 Contour (Cricut Design Space) | `command`, `ui.inspector` | — | family vector + app | R + E | L2 · Hide a contour without losing identity |
| ST097 Print Then Cut (Cricut Design Space) | `io.preview`, `io.exporter` | graph paired proof | family vector/page + app | R + F | L2 · Virtual print-and-cut registration |
| ST098 Recipes in PrimeCenter (Caldera) | `asset.macro`, `job`, `io.exporter` | graph preparation | family vector/page + app | F + R | L2 · Reviewed repeatable recipes |

All 100 rows, grouped by first full level or by remaining gap. The ranges are inclusive.

| Result | Count | Inventory IDs (ST) |
|---|---:|---|
| L0 | 1 | 19 |
| L1 | 7 | 32 36-38 41 88 96 |
| L2 | 83 | 1-6 8 10-18 20-21 23-31 33-35 39-40 42-45 47 49-50 52-54 56-73 75-81 83-87 89-95 97-100 |
| L3 | 0 | — |
| Partial | 9 | 7 9 22 46 48 51 55 74 82 |
| Blocked | 0 | — |

Counts apply to the inventory's digital workflows. Vendor handoff, specific job containers, linked
services and unverified interchange/effect fidelity account for partial rows. For ST051 run a staged local
recipe with neutral outputs. For ST082 retain checked paths and report unsupported appearances. Direct
vendor device drivers are an additional blocked capability outside the 100 sampled rows. They require
host-owned hardware integration, device access, authorization and independent device tests. A package can
offer a neutral file and preview using `io.exporter` and `io.preview` at L2 with R + F. The user can hand off
that file under the target application's own policies.

## 9. First five proofs

1. **Offset variant, L1.** Reuse the VectorCraft geometry package if its path and tolerance contract matches.
   Compare contour and proof variants, then save native materialization and reopen without the package.
2. **Island check and repair, L2.** Prove stale contour refusal, lock checks and one undo after a reviewed repair.
3. **Irregular nest, L2.** Prove mixed quantities, holes, mirror rules, legal shared edges and explicit unplaced
   parts. Share the planar package with SolidCraft after its projection proof.
4. **Paired sheet export, L2.** Compare marks and transforms from Design, Make, PDF, PNG and CLI. Fail one
   encoder and show zero device or queue calls.
5. **Contour replacement, L3.** Restore native controls on revoke during a contour gesture. Repeat with the same
   contour count but reordered paths and verify refusal before mutation.

## 10. Risks and open questions

- **Source gaps.** Verify live count, native format/version and output routes at an authorized checkout.
- **Geometry correctness.** Test holes, overlap, open paths and winding at tolerance boundaries and mirrored orientations.
- **Nested job scale.** Measure search and independent validation time, copied path bytes and peak memory by part count.
- **Print registration.** Compare sheet coordinates, scale and mark identity across all renderers and recovery.
- **Authority.** Prove injected UI, CLI and job requests cannot progress from typed preparation into driver dispatch.
- **Opaque records.** Exercise fallback and older readers before enabling a placement-bearing save.

## Spine change requests

- Confirm `job` plus `io.exporter` can carry a typed, validated planar placement result with explicit unplaced
  quantities. A native output plan can consume it after approval. This does not require a guest driver kind.
