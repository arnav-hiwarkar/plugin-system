# NoteCraft

Design for OneNote workflows. Nothing described in this chapter is built yet.
Baseline app facts and source references are **from study, not verified** here.
[Spine](../00-spine.md) · [adapter](../adapter.md) · [document API](../document-api.md) · [permissions](../permissions.md) ·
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

[Source study](../../redesign/apps/notecraft.md) · [Workspace adapter study](../../redesign/pair/adapters-workspace.md#notecraft)

## 2. Kinds hosted and slots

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
| `cite.source` | Insert reference snippet | `crates/store/src/links.rs` plus editor | L2 | M · typed local metadata |
| `io.importer`, `io.exporter` | Import Notebook and Export | `crates/import/src/lib.rs`, `crates/store/src/export.rs` | L2 | L · stage formats and report loss |
| `command` | Ribbon, search and page menu | `crates/engine/src/commands.rs:1600` | L2 | L · scoped writer |
| `ui.panel`, `ui.inspector` | Right task pane and organizer sections | `crates/ui-egui/src/app.rs:15585`, `app/proofing.rs:515` | L2 add, L3 extend/replace panel | L · focus and restore |
| `ui.param`, `ui.page`, `ui.status` | Job parameters, import/export and status | `crates/ui-egui/src/app.rs:16993`, `poll_import` | L2 | M · typed forms and state |
| `ui.overlay`, `tool.pointer` | Ink preview, text marks and scoped page tool | `inkpad.rs:465`, `pageedit.rs:82` under UI | L2 | L · host input and local geometry |
| `ui.decorations` | Page and outline row badges | `crates/ui-egui/src/app.rs:15632` | L2 | M · authorized committed page state |
| `job` | Ink recognition, clips and batch organization | `inkpad.rs:484`, `poll_import` under UI | L2 | L · detached immutable work |
| `hook.event`, `hook.check` | Committed notebook changes and output check | `crates/engine/src/watch.rs`, `store/src/export.rs` | L2 | M · coalesced and scoped |
| `element.field`, `element.object`, `element.widget` | Equation/variable, shaped object, interactive learning card | `crates/ui-egui/src/pageedit.rs`, `crates/ink/src/lib.rs:168` | L3 | XL · native format and inert fallback |

No L1 Processor. Ink access is a finished-stroke job and tables are note content,
so motion, brush, raster/vector/color, mesh/material, audio, note/animation, expression
and formula Processors are outside the offer.
No guest snap or continuous stroke plugin in the first profile.
Exclude `io.codec`, `io.preview`, `ui.lane`, `element.chart` and `hook.timer`.
LUT, pattern, gradient, standalone brush and shader asset forms have no package consumer.
Printed and recorded media stay native and retain their own authority.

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
before history is staged. Selection retains page focus, text/ink boundary and point space.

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
Wire `Anchors::follow` and `save_body_checked` under one compatible commit.
Use current editor draft and writer status to choose the captured committed view.
After edit or external watcher notification cancel stale checker work; launch only
after composition settles. No whole-notebook proofing unless explicitly granted.
Keep page tree vector, page revision and authoritatively captured attachment identities.

**Ink.** The pen path holds all raw pointer samples. After `Pad::settle`, offer only
completed selected strokes or a recognized raw-stroke batch to a user-enabled job.
Use pressure, points and optional time in versioned units. Install stable `StrokeId`
with optional capture time. Encoded strokes omit device identifiers. A local packaged
model returns a bounded shape or transcription with range evidence and confidence.
Native recognition has first choice where active. Render a host ghost.
Accept a single ink/text group that preserves or replaces the chosen stroke set exactly.
Undo restores source strokes and their attachments. Ink replay requires explicit timing;
an old stroke with no capture time gets a clear unsupported state. Recording audio
requires its own `media.read` where outside the bound input and a valid time mapping.
Speech marks and links follow the original recording clock.

**Sync and consistency.** The external-folder watcher is a source of invalidations.
Take admitted file and metadata digests under store coordination, and recheck before
publication. Stage multi-page bodies, metadata, assets, stroke and link IDs under
one writer plan. Use a durable manifest and startup recovery before opening a notebook.
Reverify expected old bytes at each publication and stop on a foreign change.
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

For a local web clip, import picked sanitized HTML, selected text and explicit
embedded images. Display source title and capture date as provenance. A URL is inert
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
An ink preview never captures pointer before the native pen mode accepts a tool switch.
Keep section unlock, file conflict, backup/restore and recording approval host-owned.
Qualify vendored pen pressure, pinch, TalkBack and RTL behavior before adopting the
renderer-bearing pin. Verify no guest activity on repaint or pen samples.

## 6. Persistence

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
Store citation and text fallback or a bounded visible drawing for a missing package.
Native notes, images and ink remain editable independently.

## 7. Required changes to the app

S <200 lines, M <800, L <2,500, XL ≥2,500. The kit owns gate, typing scheduler,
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

[100-case inventory](../../redesign/apps/notecraft.tsv). Local formats and finite operations
are the core target. Cloud clipping and invitations use the post-core permission policy.

| Reference workload | Kinds | Document API level | Permissions and scope | Core outcome |
|---|---|---|---|---|
| NC001 Onetastic | `asset.macro`, `command`, `ui.panel` | App command | `document.read` and `document.edit` for chosen pages; `files` for a picked recipe | L2 · Typed page automation. |
| NC002 OneMore | `command`, `text.checker`, `ui.panel` | Family | `document.read` and `document.edit` for a chosen page | L2 · Local formatting, tags and text edits. |
| NC004 OneNote Batch | `job`, `command` | App command | `document.read`/`document.edit` for selected pages; `files` for exports | L2 · Finite batch with per-file recovery. |
| NC005 OneNote Batch Cloud | `job`, `data.connector` | App command | `files` for picked local export, `network` for account notebook operations | Partial · Local batch; no automatic remote mirror. |
| NC006 OneNote Gem - Favorites | `ui.panel`, `command` | Common | `document.read` for chosen page identities | L2 · Local notebook favorites. |
| NC008 Mind Map for OneNote | `element.object`, `ui.panel`, `command` | Common | `document.read` for selected outline and `document.edit` for canvas placements | L3 · Persist editable mind map with fallback. |
| NC009 Pons for MindManager and OneNote | `data.connector`, `element.object` | Family | `files` for picked outline exports; `transfer` when a supported Craft peer offers a typed value | Partial · Local snapshot from foreign mind maps. |
| NC012 Auto OneNote | `hook.event`, `command` | App command | `document.read`/`document.edit` for chosen page; `background` for unattended events if separately offered | Partial · Finite user jobs and admitted triggers; no unattended remote sync. |
| NC014 Bridge for EndNote and OneNote | `cite.source`, `command` | Family | `files` for picked metadata; `document.edit` for insertion | L2 · Local bibliography note. |
| NC016 Anchor to OneNote for PDF | `io.importer`, `command` | Family | `files` for picked PDF content or `transfer` across supported Craft apps | Partial · Local manual clipping; no ambient cross-app control. |
| NC018 Gem Table for OneNote | `data.connector`, `command` | Family | `document.read` and `document.edit` for table | L2 · Sort and transform embedded note table. |
| NC021 OneCalendar | `ui.panel` | Common | `document.read` for allowed dates | L2 · Local calendar views. |
| NC026 OneMore Table Formulas | `command`, `data.connector` | Family | `document.read`/`document.edit` on note table | Partial · Materialized results; no worksheet recalculation. |
| NC028 OneMore Reminder Commands | `hook.event`, `ui.panel` | Common | `document.read` on allowed task metadata; `background` for approved unattended native scheduling when implemented | Partial · Local task preview, app scheduler required. |
| NC030 OneMore Snippets | `asset.snippet`, `command` | Family | `document.edit` for inserting captured snippet | L2 · Native editable content. |
| NC031 OneNote Web Clipper | `io.importer`, `command` | Family | `files` for picked HTML or clipboard on approved paste; `network` for approved page lookup if available | Partial · Offline clip with source provenance. |
| NC032 OneNote Class Notebook | `asset.template`, `job`, `command` | App command | `files` for picked outputs and `document.edit` for local assembly; `network` for named roster lookup | Partial · Offline classroom templates, no bulk cloud dispatch. |
| NC033 Rocketbook OneNote destination | `io.importer`, `job` | Family | `files` for picked scan; `network` for named cloud ingest if qualified | Partial · Offline scan and metadata. |
| NC034 Obsidian Importer | `io.importer`, `job` | Family | `files` for picked source and `document.edit` for imported notebook | L2 · Remap links and preserve unresolved references. |
| NC035 Ink Replay (Microsoft OneNote) | `job`, `ui.panel` | Family | `document.read` for chosen timed strokes | L2 · Playback for newly recorded timing. |
| NC036 Transcription and Ink (Microsoft OneNote) | `job`, `command` | Family | media.read on the chosen recording; `document.edit` for native transcript; `network` only for reviewed cloud speech | Partial · Timed local transcript and links; no synthetic historic timing. |
| NC037 Math Assistant (Microsoft OneNote) | `element.field`, `ui.panel`, `command` | Family | `document.read`/`document.edit` for chosen math; no network for bundled model | L3 · Editable field with instructive fallback. |
| NC038 MyScript Notes handwriting conversion | `job`, `command`, `ui.overlay` | Family | `document.propose` for recognition and `document.edit` only for explicit edit; local model | L2 · Offline handwriting candidates. |
| NC039 MyScript Notes shape conversion | `job`, `command`, `ui.overlay` | Family | `document.propose` for ghost; `document.edit` only for explicit edit; local model | L2 · One accepted native shape with undo. |
| NC044 Make Blank Annual Journal | `asset.template`, `element.object`, `command` | Family | `document.edit` for generated notebook fragment | L3 · Durable page bundle and fallback. |
| NC054 Import CSV | `io.importer`, `command` | Family | `files` for picked CSV and `document.edit` for inserted table | L2 · Local typed table. |
| NC056 Search & Replace | `text.checker`, `command` | Family | `document.read`/`document.propose` for findings and `document.edit` for explicit batch | L2 · Exact ranges and protected sections. |
| NC067 Add Footnote | `element.field`, `command` | Family | `document.edit` for note anchor and field | L3 · Break and link references preserved. |
| NC069 Recent Edits with Author Info | `doc.checker`, `ui.panel` | Common | `document.read` for explicitly opted-in local history | Partial · No assumed remote identity or hidden history. |
| NC072 Collect Clipped URLs | `doc.checker`, `job` | Common | `document.read` for selected clips; `files` for report | L2 · URL display as inert values. |
| NC079 Show Ink Anchors | `ui.overlay`, `ui.panel` | Family | `document.read` for selected ink coordinates and link fields | L2 · Clip overlay to visible page. |
| NC083 Extract segment | `command`, `job` | Family | `document.read`/`document.edit` for extracted region and destination | L2 · Preserve native linking. |
| NC085 Perfect Printouts | `io.importer`, `command`, `job` | Family | `files` for chosen input and `document.edit` for edit | L2 · Native printouts with static images and retained labels. |
| NC088 Sort Pages | `command` | App command | `document.read`/`document.edit` in admitted notebook branch | L2 · Stable sorted subtree without lost descendants. |
| NC091 Function | `command`, `data.connector` | Family | `document.read`/`document.edit` on picked cells | Partial · One-shot formula result; no live calc. |
| NC094 Tag Summary for Specific Tag | `doc.checker`, `command` | Common | `document.read` for selected tag scope and `document.edit` if creating summary | L2 · No withheld counts. |
| NC098 Template Notebook Structure | `asset.template` | Common | None for asset listing; host user chooses insertion | L0 · Portable notebook structure. |
| NC100 TOC in Current Page | `doc.checker`, `command` | Family | `document.read` for selected page structure; `document.edit` for insert | L2 · Native heading links and resolved targets. |

### Coverage of all 100 inventory rows

L0 **2** · L1 **0** · L2 **78** · L3 **4** · Partial **16** · Blocked **0**.

| Core outcome | Inventory IDs | Basis and limiting dependency |
|---|---|---|
| L0 | NC098–NC099 | Inert notebook structure and snippet assets. |
| L2 | NC001–NC004, NC006–NC007, NC011, NC014–NC015, NC018, NC020–NC025, NC027, NC029–NC030, NC034–NC035, NC038–NC043, NC045–NC066, NC068, NC070–NC088, NC089–NC090, NC092–NC097, NC100 | Local edits, text, table, archive, navigation, completed ink and organization. |
| L3 | NC008, NC037, NC044, NC067 | Document-owned mind map, math, reusable generated page or inline note field with fallback. |
| Partial | NC005, NC009–NC010, NC012–NC013, NC016–NC017, NC019, NC026, NC028, NC031–NC033, NC036, NC069, NC091 | Offline file, native edits, selected metadata or capture subset. Full workflows require reviewed transport, transfer, provider format, native reminder machinery, timed audio/ink, formula engine or author data. |

## 9. First five proof plugins

1. **Repeated words.** Reuse the WordCraft and DesignCraft checker bytes on a mixed
   RTL note, including a hot external-file edit while results are pending.
2. **Local clip.** Import selected HTML and one image with provenance. Reopen and
   print with the entry absent. No unexpected retrieval.
3. **Notebook template.** Duplicate linked pages and attachments with new IDs.
   Inject a crash and conflicting sync change during publish.
4. **Offline handwriting.** Project completed strokes and review native replacement.
   Restore the precise points and pressure in one undo.
5. **Durable math note.** Save L3 math and ink labels, remove the package, then print
   and verify a faithful fallback and recovery after sync.

## 10. Risks and open questions

| Risk | Settlement |
|---|---|
| Editor and file writer diverge | Change unsaved content and sync a backing file mid-job. Compare body, anchors, ink and redo. |
| Multi-file rollback races external sync | Fault-inject every publication stage and prove recovery preserves a third version. |
| Stylus regression | Compare pen pressure, pinch, pointer latency, RTL and TalkBack before changing pins. |
| Formats lose style or anchors | Round-trip staged edits in both HTML and Markdown, portable copy, print and supported OneNote interchange. |
| Legacy ink has no time | Verify newly captured timing and explicit unavailability for old traces. |
| Cross-notebook scope leaks | Test same paragraph IDs, hidden attachments, linked refs and locked sections across notebooks. |

## Spine change requests

- Extend the shared persistence guidance for multi-file notebooks changed by a
  separate sync client. Native commits require guarded recovery and an explicit conflict outcome.
