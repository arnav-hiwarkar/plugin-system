# StencilCraft

**Revision 2 · 12 December 2026.**
Applies [D21, D56–D69, D74–D81, D94–D95 and D99–D105](../decisions.md).

## 1. Snapshot

This is a design only. No local checkout is present. The app facts and module names come from studies.
The earlier snapshot is `de655a65dd660892592082ffdfcb5bb07fab2b07`. The
[study](../../redesign/apps/stencilcraft.md),
[paired seam study](../../redesign/pair/adapters-geometry.md#stencilcraft--contour-and-sheet-preparation)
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

The tables define the desktop offer in `offers/stencilcraft.desktop.json`. The CLI uses the desktop adapter
and the same permission checks. Headless calls need recorded answers. Only listed kinds and extensions bind.
There is no web offer in this plan.
The core refuses network, local-service and device brokers. The Plugins window verifies `.craftlicence`
offline at L0. Running entries read `cx.entitlement()`. No document can activate an entry.
The [kind contracts](../kinds.md) apply at the levels below. The module names come from the studies in §1.
Work grades describe the size of the native changes, from local (S) to several subsystems (XL).

| Kind | Slot | Built-in seam | Level | Grade and reason |
|---|---|---|---|---|
| `asset.preset@1.0` | Preparation options | `engine/src/production.rs::ProductionCommand` | L0 | M · geometric units and validation |
| `asset.palette@1.0` | Artwork roles and swatches | `doc/src/lib.rs` | L0 | M · keep color independent of operation role |
| `asset.gradient@1.0` | Print artwork fill | `layout/src/print.rs::print_sheets` | L0 | S · display and proof only |
| `asset.pattern@1.0` | Technical proof fill | `layout/src/print.rs::print_sheets` | L0 | M · forbid promotion to contour |
| `asset.template@1.0` | Reusable design sheets | `doc/src/lib.rs` | L0 | M · role and ID remap |
| `asset.theme@1.0` | Editor appearance | `apps/stencilcraft/src/main.rs::WorkspaceContent` | L0 | S · theme tokens |
| `asset.workspace@1.0` | Design and Make layout | `apps/stencilcraft/src/main.rs::WorkspaceSpecs` | L0 | M · stable panel keys |
| `asset.keymap@1.0` | Editor shortcut sets | `apps/stencilcraft/src/main.rs::handle_menu_action` | L0 | M · restricted dispatch |
| `asset.snippet@1.0` | Place editable art | `import/src/lib.rs::import_bytes` | L0 | M · unit and origin check |
| `asset.macro@1.0` | Preparation recipes | `engine/src/lib.rs::Engine::run` | L0 | M · typed steps activate at L2 |
| `asset.model@1.0` | Offline image tracing resources | `import/src/lib.rs::import_bytes` | L0 | M · input and model budgets |
| `asset.locale@1.0` | Localized plugin views | `apps/stencilcraft/src/main.rs` | L0 | S · locale |
| `vector.effect@1.0` | Contour variant preview or print appearance | `engine/src/cut_tools.rs::bridge_islands` | L1 | L · topology and role preservation |
| `vector.generator@1.0` | Generated stencil or label geometry | `engine/src/document.rs::DocumentCommand` | L1 | L · unique path provenance |
| `raster.effect@1.0` | Print proof artwork effects | `layout/src/print.rs::sheet_to_png` | L1 | L · separate from contour and marks |
| `doc.checker@1.0` | Island, role and preflight findings | `engine/src/cut_tools.rs::island_count` | L2 | M · source anchors |
| `geometry.snap@1.0` | Contour and guide editing | `apps/stencilcraft/src/main.rs::canvas_body` | L2 | M · units and transforms |
| `asset.source@1.0` | Artwork and template picker | `import/src/lib.rs::import_file` | L2 | M · scoped decode |
| `data.connector@1.0` | Picked part counts and print labels | `layout/src/mats.rs::layout_mats` | L2 | M · keyed quantities |
| `io.importer@1.0` | Place art and exchange contours | `import/src/lib.rs::{import_file,import_bytes}` | L2 | L · geometry fidelity |
| `io.exporter@1.0` | Placement plans, paired proofs and file posts | `layout/src/print.rs::{sheets_to_pdf,sheet_to_png}` | L2 | L · durable paired publication |
| `io.codec@1.0` | Proof image streams | `layout/src/print.rs::sheets_to_pdf` | L2 | M · bounded representation |
| `io.preview@1.0` | Artwork file thumbnail | `import/src/lib.rs::import_bytes` | L2 | M · bounded decoding |
| `command@1.0` | Design and Make preparation menu | `apps/stencilcraft/src/main.rs::run_command_result` | L2 | L · guarded document and plan changes |
| `ui.panel@1.0` | Sheet Review and Contour | `apps/stencilcraft/src/main.rs::WorkspaceContent::body` | L2 | M · persistent slot |
| `ui.inspector@1.0` | Object roles and contour summary | `apps/stencilcraft/src/object_menu.rs::contour_panel` | L2 | M · stable subpath IDs |
| `ui.param@1.0` | Units and preparation options | `engine/src/production.rs::ProductionCommand` | L2 | M · permitted ranges |
| `ui.page@1.0` | `dialog`, `workspace`, import, export, preferences and welcome | `apps/stencilcraft/src/print_preview.rs` | L2 | M · retain final host controls |
| `ui.status@1.0` | Preparation issues and job progress | `apps/stencilcraft/src/main.rs::run_command_result` | L2 | S · host-owned status |
| `ui.overlay@1.0` | Bounds, winding, marks and draft sheets | `apps/stencilcraft/src/main.rs::canvas_body` | L2 | L · separate target spaces |
| `tool.pointer@1.0` | Contour construction and seam picks | `apps/stencilcraft/src/main.rs::canvas_body` | L2 | L · capture and revisioned drag |
| `job@1.0` | Nest, trace and proof preparation | `layout/src/mats.rs::nest_on_page` | L2 | L · independent geometric validation |
| `hook.event@1.0` | Committed design or sheet changes | `engine/src/lib.rs::Engine::run` | L2 | M · clean ordered invalidation |
| `hook.check@1.0` | Output preflight | `layout/src/print.rs::print_sheets` | L2 | M · required native check stays in force |

### Extension offers

| Extension | Kind | Level | Scope |
|---|---|---|---|
| `preview@1.0` | `command@1.0` | L2 | Pending questions and bound pages |
| `prompts@1.0` | `command@1.0` | L2 | Point, distance and angle with keywords and recorded snap references |
| `batch@1.0` | `command@1.0`, `job@1.0`, `io.importer@1.0`, `io.exporter@1.0` | L2 | Reviewed item list, recorded answers and per-item receipts |
| `inference@1.0` | `job@1.0` | L2 | Local `craft-nn-1` trace segmentation |

L3 adds a user-selected Contour body and a Vector transfer endpoint, with no Element kinds or `entity@1`.
Editable paths, roles and placements belong to the native document. It needs no guest object to regenerate
them. `io.preview` uses `FilePreview` for thumbnails only. Live sheet review belongs to a bound page (§5).
L0 accepts typed macros. Playback requires the grants and level of each step. Scripts stay unavailable.

## 3. Document API

At L2 use the common model, `vector`, `image`, planar `cad` and scoped `page` for sheet proofs. Use typed
`table` snapshots
for quantities and label records. Use **app commands** for production-role semantics, tolerated gaps and sheet
constraints. See [document API](../document-api.md). Publish design, layer, shape, path and contour refs,
with affine transforms, real unit, fill winding, lock, role, source identity, visibility and bounds. Keep
print artwork, linked contour groups, folds, stock and sheets as distinct roles. A contour handle binds
shape identity, generation and a path fingerprint. The host resolves its actual ordinal at commit.
Use [CAD §7.11](../document-api.md#711-cad) for planar `entities`, `geometry`, `resolve`, `intersections`,
`closest`, `offset`, `project` and `measure`. Preserve f64 lines, signed arcs, conics and rational splines in
`curves64`, with source intervals, frame, orientation, physical units and tolerance. Keep exact paths until
explicit conversion. A preview polygon cannot replace a measured boundary. Omit face, solid, setup and
assembly reads, manufacturing records and solid import. Use the vector family and native preparation
commands for edits. An editable circle uses `tx.vector()?.path(parent, init)?` with native arc segments.
Refuse exact output when the host can preserve only cubic approximations.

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
operations with resolved handles. A reviewed file post consumes a pinned profile description. Keep active
device profiles, discovery, calibration, dispatch and queue control closed through UI, Jobs, CLI and MCP.
The proposed file slot has no route to `HardwareCommand`, `send_jobs` or a dry run.

## 4. Evaluation integration

1. Freeze source revision, selection, contour roles, millimetre transforms, tolerance and path identities.
   A `vector.generator` starts empty, as for box panels. For rhinestones on an existing outline use
   `vector.effect` or a command. Both vector slots use cubic `Paths`. Bound conversion error and retain
   the original contour. Apply `raster.effect` only to print art, before registration marks.
2. Trace a picked crop in a Job. Bind `cx.pixels` under `media.read` to its isolated footprint.
   Confine filter support to the crop before resampling. Mutating exterior pixels must leave the result
   unchanged. ST100 ends with a comparison overlay. Editable insertion for ST089 or T03 requires
   a separately authorized draft. Show a reduced preview and recheck the full input stamp, transform, winding,
   extent and finite controls before inserting editable paths. Reject a moved source or a lost hole.
   A compensation setting derives a new path from a closed contour. Resolve inner and outer winding, report
   collapsed slots, then map tabs onto the derived intervals. Leave the original design geometry intact.
3. Nest immutable parts and stock in a separate Job instance. Save the best feasible candidate in the
   project index. Commit the version reference and unit together with `cx.checkpoint(&cursor)` within
   `job.cursor` (1 MiB). Retain the previous candidate on failure. Recheck the source stamp before reuse.
   Keep one undo group per run. Show progress and allow pause or cancel. Resume only by user action,
   with fresh authority, handles and `cx.cursor::<T>()`. A checkpointing run has no cumulative time or call cap.
   On cancel discard the open unit. `JobEnd::Partial(result)` offers the last checkpoint for review or
   discard. Keeping it never publishes a file or silently changes the sheet. Display only validated,
   checkpointed layouts. Stop pins the displayed candidate for review, even if a later checkpoint
   arrives before the worker retires. Hold its immutable lease until review ends. A missing or stale
   lease requires a new preview. Cancel without a checkpoint leaves no candidate.
4. The nesting exporter returns [`FamilyPlan::Placement`](../document-api.md#74-vector) from the selected
   candidate. Pin stock and part revisions, sheet units, tolerance, ordered copies, sheet ids and transforms.
   Include explicit unplaced quantities. Validate quantities, grain, edge margins, rotations, mirroring,
   hole eligibility and exact clearance. Retain both owners of every shared edge. A changed allowance,
   part or sheet invalidates the proposal. Commit the previewed transforms only after review.
5. Derive one immutable sheet in millimetres before `build_job`. The host computes registration marks once.
   Feed the same mark identities, scale, mirror, placement and clipping to the page list and contour projection.
   A paired exporter streams both files under one sheet digest. Reject a changed scale or mismatched marks.
6. For file-only machine text the host maps the reviewed derived contours and order to a
   [`cad::Toolpath`](../document-api.md#711-cad). Pin setup, stock, fixtures, source revisions, units, frame,
   tolerance and target profile. Validate ordered operations, tool references, exact segments, rates and
   diagnostics. Show the plan before approval. A post `io.exporter` takes the approved toolpath and streams
   the selected dialect to a staged file. Refuse unknown operations, stale input or a changed profile.
   Re-read the post's own staged output by range for checks. No device session starts.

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
| File post | Reparse the file against the reviewed profile, units and path order. Reject a mismatch before publication. |
| Host send and driver path | Refuse guest device requests before enumeration. Expect zero driver, queue and dry-run calls. |

Each export is one `Publication`. Stage on the destination volume. Commit any separate design edit first.
Keep paired files under `Publish::AllOrNone`. A single file or new folder lands atomically. In an existing
folder a failed move removes the new members and restores reviewed overwrites. Only independent batches may
declare `Publish::PerItem`. Keep a `Receipt` per file. Publication failure leaves the design edit in history.

## 5. UI integration

For live proof the command ends by calling `cx.open_page(page, Bind::Draft(draft.id()))` and returns.
The host keeps the page and canvas on one pending draft. A placement editor uses `Bind::Placement(id)`.
Show `ui.preview(&Preview { source, overrides, region, scale })` with `PreviewSource::Plan` for placement
or toolpath review. The host draws the plan and reports unplaced parts. A fold diagram can draw derived
seam intervals beside it. There is no folded-face simulation. Display pixels never enter the plugin.
OK commits once. Cancel, closure, revocation or a changed base discards pending work. A panel preview
lasts until commit, cancel or document change.

Use core choice, node, text and number questions before editing. Point, distance and angle questions
under `prompts@1` may carry keywords. Record frame, shape, path generation and snap references.
Fail stale replay with `StaleAnswer`. Cache `geometry.snap` by region and revision. Rank locally on motion.
`tool.pointer` owns editable handles. `ui.overlay` supplies passive marks and tooltips.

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
opens stale until reviewed again. Opening runs nothing. Discard pending previews on recovery.
Never store authority in the design. The study does not establish preservation of arbitrary unknown fields. Version-gate
before any old writer can lose records. Check recovery and older readers independently. Copies remap owners
and strip pending tasks. Collaboration support is unverified. A receiving host receives only approved
materialization. The L3 Vector transfer is approved at both ends and consumed once. Send units, paths,
winding, transforms, tolerance and a loss report. Use host file handoff for larger payloads. See
[persistence](../persistence.md).

## 7. Required changes to the app

Apply [the adapter budget](../limits.md) `adapter.lines` (2,500 handwritten non-test lines) to `crates/plugin-adapter`.

### Adapter responsibilities by level

Map [the shared ports](../adapter.md#31-helpers) in `crates/plugin-adapter`. Keep domain work in StencilCraft.

| Level | App module or type | Work behind the port |
|---|---|---|
| L0 | `WorkspaceContent`, `WorkspaceSpecs` and startup | Mount Plugins, offline licence and model pack import. Bind inert assets and typed recipes. |
| L1 | `DocumentCommand`, `cut_tools.rs`, `layout/src/print.rs`, CLI | Supply the headless runner. Use the same drivers for Design, Make, thumbnails, proof, print and export. Guard each sink. Supply path data and print artwork pixels before marks. |
| L1 | `crates/doc`, `Recovery::snapshot` | Attach placement records, stamps and blob references to stable shape owners. Include path fingerprint, role, crop and calibration in the input identity. |
| L2 | Proposed `engine/src/preparation.rs`, `Engine::run`, `HistoryEntry` | Page parts by shape and path. Map §3 exact reads and list edits. Join accepted Job units under one run key with the native vector mappings. |
| L2 | `import_file`, `WorkspaceContent`, `StencilApp::run_command_result` | Mount location controls, artwork browser, project store usage and Clear. Route progress and invalidate derived sheets on edit. |
| L2 | `import_bytes`, `sheet_to_png`, app startup | Serve `cx.pixels` and `cx.stats` for scoped crops as tiled `RasterSource` inputs and statistics. Lend the compute context for Job inference with CPU fallback. |
| L2 | `canvas_body`, `print_preview_dialog`, `object_menu.rs` | Supply hover, hit parts, host questions, bound review pages and shared sheet previews. |
| L2 | `layout/src/{mats,job,print}.rs` | Map `FamilyWriter<vector::Placement>`, approved post input and brokered publication. Keep `registration_marks` tied to the same sheet as the contour writer. |
| L3 | `object_menu.rs::contour_panel`, `preparation.rs` | Restore the native body and remap transferred paths before insertion. |

For quantities and stock use `query.project::<T>()` in stable sheet and part order at a pinned revision.
Use `query.page()` for the handles of editable paths. Advancing releases unpinned handles. Validate every
role in `tx.set_many` before staging the list as one step. A stale page requires a fresh read.

Before L0 the native reader and writer must preserve unknown frames. For formats without a lossless
carrier, use the [portable bundle](../persistence.md) with a sidecar bound to source digest and owners.
At L1 `PlacementHost` maps saved inputs. At L2 use `tx.set_placement_data` for typed values and
`tx.placement_blob(placement, name)` with `write_page` and `finish` for larger results. Restrict
`common::OwnData` to this package and installation. Editing other content needs `document.edit`.
Preserve trace input digests and blob references through save, undo and recovery. Recheck source stamps
at commit. Consult `cx.data_state()` before reuse. A missing crop cannot certify a registration proof.

The artwork browser uses `FolderRef::list(page)` on a picked root. A recipe may store a `Location` name.
Resolve it with `cx.location(name)` after explicit start. Read additional art under `files` with
`FileRef::read(range)`. Stop on `FileError::Changed`. Use `cx.store(Scope::Project)` with `.index()` for
nest checkpoints and `.cache()` for disposable proof tiles. Keep user-started imports and exports in the
Job lane and file thumbnails in the Provider lane. Review count and estimated bytes, check available
space and recheck permission before moving the pair.

Checkers use `document.read` for scoped roles and paths and `document.propose` to stage a repair.
The host rechecks each affected path before committing the reviewed union in one edit.
Use `inference@1` only for local segmentation from validated `craft-nn-1` weights. The Job needs
`media.read` for the source crop. The insertion command needs `document.edit` for paths. Segmentation conveys no role or
output approval.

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
7. **M · `crates/import`, headless and output routes.** Bind picked files and paired publication through the kit.
   Test SVG unit calibration versus geometry, truncated artifacts, out-of-scope crop and revocation after preview.

## 8. Reference plugins

Count the [study](../needs/cad-fab.md#3-teardowns) rows after the
[independent check](../needs/checks/cad-fab.md#4-verdicts-retested).
The [shared decisions](../decisions.md) and the offer in §2 determine these design ratings. The older
inventory samples cover narrower tasks and do not contribute to the totals.

**9 checked rows · 6 buildable, 0 buildable with a stated loss, 3 blocked.** The check started at 3, 2 and 4.
D58 and D75 move T01 to buildable. D74 and D75 move T05 to buildable. D75 moves T06 to buildable for
a reviewed file in a supported dialect. The device workflows stay blocked.

| Row | Revision 2 | Contract or remaining loss |
|---|---|---|
| T01 True Nest | Buildable | D58 and D75 allow review of the displayed checkpoint with explicit leftovers. Stop on A as B completes and accept only A. |
| T02 Boxes.py | Buildable | A Rust generator makes the dimensioned straight-sided joint pattern. Preserve any required arcs through a separate native path edit. Running a foreign script stays excluded (D94). |
| T03 Trace Image | Buildable | D77–D79 support a pinned full crop, preview overlay and editable path insertion after review. |
| T04 Rhinestone | Buildable | A command inserts native circles along a selected outline. A cubic effect supplies a preview only when exact circles are required. Current edition availability is unverified. |
| T05 Kerf Offset | Buildable | D74–D75 keep the original contour and bind compensation, tab intervals, preview and ordered file output to the same derived path. |
| T06 Save GCode | Buildable | D75 admits a file post on a reviewed toolpath. D103 allows a staged range check. No connection or dispatch is part of this row. |
| T07 Devices and Vendor Bundles | Blocked | D69 excludes pairing, status and send. A picked bundle permits inspection and inert material presets only. |
| T08 Print Then Cut | Blocked | D76 covers paired digital proofs. Calibration, mark sensing and a registered cut require the deferred device broker (D69). |
| T09 Silhouette Connect | Blocked | D67 and D69 refuse companion control and direct send. A neutral file leaves manual import to the user. |

The [100 sheet checks](../needs/checks/fabrication-workflows.md#stencilcraft) separate preview,
editable placement, ordered file delivery and the withheld device routes. For T05 compensate a hole
and an exterior with opposite winding. Refuse any collapsed contour before T06 can stage a file.

### Recommended inventory additions

| Add or correct | Scope |
|---|---|
| Boxes.py | Material dimensions, asymmetric joints and fit correction |
| Silhouette Studio Rhinestone | Edge and fill spacing on outlined text |
| LightBurn Kerf Offset | Separate compensation at output from editable offsets |
| LightBurn Save GCode | File-only post, review and reparse |
| LightBurn Vendor Bundles | Profile inspection and material library import apart from commissioning |
| ST086 and ST089 | Update sources to the [nesting and tracing manuals](../needs/checks/cad-fab.md#7-sources) W23 and W25 |
| ST009 | Four-point marks on Cameo 5α and Cameo Pro MK-II require a separate Studio handoff |

In the [inventory](../../redesign/apps/stencilcraft.tsv), ST006 and ST016 use derived seam diagrams.
ST070, ST091 and ST097 use the bound plan page. ST046 loses its hosted search. Digital proofs confer
no device authority. The physical routes in ST001–005, ST007, ST022, ST048–052, ST054–055, ST060–062
and ST070–081 also wait under D69 wherever those products provide a direct hardware path.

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
- **Geometry correctness.** Test holes, overlap, open paths and winding at tolerance boundaries and
  mirrored orientations.
- **Nested job scale.** Measure search and independent validation time, copied path bytes and peak memory by part count.
- **Print registration.** Compare sheet coordinates, scale and mark identity across all renderers and recovery.
- **Authority.** Prove injected UI, CLI and job requests cannot progress from typed preparation into driver dispatch.
- **Opaque records.** Exercise fallback and older readers before enabling a placement-bearing save.

## 11. First adapter work packages

EffectCraft goes first in the suite. Reuse its kit registration, permission gate, headless runner,
guarded output checks, placement recovery fixtures and host UI binding tests.
Prove physical units and the hardware boundary here.

1. **Format and L0.** Inventory native and recovery writers. Preserve unknown bytes and verify old-reader
   refusal before writing placements. Install ST019 and verify its fill cannot become a contour.
2. **Driver and L1.** Reuse the VectorCraft offset fixture. Compare winding and units through Design,
   Make, PDF, PNG and the headless runner. Reopen the baked result without the package.
3. **Edits and L2.** Trace a moved crop and reject stale output. Reorder two holes without changing their
   count and reject the old ST095 target. Apply a reviewed island repair in one undo step.
4. **Nesting and publication at L2.** Share a millimetre placement fixture with SolidCraft. Stop ST086,
   review a legal hole nest and an oversized leftover, then change grain and reject acceptance. Compare
   mirrored ST097 marks across outputs. Fail the second move and restore the prior pair. Reparse a file
   post and assert zero driver and queue calls through UI, CLI, MCP, Job, importer and exporter routes.
5. **Contour body and transfer at L3.** Revoke mid-drag. Restore native focus and discard late input.
   Accept one Vector transfer with remapped owners. Refuse a repeated transfer and a mismatched sheet.
