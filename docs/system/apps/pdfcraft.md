# PdfCraft

Design for Acrobat workflows. Nothing described in this chapter is built yet.
All app facts and paths are **from study, not verified** here. Paths refer to the PdfCraft
checkout named in the studies.
[Spine](../00-spine.md) · [adapter](../adapter.md) · [document API](../document-api.md) · [permissions](../permissions.md) ·
[persistence](../persistence.md) · [UI](../ui.md) · [Acrobat prior art](../research/prior-art.md#acrobat-plugins-and-javascript)

## 1. Snapshot

PdfCraft edits PDF pages, annotations, forms and document structure. The study used
`4ba163843b92d8d4f1c0dfa72b231317faa18e98`.

| Boundary | From study, not verified |
|---|---|
| Crates | `engine`, `automation`, `ui-egui`, `ocr`, `redact`, `sign`, `a11y`, `print`. Separate `apps/pdfcraft-ocr-worker`. |
| UI pins | Craft UI from craft-libs `9888a585552d872ec94734daf064f96a0a25c41e`, via `craft` and direct `craft-ui`. egui `f5025284445ea19c35f746d96fc0b75468b3f560`. A second library pin supports nightly tooling. |
| Web | Web/editor build and parity are unverified by the supplied seam study. Offer desktop first. Confirm target support for parser, raster, signatures and output separately. |
| Registry | `crates/engine/src/commands.rs` `CommandSpec`; automation at `crates/automation/src/dispatch.rs`. No verified count in the studies. |
| Model and history | `DocId`, page tree, objects, annotations, fields, outlines and tags over the PDF model. `crates/engine/src/session/editing.rs` applies `Edit` with undo/redo. |
| Open and storage | `crates/engine/src/open.rs` prepares the PDF; `session/save.rs` owns incremental and full output, restrictions and signing. OCR add-ons and XFA scripts have separate seams. |
| Pipeline | Page content and extracted text for the editor, mapped through crop/rotation and page geometry. Native raster, output intents, imposition and print readiness live in their own paths. |
| UI | `panels/side_panels.rs::dock` uses `DockArea`, iconic rail and `native_windows(false)`. Page hits route through `canvas/page_parts.rs` and `canvas/page_tools.rs`. |

[PdfCraft study](../../redesign/apps/pdfcraft.md) · [Office adapter](../../redesign/pair/adapters-office.md#pdfcraft)

## 2. Kinds hosted and slots

| Kind | Slot | Built-in seam from study, not verified | Level | Grade and reason |
|---|---|---|---|---|
| `asset.preset` | Preflight, annotation, stamp and print presets | `crates/engine/src/printcheck.rs`, `crates/print/src/settings.rs` | L0 | M · validate preset types |
| `asset.palette` | Annotation and prepress color selection | `crates/automation/src/print_colour.rs` | L0 | S · materialize choices |
| `asset.template` | Stamp or local form-overlay templates | `crates/engine/src/fill_sign.rs` | L0 | M · exclude signing material and actions |
| `asset.theme` | App appearance | `crates/ui-egui/src/panels/side_panels.rs` | L0 | S · shared tokens |
| `asset.workspace` | Rail and side-panel arrangement | same DockArea and saved workspace | L0 | M · retain native rail and unreadable layouts |
| `asset.keymap` | PDF command shortcuts | `crates/ui-egui/src/commands/catalog.rs` | L0 | S · preserve tool priorities |
| `asset.macro` | Local batch recipes | `crates/automation/src/dispatch.rs` | L0 | M · inert workflows |
| `asset.model` | OCR model selection | `crates/ocr/src/addons.rs` | L0 | M · verified host model resources |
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
| `ui.page` | Export or preflight settings | native save and print setup | L2 | M · preserved approval boundary |
| `ui.status` | Document check outcome | command state and native status chrome | L2 | S · scoped result |
| `ui.overlay` | Page-local highlights, boxes and marks | `crates/ui-egui/src/canvas/page_tools.rs` | L2 | M · crop, rotation and clipping |
| `ui.decorations` | Issue badges in Bookmarks and preflight results | `crates/ui-egui/src/panels/bookmarks.rs::body` | L2 | M · resolve scoped outline and page IDs |
| `tool.pointer` | Annotation region and box tools | `crates/ui-egui/src/canvas/page_parts.rs` | L2 | L · capture and arbitration |
| `job` | OCR, compare, redaction planning, prepress and batch | OCR worker and print/redaction seams | L2 | XL · isolated artifacts and output |
| `hook.event` | Committed page and tag changes | `crates/engine/src/session/editing.rs` | L2 | M · revisioned deltas |
| `hook.check` | Preflight on print or release | `crates/engine/src/printcheck.rs` | L2 | L · advisory versus required proof |
| `element.object` | Stamp or placed graphic with saved appearance | page object and annotation edits | L3 | L · native appearance and refs |
| `element.field` | Managed field or value mark | Fill & Sign model and AcroForm field model | L3 | XL · portable appearance and form policy |

No L1 Processor: PDF prepress and OCR use bounded jobs and host services.
Native page rendering, color management and decode remain app-owned.
No raster, vector, mesh, material, painting, motion, expression, formula or audio
Processor bindings. `text.completion` has no safe general PDF reflow target.
`geometry.snap` remains native; `cite.source` and `asset.source` have no public slot.
`io.codec` and `io.preview` stay native.
No `ui.lane`, `hook.timer`, `element.chart` or `element.widget`.
A native form widget is a host representation of a field, with native actions disabled for guest edits.
Other L0 assets (LUT, gradient, pattern, brush, shader, dictionary, snippet)
have no standalone consumer. A stamp template carries validated embedded content.

## 3. Document API

Offer `page` for page geometry and structure, and `text` for scoped extraction
and anchors over visible text. Provide `vector` only for editable typed paths whose
native geometry and appearance can be rewritten correctly. Use app commands for
AcroForm, tags, signatures status and prepress. Preserve native PDF copy, modification,
assembly, signature and form restrictions even when the gate grants a document scope.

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

Typed edits create or move an internal bookmark, set an annotation, assign a form
value, reorder or replace admitted pages, set legal page boxes, change a documented
paint property, set alt text and repair supported tag structure. Validate all targets
in a private candidate, including resources, finite geometry, signature certification,
crop/rotation, unique destinations and final diff. Footprint checks cover nested
references. Native `Session::apply` publishes one undo step for reversible edits.
External publication has a different receipt.

Classify the actual initialized registry and count commands at the implementation pin.
Use Query, Edit and Job classes and Normal, Management, Core and Internal marks.
Record view actions and broker-mediated workflows separately. Use `CommandSpec`
and native `is_enabled` plus typed resolved edit effects.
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
| 18 | Mark redaction | Preview only until native release workflow |
| 19 | Check print readiness | Frozen output plan |
| 20 | Verify signature | Read-only status; host owns trust |

## 4. Evaluation integration

**Annotations and forms.** Bind a page-space rectangle or text quad to page ID and
layout/viewport revision. Pointer tools receive only host-semantic target events.
Project comments separately from document text. Transform geometry once and reject an
out-of-box or stale point. To batch mark or import XFDF/FDF-like data, map known fields,
show missing and locked values, and regenerate appearances in one private candidate.
Treat document JavaScript, XFA, Launch, SubmitForm and external URLs as separate native
trust decisions. An imported action stays inert for the plugin. Installation authority
cannot be minted by a PDF or a form prompt.

**Redaction and sanitization.** A checker proposes targets with page evidence.
A host review approves the mark set and removed categories. Publish a separate new
full rewrite from `crates/redact/src/lib.rs` and `crates/engine/src/session/save.rs`.
No incremental save can qualify a sanitized release. Use native verification in
`crates/redact/src/verify/mod.rs` and independently re-open the exact staged output.
Check surviving text, images, attachments, outlines, tags, forms, metadata, previous
revisions and alternate data against required coverage. An unknown region or previous
incremental revision can block release. Keep source and private redaction records out
of the derivative. Retire stale extraction, OCR and raster caches before showing the new
document. No plugin can declare redaction verified or bypass the native release decision.

**Accessibility.** Pin tag tree, read order, role, alt text and real page referents.
A `doc.checker` returns node findings and typed fixes. Use host actions for reparents,
table roles, artifact marking and alt text. Apply one accepted repair through native
edits. OCR supplies a proposed aligned text layer using page hashes, recognized spans,
confidence, script and quads from a host service or bounded local job.
Record unresolved pages and human review items. Missing data is an inconclusive check.
Validate PDF/UA or PDF/A claims separately on the staged artifact.

**Preflight.** Project spot/process colors, overprint, transparency, fonts, box geometry,
placed effective DPI, separations and output-intent identity. Include profile content hash,
imposition, copies and page selection in the native print plan. Use `doc.checker` for
findings and `hook.check` for adaptive delivery admission. The host fills drawing
and profile facts. Reuse the same qualified plan for output preview and print.
Implement typed trapping, screening and object edits separately and offer only proven
subsets. Mixed rotation and inherited boxes require native geometry resolution.
Bates numbering compiles a reviewed, finite input order and placement plan into native
stamps. Fail duplicate sequence or coordinate conflicts before writing any outputs.

**Comparison.** Pick a second PDF. Freeze two identities and scope both under their
copy and document policies. Start with per-page text and geometry differences. Use
admitted rendered tiles for visual comparisons, with an explicit raster profile,
registration transform and page-order matching. The host maps two sets of anchored
evidence to an accessible side-by-side view. Cache by both snapshots and comparison
parameters. Review an annotated result as a separately staged output.

**Signatures.** A plugin can report verification status, locate a field, or stage a
signing intent against exact bytes. It must never use a private key, password,
smartcard handle or trust settings; change signed ranges silently; mark a document
trusted; bypass certification or field locks; or supply the final signature appearance
as evidence of signing. A host confirmation chooses sign mode and identity. The host
classifies incremental revisions, validates and writes via native `save.rs`.
Native timestamp and LTV are separate host workflows. A package's remote
signing request would need an explicitly reviewed `network` upload and qualified
service. A guest has no `devices` signing authority.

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

Study paths support the major native writers. Inventory actual per-format, clipboard and
CLI routes at the implementation pin and run conformance on each path.

## 5. UI integration

Use one typed extension rail slot to begin. Add toolbar actions through `hotbar.rs`
and the command catalog. Bind page context actions to the actual selected page or mark.
`PageToolCx::geometry` maps overlay points across crop, rotation and zoom.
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

## 6. Persistence

Persist accepted markups, forms, tags, outlines and native object appearances as
ordinary PDF structures. Use the common placement codec for optional Craft fields,
stamps and local recipes. Attach well-framed inert records to an app-owned
document sidecar for PDF. Pair by verified document lineage and last saved revision.
Package the PDF and retained records together for a native portable copy with an
explicit version gate. Plain PDF saves retain native visual fallback without requiring
a sidecar to be readable. Warn before live placements are flattened or detached.
Do not alter signed PDF bytes to add a Craft record. Prove whether existing
incremental and full writers preserve arbitrary private keys; current coverage is
unverified. Choose sidecar first to respect signing and sanitization boundaries.

Retain unknown records verbatim in the native envelope and reject unsafe old writes.
A sidecar must be inert and relocatable, with no credential, paths or guest handles.
A sanitized release starts a clean artifact without the original sidecar or history.
Foreign Acrobat fields, appearances and tags remain usable as native data. Do not
import Acrobat scripts or plugins as Craft code. Missing Craft entries leave saved
appearance and native content readable. Open never executes or enables them.

## 7. Required changes to the app

S <200 lines, M <800, L <2,500, XL ≥2,500. Keep parser, signature, color and text
semantics in native crates. The kit owns shared gate, UI, drivers, artifact staging and records.

### Changes to make once in craft-libs

1. **L · Document records and version gate.** Add opaque retention with verified fallback
   and sidecar association. Test future record and portable-copy survival.
2. **M · Identity and commands.** Shared remap utilities and typed effects. Test copied page
   reference remap and unclassified operation refusal.
3. **L · Dock/rail and param support.** Named extension and replacement with recovery.
   Test old layouts and a failed provider restoring native chrome and focus.

### Changes in PdfCraft

1. **M · Host bootstrap.** Add `crates/plugin-adapter`; qualify actual Craft UI pin.
   Test install, no open activation, grant and desktop/headless binding.
2. **L · PDF snapshots and guarded edits.** Engine commands, `session/{view,editing}.rs`;
   issue page/tag/outline IDs and enforce restrictions. Test an invalid final bookmark yields zero writes.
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

Outcome refers to the sampled workflow. Named PDF and prepress profiles require
independent validation of the exact artifact.
[Inventory](../../redesign/apps/pdfcraft.tsv)

| Reference workload | Kinds | Document API level | Permissions and scope | Core outcome |
|---|---|---|---|---|
| PD001 AutoBookmark | `doc.checker`, `command`, `ui.panel` | App command | `document.read` for outline, `document.propose` for suggestion, `document.edit` for explicit insertion | L2 · Internal bookmark batch. |
| PD002 AutoSplit | `command`, `job`, `io.exporter` | App command | `document.read` for page layout and `files` for outputs | L2 · Batch split by page and bookmark. |
| PD003 AutoBatch | `job`, `command` | App command | `files` for selected files; `document.read`/`document.edit` for admitted edits | L2 · Typed recipe and tracked publication outcomes. |
| PD005 AutoRedact | `doc.checker`, `job`, `io.exporter` | Family | `document.read` and `document.propose` for marks; `files` for derivative | L2 · Native full rewrite plus verification. |
| PD006 AutoMailMerge | `data.connector`, `io.exporter`, `command` | App command | `files` for local records and outputs; `document.edit` for form edits | L2 · Offline local form merge. |
| PD007 AutoMassSecure | `command`, `io.exporter` | App command | `files` for staged bytes | Partial · Protection change stays native. |
| PD009 AutoInk | `tool.pointer`, `element.object` | Family | `document.edit` for annotation inserts | L3 · Native ink fallback. |
| PD014 TOCBuilder | `doc.checker`, `command` | App command | `document.read` and `document.propose` for headings; `document.edit` for deliberate edits | L2 · Native TOC and internal destinations. |
| PD015 MaskIt | `tool.pointer`, `ui.overlay` | Family | `document.propose` for mark proposals | Blocked · A visual cover has no release authority. |
| PD019 Flattener (Mapsoft) | `command`, `io.exporter` | App command | `document.read` for scoped pages; `files` for copy | L2 · Native checked flatten. |
| PD023 FDA Checker | `doc.checker`, `ui.panel` | Common | `document.read` for admitted PDF properties | L2 · Local profile rules. |
| PD024 ImagePlacer | `element.object`, `tool.pointer` | Family | `files` for image and `document.edit` for placement | L3 · Checked geometry and appearance. |
| PD028 Check PDF Standards | `doc.checker`, `hook.check` | Common | `document.read` for print facts | L2 · Require checks on exact bytes. |
| PD031 Check Tagging | `doc.checker`, `command`, `ui.panel` | App command | `document.read` on tags and `document.propose` for repairs | L2 · Repair native structure. |
| PD032 Redax | `doc.checker`, `tool.pointer`, `job` | Family | `document.read` and `document.propose` for marks; `files` for derivative | Partial · Native redaction subset with independently verified release. |
| PD034 StampPDF (Appligent) | `command`, `job`, `io.exporter` | App command | `files` for staged result and `document.edit` for an optional reversible stamp | L2 · Native stamps and numbering. |
| PD035 Quite Imposing Plus | `command`, `job`, `io.exporter` | Family | `document.read` for pages and `files` for output | L2 · Imposition and plates. |
| PD039 Prinect PDF Toolbox | `doc.checker`, `command`, `ui.panel` | Common | `document.read` and `document.propose` for prepress findings | L2 · Qualified color, geometry and imposition. |
| PD042 Prinect Barcode and VDP Editor | `data.connector`, `element.object`, `command` | Family | `files` for data and `document.edit` for inserts | L3 · Native barcode and variable marks. |
| PD043 Prinect Trap Editor | `command`, `job` | App command | `document.read` and `document.propose` for specified print facts | Partial · Advanced trapping needs a dedicated model. |
| PD052 Kodak Preflight Locator | `doc.checker`, `ui.panel`, `ui.overlay` | Common | `document.read` for print facts | L2 · Stable page locations for findings. |
| PD055 PitStop Pro | `doc.checker`, `command`, `ui.panel` | App command | `document.read` for print objects; `document.propose` for findings and `document.edit` for explicit mutations | L2 · PitStop-class checks and documented typed corrections. |
| PD056 PitStop Server | `doc.checker`, `job`, `io.exporter` | App command | `files` for picked batch and destination; `document.read` for scoped artifacts | L2 · Local batch preflight. |
| PD058 callas pdfToolbox Desktop | `doc.checker`, `hook.check`, `job` | Common | `document.read` and `files` for admitted profile and outputs | L2 · Checked fixup profiles. |
| PD059 callas pdfaPilot Desktop | `doc.checker`, `hook.check`, `io.exporter` | App command | `document.read` for policy checks; `files` for output | L2 · Independent PDF/A verification. |
| PD063 CommonLook PDF | `doc.checker`, `command`, `ui.panel` | App command | `document.read` and `document.propose` for structure and repairs | L2 · Reading order review. |
| PD065 Topaz Acrobat Plug-In | `command`, `ui.panel` | App command | None for trusted intent UI; signing and devices stay host-owned | Partial · Device-backed capture stays unavailable to guests. |
| PD066 PDF CanOpener | `doc.checker`, `ui.panel` | Common | `document.read` for allowed projected properties | Partial · No raw object editing. |
| PD072 FDFMerge | `data.connector`, `command` | App command | `files` for picked data; `document.edit` for values | L2 · Rebuild native appearances. |
| PD079 axesPDF | `doc.checker`, `command`, `ui.panel` | Family | `document.read` and `document.propose`; `files` for output | L2 · Independent PDF accessibility verification. |
| PD081 PAC | `doc.checker`, `ui.panel` | Family | `document.read` for admitted structure | L2 · Report manual checkpoints. |
| PD084 ABBYY FineReader PDF | `job`, `command` | Family | `files` for picked input or media.read for other page rasters; `document.propose` for fix | L2 · Offline model and aligned evidence. |
| PD089 Acrobat Sanitize Document | `doc.checker`, `job`, `io.exporter` | App command | `document.read` for scoped metadata and `files` for output | L2 · Separate clean derivative. |
| PD092 Acrobat Validate Digital Signatures | `doc.checker`, `ui.panel` | Common | `document.read` for status | Partial · Show verified native status; trust control stays native. |
| PD093 Acrobat Certificate Signatures | `command`, `ui.panel` | App command | `files` for staged output; `network` only for reviewed remote signing upload | Partial · Stage intent with no private-key or signing access. |
| PD098 Acrobat Bates Numbering | `command`, `job`, `io.exporter` | App command | `files` for picked batch/outputs; `document.edit` for reversible editing | L2 · Reviewed numbering order. |
| PD099 Acrobat Recognize Text | `job`, `command` | Family | `document.propose` for OCR proposal; `document.edit` for explicit edit; media.read for extra rasters | L2 · Local text model and checked native output. |

### Coverage of all 100 inventory rows

L0 **0** · L1 **0** · L2 **64** · L3 **7** · Partial **26** · Blocked **3**.

| Core outcome | Inventory IDs | Basis and limiting dependency |
|---|---|---|
| L2 | PD001–PD006, PD011–PD014, PD019–PD021, PD023, PD026, PD028–PD031, PD034–PD039, PD044, PD047, PD052, PD055–PD064, PD069–PD073, PD076–PD077, PD079–PD091, PD094–PD099 | Local typed editing, inspection, qualified prepress, OCR and checked delivery. |
| L3 | PD009, PD016–PD018, PD024, PD042, PD078 | Managed ink, stamp or report elements with saved appearance. |
| Partial | PD007–PD008, PD010, PD022, PD025, PD027, PD032–PD033, PD040–PD041, PD043, PD045–PD046, PD048–PD051, PD053–PD054, PD065–PD066, PD068, PD074–PD075, PD092–PD093 | Safe preparation, inspection or repair subset. Full workflow needs native protected actions, unsupported object-editing models, external service or signature authority. |
| Blocked | PD015, PD067, PD100 | A visual mask is not redaction, Acrobat scripts stay inert, and host trust stays closed. |

## 9. First five proof plugins

1. **Heading bookmarks.** Propose nested internal destinations, inject an invalid final
   child and verify zero partial inserts. Undo the valid batch once.
2. **Local form fill.** Use picked data and preserve locked fields and native appearances.
   Invalidate when the file or selection changes.
3. **Accessibility and OCR.** Review rotated-page quads and repairs, then independently
   verify text extraction, tag order and manual checkpoints.
4. **Prepress and Bates.** Compare the approved plan, mixed page geometry, numbering and
   spot plates across preview, PDF and a controlled printer backend.
5. **Verified release.** Use seeded private content to prove independent sanitization
   and a blocked output on incomplete coverage. Preserve original signature bytes.

## 10. Risks and open questions

| Risk | Settlement |
|---|---|
| Tag and page identity drift | Reorder, merge, undo and replace. Verify each anchor expires or resolves to its original target. |
| Signed source changes | Check covered bytes and certification before and after allowed and refused edits. |
| Redaction completeness | Plant text, image, metadata and revision canaries and inspect the exact release bytes. |
| Print and profile differences | Compare preview, PDF, imposition and a controlled printer with spot inks. |
| Untrusted open | Exercise action-bearing files and field data with isolated callback stubs. |
| Sidecar mismatch | Rename, copy and modify signed and plain file pairs. No metadata may attach to the wrong lineage. |

## Spine change requests

- Specify native-copy retention where source bytes are signed and cannot accept
  extension records. PdfCraft uses an inert sidecar carried in a portable bundle.
- Confirm how a checker links a finding to a host-reviewed native repair when
  the common `DocFinding` fix types cannot express a tag-tree edit.
