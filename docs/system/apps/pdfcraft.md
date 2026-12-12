# PdfCraft

Revision 2 · 12 December 2026 · Applies D30, D57–D65, D67–D69, D75–D79, D81, D90–D95 and D98–D105.

Design for Acrobat workflows. Nothing described in this chapter is built yet.
[Pass 13](../needs/checks/publishing-contract.md#pinned-source-checks) verifies selected paths.
Other paths below are from the study.
[Spine](../00-spine.md) · [adapter](../adapter.md) · [document API](../document-api.md) ·
[permissions](../permissions.md) · [persistence](../persistence.md) · [UI](../ui.md) ·
[Acrobat prior art](../research/prior-art.md#acrobat-plugins-and-javascript)

## 1. Snapshot

PdfCraft edits PDF pages, annotations, forms and document structure. The study used
`4ba163843b92d8d4f1c0dfa72b231317faa18e98`.

| Boundary | From study, not verified |
|---|---|
| Crates | `engine`, `automation`, `ui-egui`, `ocr`, `redact`, `sign`, `a11y`, `print`. Separate `apps/pdfcraft-ocr-worker`. |
| UI pins | Craft UI from craft-libs `9888a585552d872ec94734daf064f96a0a25c41e`, via `craft` and direct `craft-ui`. egui `f5025284445ea19c35f746d96fc0b75468b3f560`. A second library pin supports nightly tooling. [Pass 22](../research/delivery-review.md#recovering-the-locked-ui-files) confirms the dock measure and display paths. Exercise one action across both passes and verify trusted input independently. |
| Web | Web/editor build and parity are unverified by the supplied seam study. Offer desktop first. Confirm target support for parser, raster, signatures and output separately. |
| Registry | `crates/engine/src/commands.rs` `CommandSpec`; automation at `crates/automation/src/dispatch.rs`. No verified count in the studies. |
| Model and history | `DocId`, page tree, objects, annotations, fields, outlines and tags over the PDF model. `crates/engine/src/session/editing.rs` applies `Edit` with undo/redo. |
| Open and storage | `crates/engine/src/open.rs` prepares the PDF; `session/save.rs` owns incremental and full output, restrictions and signing. OCR add-ons and XFA scripts have separate seams. |
| Pipeline | Page content and extracted text for the editor, mapped through crop/rotation and page geometry. Native raster, output intents, imposition and print readiness live in their own paths. |
| UI | `panels/side_panels.rs::dock` uses `DockArea`, iconic rail and `native_windows(false)`. Page hits route through `canvas/page_parts.rs` and `canvas/page_tools.rs`. |

[PdfCraft study](../../redesign/apps/pdfcraft.md) · [Office adapter](../../redesign/pair/adapters-office.md#pdfcraft)

## 2. Kinds hosted and slots

The table defines `offers/pdfcraft.desktop.json`. PdfCraft has no web plugin offer in this plan.
L2 is its first code level and supplies the headless runner. The generated offer uses `@1.0` for the kinds
and extensions below.

| Kind | Slot | Built-in seam from study, not verified | Level | Grade and reason |
|---|---|---|---|---|
| `asset.preset` | Preflight, annotation, stamp and print presets | `crates/engine/src/printcheck.rs`, `crates/print/src/settings.rs` | L0 | M · validate preset types |
| `asset.palette` | Annotation and prepress color selection | `crates/automation/src/print_colour.rs` | L0 | S · materialize choices |
| `asset.template` | Stamp or local form-overlay templates | `crates/engine/src/fill_sign.rs` | L0 | M · exclude signing material and actions |
| `asset.theme` | App appearance | `crates/ui-egui/src/panels/side_panels.rs` | L0 | S · shared tokens |
| `asset.workspace` | Rail and side-panel arrangement | same DockArea and saved workspace | L0 | M · retain native rail and unreadable layouts |
| `asset.keymap` | PDF command shortcuts | `crates/ui-egui/src/commands/catalog.rs` | L0 | S · preserve tool priorities |
| `asset.macro` | Local batch recipes | `crates/automation/src/dispatch.rs` | L0 | M · inert workflows |
| `asset.font` | Session fonts for typed text and native appearances | engine page text and appearance paths | L0 | M · font policy and safe embedding |
| `asset.locale` | Panel and tool labels | UI command catalog | L0 | S · shared locale resources |
| `doc.checker` | Accessibility, Preflight, Bookmarks and Security findings | `crates/a11y/src/lib.rs`, `crates/engine/src/printcheck.rs` | L2 | XL · PDF semantics and projection |
| `text.checker` | Selected extracted page text | page tools and text extraction in engine | L2 | M · projected text with visual anchors |
| `data.connector` | Forms data import | native form data commands and session edits | L2 | L · field schema and typed import |
| `io.importer` | Import images, annotations and form data | open context and typed annotation/form handlers | L2 | L · bounded parsing and review |
| `io.exporter` | Export structure, data and proof report | `crates/engine/src/session/save.rs`, `crates/automation/src/printing.rs` | L2 | L · destination and release gate |
| `command` | Toolbar and command catalog | `crates/engine/src/commands.rs` | L2 | L · PDF effects and native locks |
| `ui.panel` | Extension rail, Bookmarks, Tags and Preflight | `panels/side_panels.rs`, `panels/right.rs` in UI | L2 add, L3 extend/replace | L · keep native chrome and restore |
| `ui.inspector` | Annotation, form or page-object summary | right side panel and page selection | L2 add, L3 extend | M · field-scoped inspection |
| `ui.param` | Stamp, OCR and print parameters | `crates/print/src/settings.rs` | L2 | M · units and profile validation |
| `ui.page` | Export and preflight settings and bound dialogs | native save and print setup | L2 | M · preserved approval boundary |
| `ui.status` | Document check outcome | command state and native status chrome | L2 | S · scoped result |
| `ui.overlay` | Read-only page-local highlights and mark previews | `crates/ui-egui/src/canvas/page_tools.rs` | L2 | M · crop, rotation and clipping |
| `ui.decorations` | Issue badges in Bookmarks and preflight results | `crates/ui-egui/src/panels/bookmarks.rs::body` | L2 | M · resolve scoped outline and page IDs |
| `tool.pointer` | Annotation region and box tools | `crates/ui-egui/src/canvas/page_parts.rs` | L2 | L · capture and arbitration |
| `job` | OCR, compare, redaction planning, prepress and batch | OCR worker and print/redaction seams | L2 | XL · isolated artifacts and output |
| `hook.event` | Committed page and tag changes | `crates/engine/src/session/editing.rs` | L2 | M · revisioned deltas |
| `hook.check` | Preflight on print or release | `crates/engine/src/printcheck.rs` | L2 | L · advisory versus required proof |
| `element.object` | Stamp or placed graphic with saved appearance | page object and annotation edits | L3 | L · native appearance and refs |
| `element.field` | Managed field or value mark | Fill & Sign model and AcroForm field model | L3 | XL · portable appearance and form policy |

PdfCraft has no L1 Processor slots. Prepress and OCR use Jobs and host services. `cx.recognise(raster)` uses
the native OCR worker and its local host-managed models at L2. The plan declines the registry's `asset.model`
row and leaves generic `inference@1` unoffered. PdfCraft has no general editable reflow target for
`text.completion` and no asset browser for `asset.source`. Both are unoffered. Snapping stays native. A PDF
form widget is the native appearance of a field. Kinds and extensions outside the offer tables are unoffered.
Network, local-service and device brokers are refused in the core. Batch recipes carry typed steps.

### Extension offers

| Extension | Kind and slot | Level |
|---|---|---|
| `preview@1` | `command` with a host-bound draft | L2 |
| `batch@1` | `io.importer`, `io.exporter`, `command` and `job` for forms, compare, prepress and output | L2 |

## 3. Document API

Offer `page` for page geometry and structure, and `text` for scoped extraction
and anchors over visible text. Provide `vector` for typed paths with a native geometry and appearance mapping.
Use app commands for AcroForm and the page family of [document API §7.10](../document-api.md#710-page) for print
facts, structure, marks, scale and public signing state. Preserve native PDF copy, modification, assembly,
signature and form restrictions even when the gate grants a document scope.

| Node | Key properties |
|---|---|
| Document | Page order, admitted metadata, effective restrictions, PDF profile and summary signature state |
| Page | Stable ID, width and points, crop/media/trim/bleed boxes, rotation and content refs |
| Page object | Type, bounds, font/image summary, effective placed resolution, paint, optional path and tag link |
| Text run | Projected UTF-8, order, page quads, language, font and source map where proven |
| Annotation | Subtype, page, geometry, author if granted, text, status and appearance |
| Form and field | Type, label, allowed values, lock, widget refs and normalized appearance |
| Outline and tag trees | Parent, order and role; internal typed destination or structure refs |
| Signature | Status, covered revision and change class; public summary only |

| L2 shared operation | Native PDF result |
|---|---|
| `page.print_facts()` | Page pinned object occurrences with boxes, effective resolution, font embedding, ink and colour spaces, overprint and output intent. Distinguish an occurrence from a reused resource. Missing facts make a check inconclusive. |
| `common::Structure` | Page tag IDs, roles, order, language, alt text and owned content. Offer typed reparent, reorder, role, association, artifact and alt-text changes. Reject invalid parents and duplicate content ownership. |
| `page.marks()` | Read native redaction marks with page quads or regions, reason codes, overlay text and revision. Typed edits create, revise or remove them. A separate host action applies the reviewed set. |
| `page.measure_scale()` | Read calibrated page ratio, units, origin and revision, or `Empty`. Map crop and rotation separately. |
| `page.signing_state()` | Read verification status, covered revision, certification restrictions and subsequent change class. Unsigned returns `Empty`. A pending result stays pending. |

Typed edits create or move an internal bookmark, set an annotation, assign a form
value, reorder or replace admitted pages, set legal page boxes, change a documented
paint property, set alt text and repair supported tag structure. Validate all targets
in a private candidate, including resources, finite geometry, signature certification,
crop/rotation, unique destinations and final diff. Footprint checks cover nested
references. `query.project::<T>()` pages plain values. `query.page()` leases handles for edits. `tx.set_many`
and `tx.items_patch` validate lists against the same candidate. Native `Session::apply` publishes one undo
step for reversible edits. `cx.fix(label, |tx| ..)` stages typed structural repairs under `document.propose`.
Apply All is a reviewed union, revalidated and committed by the host. `fix.edits` (32 steps per alternative)
counts a list edit as one step. `fix.findings` (128 findings per page) governs paging. External publication
uses its own receipt.

Classify the actual initialized registry and count commands at the implementation pin.
Use Query, Edit and Job classes and Normal, Management, Core and Internal marks.
Record view actions and broker-mediated workflows separately. Use `CommandSpec`
and native `is_enabled` plus typed resolved edit effects. Choice, node, text and number are core command questions.
Where the exact ID is absent below, derive it from the audited registry before exposure.

| Priority | Native workflow | Plugin form |
|---:|---|---|
| 1 | Navigate page | Scoped internal destination |
| 2 | Extract page text | Copy-policy projection |
| 3 | Inspect annotation | Admitted annotation fields |
| 4 | Create annotation | Typed native mark |
| 5 | Set annotation status | Scoped reversible edit |
| 6 | Import Bookmarks | Validate entire `Edit::ImportBookmarks` batch |
| 7 | Edit outline destination | Internal link only |
| 8 | Reorder pages | Reference and permission checks |
| 9 | Insert chosen pages | Brokered input and native merge |
| 10 | Set page boxes | Geometry validation |
| 11 | Inspect field | Type, name, lock, admitted value |
| 12 | Set form value | Native validation and appearance |
| 13 | Export form data | Picked typed output |
| 14 | Move accessibility tag | Checked parent and content ownership |
| 15 | Autotag preview | Frozen projection and approved repairs |
| 16 | Compare documents | Scoped chosen input |
| 17 | Inspect hidden info | Authorized categories |
| 18 | Mark redaction | Native coded mark; reviewed host action for release |
| 19 | Check print readiness | Frozen output plan |
| 20 | Verify signature | Read-only status; host owns trust |

## 4. Evaluation integration

**Annotations and forms.** Bind a page-space rectangle or text quad to page ID and
layout/viewport revision. Pointer tools receive only host-semantic target events.
Project comments separately from document text. Transform geometry once and reject an
out-of-box or stale point. To batch mark or import XFDF/FDF-like data, map known fields,
show missing and locked values, and regenerate appearances in one private candidate.
A local `Connector { schema, pull }` pages approved form values and keeps the source revision and row keys.
Treat document JavaScript, XFA, Launch, SubmitForm and external URLs as separate native
trust decisions. An imported action stays inert for the plugin. Installation authority
cannot be minted by a PDF or a form prompt.

**Redaction and sanitization.** A checker proposes targets with page evidence.
A host review approves the native mark set and affected categories against the exact source revision.
The host returns a report with removed categories, unresolved regions and verification outcome. Publish a separate new
full rewrite from `crates/redact/src/lib.rs` and `crates/engine/src/session/save.rs`.
No incremental save can qualify a sanitized release. Use native verification in
`crates/redact/src/verify/mod.rs` and independently re-open the exact staged output.
Check surviving text, images, attachments, outlines, tags, forms, metadata, previous
revisions and alternate data against required coverage. An unknown required region or retained
incremental history blocks release. Keep source and private redaction records out
of the derivative. Retire stale extraction, OCR and raster caches before showing the new
document. No plugin can declare redaction verified or bypass the native release decision.

**Accessibility.** Pin tag tree, read order, role, alt text and real page referents.
A `doc.checker` returns anchored findings and typed structural fixes using `common::Structure` and the staged
fix contract. The host applies accepted reparents, supported role edits, artifact marks and alt text through
native history. Check certification before staging a change. If it precludes editing, use a separate approved
derivative or refuse the repair.

### Recognition and release

For each admitted scan region the L2 Job supplies a source from the native page raster to
`cx.recognise(&raster)?`. Capture document incarnation, revision, page identity, content and
raster digests, clip, crop, rotation, scale, language and model. Keep original words, boxes and
confidence host-side for this unit. Use [`ocr::align`](../sdk.md#75-app-commands) with this
ordered result and proposed word corrections. Show the scan with uncertain words, corrections
and omitted regions in native review. Require an explicit decision on uncertain words before
adoption. Empty results remain unrecognized. Discard the stage on cancellation or expiry.
A later unit must recognize again. Forbid arbitrary image inputs, mixed results, duplicate or
missing ordinals, out-of-bounds quads, overlapping existing text and stale or locked pages.
Apply the inverse raster map once, then one native searchable-layer edit per reviewed unit.
An already applied region cannot gain a second layer on retry. Keep the scan and its appearance
unchanged. Check search, extraction, reading order and undo after a rotated crop.
Compare a same-count page swap and a changed protection policy immediately before commit.

A marked region can still be present in OCR and cached text. Keep these under the source
policy until release. A release with required decoded-image coverage cannot rely on raw
stream searches. Neither a page-count check nor a native pass with an unchecked required
representation suffices. Require a separate reopened-byte check for each required category,
including short strings and image pixels. Refuse when it cannot run. Keep the details with
the host, returning only authorized summary fields. A signed source that forbids rewriting
stays intact. Only an explicitly authorized, independently verified new document may carry a
sanitized result, with no inherited signature claim. Otherwise refuse.

`cx.fonts()` resolves admitted font handles, metrics, outlines and matches for native
text and stamp appearances. Independently
validate any PDF/UA or PDF/A result on the exact staged artifact.

### Printing and comparison

**Preflight.** Project spot/process colors, overprint, transparency, fonts, box geometry,
placed effective DPI, separations and output-intent identity. Include profile content hash,
imposition, copies and page selection in the native print plan. Use `doc.checker` for
findings and `hook.check` for adaptive delivery admission. The host fills drawing
and profile facts. Use `cx.stats` on pinned page regions for contrast. An imposition `io.exporter` returns
`FamilyPlan::Imposition(page::Imposition)`. The host renders it through `PreviewSource::Plan`, checks that the
source revision and plan digest still match, then writes pinned source pages, boxes, clips, marks and ink in
native PDF. The host owns printer submission. The plan supplies no byte read-back.
A separate byte exporter may check its own written ranges.
Implement typed trapping, screening and object edits separately and offer only proven
subsets. Mixed rotation and inherited boxes require native geometry resolution.
Bates numbering compiles a reviewed, finite input order and placement plan into native
stamps. Fail duplicate sequence or coordinate conflicts before writing any outputs.

Use the [shared sheet fixture](../needs/checks/publishing-contract.md#booklet-and-scan) with
DesignCraft. Consume resolved slots, including blanks. Never regenerate them from print settings
or the compact preview page list. Fail if a required stream will not decode, a printable annotation
lacks a usable appearance or a transform has no inverse. Preserve layer visibility
and revalidate effective protection. If the writer would remove required encryption, withhold
file output even when the user can print.

**Comparison.** Pick a second PDF. Freeze two identities and scope both under their
copy and document policies. Start with per-page text and geometry differences. Use
admitted rendered tiles for visual comparisons, with an explicit raster profile,
registration transform and page-order matching. The host maps two sets of anchored
evidence to an accessible side-by-side view. Cache by both snapshots and comparison
parameters. Review an annotated result as a separately staged output.

**Signatures.** A user-invoked `command` starts `cx.host_flow(Flow::Sign)` outside its draft. The host pins
the exact bytes, checks certification and field locks, and asks the user for identity and mode. It signs,
verifies and publishes through native `save.rs`. Keys, trust and credentials stay in the host. A guest reads
the public result through `page.signing_state()`. Without user interaction the flow returns `NeedsUser`.
Remote signing, local signing services and pad access remain refused by the core brokers.

| Boundary | Format, cache and output policy |
|---|---|
| Text, layout and OCR | UTF-8 and page quads or typed image tiles, page generation and extraction options; invalidate when source, policy or grant changes. |
| Annotation, form and outline previews | Typed drafts with source snapshot and approved field IDs. No clickable actions from a guest display list. |
| Native save, incremental save, recovery and archive copy | Preserve exact PDF data and records allowed by PDF policy. Check for signed or certified restrictions before changed bytes. |
| Full rewrite, sanitized derivative and signed release | Distinct verified native deliveries; independent approval and evidence on exact staged bytes. |
| Print preview, imposition and plates | Draft plan versus Delivery via `crates/print/src/imposition.rs` and `automation/src/printing.rs`. Check page/box/spot profile and completeness. |
| Physical print, Print to PDF and file output | Admit one native plan for each selected sink, confirm and stage first. No spooling from guest code. |
| Raster page export, thumbnails, text/forms/tags export and clipboard | Evaluate Delivery for explicit exports; thumbnails are draft. Enforce copy settings and omit unresolved private data. |
| Batch, direct save and headless | Check every input, callback and publication path against a scoped sink. An interactive-only approval is reported as unavailable in unattended runs. |

The file broker pages saved folders and reads `FileRef::read(range)`, with `FileError::Changed` on a changed
file. A saved `Location` can be used by a recipe the user starts in the current session. Jobs checkpoint nonfinal units
with `cx.checkpoint(&cursor)`. Resume uses `cx.cursor::<T>()?` and fresh handles after a user
action. Group document edits by run. On cancel offer Keep or undo the group. A partial report identifies prior commits only. The `Publication` is separate from the edit.
Default `Publish::AllOrNone` requires [guarded recovery](../permissions.md#output). Block uncertain destinations pending reconciliation.
`Publish::PerItem` keeps successful items only when the exporter declares it in `const PUBLISH: Publish`.
Return a `Receipt` for each file and reconcile it before retrying the Job.

Study paths support the major native writers. Inventory actual per-format, clipboard and
CLI routes at the implementation pin and run conformance on each path.

## 5. UI integration

Use one typed extension rail slot to begin. Add toolbar actions through `hotbar.rs`
and the command catalog. Bind page context actions to the actual selected page or mark.
The canvas maps points across crop, rotation and zoom. `tool.pointer` owns mark handles and editable points.
Measure uses the page scale, native snap results when present and the page-space points supplied to the tool.
Draw proposed redaction, preflight and accessibility marks as host overlays, with
distinct states and accessible text. Keep their page quads out of PDF output until
an explicit native annotation or tag edit is accepted.

Show a card at the selected annotation, field or text quad and a virtualized findings
list beside native Bookmarks or Tags. Extend a named Bookmarks section first.
Allow replacement of the Bookmarks body at L3 while retaining host header commands,
native selection validation and the Restore action. Keep Document, signing, redaction
confirmation, permission indicators and print consent in host controls.
Collapse to the existing rail and retain reader mode and keyboard focus on failure.
No active PDF or plugin display list can open another document on click without
the host's admitted navigation action.

A command opens `cx.open_page(page, Bind::Draft(draft.id()))` as its last act. The host holds the draft until OK or
Cancel. Placement editors use `Bind::Placement(id)`. The host preview shows the same pending state and keeps
pixels and final release confirmation in native chrome.

## 6. Persistence

Persist accepted markups, forms, tags, outlines and native object appearances as
ordinary PDF structures. Use the common placement codec for optional Craft fields,
stamps and local recipes. Attach well-framed inert records to an app-owned
document sidecar for PDF. Pair by verified document lineage and last saved revision.
Package the PDF and retained records together for a native portable copy with an
explicit version gate. Plain PDF saves retain native visual fallback without requiring
a sidecar to be readable. Warn before live placements are flattened or detached.
Do not alter signed PDF bytes to add a Craft record. Prove whether existing
incremental and full writers preserve arbitrary private keys. Choose sidecar first to respect signing and
sanitization boundaries.

Retain unknown records verbatim in the native envelope and reject unsafe old writes.
A sidecar must be inert and relocatable, with no credential, paths or guest handles.
A sanitized release starts a clean artifact without the original sidecar or history.
Foreign Acrobat fields, appearances and tags remain usable as native data. Do not
import Acrobat scripts or plugins as Craft code. Missing Craft entries leave saved appearance and native
content readable. Open never executes or enables them. The Opened event waits for the first admitted demand.

## 7. Required changes to the app

Grades estimate domain work. The adapter is bounded by `adapter.lines` (2,500 handwritten non-test lines).
Keep PDF semantics native. Seam names below come from the study. The pinned checkout is available in the sibling workspace.

| Shared obligation | Level | PdfCraft owner from study |
|---|---|---|
| Paged reads, list edits and structural repairs | L2 | `crates/engine/src/session/{view,editing}.rs` and `crates/a11y` pin objects, page geometry and tag IDs. `Session::apply` checks the reviewed union, restrictions and occurrence ownership. |
| Recognition, font and raster services | L0 font assets; L2 services | `crates/ocr/src/addons.rs` and `apps/pdfcraft-ocr-worker` supply the host recognition service. The page raster and extraction paths in `crates/engine` supply revision-scoped `RasterSource`, contrast stats and the native font context. Its text-layer edit maps recognised word boxes to a pinned page. |
| Job units, file ranges, locations, store and licence | L0 licence; L2 services | `crates/automation/src/dispatch.rs` and `crates/engine/src/session/editing.rs` map batch cursor and run undo. `open.rs` and `session/save.rs` take brokered handles and checked destinations. `panels/side_panels.rs` mounts Plugins usage, Clear, Locations, licence and Resume. The kit gates scoped cache and index, including data derived about people. |
| Saved placements and attachments | L2 sidecar support; L3 elements | `crates/engine/src/{open.rs,session/save.rs}` maps the common records and named blob references to sidecar lineage and rendition hashes. Scope `common::OwnData` to package and installation. Invalidate attachments when source page content changes. |
| Bound pages, measurement and plan preview | L2 | `crates/ui-egui/src/canvas/{page_parts,page_tools}.rs` maps crop, rotation, tools and page space. `panels/side_panels.rs` and native print setup mount bound dialogs and the host plan preview. |
| Print facts, marks, signing and publication | L2 | `crates/engine/src/printcheck.rs`, `crates/print/src/imposition.rs` and `crates/automation/src/printing.rs` map preflight, plans and receipts. `crates/redact` and its verifier apply the reviewed marks. `crates/sign` and `session/save.rs` pin, sign and verify. All writers share the guarded output path. |

### Changes to make once in craft-libs

1. **L · Document records and version gate.** Add opaque retention with verified fallback
   and sidecar association. Test future record and portable-copy survival.
2. **M · Identity and commands.** Shared remap utilities and typed effects. Test copied page
   reference remap and unclassified operation refusal.
3. **L · Dock/rail and param support.** Named extension and replacement with recovery.
   Test old layouts and a failed provider restoring native chrome and focus.

### Changes in PdfCraft

1. **M · Host bootstrap.** Add `crates/plugin-adapter` and qualify the actual Craft UI pin.
   Test install, no open activation, grant and desktop/headless binding.
2. **L · PDF snapshots and guarded edits.** In engine commands and `session/{view,editing}.rs`, issue
   page, tag and outline IDs and enforce restrictions. Test an invalid final bookmark yields zero writes.
3. **L · Annotations, forms and tools.** Page parts/tools, field and annotation edits.
   Test crop, rotation, locked fields, stale shape and nested attachment privacy.
4. **XL · Open and transport trust.** `engine/src/{open,live_scripts,links}.rs`, UI open worker,
   automation. Verify documents cannot supply grant or external action at import/open.
5. **XL · Redaction release.** Redact, verifier, engine full save and automation.
   Seed canaries across revision layers and referenced assets. Prove incomplete verification blocks output.
6. **XL · Accessibility and OCR.** Tags, reading order, OCR add-ons and worker.
   Test signed, rotated and scanned pages, with no success claim on missing tags or model.
7. **XL · Print and preflight.** Engine printcheck, `print`, color automation and
   all physical and file sinks. Compare known plates and imposition against approved plan.
8. **L · Signing projection.** `sign` and `session/save.rs`. Validate
   approved exact bytes, key isolation, field locks and certificate-status read semantics.
9. **L · Native fallback and retention.** Sidecar, file loaders, stamps and form appearance.
   Test missing entry, older reader, signed source, foreign Acrobat save and private derivative.
10. **L · UI.** Right-panel state, DockArea routing, command catalog and canvas. Test bookmarks
    restore, accessible findings, revoked drag and no poll on repaint.
11. **L · Batch and compare.** Automation dispatch plus native plans for compare, Bates
    and selected outputs. Inject sink failure and prove exact per-target publication receipts.

## 8. Reference plugins

The [study](../needs/design-deck-pdf.md) and [independent check](../needs/checks/design-deck-pdf.md#4-verdicts-retested)
count each checked teardown group once. The [inventory](../../redesign/apps/pdfcraft.tsv) is a separate set of
workflow samples. The [individual checks](../needs/checks/pdfcraft-workflows.md) remain proposed tests.

**0 buildable · 8 buildable with a stated loss · 0 blocked.**

| Checked product | Revision 2 verdict | Shared contract and remaining loss |
|---|---|---|
| P1 PitStop Pro | With loss | D57 and D90 support paged print facts, reviewed Apply All and typed box or paint repairs. Arbitrary object editing and unattended Server operation remain outside the offer. |
| P2 CommonLook PDF | With loss | D30 and D90 allow direct typed structure edits and reviewed fixes, with contrast from host statistics. Full table attribute editing and layout-table linearization remain outside the offer. |
| P3 Redax | With loss | D90 gives coded native marks, a separate full rewrite and a verification report. The contract does not offer third-party control of annotation retention in the derivative or the standalone and server workflows. |
| P4 Acrobat OCR / ABBYY | Blocked → With loss | D58, D90–91 and D148 propose a local, batched searchable-layer workflow with word boxes and uncertainty review. Full editable reconstruction, arbitrary guest recognizers and ABBYY-specific layout analysis stay outside the offer. |
| P5 Acrobat Measure | With loss | D81 and D90 support pointer tools and calibrated page scale. Imported per-viewport calibration, exact intersection snaps on arbitrary PDF content and portable native measurement annotations still lack an offer. |
| P6 AutoBatch | Blocked → With loss | D58, D63, D64 and D76 support repeated user-started local runs from saved locations with checkpoints and receipts. A scheduler cannot silently start a new run or pick a folder. |
| P7 Acrobat certificates / Sign / pads | Blocked → With loss | D90 adds local host signing and public state. Cloud requests, remote providers and direct pad input remain closed under D67 and D69. |
| P8 Quite Imposing Plus | Blocked → With loss | D75 and D78 give the exporter a typed plan and native preview. It writes a separate PDF. A live editable document handoff, raw PDF editing and watched-folder server operation stay outside the offer. |

### Recommended inventory additions

| Add or update | Detail |
|---|---|
| Add Acrobat Measure tools | Calibrated distance, perimeter, area and markup interchange. |
| Add Acrobat Sign | Request flow and cloud signatures as distinct from local certificate signing. |
| Add Acrobat Compare Files | Candidate only. Verify the public source before entry. |
| Flag PD005 and PD069 | Current availability for AutoRedact is unverified. PD069 is labelled legacy. |
| Annotate PD100 | Record the announced mandatory Protected Mode rollout. The study checked the announcement, without establishing actual rollout on all builds. |

## 9. First five proof plugins

EffectCraft comes first in the suite. Reuse its install and revocation path, guarded output and headless
conformance harness when they qualify. PdfCraft starts its code runner at L2. Verify its seams on an actual checkout.

1. **Retention and install.** Pair a plain and signed PDF with inert sidecars. Prove unknown record and
   appearance survival, no association to the wrong document, unchanged covered bytes and zero calls at open.
2. **Bookmarks and forms, L2.** Propose a nested bookmark batch with an invalid final child, then apply a valid
   batch with one undo. Bind a form-import preview, retain locked fields and check range change or lost access.
3. **Accessibility and OCR, L2.** Use the native recognizer on rotated scans and verify aligned text extraction.
   Review a tag-tree repair on plain and certified input. Prove one undo of an Apply All union and reject stale
   page hashes or incomplete evidence.
4. **Preflight and imposition, L2.** Use the same booklet entry as DesignCraft. Compare the approved plan,
   mixed page boxes, crop, numbering and spot plates across preview and PDF. Cancel one batch. Pause and resume another and
   verify publication rollback or declared per-item receipts on write failure.
5. **Native release, L2.** Mark seeded private text, images and prior revisions. Require an independent read
   of the exact derivative and refuse incomplete coverage. Invoke host signing separately and verify public
   signing state, certification checks and original-byte retention.
