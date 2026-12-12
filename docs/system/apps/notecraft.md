# NoteCraft

Revision 2 · 12 December 2026 · D24–D25, D56–D58, D63–D68, D76, D78, D87, D91, D94–D95, D99, D102 and D105.

Design for OneNote workflows. Nothing described in this chapter is built yet.
[Pass 13](../needs/checks/publishing-contract.md#pinned-source-checks) verifies selected paths.
Other observations below are from the study.
[Spine](../00-spine.md) · [adapter](../adapter.md) · [document API](../document-api.md) ·
[permissions](../permissions.md) ·
[UI](../ui.md) · [persistence](../persistence.md)

## 1. Snapshot

NoteCraft organizes notebooks, sections and freeform pages with text, ink and attachments.
The study used `ca0ba582abab56d5a94262c06da05a31db201fae`, version 0.0.34.
`engine`, `store`, `model`, `formats`, `ink`, `import`, `ui-egui` and `mcp`
own commands, on-disk notebooks, page data, rendering/editing and automation.
The web editor's entry point and parity were not established in the studies.
Desktop and headless come first.

| Boundary | From study, not verified |
|---|---|
| UI | egui 0.37.0 from crates.io, with vendored eframe, epaint, winit and accesskit_winit. No shared Craft UI renderer dependency. |
| craft-libs | `craft-i18n@92d392c`, `craft-print@60ede99`, `craft-gpu@d01306b`. Copied `craft-update` at `1b34eba`. See `Cargo.toml:100` in the study. |
| Commands | `crates/engine/src/commands.rs:1600` registry and `session.rs:289` `run_with_origin`. Count unique active specs at the actual pin; count absent from the studies. |
| Format | Folder tree with HTML or CommonMark+GFM page body, metadata and companions, including `ink.svg`, anchors and attachments. `crates/formats/src/markdown.rs`; `crates/store/src/page.rs`. |
| Undo and sync | `crates/ui-egui/src/history.rs:47`, `:76` page undo, ink `Pad::settle` at `inkpad.rs:465`, page writer `crates/store/src/coordination.rs:19` and watcher `crates/engine/src/watch.rs`. |
| Layout and render | `pageedit.rs:82` caret and block layout, `app.rs` renderer and `inkpad.rs` pressure input/recognition. Page protection stays in `store/src/protect.rs`. |

[Source study](../../redesign/apps/notecraft.md) ·
[Workspace adapter study](../../redesign/pair/adapters-workspace.md#notecraft)

## 2. Kinds hosted and slots

Generate `offers/notecraft.desktop.json` from the slots below, at version `1.0` for the listed contracts.
The first executable level is L2, including headless. A web build has no plugin offer in this pass.

| Kind | Slot | Built-in seam from study, not verified | Level | Grade and reason |
|---|---|---|---|---|
| `asset.preset` | Page/ink and print settings | page and ink controls in `crates/ui-egui/src/app.rs` | L0 | S · typed defaults |
| `asset.palette` | Ink and note colors | `crates/ui-egui/src/inkpad.rs` | L0 | S · copy safe values |
| `asset.template` | New page and notebook | `crates/store/src/ops.rs` | L0 | M · checked subtree remap |
| `asset.snippet` | Insert note fragment | editor blocks in `app.rs` under UI | L0 | M · preserve source format |
| `asset.dictionary` | Proofing languages | `crates/ui-egui/src/app/proofing.rs:330` | L0 | M · locale and resource checks |
| `asset.theme`, `asset.workspace`, `asset.keymap`, `asset.locale` | Appearance, pane layout, shortcuts, labels | fixed panels in `crates/ui-egui/src/app.rs:9043`, `:16993` | L0 | M · qualify UI fork and local state |
| `asset.macro` | Page and notebook action recipes | `crates/engine/src/commands.rs:1600` | L0 | M · checked inert steps |
| `asset.model` | Local ink and scan recognition | `crates/ui-egui/src/inkpad.rs:484` | L0 | M · model identity and bounds |
| `text.checker`, `text.completion` | Page Proofing and Rewrite Selection | `app/proofing.rs:330`, `pageedit.rs:82` under UI | L2 | L · semantic ranges and drafts |
| `doc.checker` | Accessibility and link checks | `crates/ui-egui/src/app.rs:14127`, `crates/store/src/links.rs` | L2 | M · scoped tree and links |
| `asset.source`, `data.connector` | Local clip and table library | `crates/import/src/lib.rs` and page import | L2 | L · normalize picked inputs |
| `asset.font` | Package fonts for note text and fields | Page editor and native print font resolution | L0 | M · session registration |
| `cite.source` | Insert reference snippet | `crates/store/src/links.rs` plus editor | L2 | M · typed local metadata |
| `io.importer`, `io.exporter` | Import Notebook and Export | `crates/import/src/lib.rs`, `crates/store/src/export.rs` | L2 | L · stage formats and report loss |
| `command` | Ribbon, search and page menu | `crates/engine/src/commands.rs:1600` | L2 | L · scoped writer |
| `ui.panel`, `ui.inspector` | Right task pane and organizer sections | `crates/ui-egui/src/app.rs:15585`, `app/proofing.rs:515` | L2 add, L3 extend/replace panel | L · focus and restore |
| `ui.param`, `ui.page`, `ui.status` | Job parameters, import/export dialog and status | `crates/ui-egui/src/app.rs:16993`, `poll_import` | L2 | M · typed forms and state |
| `ui.overlay`, `tool.pointer` | Ink preview, text marks and scoped page tool | `inkpad.rs:465`, `pageedit.rs:82` under UI | L2 | L · host input and local geometry |
| `ui.decorations` | Page and outline row badges | `crates/ui-egui/src/app.rs:15632` | L2 | M · authorized committed page state |
| `job` | Ink recognition, clips and batch organization | `inkpad.rs:484`, `poll_import` under UI | L2 | L · detached immutable work |
| `hook.event`, `hook.check` | Committed notebook changes and output check | `crates/engine/src/watch.rs`, `store/src/export.rs` | L2 | M · coalesced and scoped |
| `element.field`, `element.object`, `element.widget` | Equation/variable, shaped object, interactive learning card | `crates/ui-egui/src/pageedit.rs`, `crates/ink/src/lib.rs:168` | L3 | XL · native format and inert fallback |

### Extension offers

| Extension | Kind | Slot | Level |
|---|---|---|---|
| `inference@1` | `text.checker`, `text.completion`, `job` | Local selected text and completed-ink or scan Jobs | L2 |
| `baseline@1` | `element.object`, `element.field` | Inline note flow | L3 |
| `shared@1` | `element.widget` | Learning card records by author | L3 |
| `preview@1` | `command` | Pending edit in a host dialog or page | L2 |
| `batch@1` | `io.importer`, `io.exporter`, `command`, `job` | Reviewed local batch and headless replay | L2 |

Embedded tables are native note content. NoteCraft offers no `table.function@1` or per-page `workspace` view.
A page-specific board is a task pane beside the editor. `scripts@1` is deferred under D94 and O4. Other unlisted
kinds and extensions have no slot.

## 3. Document API

Offer `text`, `table` for embedded note tables, and `page` with page-local geometry.
Project notebook → section group → section → page and subordinate pages, preserving
ordered store ownership. Page owns blocks, floating containers, ink and attachment
references. Expose title, format, outline role, tag, task state, editable/locked status,
language, stable paragraph anchor, link destination and geometry in the correct scope.
Page root links can refer to attachments or recording moments through separately
authorized handles. Native coordinates are not file paths.

Typed edits create/move/copy a subtree, replace text, insert a fragment, change a tag,
patch table cells, preserve internal link referents, and replace selected strokes
with a checked shape. Remap owned link targets on copy. Untouched HTML or Markdown
fragments and companion data remain intact. Build a private plan against all
touched bodies, layouts, anchors and assets. Branch on protected or changed data
before history is staged. Selection retains page focus, text/ink boundary and point space. Read large note scopes in
`query.project::<T>()` pages and validate ordered table list edits against the same page revision.
Page tables support materialized values and edits. Formula results, when produced by a Job, are ordinary content.

Classify counted specs using Query, Edit and Job and Normal, Management, Core
and Internal marks. Record view actions and broker-mediated outcomes separately.
Protection, restore, recording, open-by-path and script routes are host-owned.
Use these 20 native workflows to locate exact IDs at the implementation pin.

| Priority | Workflows in order | Plugin form |
|---|---|---|
| 1–4 | Read selection; Get page outline; Find pages; Find tags | Filter before traversal and counts |
| 5–8 | Follow internal link; Replace text; Apply style; Set proofing language | Typed links and reviewed range changes |
| 9–12 | Create page; Set title; Place page; Copy page | Store ownership, revision and remap |
| 13–16 | Create section; Insert table; Edit table cell; Toggle task tag | Single checked transaction |
| 17–20 | Insert attachment; Insert recording link; Import pages; Export page or notebook | Picker or typed handle, host-stage artifacts |

## 4. Evaluation integration

**Page and section changes.** Parse authorized page blocks as typed text/run, table
or object data. Retain a private mapping from projected grapheme ranges to semantic
paragraph anchors and original format positions. Do not send raw HTML to a text provider.
Treat `Anchors::follow` as a navigation hint. A body-only `save_body_checked` comparison
cannot validate a plugin edit.
Use current editor draft and writer status to choose the captured committed view.
After edit or external watcher notification cancel stale checker work; launch only
after composition settles. No whole-notebook proofing unless explicitly granted.
Keep the page order, revision and captured attachment identities. A local `Connector { schema, pull }` pages
selected data with row keys and source revision, honoring cancellation between pages.
Index admitted page and task fields in the library-scoped `cx.store(Scope::Library).index()`.
Use the notebook watch to retire changed rows and resume a rebuild by explicit Job action.
Task and query panels recheck the page anchor at accept. There is no host-evaluated inline notebook query slot.

### Page identity and study records

Use the [generated notebook calls](../sdk.md#75-app-commands) on a scoped, committed
snapshot. For an untagged block return a temporary occurrence bound to that snapshot.
Reading never writes an anchor. At the first approved edit mint persistent identities
in the same transaction as the change. Preserve them through native moves. Allocate
new identities on copy and remap internal links. An external rewrite that loses or
duplicates the mapping needs manual repair. Never use nearest text, normalized words,
a byte offset or an old paragraph index as the deciding identity. Validate exact text,
format and boundaries against D145. Compare untouched source bytes including leading
newlines, front matter, links and embedded assets after serialization. Refuse a lossy
round trip before history changes.

- **N5.** A panel shows the chosen civil month in an explicit zone. Choose a section,
  date format and inert template in native review. Use the unique key (notebook,
  section, calendar, civil date). Freeze the date at the click. Zone, display name and
  template affect interpretation or creation, never identity. Bind an existing unkeyed
  note only after confirmation. Reject ambiguous names and incomplete section access.
  Under the writer guard open a single matching page or create one with the index entry.
  Racing creators must resolve to the same page or return conflict. Navigation needs
  no history. Undo creation only if that version remains current.
- **N8.** Explicitly bind each selected Markdown card to a durable occurrence and side.
  Page its admitted prompt, answer and schedule. Reveal locally before accepting a
  rating. The command computes a new civil due date from the captured day, algorithm
  version, prior state and rating. Write one native companion record keyed by notebook,
  card, direction and local learner with an expected generation. Keep the schedule
  out of general settings and shared widgets. Two identical prompts remain distinct.
  Copy without borrowing a review history. An altered question needs review before
  reusing progress. One confirmed grade advances once, undo restores the prior record
  with a fresh generation, and a delayed duplicate cannot revive it. Ordinary Markdown
  stays readable with the package absent. No vault-wide scheduling claim.
- **NC100.** Resolve heading occurrences before rendering an index. Replace one
  generated block by its own identity. Exclude it from the input list. A moved heading
  keeps its link, two identical titles retain different links and a second unchanged
  refresh makes no edit.

**Ink.** The pen path holds all raw pointer samples. After `Pad::settle`, offer only
completed selected strokes or a recognized raw-stroke batch to a user-enabled job.
Use pressure, points and optional time in versioned units. Install stable `StrokeId`
with optional capture time. Encoded strokes omit device identifiers. An admitted `asset.model` or user-installed
`.craftmodel` can process a selected stroke or audio input
through `inference@1` and return a bounded shape or transcript with evidence and confidence.
Native recognition has first choice where active. Render a host ghost.
Accept a single ink/text group that preserves or replaces the chosen stroke set exactly.
Undo restores source strokes and their attachments. Ink replay requires explicit timing;
an old stroke with no capture time gets a clear unsupported state. Recording audio
requires its own `media.read` where outside the bound input and a valid time mapping.
Speech marks and links follow the original recording clock.
The [ink operations](../sdk.md#75-app-commands) never infer time from point order. Split and join allocate
new stroke identities. The selection stamp includes grouping, stacking, transform,
pressure and recording generation. Reject a stale connector endpoint or an unsettled
pen group. A native seek does not deliver samples or start playback.

**Sync and consistency.** The external-folder watcher is a source of invalidations.
Keep native multi-file notebook transactions under D25. A separate file export follows D26 and D76.
Take admitted file and metadata digests under store coordination, and recheck before
publication. Stage multi-page bodies, metadata, assets, stroke and link IDs under
one writer plan. Use a durable manifest and startup recovery before opening a notebook.
Require a conditional write or effective exclusion of other writers through replacement.
A last read before rename leaves a race. Without that guarantee offer a detached native copy
at an approved new destination. Never attempt in-place multi-file adoption there.
Recover only files whose current contents match a journal version.
Do not overwrite a third version from a sync client. Report a native conflict.
Use one committed step that the page and ink editors both understand. Reopen never
starts a guest or observes an unfinished plugin journal.
A local reader sees the coherent transaction. An external file-sync process may observe
intermediate files. Recovery reports what was published if a conflicting external write
prevents full rollback. Notebook sharing and remote coauthoring need app-owned sync semantics and
additional authorization. Guest jobs have no sync token or hidden peer revisions.

| Boundary | Formats and output |
|---|---|
| Read and edit | Scoped HTML/CommonMark semantic blocks, typed tables, point-space stroke buffers, attachment handles |
| Cache | Notebook/page/paragraph identity, file digest, representation, layer/anchor revision and grant. Clear projection and geometry separately. |
| Native save, external sync, backup and recovery | Carry committed native body, metadata and companions. No preview or transient recognition result. |
| Page export, print/Print to PDF and rendered images | Freeze page geometry and placements through `crates/store/src/export.rs::prepare` and the actual print sink. Evaluate selected page set and fallback. |
| HTML/Markdown, attachment, notebook copy and clipboard interchange | Preserve records only on qualified native routes. Foreign artifacts materialize supported content and report loss. |
| Other native writers, batch and CLI | Enumerate before advertising. Check stale identical pages, protected sections and unavailable placement on every delivery route. |

For a local web clip, the host passes picked bytes to `io.importer`. Return a draft with sanitized HTML,
selected text and explicit embedded images for host review. No extra file or document grant is needed. Display source
title and capture date as provenance. A URL is inert
and a missing asset stays missing until a separate approved import. Apply one native
page edit and retain its links and headings in printable output.

## 5. UI integration

Add right-edge `PaneArea` task panes beside spelling and thesaurus. Integrate ribbon,
page context and palette items through the existing action router.
Leave fixed notebook tree, page list, editor and ink surface in place.
At L3 extend Organizers and allow explicitly chosen replacements for the Organizers
and Thesaurus bodies. Keep close, focus and Restore native.
Use page-space underlines, margin marks and shapes tied to stable text or ink anchors.
Cards use virtualized render geometry and accessible navigation.
Ink previews are passive. `tool.pointer` owns gestures after the native pen mode admits the tool.
A page board opens beside the editor and uses reviewed native note edits. The editor retains the page body.
Keep section unlock, file conflict, backup/restore and recording approval host-owned.
Qualify vendored pen pressure, pinch, TalkBack and RTL behavior before adopting the
renderer-bearing pin. Verify no guest activity on repaint or pen samples.

## 6. Persistence

Opening and recovery show committed values and run no plugin code (D24). One `hook.event` entry binds to one
event. The host delivers Opened at the first admitted demand of the session (D99).

Persist stable ink IDs and optional time in host-owned `ink.svg` metadata.
Store notebook placement records in a reserved app-owned metadata companion indexed
by stable notebook, page and owner keys. Body, placement and fallback publish together.
Keep opaque newer records unchanged. Test whole-folder sync, backup and export handling
before declaring old reader support. An older writer that drops the companion or breaks
links must refuse editable open of the new native format, or receive a detached export.
Existing unknown retention is unverified. Preserve untouched HTML/Markdown source fragments.
Package portable notebook copies with managed companions and version information.
OneNote interchange uses supported static pages, text, images and logical ink through
a qualified importer/exporter. Do not promise lossless `.one` interop.
Preferences, grants and clipped source authorization remain local.
Store citation and text fallback or a bounded visible drawing for a missing package. Inline elements save
ascent, descent, baseline and accessible text. L3 learning-card widgets store per-author sub-records and
show the [D134 fallback](../persistence.md#shared-widget-recovery) to readers without an active
package. This opaque record profile cannot recompute a merged card. Label stale results and
withhold shared interaction without a verified author mapping and ordered journal.
Native notes, images and ink remain editable independently.

## 7. Required changes to the app

Keep the kit-facing crate within `adapter.lines` (2,500 handwritten non-test Rust lines).

### Revision 2 host seams

Jobs use the shared unit budget `job.unit`, record progress with `cx.checkpoint(&cursor)` and load
`cx.cursor::<T>()` on explicit Resume. The host reacquires handles, validates native dependencies and can let the
user keep a checkpointed partial result. Reopen never resumes a Job.

When a session entry declares `common::OwnData` in `type Access`, the placement owner checks the package and
installation before allowing `tx.set_placement_data` or `tx.placement_blob`. Native save and undo retain sealed
blob references through the common codec.

| Level | Contract | NoteCraft owner from the source study |
|---|---|---|
| L0 | Offline `.craftlicence`, session fonts and validated model resources | Plugins window, native text/print font resolver and desktop model pack install |
| L2 | Paged reads, list edits, Job units and undo groups | `pageedit.rs`, `save_body_checked`, page and ink histories, and the notebook store coordinator. `poll_import` and the task pane expose progress and explicit Resume |
| L2 | Range files, saved locations, library index and publications | `crates/import/src/lib.rs`, `crates/store/src/export.rs` and the notebook identity in the store. Broker exported files, mount storage usage and Clear, and start saved-location recipes only by user action |
| L2 | `inference@1` and font service | App bootstrap supplies the kit compute context with CPU fallback. `inkpad.rs` supplies completed strokes to Jobs. `pageedit.rs` and native print map `cx.fonts()` to matches, metrics and outlines |
| L2 | Bound pages and host preview | Native page editor and dialog chrome display the same pending import or cleanup. The command opens its bound page last. Host drawing stays separate from the entry's data |
| L3 | Placement data, blobs, source identity and widget records | `crates/store/src/{page,coordination}.rs` stores companions with body and fallback. Compare the page or ink source revision before publishing saved analysis. Keep per-author widget records and unknown data |

The kit owns gate, typing scheduler,
driver and UI renderer. The app owns tree, formats, page/ink history and writers.

### Changes to make once in craft-libs

1. **L · Record codec and version gate.** Preserve opaque companion metadata.
   Prove future record round-trip and unsafe reader rejection.
2. **M · Keys and command metadata.** Shared identity/remap and effect flags.
   Prove recursive copy remaps references once and exposure is classified.
3. **L · Task pane and parameter APIs.** Qualify focus, accessible navigation,
   placeholder and replace/restore semantics with the native fork.

### Changes in NoteCraft

1. **M · Bootstrap and routing.** `crates/plugin-adapter`, `engine/src/{commands,session,voice}.rs`,
   UI and MCP. Prove typed origin, same public action and no open execution.
2. **L · Page projection and edits.** `store/src/{page,links,protect}.rs`, formats,
   editor and anchors. Prove exact HTML/Markdown replacement and locked-section refusal.
3. **XL · Multi-file transaction.** `store/src/{ops,coordination}.rs`, `engine/src/watch.rs`,
   page/ink histories. Inject crashed and concurrent writers and prove deterministic recovery.
4. **L · Ink job and composite undo.** Ink crate, `inkpad.rs`, page editor.
   Test pressure, identical strokes, hidden adjacent strokes and original restoration.
5. **L · Local clips, templates and export.** Import, export, file picker and native print.
   Verify staged clips and static clips in print without stale overlays.
6. **L · UI pin and panes.** UI `app.rs`, proofing, theme and native fork; add typed pane keys.
   Prove pen/pinch, RTL, TalkBack and safe restore.
7. **L · Persistent placement and output fallback.** Native page companions and export,
   managed notes/widgets. Test missing entry, sync move, old-version refusal and flattened print.

## 8. Reference plugins

[100-case inventory](../../redesign/apps/notecraft.tsv) · [Individual checks](../needs/checks/notecraft-workflows.md).
Checkers need both scoped read and propose. Local formats and finite operations
are the core target. Cloud clipping and invitations use the post-core permission policy.

| Reference workload | Kinds | Document API level | Permissions and scope | Core outcome |
|---|---|---|---|---|
| NC001 Onetastic | `asset.macro`, `command`, `ui.panel` | App command | `document.read` and `document.edit` for chosen pages; `files` for a picked recipe | L2 · Typed page automation. |
| NC002 OneMore | `command`, `text.checker`, `ui.panel` | Family | `document.read` and `document.edit` for a chosen page | L2 · Local formatting, tags and text edits. |
| NC004 OneNote Batch | `job`, `command` | App command | `document.read`/`document.edit` for selected pages; `files` for exports | L2 · Finite batch with per-file recovery. |
| NC005 OneNote Batch Cloud | `job`, `data.connector` | App command | `files` for picked local export, `network` for account notebook operations | Partial · Local batch; no automatic remote mirror. |
| NC006 OneNote Gem - Favorites | `ui.panel`, `command` | Common | `document.read` for chosen page identities | L2 · Local notebook favorites. |
| NC008 Mind Map for OneNote | `element.object`, `ui.panel`, `command` | Common | `document.read` for selected outline and `document.edit` for canvas placements | L3 · Persist editable mind map with fallback. |
| NC009 Pons for MindManager and OneNote | `data.connector`, `element.object` | Family | Picked outline export, separate document edit for placement. No transfer slot | Partial · Local snapshot from foreign mind maps. |
| NC012 Auto OneNote | `hook.event`, `command` | App command | `document.read`/`document.edit` for chosen page; `background` for unattended events if separately offered | Partial · Finite user jobs and admitted triggers; no unattended remote sync. |
| NC014 Bridge for EndNote and OneNote | `cite.source`, `command` | Family | `files` for picked metadata; `document.edit` for insertion | L2 · Local bibliography note. |
| NC016 Anchor to OneNote for PDF | `io.importer`, `command` | Family | Bound importer bytes and scoped command edit. No transfer slot | Partial · Local manual clipping; no ambient cross-app control. |
| NC018 Gem Table for OneNote | `data.connector`, `command` | Family | `document.read` and `document.edit` for table | L2 · Sort and transform embedded note table. |
| NC021 OneCalendar | `ui.panel` | Common | `document.read` for allowed dates | L2 · Local calendar views. |
| NC026 OneMore Table Formulas | `command`, `data.connector` | Family | `document.read`/`document.edit` on note table | Partial · Materialized results; no worksheet recalculation. |
| NC028 OneMore Reminder Commands | `hook.event`, `ui.panel` | Common | `document.read` on allowed task metadata; `background` for approved unattended native scheduling when implemented | Partial · Local task preview, app scheduler required. |
| NC030 OneMore Snippets | `asset.snippet`, `command` | Family | `document.edit` for inserting captured snippet | L2 · Native editable content. |
| NC031 OneNote Web Clipper | `io.importer`, `command` | Family | Bound importer bytes or `clipboard` for an approved paste. No page lookup | Partial · Offline clip with source provenance. |
| NC032 OneNote Class Notebook | `asset.template`, `job`, `command` | App command | `files` for picked outputs and `document.edit` for local assembly; `network` for named roster lookup | Partial · Offline classroom templates, no bulk cloud dispatch. |
| NC033 Rocketbook OneNote destination | `io.importer`, `job` | Family | Bound scan bytes and separate access for Job inputs. No cloud ingest | Partial · Offline scan and metadata. |
| NC034 Obsidian Importer | `io.importer`, `job` | Family | Bound importer construction, separate grants for extra Job inputs and edits | L2 · Remap links and preserve unresolved references. |
| NC035 Ink Replay (Microsoft OneNote) | `job`, `ui.overlay` | Family | `document.read` for chosen timed strokes | L2 · Playback for newly recorded timing. |
| NC036 Transcription and Ink (Microsoft OneNote) | `command` | Family | `document.read` for selected anchors and `media.read` for the approved recording | Partial · Seek by recorded ink timestamps. Missing alignment disables seek. No transcription required. |
| NC037 Math Assistant (Microsoft OneNote) | `job`, `element.field`, `ui.panel`, `command` | Family | `document.read` for selected strokes and `document.edit` for insertion | Partial · Correct a math candidate before field creation. Raster OCR cannot establish equation recognition. |
| NC038 MyScript Notes handwriting conversion | `job`, `command`, `ui.overlay` | Family | `document.read` on completed strokes and `document.edit` for reviewed replacement | Partial · Requires a qualified stroke model. Offline handwriting candidates. |
| NC039 MyScript Notes shape conversion | `job`, `command`, `ui.overlay` | Family | `document.read` on completed strokes and `document.edit` for reviewed replacement | Partial · Requires a qualified stroke model. One accepted native shape with undo. |
| NC044 Make Blank Annual Journal | `asset.template`, `element.object`, `command` | Family | `document.edit` for generated notebook fragment | L3 · Durable page bundle and fallback. |
| NC054 Import CSV | `io.importer`, `command` | Family | Bound importer construction, `document.edit` for separate command insertion | L2 · Local typed table. |
| NC056 Search & Replace | `text.checker`, `command` | Family | `document.read`/`document.propose` for findings and `document.edit` for explicit batch | L2 · Exact ranges and protected sections. |
| NC067 Add Footnote | `element.field`, `command` | Family | `document.edit` for note anchor and field | L3 · Break and link references preserved. |
| NC069 Recent Edits with Author Info | `doc.checker`, `ui.panel` | Common | `document.read` for explicitly opted-in local history | Partial · No assumed remote identity or hidden history. |
| NC072 Collect Clipped URLs | `doc.checker`, `job` | Common | `document.read` for selected clips; `files` for report | L2 · URL display as inert values. |
| NC079 Show Ink Anchors | `ui.overlay`, `ui.panel` | Family | `document.read` for selected ink coordinates and link fields | L2 · Clip overlay to visible page. |
| NC083 Extract segment | `command`, `job` | Family | `document.read`/`document.edit` for extracted region and destination | L2 · Preserve native linking. |
| NC085 Perfect Printouts | `io.importer`, `command`, `job` | Family | Bound importer bytes, scoped read and edit for later layout | L2 · Native printouts with static images and retained labels. |
| NC088 Sort Pages | `command` | App command | `document.read`/`document.edit` in admitted notebook branch | L2 · Stable sorted subtree without lost descendants. |
| NC091 Function | `command`, `data.connector` | Family | `document.read`/`document.edit` on picked cells | Partial · One-shot formula result; no live calc. |
| NC094 Tag Summary for Specific Tag | `doc.checker`, `command` | Common | `document.read` for selected tag scope and `document.edit` if creating summary | L2 · No withheld counts. |
| NC098 Template Notebook Structure | `asset.template` | Common | None for asset listing; host user chooses insertion | L0 · Portable notebook structure. |
| NC100 TOC in Current Page | `command` | Family | `document.read` for selected page structure; `document.edit` for insert | L2 · Native heading links and resolved targets. |

### Checked product coverage

**2 buildable · 8 buildable with a stated loss · 0 blocked** across 10 checked Note product rows.
The checked baseline has the same counts. See the [study](../needs/office-notes.md#3-teardowns) and its
[independent check](../needs/checks/office-notes.md#4-verdicts-retested).

| Rows | Verdict | Revision 2 basis |
|---|---|---|
| N5 Calendar | Buildable | D150 binds local navigation and guarded creation to one civil day in the chosen section. |
| N8 Spaced Repetition | Buildable | D150 gives a selected card a reviewed, durable schedule and a checked source occurrence. Private settings alone could not supply this. |
| N1 Dataview, N3 Tasks | With loss | D57 and D65 support watched notebook indexes and stable row summaries in panes. Live inline query results have no contract. DataviewJS stays out under D94. |
| N2 Templater | With loss | Typed templates and reviewed native command steps fit. User JavaScript, shell commands and general branching template programs stay outside the core. |
| N4 Kanban, N6 Excalidraw | With loss | A board in a side pane and a bounded diagram with an element fallback fit. D95 leaves the per-page editor/workspace slot unoffered. Shared drawing sessions depend on the app's sharing service. |
| N7 Git | With loss | Picked local history can be inspected. There is no guest repository action or subprocess on grant of a folder. Remote sync waits for D67 and host-owned repository conflict handling. |
| N9 Web Clipper | With loss | Picked captures import locally. Browser capture stays outside the plugin system. Hosted Interpreter waits for D67. |
| N10 Copilot | With loss | D65 and D66 support a scoped local index and local model operations backed by the offered profile. Hosted grounding and named model-server links wait for D67. |

### Recommended inventory additions

| Add | Change or flag |
|---|---|
| The ten note teardown workflows, including Excalidraw; native Bases; Notion databases and views; Sync and Publish; theme tokens versus CSS | Keep NC031 as a browser-capture comparison. Track native Bases separately from plugin Kanban. |

<a id="10-risks-and-open-questions"></a>

## Risks and open questions

| Risk | Settlement |
|---|---|
| Editor and file writer diverge | Change unsaved content and sync a backing file mid-job. Compare body, anchors, ink and redo. |
| Multi-file rollback races external sync | Fault-inject every publication stage and prove recovery preserves a third version. |
| Stylus regression | Compare pen pressure, pinch, pointer latency, RTL and TalkBack before changing pins. |
| Formats lose style or anchors | Round-trip staged edits in both HTML and Markdown, portable copy, print and supported OneNote interchange. |
| Legacy ink has no time | Verify newly captured timing and explicit unavailability for old traces. |
| Cross-notebook scope leaks | Test same paragraph IDs, hidden attachments, linked refs and locked sections across notebooks. |

<a id="9-first-five-proof-plugins"></a>

## 9. First work packages and closing proofs

EffectCraft closes the first adapter proofs for the suite. Reuse its qualified kit paths in the order below.

1. **L0 · Records and coordination.** Reuse EffectCraft's lifecycle and record conformance, including inert open.
   Close with unknown page metadata retained and guarded recovery that preserves a sync client's third version.
2. **L2 · Repeated words.** Reuse WordCraft and DesignCraft checker bytes and the shared staged-edit path. Close
   with matching findings in authorized HTML and Markdown, no edit to protected text and a stale reply discarded
   after an external file change.
3. **L2 · Local clipping and templates.** Close with an imported clip that prints from native material, linked
   template pages copied with remapped IDs, and old destination bytes after a failed export.
4. **L2 · Offline handwriting and indexed tasks.** Close with an explicitly resumed Job rejecting a stale page,
   completed strokes restored by one Undo and task panes omitting barred pages.
5. **L3 · Durable math and learning card.** Close with per-author edits merged, baseline preserved, and readable
   print fallback after a sync move and package removal.
