# StencilCraft plugin research

The first useful extension path is **selection snapshot → preparation proposal → host preview → explicit commit**. Use it for contour repair, irregular nesting and paired print proofs. Keep sending in the existing trusted host path. A guest can describe linework and relationships on a virtual sheet, and the host decides what counts as a valid plan.

## Evidence and selection

The [100-row inventory](stencilcraft.tsv) spans specialist cutting extensions, upstream vector tools, print and packaging prepress, consumer design software and industrial nesting. It contains 33 plugins, one suite, one integration, six scripts, six modules, one asset, 15 built-ins and 37 adjacent applications or tools. The 33 plugin entries are individually named products or components of third-party suites. The built-ins and adjacent entries are workflow stress cases. The source column identifies the reference behavior. The workflow, needs and access columns describe how that behavior could be represented in Craft.

Vendor pages and manuals provide the strongest evidence for the preparation features. Adobe's dated partner directory and the Inkscape wiki establish product names and documented workflows, with weaker evidence for current availability or version support. Public descriptions establish user-visible behavior only. No vendor application or install was inspected, and no vendor SDK, copyleft source, proprietary files or market-share data was used. The inventory makes no interoperability or support claims. [Graphtec cutting software](https://graphtecamerica.com/software/), [Esko DeskPack](https://www.esko.com/en/products/deskpack), [Adobe's Illustrator directory](https://helpx.adobe.com/illustrator/plug-ins.html), [Astute Graphics documentation](https://docs.astutegraphics.com/), [Inkscape extension repository](https://wiki.inkscape.org/wiki/index.php/Extension_repository).

## StencilCraft at HEAD

Read-only inspection of `../main/stencilcraft` at `de655a65dd660892592082ffdfcb5bb07fab2b07`. The crate code is ahead of several roadmap and README descriptions. Preserve the existing implementations through their normal entry points. No Craft plugin dependency or loader appeared in the scanned StencilCraft Cargo and source trees.

| Existing seam | Preserve and extend |
|---|---|
| `crates/doc/src/lib.rs` re-exports the shared document model. `Cargo.toml` pins `craft-stencilcraft-document` at `351401b89f3a58c33535abc50f73f15c8c8181d6`. `crates/doc/src/recovery.rs` owns `Recovery::snapshot`. | Keep native document format and recovery, existing operation metadata, IDs and mm conventions. Persist accepted preparation state in a versioned host-owned representation. |
| `crates/engine/src/lib.rs` has `Engine::run`, `instance_id`, `revision`, `undo` and `redo`. It translates between the StencilCraft document and a transient VectorCraft session. `crates/engine/src/document.rs` defines `DocumentCommand`. `crates/engine/src/production.rs` defines `ProductionCommand`. | Keep selection, lock checks, transformations, text, path editing, role assignment, boolean actions and history. Add a preparation command at the Engine boundary. Its two payloads carry adapter-validated edits and plans through the same mutation and status path used by Design, Make and headless preparation. Avoid exposing transient VectorCraft node IDs. |
| `crates/engine/src/cut_tools.rs` already implements `island_count` and `bridge_islands`. `Engine::run` has `ShapesNest` and `ShapesBridge`. `crates/kerf/src/lib.rs` and `crates/tiling/src/lib.rs` own existing compensation and `tile_document_with`. | Expose bounded stock helpers where useful. Distinguish designed bridge geometry from withheld intervals in a derived plan. Preserve compound contour hierarchy, open runs produced by clipping and the established order of geometry transforms. |
| `crates/layout/src/mats.rs` provides `layout_mats` and `nest_on_page`, with bounding-box and contour-aware voxel placement. `crates/layout/src/job.rs` has `build_job`, `CutOp`, `MatJob` and a `CutJob` with machine, origin and feed data. | Reuse placement, role grouping and order derivation. Extract a device-independent intermediate before profile-specific mapping. Keep the existing host API as a consumer of that intermediate. |
| `crates/layout/src/print.rs` has `print_sheets`, `registration_marks`, `sheets_to_pdf` and `sheet_to_png`. The desktop has `print_preview.rs` and `print_marks.rs`. The CLI has `print_cut_command`. | Give print and contour outputs the same immutable sheet placement and registration set. Preserve current PDF, PNG and CLI paths, and check the Design and Make previews against the same result. |
| `crates/import/src/lib.rs` has `import_file` and `import_bytes`. `crates/mcp/src/lib.rs` contains `Session::dispatch` and the existing command/export surface. | Keep the import parser and warning behavior. Use the same validated extension command path from GUI and headless preparation. Keep SVG import diagnostics visible, including unsupported content, and preserve the distinction between import warnings and refused imports. |
| `apps/stencilcraft/src/main.rs` has `StencilApp::run_command_result` and `send_tab`. `apps/stencilcraft/src/send_modes.rs` has `send_jobs`. `crates/engine/src/hardware.rs` owns `HardwareCommand` and `run`. `crates/machine/src/driver.rs` has `dry_run`. | Preserve the host's current control paths. At this HEAD, layout jobs and machine jobs are separate types. Follow both paths in tests so an accepted design proposal cannot acquire hardware authority through command forwarding or queue conversion. |

The gaps relevant to plugins are a revision-scoped document projection, a shared transaction for coupled geometry and operation edits, independently verifiable placement and registration results, and a portable preparation artifact. The project already has built-in nesting and bridge geometry. Its import rules, thin-feature topology, clip and contour behavior and registration transformation remain important compatibility inputs.

## Proposed host contract

Use a local `.craftplugin` package with a versioned interface and a manifest of entry points and capabilities. Start with Wasmtime and the same typed message boundary for a separately sandboxed native helper when an isolated native option is ready. Give both backends bounded memory, CPU/time, I/O and work queues. Disable network access and ambient filesystem access. Broker only explicitly picked regular files and host-staged export destinations. Reject special files and path substitution at the boundary. Use the shared plugin window for local installation, grant review, entry panels and diagnostics. Marketplace work is deferred.

Conceptual Rust shapes for the wire and adapter. The codec checks numeric bounds, item limits, schema and enum variants. The adapter checks references, topology, permission and revision against the live document.

```rust
struct Revision { instance: DocumentInstanceId, edit: u64 }
struct Scope { revision: Revision, capability: PreparationGrantId }
struct SelectionView { scope: Scope, shapes: Vec<ShapeView>, spaces: Vec<FrameView> }
struct ShapeView {
    id: ShapeId,
    parent: Option<ShapeId>,
    local_to_document: AffineMm,
    contours: Vec<ContourView>,
    role: DesignRole,
    operation: Option<OperationId>,
    visible: bool,
    locked: bool,
}
enum DesignRole { Decoration, PrintArt, Boundary, ScoreLine, Guide }
enum ProposalBody { Design(EditPatch), Preparation(PlanDraft), Review(Vec<Finding>) }
struct Proposal {
    base: Scope,
    request: RequestId,
    basis: InputDigest,
    body: ProposalBody,
}
enum PrepareCommand { ApplyDesign(ValidatedEdit), AcceptPlan(ValidatedPlan) }
struct PlanDraft { sheets: Vec<SheetDraft>, unplaced: Vec<UnplacedPart> }
struct SheetDraft {
    id: SheetId,
    frame: SheetFrameMm,
    placements: Vec<Placement>,
    print: Vec<PrintItemRef>,
    registration: Vec<RegistrationMark>,
    contours: Vec<PlannedContour>,
    precedence: Vec<Precedes>,
}
struct PlannedContour {
    source: SourceContourRef,
    role: DesignRole,
    geometry: PathMm,
    exclusions: Vec<ContourInterval>,
}
enum Rejection {
    BadInput, Stale, Locked, ScopeDenied, InvalidTopology, InvalidPlacement,
    InvalidRegistration, UnsupportedRole, BudgetExceeded, Cancelled,
}
```

- **Projection and mutation.** Invoke with a capability-scoped selection, page context or expressly granted document view, and page only the required fields and geometry. A `SourceContourRef` binds a shape and contour to its captured geometry digest. Treat logical draft IDs as guest-local references and allocate committed IDs in the host. Expose typed edit operations for paths, transforms, group membership, visibility-independent semantic labels and approved operation references. Check the live grant, each target and exact allowed action at apply time. Construct validated payloads only inside the host adapter and recheck revision before the engine commits. Expose preparation commands through an explicit allowlist in the adapter and validate command parameters against the grant. Keep hardware commands outside every guest registry, including dry-run hardware commands, status queries and enumeration. Guest dry-run means a pure virtual layout.
- **Plans and validation.** Put the generic validation envelope in the kit and the topology, role and placement semantics in StencilCraft's adapter and layout crates. Use finite mm coordinates in explicit frames and a documented flattening tolerance. Validate locked or hidden input semantics, closed versus open contours, fill rules and winding, holes, duplicate output edges, exclusion intervals, bounds, rotation/mirror constraints, keep-outs, clearance, sheet and instance identity, and cycle-free precedence. Keep outside pieces and ambiguous contours as findings tied to source IDs. Validate before and after clipping or offset wherever those operations can split, reverse or erase contours. Material and media constraints in this contract are geometric. Device profiles, endpoints, operational settings, dispatch state and machine instruction encoding belong to the trusted host. Guest export can publish only allowlisted preparation formats. Host parsers revalidate imported preparation artifacts, and the queue never consumes a guest file or request as a dispatch instruction.
- **Design and Make UI.** Use the shared declarative controls and translated Accessible UI semantics. Design shows before/after geometry and indexed findings. Make shows draft sheet selection, print art, marks, transformed contours, unplaced pieces and abstract order as independently toggled layers. Dispatch receives only a separately authorized, currently valid host-owned result after the host's own review. Opening a plugin panel or approving a geometry patch carries no dispatch authority. Route preview and apply through native app commands and expose equivalent preparation results through the headless surface under its own root grants.
- **Threads and events.** The document owner thread captures an immutable bounded snapshot and grant, then enqueues a cancellable task. A worker computes proposals or diagnostics and emits bounded progress keyed by request ID. Never call guest code in the UI paint loop or while holding document, history or UI locks. Coalesce drag events and passive invalidations. Emit host-ordered `SelectionChanged`, `DocumentCommitted`, `PreviewInvalidated` and `DocumentClosed` after state transitions. Observers produce findings only. On completion, compare instance, edit revision, request generation and input/options digest. Cancel or drop obsolete results even if the guest finishes successfully. Cache against scope + normalized inputs + options + plugin digest + contract version. Validate results again at apply.
- **Persistence and undo.** Accepted design changes enter the same Engine history entry as corresponding roles and metadata. Failed and empty changes add no entry. Keep preview state, current grants and running tasks out of the document. Persist versioned plugin-owned settings only in a namespaced, size-limited record and accepted geometry or plan as host-readable data with provenance and source digests. Reopen baked results with the plugin missing or disabled. Keep unreadable settings opaque, mark derived results stale after input changes and preserve unknown records on save. Undo and redo restore geometry and associated roles together, and their revision changes invalidate live proposals. Durable export uses picked output handles, manifest hashes and staging with a single atomic publication boundary for multi-file output. A failed serializer or cancelled task leaves no accepted partial output.
- **Failure and throughput.** Report typed refusals or per-item batch results. Meter guest fuel, memory and elapsed deadline separately from host CPU spent checking geometry or raster data. Bound geometry complexity, subdivision, image dimensions, nesting search and expanded instance count. Chunk large input by stable IDs and use host-side broad-phase bounds plus exact validation for final placements. Do not resume an old render or accept a candidate after timeout once its request is closed. Record sanitized plugin version, timing and diagnostic code. Preserve live document, undo and last complete artifact across guest traps or helper exit.

## Evidence-to-interface map

| Surface | Families and sample IDs | Shared kit and StencilCraft responsibility |
|---|---|---|
| Geometry edits and gestures | vector, action, tool, raster, ST008, ST023–043, ST053, ST068–069, ST084, ST087–090, ST092–096, ST100 | Kit supplies scoped queries, input lifecycle, preview and commit. Adapter maps mm paths, snapping, affine transforms, roles, and raster views to engine types. |
| Print, marks and interchange | vector, panel, codec, data, automation, ST001–005, ST007–014, ST021–022, ST047–050, ST054–056, ST062, ST072–078, ST083, ST097–098 | Kit supplies field-scoped broker, UI and output transactions. Adapter resolves role-bearing imports, transforms, print art and matching contour output. |
| Nesting and sequence | vector, data, automation, ST030, ST042, ST044–048, ST051–052, ST057–058, ST060, ST063–067, ST070–071, ST079–081, ST086, ST091, ST099 | Kit supplies worker budgets and proposal lifecycle. Adapter reuses layout transforms and validates sheet constraints and abstract order. |
| Proof, diagnostics and annotation | observer, scene, data, tool, ST006, ST011–013, ST015–020, ST059, ST061, ST082, ST085 | Kit supplies findings/events, preview surfaces and schema-defined controls. Adapter resolves anchors, print identity, fold relationships and non-output annotations. |

Several rows exercise more than one surface. The primary family in the TSV is the dominant requirement for that workflow. Text outline conversion is available as an input or helper across vector and proof cases. Timeline, audio, brush and graph editing do not require an independent StencilCraft entry point for this inventory.

## Traces and proof cases

1. **Deepnest irregular placement and common edges, ST044.** Take a selected snapshot with compound shapes and different allowed rotations. Compute a budgeted proposal of transforms and mark candidate shared edges by both source identities. The host checks holes and clearances, distinguishes overlapping material from legal coincidence, then exposes one canonical plan edge with two provenance references when roles and transform constraints agree. Do that in a derived draft. Leave the source design editable. Use an L-shaped part, a part inside a hole and a mirrored piece. Reject a false shared edge from near-coincidence, a role mismatch and a result computed before an undo. Run the same proposal through fresh and cached validation and compare the accepted placements. [Deepnest behavior](https://deepnest.io/), [SVGnest behavior](https://svgnest.com/).
2. **FineCut/Coat9 and PrimeCenter paired artwork, ST003, ST047, ST098.** Capture selected artwork and local preparation settings. A recipe requests preflight, derived contours and local annotation data. Host computes an immutable printable frame with reserved mark space, then applies a single sheet transform to art, contour and marks. Both output renderers use the same sheet identity and recorded transform. A digital proof can show mark clearance and missing contours without claiming registration on a device. Compare mirrored and rotated copies using original generated test art. Reject mismatched marks, art crossing keep-outs, partial batch encoding and changed source content before apply. Keep per-file reasons attached to the batch run. [FineCut/Coat9 product page](https://mimaki.com/product/software/cutting/fine-cut9-ai/top.html), [PrimeCenter recipe help](https://helpdesk.caldera.com/hc/en-us/articles/5687489502609-Recipes-in-PrimeCenter), [Esko paired output guide](https://docs.esko.com/docs/en-us/icutlayout/18/userguide/en-us/common/icl/topic/to_export_production_files.html).
3. **VectorFirstAid repair before nesting, ST028.** Give a plugin selected contours and the app's tolerance in mm. Preview a patch with duplicate segments and near-open paths identified by stable references. Show the change to contour nesting and roles before accepting a replacement. Prove nested counters survive when intended, already-normalized paths produce no history entry, and lock or operation changes after preview cause refusal. Save, reopen with the plugin absent, and verify source relationships and accepted geometry. [Astute Graphics documentation](https://docs.astutegraphics.com/).
4. **Zünd Design Center and Origami fold proof, ST006 and ST016.** Build a derived face mesh from an explicitly selected edge-and-crease graph. Map artwork into the face frame and show a seam mismatch as a finding with a direct path reference. A disconnected face, inconsistent orientation or non-manifold adjacency invalidates the preview with a finding. Any design edit uses the same controlled patch and undo path as ordinary vector editing. [Zünd software overview](https://www.zund.com/en/software), [Adobe partner directory](https://helpx.adobe.com/illustrator/plug-ins.html).
5. **Creative extension using the same primitives.** Generate a stencil alphabet proof with test lettering, island diagnostics, proposed design bridges, a virtual sheet arrangement, and a printable caption layer. A second local plugin can annotate alternate layouts from the accepted geometry snapshot. Validate that the caption layer remains print-only, bridge edits undo as one transaction, and an unresolved island remains visible as a diagnostic after save and reopen. Compare host-native and proposal-driven previews using the same synthetic inputs and tolerance.

## Implementation sequence and acceptance

1. Introduce the preparation grant, snapshot and proposal contract with one local Wasmtime reference action. Install through the shared window, run it on a scoped design in the app and from headless preparation, and compare outcomes. Exercise revoked scope, stale revision, foreign IDs, locked targets, NaN, oversized geometry, guest trap and rollback. Tests should prove the hardware command enum is unrepresentable on the wire and cannot be reached via UI forwarding, file broker, or headless plugin invocation.
2. Add alternate nesting drafts over the current layout preparation seam. Property-test bounds, collision, ID conservation, repeatability for equal input, explicit unplaced parts, rotation restrictions, and preservation of holes and cut-versus-print roles. Benchmark representative medium and large synthetic sheets against the built-in preparation path and measure worker time, validation time and peak memory. Verify preview cancellation under edit churn and cancellation without partial output.
3. Publish a paired local proof through the same artifact path from GUI and CLI. Assert shared frames and artifact hashes using generated designs, then fail one write and verify the previously accepted publication stays intact. Run all dispatch-boundary proofs against a fake host transport and count calls before host action. Prove device authority stays host-only through permission changes and reopen. Reuse the conformance suite for the native helper once equivalent isolation and resource limits are established.

These are research proposals and acceptance cases. The study verified repository symbols and public evidence for the references. Runtime integration, packaging, app behavior and compatibility remain to be proved.
